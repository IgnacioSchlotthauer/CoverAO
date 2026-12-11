//! Paquetes cliente → servidor (`ClientPacketID`, Protocol.bas).
//!
//! **Generado** por `tools/gen_protocol.py` a partir de los `Handle*` del servidor.
//! No editar a mano.

#![allow(clippy::too_many_lines)]

use crate::bytequeue::{ByteQueue, QResult, Reader};

/// Cantidad de IDs de cliente (`LAST_CLIENT_PACKET_ID` es 244, pero hay 248).
pub const CLIENT_PACKET_COUNT: u8 = 248;

/// Un paquete del cliente ya decodificado.
#[derive(Debug, Clone, PartialEq)]
pub enum ClientPacket {
    /// ID 0 — `HandleLoginAccount` (Protocol.bas:16803).
    ConnectAccount {
        user_name: String,
        user_password: String,
    },
    /// ID 1 — `HandleLoginNewAccount` (Protocol.bas:16780).
    CreateNewAccount {
        user_name: String,
        user_password: String,
        user_email: String,
        user_answer: String,
        user_question: u8,
    },
    /// ID 2 — `HandleLoginExistingChar` (Protocol.bas:1289).
    LoginExistingChar { user_name: String, cuenta: String },
    /// ID 3 — `HandleLoginNewChar` (Protocol.bas:1349).
    LoginNewChar {
        user_name: String,
        account: String,
        race: u8,
        gender: u8,
        class: u8,
        skills: [u8; 27],
        homeland: u8,
        fuerza: u8,
        agilidad: u8,
        carisma: u8,
        constitucion: u8,
        inteligencia: u8,
        cabeza: i16,
    },
    /// ID 4 — `HandleTalk` (Protocol.bas:1434).
    Talk { chat: String, talk_mode: u8 },
    /// ID 5 — `HandleWhisper` (Protocol.bas:1493).
    Whisper {
        target_char_index: i16,
        chat: String,
    },
    /// ID 6 — `HandleWalk` (Protocol.bas:1586).
    /// Chequeo original: `incomingData.length < 2`; tamaño real 2.
    Walk { heading: u8 },
    /// ID 7 — `HandleRequestPositionUpdate` (Protocol.bas:1679).
    RequestPositionUpdate,
    /// ID 8 — `HandleAttack` (Protocol.bas:1696).
    Attack,
    /// ID 9 — `HandlePickUp` (Protocol.bas:1755).
    PickUp,
    /// ID 10 — `HanldeCombatModeToggle` (Protocol.bas:1788).
    CombatModeToggle,
    /// ID 11 — `HandleSafeToggle` (Protocol.bas:1813).
    SafeToggle,
    /// ID 12 — `HandleResuscitationToggle` (Protocol.bas:1838).
    ResuscitationSafeToggle,
    /// ID 13 — `HandleRequestGuildLeaderInfo` (Protocol.bas:1861).
    RequestGuildLeaderInfo,
    /// ID 14 — `HandleRequestEstadisticas` (Protocol.bas:1878).
    RequestEstadisticas,
    /// ID 15 — `HandleCommerceEnd` (Protocol.bas:1898).
    CommerceEnd,
    /// ID 16 — `HandleUserCommerceEnd` (Protocol.bas:1917).
    UserCommerceEnd,
    /// ID 17 — `HandleBankEnd` (Protocol.bas:1945).
    BankEnd,
    /// ID 18 — `HandleUserCommerceOk` (Protocol.bas:1966).
    UserCommerceOk,
    /// ID 19 — `HandleUserCommerceReject` (Protocol.bas:1984).
    UserCommerceReject,
    /// ID 20 — `HandleDrop` (Protocol.bas:2014).
    /// Chequeo original: `incomingData.length < 4`; tamaño real 6.
    Drop { slot: u8, amount: i32 },
    /// ID 21 — `HandleCastSpell` (Protocol.bas:2066).
    /// Chequeo original: `incomingData.length < 2`; tamaño real 2.
    CastSpell { spell: u8 },
    /// ID 22 — `HandleLeftClick` (Protocol.bas:2105).
    /// Chequeo original: `incomingData.length < 3`; tamaño real 3.
    LeftClick { x: u8, y: u8 },
    /// ID 23 — `HandleDoubleClick` (Protocol.bas:2135).
    /// Chequeo original: `incomingData.length < 3`; tamaño real 3.
    DoubleClick { x: u8, y: u8 },
    /// ID 24 — `HandleWork` (Protocol.bas:2165).
    /// Chequeo original: `incomingData.length < 2`; tamaño real 2.
    Work { skill: u8 },
    /// ID 25 — `HandleUseSpellMacro` (Protocol.bas:2234).
    UseSpellMacro,
    /// ID 26 — `HandleUseItem` (Protocol.bas:2251).
    /// Chequeo original: `incomingData.length < 2`; tamaño real 2.
    UseItem { slot: u8 },
    /// ID 27 — `HandleCraftBlacksmith` (Protocol.bas:2287).
    /// Chequeo original: `incomingData.length < 3`; tamaño real 3.
    CraftBlacksmith { item: i16 },
    /// ID 28 — `HandleCraftCarpenter` (Protocol.bas:2319).
    /// Chequeo original: `incomingData.length < 3`; tamaño real 3.
    CraftCarpenter { item: i16 },
    /// ID 29 — `HandleWorkLeftClick` (Protocol.bas:2351).
    /// Chequeo original: `incomingData.length < 4`; tamaño real 4.
    WorkLeftClick { x: u8, y: u8, skill: u8 },
    /// ID 30 — `HandleCreateNewGuild` (Protocol.bas:2774).
    CreateNewGuild {
        desc: String,
        guild_name: String,
        site: String,
        codex: String,
    },
    /// ID 31 — `HandleSpellInfo` (Protocol.bas:2837).
    /// Chequeo original: `incomingData.length < 2`; tamaño real 2.
    SpellInfo { spell_slot: u8 },
    /// ID 32 — `HandleEquipItem` (Protocol.bas:2885).
    /// Chequeo original: `incomingData.length < 2`; tamaño real 2.
    EquipItem { item_slot: u8 },
    /// ID 33 — `HandleChangeHeading` (Protocol.bas:2924).
    /// Chequeo original: `incomingData.length < 2`; tamaño real 2.
    ChangeHeading { heading: u8 },
    /// ID 34 — `HandleModifySkills` (Protocol.bas:2977).
    ModifySkills { points: [u8; 27] },
    /// ID 35 — `HandleTrain` (Protocol.bas:3038).
    /// Chequeo original: `incomingData.length < 2`; tamaño real 2.
    Train { pet_index: u8 },
    /// ID 36 — `HandleCommerceBuy` (Protocol.bas:3083).
    /// Chequeo original: `incomingData.length < 4`; tamaño real 4.
    CommerceBuy { slot: u8, amount: i16 },
    /// ID 37 — `HandleBankExtractItem` (Protocol.bas:3135).
    /// Chequeo original: `incomingData.length < 4`; tamaño real 4.
    BankExtractItem { slot: u8, amount: i16 },
    /// ID 38 — `HandleCommerceSell` (Protocol.bas:3180).
    /// Chequeo original: `incomingData.length < 4`; tamaño real 4.
    CommerceSell { slot: u8, amount: i16 },
    /// ID 39 — `HandleBankDeposit` (Protocol.bas:3226).
    /// Chequeo original: `incomingData.length < 4`; tamaño real 4.
    BankDeposit { slot: u8, amount: i16 },
    /// ID 40 — `HandleForumPost` (Protocol.bas:3271).
    ForumPost { title: String, msg: String },
    /// ID 41 — `HandleMoveSpell` (Protocol.bas:3356).
    /// Chequeo original: `incomingData.length < 3`; tamaño real 3.
    MoveSpell { unused: bool, unused2: u8 },
    /// ID 42 — `HandleClanCodexUpdate` (Protocol.bas:3388).
    ClanCodexUpdate { desc: String, codex: String },
    /// ID 43 — `HandleUserCommerceOffer` (Protocol.bas:3437).
    /// Chequeo original: `incomingData.length < 6`; tamaño real 6.
    UserCommerceOffer { slot: u8, amount: i32 },
    /// ID 44 — `HandleGuildAcceptPeace` (Protocol.bas:3534).
    GuildAcceptPeace { guild: String },
    /// ID 45 — `HandleGuildRejectAlliance` (Protocol.bas:3590).
    GuildRejectAlliance { guild: String },
    /// ID 46 — `HandleGuildRejectPeace` (Protocol.bas:3646).
    GuildRejectPeace { guild: String },
    /// ID 47 — `HandleGuildAcceptAlliance` (Protocol.bas:3702).
    GuildAcceptAlliance { guild: String },
    /// ID 48 — `HandleGuildOfferPeace` (Protocol.bas:3758).
    GuildOfferPeace { guild: String, proposal: String },
    /// ID 49 — `HandleGuildOfferAlliance` (Protocol.bas:3812).
    GuildOfferAlliance { guild: String, proposal: String },
    /// ID 50 — `HandleGuildAllianceDetails` (Protocol.bas:3866).
    GuildAllianceDetails { guild: String },
    /// ID 51 — `HandleGuildPeaceDetails` (Protocol.bas:3921).
    GuildPeaceDetails { guild: String },
    /// ID 52 — `HandleGuildRequestJoinerInfo` (Protocol.bas:3976).
    GuildRequestJoinerInfo { user: String },
    /// ID 53 — `HandleGuildAlliancePropList` (Protocol.bas:4030).
    GuildAlliancePropList,
    /// ID 54 — `HandleGuildPeacePropList` (Protocol.bas:4047).
    GuildPeacePropList,
    /// ID 55 — `HandleGuildDeclareWar` (Protocol.bas:4064).
    GuildDeclareWar { guild: String },
    /// ID 56 — `HandleGuildNewWebsite` (Protocol.bas:4123).
    GuildNewWebsite { unused: String },
    /// ID 57 — `HandleGuildAcceptNewMember` (Protocol.bas:4166).
    GuildAcceptNewMember { user_name: String },
    /// ID 58 — `HandleGuildRejectNewMember` (Protocol.bas:4226).
    GuildRejectNewMember { user_name: String, reason: String },
    /// ID 59 — `HandleGuildKickMember` (Protocol.bas:4289).
    GuildKickMember { user_name: String },
    /// ID 60 — `HandleGuildUpdateNews` (Protocol.bas:4344).
    GuildUpdateNews { unused: String },
    /// ID 61 — `HandleGuildMemberInfo` (Protocol.bas:4387).
    GuildMemberInfo { unused: String },
    /// ID 62 — `HandleGuildOpenElections` (Protocol.bas:4430).
    GuildOpenElections,
    /// ID 63 — `HandleGuildRequestMembership` (Protocol.bas:4455).
    GuildRequestMembership { guild: String, application: String },
    /// ID 64 — `HandleGuildRequestDetails` (Protocol.bas:4509).
    GuildRequestDetails { unused: String },
    /// ID 65 — `HandleOnline` (Protocol.bas:4552).
    Online,
    /// ID 66 — `HandleQuit` (Protocol.bas:4580).
    Quit,
    /// ID 67 — `HandleGuildLeave` (Protocol.bas:4624).
    GuildLeave,
    /// ID 68 — `HandleRequestAccountState` (Protocol.bas:4653).
    RequestAccountState,
    /// ID 69 — `HandlePetStand` (Protocol.bas:4710).
    PetStand,
    /// ID 70 — `HandlePetFollow` (Protocol.bas:4753).
    PetFollow,
    /// ID 71 — `HandleTrainList` (Protocol.bas:4796).
    TrainList,
    /// ID 72 — `HandleRest` (Protocol.bas:4850).
    Rest,
    /// ID 73 — `HandleMeditate` (Protocol.bas:4895).
    Meditate,
    /// ID 74 — `HanDleHogar` (Protocol.bas:4836).
    Hogar,
    /// ID 75 — `HandleResucitate` (Protocol.bas:4949).
    Resucitate,
    /// ID 76 — `HandleHeal` (Protocol.bas:4986).
    Heal,
    /// ID 77 — `HandleHelp` (Protocol.bas:5041).
    Help,
    /// ID 78 — `HandleRequestStats` (Protocol.bas:5024).
    RequestStats,
    /// ID 79 — `HandleCommerceStart` (Protocol.bas:5058).
    CommerceStart,
    /// ID 80 — `HandleBankStart` (Protocol.bas:5152).
    BankStart,
    /// ID 81 — `HandleEnlist` (Protocol.bas:5195).
    Enlist,
    /// ID 82 — `HandleInformation` (Protocol.bas:5234).
    Information,
    /// ID 83 — `HandleReward` (Protocol.bas:5279).
    Reward,
    /// ID 84 — `HandleRequestMOTD` (Protocol.bas:5330).
    RequestMOTD,
    /// ID 85 — `HandleUpTime` (Protocol.bas:5347).
    UpTime,
    /// ID 86 — `HandlePartyLeave` (Protocol.bas:5386).
    PartyLeave,
    /// ID 87 — `HandlePartyCreate` (Protocol.bas:5403).
    PartyCreate,
    /// ID 88 — `HandlePartyJoin` (Protocol.bas:5422).
    PartyJoin,
    /// ID 89 — `HandleInquiry` (Protocol.bas:5439).
    Inquiry,
    /// ID 90 — `HandleGuildMessage` (Protocol.bas:5456).
    GuildMessage { chat: String },
    /// ID 91 — `HandlePartyMessage` (Protocol.bas:5511).
    PartyMessage { chat: String },
    /// ID 92 — `HandleCentinelReport` (Protocol.bas:5565).
    /// Chequeo original: `incomingData.length < 3`; tamaño real 3.
    CentinelReport { unused: i16 },
    /// ID 93 — `HandleGuildOnline` (Protocol.bas:5589).
    GuildOnline,
    /// ID 94 — `HandlePartyOnline` (Protocol.bas:5616).
    PartyOnline,
    /// ID 95 — `HandleCouncilMessage` (Protocol.bas:5633).
    CouncilMessage { chat: String },
    /// ID 96 — `HandleRoleMasterRequest` (Protocol.bas:5689).
    RoleMasterRequest { request: String },
    /// ID 97 — `HandleGMRequest` (Protocol.bas:5739).
    GMRequest,
    /// ID 98 — `HandleBugReport` (Protocol.bas:5765).
    BugReport { bug_report: String },
    /// ID 99 — `HandleChangeDescription` (Protocol.bas:5820).
    ChangeDescription { description: String },
    /// ID 100 — `HandleGuildVote` (Protocol.bas:5876).
    GuildVote { vote: String },
    /// ID 101 — `HandlePunishments` (Protocol.bas:5928).
    Punishments { name: String },
    /// ID 102 — `HandleChangePassword` (Protocol.bas:6003).
    ChangePassword { old_pass: String, new_pass: String },
    /// ID 103 — `HandleGamble` (Protocol.bas:6068).
    /// Chequeo original: `incomingData.length < 3`; tamaño real 3.
    Gamble { amount: i16 },
    /// ID 104 — `HandleInquiryVote` (Protocol.bas:6131).
    /// Chequeo original: `incomingData.length < 2`; tamaño real 2.
    InquiryVote { opt: u8 },
    /// ID 105 — `HandleLeaveFaction` (Protocol.bas:6214).
    LeaveFaction,
    /// ID 106 — `HandleBankExtractGold` (Protocol.bas:6159).
    /// Chequeo original: `incomingData.length < 5`; tamaño real 5.
    BankExtractGold { amount: i32 },
    /// ID 107 — `HandleBankDepositGold` (Protocol.bas:6272).
    /// Chequeo original: `incomingData.length < 5`; tamaño real 5.
    BankDepositGold { amount: i32 },
    /// ID 108 — `HandleDenounce` (Protocol.bas:6327).
    Denounce { text: String },
    /// ID 109 — `HandleGuildFundate` (Protocol.bas:6380).
    /// Chequeo original: `incomingData.length < 2`; tamaño real 2.
    GuildFundate { clan_type: u8 },
    /// ID 110 — `HandlePartyKick` (Protocol.bas:6432).
    PartyKick { user_name: String },
    /// ID 111 — `HandlePartySetLeader` (Protocol.bas:6493).
    PartySetLeader { user_name: String },
    /// ID 112 — `HandlePartyAcceptMember` (Protocol.bas:6559).
    PartyAcceptMember { user_name: String },
    /// ID 113 — `HandlePing` (Protocol.bas:12970).
    Ping,
    /// ID 114 — `HandleGMMessage` (Protocol.bas:6707).
    GMMessage { message: String },
    /// ID 115 — `HandleShowName` (Protocol.bas:6763).
    ShowName,
    /// ID 116 — `HandleOnlineRoyalArmy` (Protocol.bas:6786).
    OnlineRoyalArmy,
    /// ID 117 — `HandleOnlineChaosLegion` (Protocol.bas:6825).
    OnlineChaosLegion,
    /// ID 118 — `HandleGoNearby` (Protocol.bas:6864).
    GoNearby { user_name: String },
    /// ID 119 — `HandleComment` (Protocol.bas:6951).
    Comment { comment: String },
    /// ID 120 — `HandleServerTime` (Protocol.bas:7000).
    ServerTime,
    /// ID 121 — `HandleWhere` (Protocol.bas:7023).
    Where { user_name: String },
    /// ID 122 — `HandleCreaturesInMap` (Protocol.bas:7081).
    /// Chequeo original: `incomingData.length < 3`; tamaño real 3.
    CreaturesInMap { map: i16 },
    /// ID 123 — `HandleWarpMeToTarget` (Protocol.bas:7189).
    WarpMeToTarget,
    /// ID 124 — `HandleWarpChar` (Protocol.bas:7218).
    WarpChar {
        user_name: String,
        map: i16,
        x: u8,
        y: u8,
    },
    /// ID 125 — `HandleSilence` (Protocol.bas:7291).
    Silence { user_name: String },
    /// ID 126 — `HandleSOSShowList` (Protocol.bas:7359).
    SOSShowList,
    /// ID 127 — `HandleSOSRemove` (Protocol.bas:7379).
    SOSRemove { user_name: String },
    /// ID 128 — `HandleGoToChar` (Protocol.bas:7426).
    GoToChar { user_name: String },
    /// ID 129 — `HandleInvisible` (Protocol.bas:7497).
    Invisible,
    /// ID 130 — `HandleGMPanel` (Protocol.bas:7519).
    GMPanel,
    /// ID 131 — `HandleRequestUserList` (Protocol.bas:7540).
    RequestUserList,
    /// ID 132 — `HandleWorking` (Protocol.bas:7578).
    Working,
    /// ID 133 — `HandleHiding` (Protocol.bas:7617).
    Hiding,
    /// ID 134 — `HandleJail` (Protocol.bas:7652).
    Jail {
        user_name: String,
        reason: String,
        jail_time: u8,
    },
    /// ID 135 — `HandleKillNPC` (Protocol.bas:7742).
    KillNPC,
    /// ID 136 — `HandleWarnUser` (Protocol.bas:7786).
    WarnUser { user_name: String, reason: String },
    /// ID 137 — `HandleEditChar` (Protocol.bas:7863).
    EditChar {
        user_name: String,
        opcion: u8,
        arg1: String,
        arg2: String,
    },
    /// ID 138 — `HandleRequestCharInfo` (Protocol.bas:8185).
    RequestCharInfo { target_name: String },
    /// ID 139 — `HandleRequestCharStats` (Protocol.bas:8249).
    RequestCharStats { user_name: String },
    /// ID 140 — `HandleRequestCharGold` (Protocol.bas:8308).
    RequestCharGold { user_name: String },
    /// ID 141 — `HandleRequestCharInventory` (Protocol.bas:8367).
    RequestCharInventory { user_name: String },
    /// ID 142 — `HandleRequestCharBank` (Protocol.bas:8427).
    RequestCharBank { user_name: String },
    /// ID 143 — `HandleRequestCharSkills` (Protocol.bas:8487).
    RequestCharSkills { user_name: String },
    /// ID 144 — `HandleReviveChar` (Protocol.bas:8558).
    ReviveChar { user_name: String },
    /// ID 145 — `HandleOnlineGM` (Protocol.bas:8641).
    OnlineGM,
    /// ID 146 — `HandleOnlineMap` (Protocol.bas:8681).
    OnlineMap { map: i16 },
    /// ID 147 — `HandleForgive` (Protocol.bas:8721).
    Forgive { user_name: String },
    /// ID 148 — `HandleKick` (Protocol.bas:8780).
    Kick { user_name: String },
    /// ID 149 — `HandleExecute` (Protocol.bas:8845).
    Execute { user_name: String },
    /// ID 150 — `HandleBanChar` (Protocol.bas:8907).
    BanChar { user_name: String, reason: String },
    /// ID 151 — `HandleUnbanChar` (Protocol.bas:8958).
    UnbanChar { user_name: String },
    /// ID 152 — `HandleNPCFollow` (Protocol.bas:9031).
    NPCFollow,
    /// ID 153 — `HandleSummonChar` (Protocol.bas:9057).
    SummonChar { user_name: String },
    /// ID 154 — `HandleSpawnListRequest` (Protocol.bas:9125).
    SpawnListRequest,
    /// ID 155 — `HandleSpawnCreature` (Protocol.bas:9146).
    /// Chequeo original: `incomingData.length < 3`; tamaño real 3.
    SpawnCreature { npc: i16 },
    /// ID 156 — `HandleResetNPCInventory` (Protocol.bas:9178).
    ResetNPCInventory,
    /// ID 157 — `HandleCleanWorld` (Protocol.bas:9201).
    CleanWorld,
    /// ID 158 — `HandleServerMessage` (Protocol.bas:9277).
    ServerMessage { message: String },
    /// ID 159 — `HandleNickToIP` (Protocol.bas:9328).
    NickToIP { user_name: String },
    /// ID 160 — `HandleIPToNick` (Protocol.bas:9409).
    /// Chequeo original: `incomingData.length < 5`; tamaño real 5.
    IPToNick { ip: u8, ip2: u8, ip3: u8, ip4: u8 },
    /// ID 161 — `HandleGuildOnlineMembers` (Protocol.bas:9464).
    GuildOnlineMembers { guild_name: String },
    /// ID 162 — `HandleTeleportCreate` (Protocol.bas:9523).
    /// Chequeo original: `incomingData.length < 5`; tamaño real 5.
    TeleportCreate { mapa: i16, x: u8, y: u8 },
    /// ID 163 — `HandleTeleportDestroy` (Protocol.bas:9588).
    TeleportDestroy,
    /// ID 164 — `HandleRainToggle` (Protocol.bas:9636).
    RainToggle { trueno: u8 },
    /// ID 165 — `HandleSetCharDescription` (Protocol.bas:9679).
    SetCharDescription { desc: String },
    /// ID 166 — `HanldeForceMIDIToMap` (Protocol.bas:9734).
    /// Chequeo original: `incomingData.length < 4`; tamaño real 4.
    ForceMIDIToMap { midi_id: u8, mapa: i16 },
    /// ID 167 — `HandleForceWAVEToMap` (Protocol.bas:9778).
    /// Chequeo original: `incomingData.length < 6`; tamaño real 6.
    ForceWAVEToMap {
        wave_id: u8,
        mapa: i16,
        x: u8,
        y: u8,
    },
    /// ID 168 — `HandleRoyalArmyMessage` (Protocol.bas:9823).
    RoyalArmyMessage { message: String },
    /// ID 169 — `HandleChaosLegionMessage` (Protocol.bas:9872).
    ChaosLegionMessage { message: String },
    /// ID 170 — `HandleCitizenMessage` (Protocol.bas:9921).
    CitizenMessage { message: String },
    /// ID 171 — `HandleCriminalMessage` (Protocol.bas:9970).
    CriminalMessage { message: String },
    /// ID 172 — `HandleTalkAsNPC` (Protocol.bas:10019).
    TalkAsNPC { message: String },
    /// ID 173 — `HandleDestroyAllItemsInArea` (Protocol.bas:10073).
    DestroyAllItemsInArea,
    /// ID 174 — `HandleAcceptRoyalCouncilMember` (Protocol.bas:10109).
    AcceptRoyalCouncilMember { user_name: String },
    /// ID 175 — `HandleAcceptChaosCouncilMember` (Protocol.bas:10171).
    AcceptChaosCouncilMember { user_name: String },
    /// ID 176 — `HandleItemsInTheFloor` (Protocol.bas:10234).
    ItemsInTheFloor,
    /// ID 177 — `HandleMakeDumb` (Protocol.bas:10269).
    MakeDumb { user_name: String },
    /// ID 178 — `HandleMakeDumbNoMore` (Protocol.bas:10325).
    MakeDumbNoMore { user_name: String },
    /// ID 179 — `HandleDumpIPTables` (Protocol.bas:10382).
    DumpIPTables,
    /// ID 180 — `HandleCouncilKick` (Protocol.bas:10403).
    CouncilKick { user_name: String },
    /// ID 181 — `HandleSetTrigger` (Protocol.bas:10480).
    /// Chequeo original: `incomingData.length < 2`; tamaño real 2.
    SetTrigger { t_trigger: u8 },
    /// ID 182 — `HandleAskTrigger` (Protocol.bas:10517).
    AskTrigger,
    /// ID 183 — `HandleBannedIPList` (Protocol.bas:10546).
    BannedIPList,
    /// ID 184 — `HandleBannedIPReload` (Protocol.bas:10578).
    BannedIPReload,
    /// ID 185 — `HandleGuildMemberList` (Protocol.bas:6638).
    GuildMemberList { guild: String },
    /// ID 186 — `HandleGuildBan` (Protocol.bas:10600).
    GuildBan { guild_name: String },
    /// ID 187 — `HandleBanIP` (Protocol.bas:10688).
    BanIP {
        by_ip: bool,
        ip: [u8; 4],
        user_name: String,
        reason: String,
    },
    /// ID 188 — `HandleUnbanIP` (Protocol.bas:10778).
    /// Chequeo original: `incomingData.length < 5`; tamaño real 5.
    UnbanIP {
        banned_ip: u8,
        banned_ip2: u8,
        banned_ip3: u8,
        banned_ip4: u8,
    },
    /// ID 189 — `HandleCreateItem` (Protocol.bas:10815).
    CreateItem { obj: i16 },
    /// ID 190 — `HandleDestroyItems` (Protocol.bas:10863).
    DestroyItems,
    /// ID 191 — `HandleChaosLegionKick` (Protocol.bas:10893).
    ChaosLegionKick { user_name: String },
    /// ID 192 — `HandleRoyalArmyKick` (Protocol.bas:10967).
    RoyalArmyKick { user_name: String },
    /// ID 193 — `HandleForceMIDIAll` (Protocol.bas:11041).
    /// Chequeo original: `incomingData.length < 2`; tamaño real 2.
    ForceMIDIAll { midi_id: u8 },
    /// ID 194 — `HandleForceWAVEAll` (Protocol.bas:11072).
    /// Chequeo original: `incomingData.length < 2`; tamaño real 2.
    ForceWAVEAll { wave_id: u8 },
    /// ID 195 — `HandleRemovePunishment` (Protocol.bas:11101).
    RemovePunishment {
        user_name: String,
        punishment: u8,
        new_text: String,
    },
    /// ID 196 — `HandleTileBlockedToggle` (Protocol.bas:11173).
    TileBlockedToggle,
    /// ID 197 — `HandleKillNPCNoRespawn` (Protocol.bas:11202).
    KillNPCNoRespawn,
    /// ID 198 — `HandleKillAllNearbyNPCs` (Protocol.bas:11226).
    KillAllNearbyNPCs,
    /// ID 199 — `HandleLastIP` (Protocol.bas:11257).
    LastIP { user_name: String },
    /// ID 200 — `HandleChangeMOTD` (Protocol.bas:12934).
    ChangeMOTD,
    /// ID 201 — `HandleSetMOTD` (Protocol.bas:12865).
    SetMOTD { new_motd: String },
    /// ID 202 — `HandleSystemMessage` (Protocol.bas:12815).
    SystemMessage { message: String },
    /// ID 203 — `HandleCreateNPC` (Protocol.bas:12434).
    /// Chequeo original: `incomingData.length < 3`; tamaño real 3.
    CreateNPC { npc_index: i16 },
    /// ID 204 — `HandleCreateNPCWithRespawn` (Protocol.bas:12469).
    /// Chequeo original: `incomingData.length < 3`; tamaño real 3.
    CreateNPCWithRespawn { npc_index: i16 },
    /// ID 205 — `HandleNavigateToggle` (Protocol.bas:12504).
    NavigateToggle,
    /// ID 206 — `HandleServerOpenToUsersToggle` (Protocol.bas:12532).
    ServerOpenToUsersToggle,
    /// ID 207 — `HandleTurnOffServer` (Protocol.bas:12559).
    TurnOffServer,
    /// ID 208 — `HandleCloseGuild` (Protocol.bas:16975).
    CloseGuild,
    /// ID 209 — `HandleTurnCriminal` (Protocol.bas:12593).
    TurnCriminal { user_name: String },
    /// ID 210 — `HandleResetFactions` (Protocol.bas:12647).
    ResetFactions { user_name: String },
    /// ID 211 — `HandleRemoveCharFromGuild` (Protocol.bas:12702).
    RemoveCharFromGuild { user_name: String },
    /// ID 212 — `HandleRequestCharMail` (Protocol.bas:12761).
    RequestCharMail { user_name: String },
    /// ID 213 — `HandleAlterPassword` (Protocol.bas:12369).
    AlterPassword {
        user_name: String,
        copy_from: String,
    },
    /// ID 214 — `HandleAlterMail` (Protocol.bas:12307).
    AlterMail { user_name: String, new_mail: String },
    /// ID 215 — `HandleAlterName` (Protocol.bas:12215).
    AlterName { user_name: String, new_name: String },
    /// ID 216 — `HandleToggleCentinelActivated` (Protocol.bas:12176).
    ToggleCentinelActivated,
    /// ID 217 — `HandleDoBackUp` (Protocol.bas:12153).
    DoBackUp,
    /// ID 218 — `HandleShowGuildMessages` (Protocol.bas:12103).
    ShowGuildMessages { guild: String },
    /// ID 219 — `HandleSaveMap` (Protocol.bas:12078).
    SaveMap,
    /// ID 220 — `HandleChangeMapInfoPK` (Protocol.bas:11771).
    /// Chequeo original: `incomingData.length < 2`; tamaño real 2.
    ChangeMapInfoPK { is_map_pk: bool },
    /// ID 221 — `HandleChangeMapInfoBackup` (Protocol.bas:11728).
    /// Chequeo original: `incomingData.length < 2`; tamaño real 2.
    ChangeMapInfoBackup { do_the_back_up: bool },
    /// ID 222 — `HandleChangeMapInfoRestricted` (Protocol.bas:11809).
    ChangeMapInfoRestricted { t_str: String },
    /// ID 223 — `HandleChangeMapInfoNoMagic` (Protocol.bas:11865).
    /// Chequeo original: `incomingData.length < 2`; tamaño real 2.
    ChangeMapInfoNoMagic { nomagic: bool },
    /// ID 224 — `HandleChangeMapInfoNoInvi` (Protocol.bas:11898).
    /// Chequeo original: `incomingData.length < 2`; tamaño real 2.
    ChangeMapInfoNoInvi { noinvi: bool },
    /// ID 225 — `HandleChangeMapInfoNoResu` (Protocol.bas:11931).
    /// Chequeo original: `incomingData.length < 2`; tamaño real 2.
    ChangeMapInfoNoResu { noresu: bool },
    /// ID 226 — `HandleChangeMapInfoLand` (Protocol.bas:11964).
    ChangeMapInfoLand { t_str: String },
    /// ID 227 — `HandleChangeMapInfoZone` (Protocol.bas:12021).
    ChangeMapInfoZone { t_str: String },
    /// ID 228 — `HandleSaveChars` (Protocol.bas:11704).
    SaveChars,
    /// ID 229 — `HandleCleanSOS` (Protocol.bas:11681).
    CleanSOS,
    /// ID 230 — `HandleShowServerForm` (Protocol.bas:11659).
    ShowServerForm,
    /// ID 231 — `HandleNight` (Protocol.bas:11628).
    Night,
    /// ID 232 — `HandleKickAllChars` (Protocol.bas:11605).
    KickAllChars,
    /// ID 233 — `HandleReloadNPCs` (Protocol.bas:11580).
    ReloadNPCs,
    /// ID 234 — `HandleReloadServerIni` (Protocol.bas:11557).
    ReloadServerIni,
    /// ID 235 — `HandleReloadSpells` (Protocol.bas:11534).
    ReloadSpells,
    /// ID 236 — `HandleReloadObjects` (Protocol.bas:11511).
    ReloadObjects,
    /// ID 237 — `HandleRestart` (Protocol.bas:11486).
    Restart,
    /// ID 238 — `HandleResetAutoUpdate` (Protocol.bas:11464).
    ResetAutoUpdate,
    /// ID 239 — `HandleChatColor` (Protocol.bas:11343).
    ChatColor { r: u8, g: u8, b: u8 },
    /// ID 240 — `HandleIgnored` (Protocol.bas:11374).
    Ignored,
    /// ID 241 — `HandleCheckSlot` (Protocol.bas:11395).
    CheckSlot { user_name: String, slot: u8 },
    /// ID 242 — `HandleSinDuelo` (Protocol.bas:16763).
    SinDuelo,
    /// ID 243 — `HandleSinDeath` (Protocol.bas:16749).
    SinDeath,
    /// ID 244 — `HandleDuelo` (Protocol.bas:16671).
    Duelo,
    /// ID 245 — `HandleDeath` (Protocol.bas:16712).
    Death,
    /// ID 246 — `HandleSearchObj` (Protocol.bas:9216).
    SearchObj { user_obj: String },
    /// ID 247 — `HandleBeta` (Protocol.bas:16908).
    Beta { arg: u8 },
}

impl ClientPacket {
    /// ID del paquete.
    pub fn id(&self) -> u8 {
        match self {
            ClientPacket::ConnectAccount { .. } => 0,
            ClientPacket::CreateNewAccount { .. } => 1,
            ClientPacket::LoginExistingChar { .. } => 2,
            ClientPacket::LoginNewChar { .. } => 3,
            ClientPacket::Talk { .. } => 4,
            ClientPacket::Whisper { .. } => 5,
            ClientPacket::Walk { .. } => 6,
            ClientPacket::RequestPositionUpdate => 7,
            ClientPacket::Attack => 8,
            ClientPacket::PickUp => 9,
            ClientPacket::CombatModeToggle => 10,
            ClientPacket::SafeToggle => 11,
            ClientPacket::ResuscitationSafeToggle => 12,
            ClientPacket::RequestGuildLeaderInfo => 13,
            ClientPacket::RequestEstadisticas => 14,
            ClientPacket::CommerceEnd => 15,
            ClientPacket::UserCommerceEnd => 16,
            ClientPacket::BankEnd => 17,
            ClientPacket::UserCommerceOk => 18,
            ClientPacket::UserCommerceReject => 19,
            ClientPacket::Drop { .. } => 20,
            ClientPacket::CastSpell { .. } => 21,
            ClientPacket::LeftClick { .. } => 22,
            ClientPacket::DoubleClick { .. } => 23,
            ClientPacket::Work { .. } => 24,
            ClientPacket::UseSpellMacro => 25,
            ClientPacket::UseItem { .. } => 26,
            ClientPacket::CraftBlacksmith { .. } => 27,
            ClientPacket::CraftCarpenter { .. } => 28,
            ClientPacket::WorkLeftClick { .. } => 29,
            ClientPacket::CreateNewGuild { .. } => 30,
            ClientPacket::SpellInfo { .. } => 31,
            ClientPacket::EquipItem { .. } => 32,
            ClientPacket::ChangeHeading { .. } => 33,
            ClientPacket::ModifySkills { .. } => 34,
            ClientPacket::Train { .. } => 35,
            ClientPacket::CommerceBuy { .. } => 36,
            ClientPacket::BankExtractItem { .. } => 37,
            ClientPacket::CommerceSell { .. } => 38,
            ClientPacket::BankDeposit { .. } => 39,
            ClientPacket::ForumPost { .. } => 40,
            ClientPacket::MoveSpell { .. } => 41,
            ClientPacket::ClanCodexUpdate { .. } => 42,
            ClientPacket::UserCommerceOffer { .. } => 43,
            ClientPacket::GuildAcceptPeace { .. } => 44,
            ClientPacket::GuildRejectAlliance { .. } => 45,
            ClientPacket::GuildRejectPeace { .. } => 46,
            ClientPacket::GuildAcceptAlliance { .. } => 47,
            ClientPacket::GuildOfferPeace { .. } => 48,
            ClientPacket::GuildOfferAlliance { .. } => 49,
            ClientPacket::GuildAllianceDetails { .. } => 50,
            ClientPacket::GuildPeaceDetails { .. } => 51,
            ClientPacket::GuildRequestJoinerInfo { .. } => 52,
            ClientPacket::GuildAlliancePropList => 53,
            ClientPacket::GuildPeacePropList => 54,
            ClientPacket::GuildDeclareWar { .. } => 55,
            ClientPacket::GuildNewWebsite { .. } => 56,
            ClientPacket::GuildAcceptNewMember { .. } => 57,
            ClientPacket::GuildRejectNewMember { .. } => 58,
            ClientPacket::GuildKickMember { .. } => 59,
            ClientPacket::GuildUpdateNews { .. } => 60,
            ClientPacket::GuildMemberInfo { .. } => 61,
            ClientPacket::GuildOpenElections => 62,
            ClientPacket::GuildRequestMembership { .. } => 63,
            ClientPacket::GuildRequestDetails { .. } => 64,
            ClientPacket::Online => 65,
            ClientPacket::Quit => 66,
            ClientPacket::GuildLeave => 67,
            ClientPacket::RequestAccountState => 68,
            ClientPacket::PetStand => 69,
            ClientPacket::PetFollow => 70,
            ClientPacket::TrainList => 71,
            ClientPacket::Rest => 72,
            ClientPacket::Meditate => 73,
            ClientPacket::Hogar => 74,
            ClientPacket::Resucitate => 75,
            ClientPacket::Heal => 76,
            ClientPacket::Help => 77,
            ClientPacket::RequestStats => 78,
            ClientPacket::CommerceStart => 79,
            ClientPacket::BankStart => 80,
            ClientPacket::Enlist => 81,
            ClientPacket::Information => 82,
            ClientPacket::Reward => 83,
            ClientPacket::RequestMOTD => 84,
            ClientPacket::UpTime => 85,
            ClientPacket::PartyLeave => 86,
            ClientPacket::PartyCreate => 87,
            ClientPacket::PartyJoin => 88,
            ClientPacket::Inquiry => 89,
            ClientPacket::GuildMessage { .. } => 90,
            ClientPacket::PartyMessage { .. } => 91,
            ClientPacket::CentinelReport { .. } => 92,
            ClientPacket::GuildOnline => 93,
            ClientPacket::PartyOnline => 94,
            ClientPacket::CouncilMessage { .. } => 95,
            ClientPacket::RoleMasterRequest { .. } => 96,
            ClientPacket::GMRequest => 97,
            ClientPacket::BugReport { .. } => 98,
            ClientPacket::ChangeDescription { .. } => 99,
            ClientPacket::GuildVote { .. } => 100,
            ClientPacket::Punishments { .. } => 101,
            ClientPacket::ChangePassword { .. } => 102,
            ClientPacket::Gamble { .. } => 103,
            ClientPacket::InquiryVote { .. } => 104,
            ClientPacket::LeaveFaction => 105,
            ClientPacket::BankExtractGold { .. } => 106,
            ClientPacket::BankDepositGold { .. } => 107,
            ClientPacket::Denounce { .. } => 108,
            ClientPacket::GuildFundate { .. } => 109,
            ClientPacket::PartyKick { .. } => 110,
            ClientPacket::PartySetLeader { .. } => 111,
            ClientPacket::PartyAcceptMember { .. } => 112,
            ClientPacket::Ping => 113,
            ClientPacket::GMMessage { .. } => 114,
            ClientPacket::ShowName => 115,
            ClientPacket::OnlineRoyalArmy => 116,
            ClientPacket::OnlineChaosLegion => 117,
            ClientPacket::GoNearby { .. } => 118,
            ClientPacket::Comment { .. } => 119,
            ClientPacket::ServerTime => 120,
            ClientPacket::Where { .. } => 121,
            ClientPacket::CreaturesInMap { .. } => 122,
            ClientPacket::WarpMeToTarget => 123,
            ClientPacket::WarpChar { .. } => 124,
            ClientPacket::Silence { .. } => 125,
            ClientPacket::SOSShowList => 126,
            ClientPacket::SOSRemove { .. } => 127,
            ClientPacket::GoToChar { .. } => 128,
            ClientPacket::Invisible => 129,
            ClientPacket::GMPanel => 130,
            ClientPacket::RequestUserList => 131,
            ClientPacket::Working => 132,
            ClientPacket::Hiding => 133,
            ClientPacket::Jail { .. } => 134,
            ClientPacket::KillNPC => 135,
            ClientPacket::WarnUser { .. } => 136,
            ClientPacket::EditChar { .. } => 137,
            ClientPacket::RequestCharInfo { .. } => 138,
            ClientPacket::RequestCharStats { .. } => 139,
            ClientPacket::RequestCharGold { .. } => 140,
            ClientPacket::RequestCharInventory { .. } => 141,
            ClientPacket::RequestCharBank { .. } => 142,
            ClientPacket::RequestCharSkills { .. } => 143,
            ClientPacket::ReviveChar { .. } => 144,
            ClientPacket::OnlineGM => 145,
            ClientPacket::OnlineMap { .. } => 146,
            ClientPacket::Forgive { .. } => 147,
            ClientPacket::Kick { .. } => 148,
            ClientPacket::Execute { .. } => 149,
            ClientPacket::BanChar { .. } => 150,
            ClientPacket::UnbanChar { .. } => 151,
            ClientPacket::NPCFollow => 152,
            ClientPacket::SummonChar { .. } => 153,
            ClientPacket::SpawnListRequest => 154,
            ClientPacket::SpawnCreature { .. } => 155,
            ClientPacket::ResetNPCInventory => 156,
            ClientPacket::CleanWorld => 157,
            ClientPacket::ServerMessage { .. } => 158,
            ClientPacket::NickToIP { .. } => 159,
            ClientPacket::IPToNick { .. } => 160,
            ClientPacket::GuildOnlineMembers { .. } => 161,
            ClientPacket::TeleportCreate { .. } => 162,
            ClientPacket::TeleportDestroy => 163,
            ClientPacket::RainToggle { .. } => 164,
            ClientPacket::SetCharDescription { .. } => 165,
            ClientPacket::ForceMIDIToMap { .. } => 166,
            ClientPacket::ForceWAVEToMap { .. } => 167,
            ClientPacket::RoyalArmyMessage { .. } => 168,
            ClientPacket::ChaosLegionMessage { .. } => 169,
            ClientPacket::CitizenMessage { .. } => 170,
            ClientPacket::CriminalMessage { .. } => 171,
            ClientPacket::TalkAsNPC { .. } => 172,
            ClientPacket::DestroyAllItemsInArea => 173,
            ClientPacket::AcceptRoyalCouncilMember { .. } => 174,
            ClientPacket::AcceptChaosCouncilMember { .. } => 175,
            ClientPacket::ItemsInTheFloor => 176,
            ClientPacket::MakeDumb { .. } => 177,
            ClientPacket::MakeDumbNoMore { .. } => 178,
            ClientPacket::DumpIPTables => 179,
            ClientPacket::CouncilKick { .. } => 180,
            ClientPacket::SetTrigger { .. } => 181,
            ClientPacket::AskTrigger => 182,
            ClientPacket::BannedIPList => 183,
            ClientPacket::BannedIPReload => 184,
            ClientPacket::GuildMemberList { .. } => 185,
            ClientPacket::GuildBan { .. } => 186,
            ClientPacket::BanIP { .. } => 187,
            ClientPacket::UnbanIP { .. } => 188,
            ClientPacket::CreateItem { .. } => 189,
            ClientPacket::DestroyItems => 190,
            ClientPacket::ChaosLegionKick { .. } => 191,
            ClientPacket::RoyalArmyKick { .. } => 192,
            ClientPacket::ForceMIDIAll { .. } => 193,
            ClientPacket::ForceWAVEAll { .. } => 194,
            ClientPacket::RemovePunishment { .. } => 195,
            ClientPacket::TileBlockedToggle => 196,
            ClientPacket::KillNPCNoRespawn => 197,
            ClientPacket::KillAllNearbyNPCs => 198,
            ClientPacket::LastIP { .. } => 199,
            ClientPacket::ChangeMOTD => 200,
            ClientPacket::SetMOTD { .. } => 201,
            ClientPacket::SystemMessage { .. } => 202,
            ClientPacket::CreateNPC { .. } => 203,
            ClientPacket::CreateNPCWithRespawn { .. } => 204,
            ClientPacket::NavigateToggle => 205,
            ClientPacket::ServerOpenToUsersToggle => 206,
            ClientPacket::TurnOffServer => 207,
            ClientPacket::CloseGuild => 208,
            ClientPacket::TurnCriminal { .. } => 209,
            ClientPacket::ResetFactions { .. } => 210,
            ClientPacket::RemoveCharFromGuild { .. } => 211,
            ClientPacket::RequestCharMail { .. } => 212,
            ClientPacket::AlterPassword { .. } => 213,
            ClientPacket::AlterMail { .. } => 214,
            ClientPacket::AlterName { .. } => 215,
            ClientPacket::ToggleCentinelActivated => 216,
            ClientPacket::DoBackUp => 217,
            ClientPacket::ShowGuildMessages { .. } => 218,
            ClientPacket::SaveMap => 219,
            ClientPacket::ChangeMapInfoPK { .. } => 220,
            ClientPacket::ChangeMapInfoBackup { .. } => 221,
            ClientPacket::ChangeMapInfoRestricted { .. } => 222,
            ClientPacket::ChangeMapInfoNoMagic { .. } => 223,
            ClientPacket::ChangeMapInfoNoInvi { .. } => 224,
            ClientPacket::ChangeMapInfoNoResu { .. } => 225,
            ClientPacket::ChangeMapInfoLand { .. } => 226,
            ClientPacket::ChangeMapInfoZone { .. } => 227,
            ClientPacket::SaveChars => 228,
            ClientPacket::CleanSOS => 229,
            ClientPacket::ShowServerForm => 230,
            ClientPacket::Night => 231,
            ClientPacket::KickAllChars => 232,
            ClientPacket::ReloadNPCs => 233,
            ClientPacket::ReloadServerIni => 234,
            ClientPacket::ReloadSpells => 235,
            ClientPacket::ReloadObjects => 236,
            ClientPacket::Restart => 237,
            ClientPacket::ResetAutoUpdate => 238,
            ClientPacket::ChatColor { .. } => 239,
            ClientPacket::Ignored => 240,
            ClientPacket::CheckSlot { .. } => 241,
            ClientPacket::SinDuelo => 242,
            ClientPacket::SinDeath => 243,
            ClientPacket::Duelo => 244,
            ClientPacket::Death => 245,
            ClientPacket::SearchObj { .. } => 246,
            ClientPacket::Beta { .. } => 247,
        }
    }

    /// Nombre del `ClientPacketID`.
    pub fn name_of(id: u8) -> Option<&'static str> {
        Some(match id {
            0 => "ConnectAccount",
            1 => "CreateNewAccount",
            2 => "LoginExistingChar",
            3 => "LoginNewChar",
            4 => "Talk",
            5 => "Whisper",
            6 => "Walk",
            7 => "RequestPositionUpdate",
            8 => "Attack",
            9 => "PickUp",
            10 => "CombatModeToggle",
            11 => "SafeToggle",
            12 => "ResuscitationSafeToggle",
            13 => "RequestGuildLeaderInfo",
            14 => "RequestEstadisticas",
            15 => "CommerceEnd",
            16 => "UserCommerceEnd",
            17 => "BankEnd",
            18 => "UserCommerceOk",
            19 => "UserCommerceReject",
            20 => "Drop",
            21 => "CastSpell",
            22 => "LeftClick",
            23 => "DoubleClick",
            24 => "Work",
            25 => "UseSpellMacro",
            26 => "UseItem",
            27 => "CraftBlacksmith",
            28 => "CraftCarpenter",
            29 => "WorkLeftClick",
            30 => "CreateNewGuild",
            31 => "SpellInfo",
            32 => "EquipItem",
            33 => "ChangeHeading",
            34 => "ModifySkills",
            35 => "Train",
            36 => "CommerceBuy",
            37 => "BankExtractItem",
            38 => "CommerceSell",
            39 => "BankDeposit",
            40 => "ForumPost",
            41 => "MoveSpell",
            42 => "ClanCodexUpdate",
            43 => "UserCommerceOffer",
            44 => "GuildAcceptPeace",
            45 => "GuildRejectAlliance",
            46 => "GuildRejectPeace",
            47 => "GuildAcceptAlliance",
            48 => "GuildOfferPeace",
            49 => "GuildOfferAlliance",
            50 => "GuildAllianceDetails",
            51 => "GuildPeaceDetails",
            52 => "GuildRequestJoinerInfo",
            53 => "GuildAlliancePropList",
            54 => "GuildPeacePropList",
            55 => "GuildDeclareWar",
            56 => "GuildNewWebsite",
            57 => "GuildAcceptNewMember",
            58 => "GuildRejectNewMember",
            59 => "GuildKickMember",
            60 => "GuildUpdateNews",
            61 => "GuildMemberInfo",
            62 => "GuildOpenElections",
            63 => "GuildRequestMembership",
            64 => "GuildRequestDetails",
            65 => "Online",
            66 => "Quit",
            67 => "GuildLeave",
            68 => "RequestAccountState",
            69 => "PetStand",
            70 => "PetFollow",
            71 => "TrainList",
            72 => "Rest",
            73 => "Meditate",
            74 => "Hogar",
            75 => "Resucitate",
            76 => "Heal",
            77 => "Help",
            78 => "RequestStats",
            79 => "CommerceStart",
            80 => "BankStart",
            81 => "Enlist",
            82 => "Information",
            83 => "Reward",
            84 => "RequestMOTD",
            85 => "UpTime",
            86 => "PartyLeave",
            87 => "PartyCreate",
            88 => "PartyJoin",
            89 => "Inquiry",
            90 => "GuildMessage",
            91 => "PartyMessage",
            92 => "CentinelReport",
            93 => "GuildOnline",
            94 => "PartyOnline",
            95 => "CouncilMessage",
            96 => "RoleMasterRequest",
            97 => "GMRequest",
            98 => "bugReport",
            99 => "ChangeDescription",
            100 => "GuildVote",
            101 => "Punishments",
            102 => "ChangePassword",
            103 => "Gamble",
            104 => "InquiryVote",
            105 => "LeaveFaction",
            106 => "BankExtractGold",
            107 => "BankDepositGold",
            108 => "Denounce",
            109 => "GuildFundate",
            110 => "PartyKick",
            111 => "PartySetLeader",
            112 => "PartyAcceptMember",
            113 => "Ping",
            114 => "GMMessage",
            115 => "showName",
            116 => "OnlineRoyalArmy",
            117 => "OnlineChaosLegion",
            118 => "GoNearby",
            119 => "comment",
            120 => "serverTime",
            121 => "Where",
            122 => "CreaturesInMap",
            123 => "WarpMeToTarget",
            124 => "WarpChar",
            125 => "Silence",
            126 => "SOSShowList",
            127 => "SOSRemove",
            128 => "GoToChar",
            129 => "invisible",
            130 => "GMPanel",
            131 => "RequestUserList",
            132 => "Working",
            133 => "Hiding",
            134 => "Jail",
            135 => "KillNPC",
            136 => "WarnUser",
            137 => "EditChar",
            138 => "RequestCharInfo",
            139 => "RequestCharStats",
            140 => "RequestCharGold",
            141 => "RequestCharInventory",
            142 => "RequestCharBank",
            143 => "RequestCharSkills",
            144 => "ReviveChar",
            145 => "OnlineGM",
            146 => "OnlineMap",
            147 => "Forgive",
            148 => "Kick",
            149 => "Execute",
            150 => "BanChar",
            151 => "UnbanChar",
            152 => "NPCFollow",
            153 => "SummonChar",
            154 => "SpawnListRequest",
            155 => "SpawnCreature",
            156 => "ResetNPCInventory",
            157 => "CleanWorld",
            158 => "ServerMessage",
            159 => "NickToIP",
            160 => "IPToNick",
            161 => "GuildOnlineMembers",
            162 => "TeleportCreate",
            163 => "TeleportDestroy",
            164 => "RainToggle",
            165 => "SetCharDescription",
            166 => "ForceMIDIToMap",
            167 => "ForceWAVEToMap",
            168 => "RoyalArmyMessage",
            169 => "ChaosLegionMessage",
            170 => "CitizenMessage",
            171 => "CriminalMessage",
            172 => "TalkAsNPC",
            173 => "DestroyAllItemsInArea",
            174 => "AcceptRoyalCouncilMember",
            175 => "AcceptChaosCouncilMember",
            176 => "ItemsInTheFloor",
            177 => "MakeDumb",
            178 => "MakeDumbNoMore",
            179 => "DumpIPTables",
            180 => "CouncilKick",
            181 => "SetTrigger",
            182 => "AskTrigger",
            183 => "BannedIPList",
            184 => "BannedIPReload",
            185 => "GuildMemberList",
            186 => "GuildBan",
            187 => "BanIP",
            188 => "UnbanIP",
            189 => "CreateItem",
            190 => "DestroyItems",
            191 => "ChaosLegionKick",
            192 => "RoyalArmyKick",
            193 => "ForceMIDIAll",
            194 => "ForceWAVEAll",
            195 => "RemovePunishment",
            196 => "TileBlockedToggle",
            197 => "KillNPCNoRespawn",
            198 => "KillAllNearbyNPCs",
            199 => "LastIP",
            200 => "ChangeMOTD",
            201 => "SetMOTD",
            202 => "SystemMessage",
            203 => "CreateNPC",
            204 => "CreateNPCWithRespawn",
            205 => "NavigateToggle",
            206 => "ServerOpenToUsersToggle",
            207 => "TurnOffServer",
            208 => "CloseGuild",
            209 => "TurnCriminal",
            210 => "ResetFactions",
            211 => "RemoveCharFromGuild",
            212 => "RequestCharMail",
            213 => "AlterPassword",
            214 => "AlterMail",
            215 => "AlterName",
            216 => "ToggleCentinelActivated",
            217 => "DoBackUp",
            218 => "ShowGuildMessages",
            219 => "SaveMap",
            220 => "ChangeMapInfoPK",
            221 => "ChangeMapInfoBackup",
            222 => "ChangeMapInfoRestricted",
            223 => "ChangeMapInfoNoMagic",
            224 => "ChangeMapInfoNoInvi",
            225 => "ChangeMapInfoNoResu",
            226 => "ChangeMapInfoLand",
            227 => "ChangeMapInfoZone",
            228 => "SaveChars",
            229 => "CleanSOS",
            230 => "ShowServerForm",
            231 => "night",
            232 => "KickAllChars",
            233 => "ReloadNPCs",
            234 => "ReloadServerIni",
            235 => "ReloadSpells",
            236 => "ReloadObjects",
            237 => "Restart",
            238 => "ResetAutoUpdate",
            239 => "ChatColor",
            240 => "Ignored",
            241 => "CheckSlot",
            242 => "SinDuelo",
            243 => "SinDeath",
            244 => "Duelo",
            245 => "Death",
            246 => "SearchObj",
            247 => "Beta",
            _ => return None,
        })
    }

    /// Decodifica el paquete cuyo ID es `id` (ya leído por `r`). Devuelve
    /// `NotEnoughData` si el paquete está incompleto. `None` si el ID es desconocido.
    pub fn decode_body(id: u8, r: &mut Reader<'_>) -> QResult<Option<ClientPacket>> {
        Ok(Some(match id {
            0 => {
                let user_name = r.string()?;
                let user_password = r.string()?;
                ClientPacket::ConnectAccount {
                    user_name,
                    user_password,
                }
            }
            1 => {
                let user_name = r.string()?;
                let user_password = r.string()?;
                let user_email = r.string()?;
                let user_answer = r.string()?;
                let user_question = r.byte()?;
                ClientPacket::CreateNewAccount {
                    user_name,
                    user_password,
                    user_email,
                    user_answer,
                    user_question,
                }
            }
            2 => {
                let user_name = r.string()?;
                let cuenta = r.string()?;
                ClientPacket::LoginExistingChar { user_name, cuenta }
            }
            3 => {
                let user_name = r.string()?;
                let account = r.string()?;
                let race = r.byte()?;
                let gender = r.byte()?;
                let class = r.byte()?;
                let skills: [u8; 27] = r.block(27)?.try_into().expect("27");
                let homeland = r.byte()?;
                let fuerza = r.byte()?;
                let agilidad = r.byte()?;
                let carisma = r.byte()?;
                let constitucion = r.byte()?;
                let inteligencia = r.byte()?;
                let cabeza = r.integer()?;
                ClientPacket::LoginNewChar {
                    user_name,
                    account,
                    race,
                    gender,
                    class,
                    skills,
                    homeland,
                    fuerza,
                    agilidad,
                    carisma,
                    constitucion,
                    inteligencia,
                    cabeza,
                }
            }
            4 => {
                let chat = r.string()?;
                let talk_mode = r.byte()?;
                ClientPacket::Talk { chat, talk_mode }
            }
            5 => {
                let target_char_index = r.integer()?;
                let chat = r.string()?;
                ClientPacket::Whisper {
                    target_char_index,
                    chat,
                }
            }
            6 => {
                let heading = r.byte()?;
                ClientPacket::Walk { heading }
            }
            7 => ClientPacket::RequestPositionUpdate,
            8 => ClientPacket::Attack,
            9 => ClientPacket::PickUp,
            10 => ClientPacket::CombatModeToggle,
            11 => ClientPacket::SafeToggle,
            12 => ClientPacket::ResuscitationSafeToggle,
            13 => ClientPacket::RequestGuildLeaderInfo,
            14 => ClientPacket::RequestEstadisticas,
            15 => ClientPacket::CommerceEnd,
            16 => ClientPacket::UserCommerceEnd,
            17 => ClientPacket::BankEnd,
            18 => ClientPacket::UserCommerceOk,
            19 => ClientPacket::UserCommerceReject,
            20 => {
                let slot = r.byte()?;
                let amount = r.long()?;
                ClientPacket::Drop { slot, amount }
            }
            21 => {
                let spell = r.byte()?;
                ClientPacket::CastSpell { spell }
            }
            22 => {
                let x = r.byte()?;
                let y = r.byte()?;
                ClientPacket::LeftClick { x, y }
            }
            23 => {
                let x = r.byte()?;
                let y = r.byte()?;
                ClientPacket::DoubleClick { x, y }
            }
            24 => {
                let skill = r.byte()?;
                ClientPacket::Work { skill }
            }
            25 => ClientPacket::UseSpellMacro,
            26 => {
                let slot = r.byte()?;
                ClientPacket::UseItem { slot }
            }
            27 => {
                let item = r.integer()?;
                ClientPacket::CraftBlacksmith { item }
            }
            28 => {
                let item = r.integer()?;
                ClientPacket::CraftCarpenter { item }
            }
            29 => {
                let x = r.byte()?;
                let y = r.byte()?;
                let skill = r.byte()?;
                ClientPacket::WorkLeftClick { x, y, skill }
            }
            30 => {
                let desc = r.string()?;
                let guild_name = r.string()?;
                let site = r.string()?;
                let codex = r.string()?;
                ClientPacket::CreateNewGuild {
                    desc,
                    guild_name,
                    site,
                    codex,
                }
            }
            31 => {
                let spell_slot = r.byte()?;
                ClientPacket::SpellInfo { spell_slot }
            }
            32 => {
                let item_slot = r.byte()?;
                ClientPacket::EquipItem { item_slot }
            }
            33 => {
                let heading = r.byte()?;
                ClientPacket::ChangeHeading { heading }
            }
            34 => {
                let mut points = [0u8; 27];
                for p in points.iter_mut() {
                    *p = r.byte()?;
                }
                ClientPacket::ModifySkills { points }
            }
            35 => {
                let pet_index = r.byte()?;
                ClientPacket::Train { pet_index }
            }
            36 => {
                let slot = r.byte()?;
                let amount = r.integer()?;
                ClientPacket::CommerceBuy { slot, amount }
            }
            37 => {
                let slot = r.byte()?;
                let amount = r.integer()?;
                ClientPacket::BankExtractItem { slot, amount }
            }
            38 => {
                let slot = r.byte()?;
                let amount = r.integer()?;
                ClientPacket::CommerceSell { slot, amount }
            }
            39 => {
                let slot = r.byte()?;
                let amount = r.integer()?;
                ClientPacket::BankDeposit { slot, amount }
            }
            40 => {
                let title = r.string()?;
                let msg = r.string()?;
                ClientPacket::ForumPost { title, msg }
            }
            41 => {
                let unused = r.boolean()?;
                let unused2 = r.byte()?;
                ClientPacket::MoveSpell { unused, unused2 }
            }
            42 => {
                let desc = r.string()?;
                let codex = r.string()?;
                ClientPacket::ClanCodexUpdate { desc, codex }
            }
            43 => {
                let slot = r.byte()?;
                let amount = r.long()?;
                ClientPacket::UserCommerceOffer { slot, amount }
            }
            44 => {
                let guild = r.string()?;
                ClientPacket::GuildAcceptPeace { guild }
            }
            45 => {
                let guild = r.string()?;
                ClientPacket::GuildRejectAlliance { guild }
            }
            46 => {
                let guild = r.string()?;
                ClientPacket::GuildRejectPeace { guild }
            }
            47 => {
                let guild = r.string()?;
                ClientPacket::GuildAcceptAlliance { guild }
            }
            48 => {
                let guild = r.string()?;
                let proposal = r.string()?;
                ClientPacket::GuildOfferPeace { guild, proposal }
            }
            49 => {
                let guild = r.string()?;
                let proposal = r.string()?;
                ClientPacket::GuildOfferAlliance { guild, proposal }
            }
            50 => {
                let guild = r.string()?;
                ClientPacket::GuildAllianceDetails { guild }
            }
            51 => {
                let guild = r.string()?;
                ClientPacket::GuildPeaceDetails { guild }
            }
            52 => {
                let user = r.string()?;
                ClientPacket::GuildRequestJoinerInfo { user }
            }
            53 => ClientPacket::GuildAlliancePropList,
            54 => ClientPacket::GuildPeacePropList,
            55 => {
                let guild = r.string()?;
                ClientPacket::GuildDeclareWar { guild }
            }
            56 => {
                let unused = r.string()?;
                ClientPacket::GuildNewWebsite { unused }
            }
            57 => {
                let user_name = r.string()?;
                ClientPacket::GuildAcceptNewMember { user_name }
            }
            58 => {
                let user_name = r.string()?;
                let reason = r.string()?;
                ClientPacket::GuildRejectNewMember { user_name, reason }
            }
            59 => {
                let user_name = r.string()?;
                ClientPacket::GuildKickMember { user_name }
            }
            60 => {
                let unused = r.string()?;
                ClientPacket::GuildUpdateNews { unused }
            }
            61 => {
                let unused = r.string()?;
                ClientPacket::GuildMemberInfo { unused }
            }
            62 => ClientPacket::GuildOpenElections,
            63 => {
                let guild = r.string()?;
                let application = r.string()?;
                ClientPacket::GuildRequestMembership { guild, application }
            }
            64 => {
                let unused = r.string()?;
                ClientPacket::GuildRequestDetails { unused }
            }
            65 => ClientPacket::Online,
            66 => ClientPacket::Quit,
            67 => ClientPacket::GuildLeave,
            68 => ClientPacket::RequestAccountState,
            69 => ClientPacket::PetStand,
            70 => ClientPacket::PetFollow,
            71 => ClientPacket::TrainList,
            72 => ClientPacket::Rest,
            73 => ClientPacket::Meditate,
            74 => ClientPacket::Hogar,
            75 => ClientPacket::Resucitate,
            76 => ClientPacket::Heal,
            77 => ClientPacket::Help,
            78 => ClientPacket::RequestStats,
            79 => ClientPacket::CommerceStart,
            80 => ClientPacket::BankStart,
            81 => ClientPacket::Enlist,
            82 => ClientPacket::Information,
            83 => ClientPacket::Reward,
            84 => ClientPacket::RequestMOTD,
            85 => ClientPacket::UpTime,
            86 => ClientPacket::PartyLeave,
            87 => ClientPacket::PartyCreate,
            88 => ClientPacket::PartyJoin,
            89 => ClientPacket::Inquiry,
            90 => {
                let chat = r.string()?;
                ClientPacket::GuildMessage { chat }
            }
            91 => {
                let chat = r.string()?;
                ClientPacket::PartyMessage { chat }
            }
            92 => {
                let unused = r.integer()?;
                ClientPacket::CentinelReport { unused }
            }
            93 => ClientPacket::GuildOnline,
            94 => ClientPacket::PartyOnline,
            95 => {
                let chat = r.string()?;
                ClientPacket::CouncilMessage { chat }
            }
            96 => {
                let request = r.string()?;
                ClientPacket::RoleMasterRequest { request }
            }
            97 => ClientPacket::GMRequest,
            98 => {
                let bug_report = r.string()?;
                ClientPacket::BugReport { bug_report }
            }
            99 => {
                let description = r.string()?;
                ClientPacket::ChangeDescription { description }
            }
            100 => {
                let vote = r.string()?;
                ClientPacket::GuildVote { vote }
            }
            101 => {
                let name = r.string()?;
                ClientPacket::Punishments { name }
            }
            102 => {
                let old_pass = r.string()?;
                let new_pass = r.string()?;
                ClientPacket::ChangePassword { old_pass, new_pass }
            }
            103 => {
                let amount = r.integer()?;
                ClientPacket::Gamble { amount }
            }
            104 => {
                let opt = r.byte()?;
                ClientPacket::InquiryVote { opt }
            }
            105 => ClientPacket::LeaveFaction,
            106 => {
                let amount = r.long()?;
                ClientPacket::BankExtractGold { amount }
            }
            107 => {
                let amount = r.long()?;
                ClientPacket::BankDepositGold { amount }
            }
            108 => {
                let text = r.string()?;
                ClientPacket::Denounce { text }
            }
            109 => {
                let clan_type = r.byte()?;
                ClientPacket::GuildFundate { clan_type }
            }
            110 => {
                let user_name = r.string()?;
                ClientPacket::PartyKick { user_name }
            }
            111 => {
                let user_name = r.string()?;
                ClientPacket::PartySetLeader { user_name }
            }
            112 => {
                let user_name = r.string()?;
                ClientPacket::PartyAcceptMember { user_name }
            }
            113 => ClientPacket::Ping,
            114 => {
                let message = r.string()?;
                ClientPacket::GMMessage { message }
            }
            115 => ClientPacket::ShowName,
            116 => ClientPacket::OnlineRoyalArmy,
            117 => ClientPacket::OnlineChaosLegion,
            118 => {
                let user_name = r.string()?;
                ClientPacket::GoNearby { user_name }
            }
            119 => {
                let comment = r.string()?;
                ClientPacket::Comment { comment }
            }
            120 => ClientPacket::ServerTime,
            121 => {
                let user_name = r.string()?;
                ClientPacket::Where { user_name }
            }
            122 => {
                let map = r.integer()?;
                ClientPacket::CreaturesInMap { map }
            }
            123 => ClientPacket::WarpMeToTarget,
            124 => {
                let user_name = r.string()?;
                let map = r.integer()?;
                let x = r.byte()?;
                let y = r.byte()?;
                ClientPacket::WarpChar {
                    user_name,
                    map,
                    x,
                    y,
                }
            }
            125 => {
                let user_name = r.string()?;
                ClientPacket::Silence { user_name }
            }
            126 => ClientPacket::SOSShowList,
            127 => {
                let user_name = r.string()?;
                ClientPacket::SOSRemove { user_name }
            }
            128 => {
                let user_name = r.string()?;
                ClientPacket::GoToChar { user_name }
            }
            129 => ClientPacket::Invisible,
            130 => ClientPacket::GMPanel,
            131 => ClientPacket::RequestUserList,
            132 => ClientPacket::Working,
            133 => ClientPacket::Hiding,
            134 => {
                let user_name = r.string()?;
                let reason = r.string()?;
                let jail_time = r.byte()?;
                ClientPacket::Jail {
                    user_name,
                    reason,
                    jail_time,
                }
            }
            135 => ClientPacket::KillNPC,
            136 => {
                let user_name = r.string()?;
                let reason = r.string()?;
                ClientPacket::WarnUser { user_name, reason }
            }
            137 => {
                let user_name = r.string()?;
                let opcion = r.byte()?;
                let arg1 = r.string()?;
                let arg2 = r.string()?;
                ClientPacket::EditChar {
                    user_name,
                    opcion,
                    arg1,
                    arg2,
                }
            }
            138 => {
                let target_name = r.string()?;
                ClientPacket::RequestCharInfo { target_name }
            }
            139 => {
                let user_name = r.string()?;
                ClientPacket::RequestCharStats { user_name }
            }
            140 => {
                let user_name = r.string()?;
                ClientPacket::RequestCharGold { user_name }
            }
            141 => {
                let user_name = r.string()?;
                ClientPacket::RequestCharInventory { user_name }
            }
            142 => {
                let user_name = r.string()?;
                ClientPacket::RequestCharBank { user_name }
            }
            143 => {
                let user_name = r.string()?;
                ClientPacket::RequestCharSkills { user_name }
            }
            144 => {
                let user_name = r.string()?;
                ClientPacket::ReviveChar { user_name }
            }
            145 => ClientPacket::OnlineGM,
            146 => {
                let map = r.integer()?;
                ClientPacket::OnlineMap { map }
            }
            147 => {
                let user_name = r.string()?;
                ClientPacket::Forgive { user_name }
            }
            148 => {
                let user_name = r.string()?;
                ClientPacket::Kick { user_name }
            }
            149 => {
                let user_name = r.string()?;
                ClientPacket::Execute { user_name }
            }
            150 => {
                let user_name = r.string()?;
                let reason = r.string()?;
                ClientPacket::BanChar { user_name, reason }
            }
            151 => {
                let user_name = r.string()?;
                ClientPacket::UnbanChar { user_name }
            }
            152 => ClientPacket::NPCFollow,
            153 => {
                let user_name = r.string()?;
                ClientPacket::SummonChar { user_name }
            }
            154 => ClientPacket::SpawnListRequest,
            155 => {
                let npc = r.integer()?;
                ClientPacket::SpawnCreature { npc }
            }
            156 => ClientPacket::ResetNPCInventory,
            157 => ClientPacket::CleanWorld,
            158 => {
                let message = r.string()?;
                ClientPacket::ServerMessage { message }
            }
            159 => {
                let user_name = r.string()?;
                ClientPacket::NickToIP { user_name }
            }
            160 => {
                let ip = r.byte()?;
                let ip2 = r.byte()?;
                let ip3 = r.byte()?;
                let ip4 = r.byte()?;
                ClientPacket::IPToNick { ip, ip2, ip3, ip4 }
            }
            161 => {
                let guild_name = r.string()?;
                ClientPacket::GuildOnlineMembers { guild_name }
            }
            162 => {
                let mapa = r.integer()?;
                let x = r.byte()?;
                let y = r.byte()?;
                ClientPacket::TeleportCreate { mapa, x, y }
            }
            163 => ClientPacket::TeleportDestroy,
            164 => {
                let trueno = r.byte()?;
                ClientPacket::RainToggle { trueno }
            }
            165 => {
                let desc = r.string()?;
                ClientPacket::SetCharDescription { desc }
            }
            166 => {
                let midi_id = r.byte()?;
                let mapa = r.integer()?;
                ClientPacket::ForceMIDIToMap { midi_id, mapa }
            }
            167 => {
                let wave_id = r.byte()?;
                let mapa = r.integer()?;
                let x = r.byte()?;
                let y = r.byte()?;
                ClientPacket::ForceWAVEToMap {
                    wave_id,
                    mapa,
                    x,
                    y,
                }
            }
            168 => {
                let message = r.string()?;
                ClientPacket::RoyalArmyMessage { message }
            }
            169 => {
                let message = r.string()?;
                ClientPacket::ChaosLegionMessage { message }
            }
            170 => {
                let message = r.string()?;
                ClientPacket::CitizenMessage { message }
            }
            171 => {
                let message = r.string()?;
                ClientPacket::CriminalMessage { message }
            }
            172 => {
                let message = r.string()?;
                ClientPacket::TalkAsNPC { message }
            }
            173 => ClientPacket::DestroyAllItemsInArea,
            174 => {
                let user_name = r.string()?;
                ClientPacket::AcceptRoyalCouncilMember { user_name }
            }
            175 => {
                let user_name = r.string()?;
                ClientPacket::AcceptChaosCouncilMember { user_name }
            }
            176 => ClientPacket::ItemsInTheFloor,
            177 => {
                let user_name = r.string()?;
                ClientPacket::MakeDumb { user_name }
            }
            178 => {
                let user_name = r.string()?;
                ClientPacket::MakeDumbNoMore { user_name }
            }
            179 => ClientPacket::DumpIPTables,
            180 => {
                let user_name = r.string()?;
                ClientPacket::CouncilKick { user_name }
            }
            181 => {
                let t_trigger = r.byte()?;
                ClientPacket::SetTrigger { t_trigger }
            }
            182 => ClientPacket::AskTrigger,
            183 => ClientPacket::BannedIPList,
            184 => ClientPacket::BannedIPReload,
            185 => {
                let guild = r.string()?;
                ClientPacket::GuildMemberList { guild }
            }
            186 => {
                let guild_name = r.string()?;
                ClientPacket::GuildBan { guild_name }
            }
            187 => {
                let by_ip = r.boolean()?;
                let mut ip = [0u8; 4];
                let mut user_name = String::new();
                if by_ip {
                    for b in ip.iter_mut() {
                        *b = r.byte()?;
                    }
                } else {
                    user_name = r.string()?;
                }
                let reason = r.string()?;
                ClientPacket::BanIP {
                    by_ip,
                    ip,
                    user_name,
                    reason,
                }
            }
            188 => {
                let banned_ip = r.byte()?;
                let banned_ip2 = r.byte()?;
                let banned_ip3 = r.byte()?;
                let banned_ip4 = r.byte()?;
                ClientPacket::UnbanIP {
                    banned_ip,
                    banned_ip2,
                    banned_ip3,
                    banned_ip4,
                }
            }
            189 => {
                let obj = r.integer()?;
                ClientPacket::CreateItem { obj }
            }
            190 => ClientPacket::DestroyItems,
            191 => {
                let user_name = r.string()?;
                ClientPacket::ChaosLegionKick { user_name }
            }
            192 => {
                let user_name = r.string()?;
                ClientPacket::RoyalArmyKick { user_name }
            }
            193 => {
                let midi_id = r.byte()?;
                ClientPacket::ForceMIDIAll { midi_id }
            }
            194 => {
                let wave_id = r.byte()?;
                ClientPacket::ForceWAVEAll { wave_id }
            }
            195 => {
                let user_name = r.string()?;
                let punishment = r.byte()?;
                let new_text = r.string()?;
                ClientPacket::RemovePunishment {
                    user_name,
                    punishment,
                    new_text,
                }
            }
            196 => ClientPacket::TileBlockedToggle,
            197 => ClientPacket::KillNPCNoRespawn,
            198 => ClientPacket::KillAllNearbyNPCs,
            199 => {
                let user_name = r.string()?;
                ClientPacket::LastIP { user_name }
            }
            200 => ClientPacket::ChangeMOTD,
            201 => {
                let new_motd = r.string()?;
                ClientPacket::SetMOTD { new_motd }
            }
            202 => {
                let message = r.string()?;
                ClientPacket::SystemMessage { message }
            }
            203 => {
                let npc_index = r.integer()?;
                ClientPacket::CreateNPC { npc_index }
            }
            204 => {
                let npc_index = r.integer()?;
                ClientPacket::CreateNPCWithRespawn { npc_index }
            }
            205 => ClientPacket::NavigateToggle,
            206 => ClientPacket::ServerOpenToUsersToggle,
            207 => ClientPacket::TurnOffServer,
            208 => ClientPacket::CloseGuild,
            209 => {
                let user_name = r.string()?;
                ClientPacket::TurnCriminal { user_name }
            }
            210 => {
                let user_name = r.string()?;
                ClientPacket::ResetFactions { user_name }
            }
            211 => {
                let user_name = r.string()?;
                ClientPacket::RemoveCharFromGuild { user_name }
            }
            212 => {
                let user_name = r.string()?;
                ClientPacket::RequestCharMail { user_name }
            }
            213 => {
                let user_name = r.string()?;
                let copy_from = r.string()?;
                ClientPacket::AlterPassword {
                    user_name,
                    copy_from,
                }
            }
            214 => {
                let user_name = r.string()?;
                let new_mail = r.string()?;
                ClientPacket::AlterMail {
                    user_name,
                    new_mail,
                }
            }
            215 => {
                let user_name = r.string()?;
                let new_name = r.string()?;
                ClientPacket::AlterName {
                    user_name,
                    new_name,
                }
            }
            216 => ClientPacket::ToggleCentinelActivated,
            217 => ClientPacket::DoBackUp,
            218 => {
                let guild = r.string()?;
                ClientPacket::ShowGuildMessages { guild }
            }
            219 => ClientPacket::SaveMap,
            220 => {
                let is_map_pk = r.boolean()?;
                ClientPacket::ChangeMapInfoPK { is_map_pk }
            }
            221 => {
                let do_the_back_up = r.boolean()?;
                ClientPacket::ChangeMapInfoBackup { do_the_back_up }
            }
            222 => {
                let t_str = r.string()?;
                ClientPacket::ChangeMapInfoRestricted { t_str }
            }
            223 => {
                let nomagic = r.boolean()?;
                ClientPacket::ChangeMapInfoNoMagic { nomagic }
            }
            224 => {
                let noinvi = r.boolean()?;
                ClientPacket::ChangeMapInfoNoInvi { noinvi }
            }
            225 => {
                let noresu = r.boolean()?;
                ClientPacket::ChangeMapInfoNoResu { noresu }
            }
            226 => {
                let t_str = r.string()?;
                ClientPacket::ChangeMapInfoLand { t_str }
            }
            227 => {
                let t_str = r.string()?;
                ClientPacket::ChangeMapInfoZone { t_str }
            }
            228 => ClientPacket::SaveChars,
            229 => ClientPacket::CleanSOS,
            230 => ClientPacket::ShowServerForm,
            231 => ClientPacket::Night,
            232 => ClientPacket::KickAllChars,
            233 => ClientPacket::ReloadNPCs,
            234 => ClientPacket::ReloadServerIni,
            235 => ClientPacket::ReloadSpells,
            236 => ClientPacket::ReloadObjects,
            237 => ClientPacket::Restart,
            238 => ClientPacket::ResetAutoUpdate,
            239 => {
                let r_ = r.byte()?;
                let g = r.byte()?;
                let b = r.byte()?;
                ClientPacket::ChatColor { r: r_, g, b }
            }
            240 => ClientPacket::Ignored,
            241 => {
                let user_name = r.string()?;
                let slot = r.byte()?;
                ClientPacket::CheckSlot { user_name, slot }
            }
            242 => ClientPacket::SinDuelo,
            243 => ClientPacket::SinDeath,
            244 => ClientPacket::Duelo,
            245 => ClientPacket::Death,
            246 => {
                let user_obj = r.string()?;
                ClientPacket::SearchObj { user_obj }
            }
            247 => {
                let arg = r.byte()?;
                ClientPacket::Beta { arg }
            }
            _ => return Ok(None),
        }))
    }

    /// Codifica el paquete (lo usa el cliente falso de los tests).
    pub fn encode(&self, q: &mut ByteQueue) -> QResult<()> {
        q.write_byte(self.id())?;
        match self {
            ClientPacket::ConnectAccount {
                user_name,
                user_password,
            } => {
                q.write_ascii_string(user_name)?;
                q.write_ascii_string(user_password)?;
            }
            ClientPacket::CreateNewAccount {
                user_name,
                user_password,
                user_email,
                user_answer,
                user_question,
            } => {
                q.write_ascii_string(user_name)?;
                q.write_ascii_string(user_password)?;
                q.write_ascii_string(user_email)?;
                q.write_ascii_string(user_answer)?;
                q.write_byte(*user_question)?;
            }
            ClientPacket::LoginExistingChar { user_name, cuenta } => {
                q.write_ascii_string(user_name)?;
                q.write_ascii_string(cuenta)?;
            }
            ClientPacket::LoginNewChar {
                user_name,
                account,
                race,
                gender,
                class,
                skills,
                homeland,
                fuerza,
                agilidad,
                carisma,
                constitucion,
                inteligencia,
                cabeza,
            } => {
                q.write_ascii_string(user_name)?;
                q.write_ascii_string(account)?;
                q.write_byte(*race)?;
                q.write_byte(*gender)?;
                q.write_byte(*class)?;
                q.write_block(skills)?;
                q.write_byte(*homeland)?;
                q.write_byte(*fuerza)?;
                q.write_byte(*agilidad)?;
                q.write_byte(*carisma)?;
                q.write_byte(*constitucion)?;
                q.write_byte(*inteligencia)?;
                q.write_integer(*cabeza)?;
            }
            ClientPacket::Talk { chat, talk_mode } => {
                q.write_ascii_string(chat)?;
                q.write_byte(*talk_mode)?;
            }
            ClientPacket::Whisper {
                target_char_index,
                chat,
            } => {
                q.write_integer(*target_char_index)?;
                q.write_ascii_string(chat)?;
            }
            ClientPacket::Walk { heading } => {
                q.write_byte(*heading)?;
            }
            ClientPacket::RequestPositionUpdate => {}
            ClientPacket::Attack => {}
            ClientPacket::PickUp => {}
            ClientPacket::CombatModeToggle => {}
            ClientPacket::SafeToggle => {}
            ClientPacket::ResuscitationSafeToggle => {}
            ClientPacket::RequestGuildLeaderInfo => {}
            ClientPacket::RequestEstadisticas => {}
            ClientPacket::CommerceEnd => {}
            ClientPacket::UserCommerceEnd => {}
            ClientPacket::BankEnd => {}
            ClientPacket::UserCommerceOk => {}
            ClientPacket::UserCommerceReject => {}
            ClientPacket::Drop { slot, amount } => {
                q.write_byte(*slot)?;
                q.write_long(*amount)?;
            }
            ClientPacket::CastSpell { spell } => {
                q.write_byte(*spell)?;
            }
            ClientPacket::LeftClick { x, y } => {
                q.write_byte(*x)?;
                q.write_byte(*y)?;
            }
            ClientPacket::DoubleClick { x, y } => {
                q.write_byte(*x)?;
                q.write_byte(*y)?;
            }
            ClientPacket::Work { skill } => {
                q.write_byte(*skill)?;
            }
            ClientPacket::UseSpellMacro => {}
            ClientPacket::UseItem { slot } => {
                q.write_byte(*slot)?;
            }
            ClientPacket::CraftBlacksmith { item } => {
                q.write_integer(*item)?;
            }
            ClientPacket::CraftCarpenter { item } => {
                q.write_integer(*item)?;
            }
            ClientPacket::WorkLeftClick { x, y, skill } => {
                q.write_byte(*x)?;
                q.write_byte(*y)?;
                q.write_byte(*skill)?;
            }
            ClientPacket::CreateNewGuild {
                desc,
                guild_name,
                site,
                codex,
            } => {
                q.write_ascii_string(desc)?;
                q.write_ascii_string(guild_name)?;
                q.write_ascii_string(site)?;
                q.write_ascii_string(codex)?;
            }
            ClientPacket::SpellInfo { spell_slot } => {
                q.write_byte(*spell_slot)?;
            }
            ClientPacket::EquipItem { item_slot } => {
                q.write_byte(*item_slot)?;
            }
            ClientPacket::ChangeHeading { heading } => {
                q.write_byte(*heading)?;
            }
            ClientPacket::ModifySkills { points } => {
                for p in points {
                    q.write_byte(*p)?;
                }
            }
            ClientPacket::Train { pet_index } => {
                q.write_byte(*pet_index)?;
            }
            ClientPacket::CommerceBuy { slot, amount } => {
                q.write_byte(*slot)?;
                q.write_integer(*amount)?;
            }
            ClientPacket::BankExtractItem { slot, amount } => {
                q.write_byte(*slot)?;
                q.write_integer(*amount)?;
            }
            ClientPacket::CommerceSell { slot, amount } => {
                q.write_byte(*slot)?;
                q.write_integer(*amount)?;
            }
            ClientPacket::BankDeposit { slot, amount } => {
                q.write_byte(*slot)?;
                q.write_integer(*amount)?;
            }
            ClientPacket::ForumPost { title, msg } => {
                q.write_ascii_string(title)?;
                q.write_ascii_string(msg)?;
            }
            ClientPacket::MoveSpell { unused, unused2 } => {
                q.write_boolean(*unused)?;
                q.write_byte(*unused2)?;
            }
            ClientPacket::ClanCodexUpdate { desc, codex } => {
                q.write_ascii_string(desc)?;
                q.write_ascii_string(codex)?;
            }
            ClientPacket::UserCommerceOffer { slot, amount } => {
                q.write_byte(*slot)?;
                q.write_long(*amount)?;
            }
            ClientPacket::GuildAcceptPeace { guild } => {
                q.write_ascii_string(guild)?;
            }
            ClientPacket::GuildRejectAlliance { guild } => {
                q.write_ascii_string(guild)?;
            }
            ClientPacket::GuildRejectPeace { guild } => {
                q.write_ascii_string(guild)?;
            }
            ClientPacket::GuildAcceptAlliance { guild } => {
                q.write_ascii_string(guild)?;
            }
            ClientPacket::GuildOfferPeace { guild, proposal } => {
                q.write_ascii_string(guild)?;
                q.write_ascii_string(proposal)?;
            }
            ClientPacket::GuildOfferAlliance { guild, proposal } => {
                q.write_ascii_string(guild)?;
                q.write_ascii_string(proposal)?;
            }
            ClientPacket::GuildAllianceDetails { guild } => {
                q.write_ascii_string(guild)?;
            }
            ClientPacket::GuildPeaceDetails { guild } => {
                q.write_ascii_string(guild)?;
            }
            ClientPacket::GuildRequestJoinerInfo { user } => {
                q.write_ascii_string(user)?;
            }
            ClientPacket::GuildAlliancePropList => {}
            ClientPacket::GuildPeacePropList => {}
            ClientPacket::GuildDeclareWar { guild } => {
                q.write_ascii_string(guild)?;
            }
            ClientPacket::GuildNewWebsite { unused } => {
                q.write_ascii_string(unused)?;
            }
            ClientPacket::GuildAcceptNewMember { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::GuildRejectNewMember { user_name, reason } => {
                q.write_ascii_string(user_name)?;
                q.write_ascii_string(reason)?;
            }
            ClientPacket::GuildKickMember { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::GuildUpdateNews { unused } => {
                q.write_ascii_string(unused)?;
            }
            ClientPacket::GuildMemberInfo { unused } => {
                q.write_ascii_string(unused)?;
            }
            ClientPacket::GuildOpenElections => {}
            ClientPacket::GuildRequestMembership { guild, application } => {
                q.write_ascii_string(guild)?;
                q.write_ascii_string(application)?;
            }
            ClientPacket::GuildRequestDetails { unused } => {
                q.write_ascii_string(unused)?;
            }
            ClientPacket::Online => {}
            ClientPacket::Quit => {}
            ClientPacket::GuildLeave => {}
            ClientPacket::RequestAccountState => {}
            ClientPacket::PetStand => {}
            ClientPacket::PetFollow => {}
            ClientPacket::TrainList => {}
            ClientPacket::Rest => {}
            ClientPacket::Meditate => {}
            ClientPacket::Hogar => {}
            ClientPacket::Resucitate => {}
            ClientPacket::Heal => {}
            ClientPacket::Help => {}
            ClientPacket::RequestStats => {}
            ClientPacket::CommerceStart => {}
            ClientPacket::BankStart => {}
            ClientPacket::Enlist => {}
            ClientPacket::Information => {}
            ClientPacket::Reward => {}
            ClientPacket::RequestMOTD => {}
            ClientPacket::UpTime => {}
            ClientPacket::PartyLeave => {}
            ClientPacket::PartyCreate => {}
            ClientPacket::PartyJoin => {}
            ClientPacket::Inquiry => {}
            ClientPacket::GuildMessage { chat } => {
                q.write_ascii_string(chat)?;
            }
            ClientPacket::PartyMessage { chat } => {
                q.write_ascii_string(chat)?;
            }
            ClientPacket::CentinelReport { unused } => {
                q.write_integer(*unused)?;
            }
            ClientPacket::GuildOnline => {}
            ClientPacket::PartyOnline => {}
            ClientPacket::CouncilMessage { chat } => {
                q.write_ascii_string(chat)?;
            }
            ClientPacket::RoleMasterRequest { request } => {
                q.write_ascii_string(request)?;
            }
            ClientPacket::GMRequest => {}
            ClientPacket::BugReport { bug_report } => {
                q.write_ascii_string(bug_report)?;
            }
            ClientPacket::ChangeDescription { description } => {
                q.write_ascii_string(description)?;
            }
            ClientPacket::GuildVote { vote } => {
                q.write_ascii_string(vote)?;
            }
            ClientPacket::Punishments { name } => {
                q.write_ascii_string(name)?;
            }
            ClientPacket::ChangePassword { old_pass, new_pass } => {
                q.write_ascii_string(old_pass)?;
                q.write_ascii_string(new_pass)?;
            }
            ClientPacket::Gamble { amount } => {
                q.write_integer(*amount)?;
            }
            ClientPacket::InquiryVote { opt } => {
                q.write_byte(*opt)?;
            }
            ClientPacket::LeaveFaction => {}
            ClientPacket::BankExtractGold { amount } => {
                q.write_long(*amount)?;
            }
            ClientPacket::BankDepositGold { amount } => {
                q.write_long(*amount)?;
            }
            ClientPacket::Denounce { text } => {
                q.write_ascii_string(text)?;
            }
            ClientPacket::GuildFundate { clan_type } => {
                q.write_byte(*clan_type)?;
            }
            ClientPacket::PartyKick { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::PartySetLeader { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::PartyAcceptMember { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::Ping => {}
            ClientPacket::GMMessage { message } => {
                q.write_ascii_string(message)?;
            }
            ClientPacket::ShowName => {}
            ClientPacket::OnlineRoyalArmy => {}
            ClientPacket::OnlineChaosLegion => {}
            ClientPacket::GoNearby { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::Comment { comment } => {
                q.write_ascii_string(comment)?;
            }
            ClientPacket::ServerTime => {}
            ClientPacket::Where { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::CreaturesInMap { map } => {
                q.write_integer(*map)?;
            }
            ClientPacket::WarpMeToTarget => {}
            ClientPacket::WarpChar {
                user_name,
                map,
                x,
                y,
            } => {
                q.write_ascii_string(user_name)?;
                q.write_integer(*map)?;
                q.write_byte(*x)?;
                q.write_byte(*y)?;
            }
            ClientPacket::Silence { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::SOSShowList => {}
            ClientPacket::SOSRemove { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::GoToChar { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::Invisible => {}
            ClientPacket::GMPanel => {}
            ClientPacket::RequestUserList => {}
            ClientPacket::Working => {}
            ClientPacket::Hiding => {}
            ClientPacket::Jail {
                user_name,
                reason,
                jail_time,
            } => {
                q.write_ascii_string(user_name)?;
                q.write_ascii_string(reason)?;
                q.write_byte(*jail_time)?;
            }
            ClientPacket::KillNPC => {}
            ClientPacket::WarnUser { user_name, reason } => {
                q.write_ascii_string(user_name)?;
                q.write_ascii_string(reason)?;
            }
            ClientPacket::EditChar {
                user_name,
                opcion,
                arg1,
                arg2,
            } => {
                q.write_ascii_string(user_name)?;
                q.write_byte(*opcion)?;
                q.write_ascii_string(arg1)?;
                q.write_ascii_string(arg2)?;
            }
            ClientPacket::RequestCharInfo { target_name } => {
                q.write_ascii_string(target_name)?;
            }
            ClientPacket::RequestCharStats { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::RequestCharGold { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::RequestCharInventory { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::RequestCharBank { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::RequestCharSkills { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::ReviveChar { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::OnlineGM => {}
            ClientPacket::OnlineMap { map } => {
                q.write_integer(*map)?;
            }
            ClientPacket::Forgive { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::Kick { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::Execute { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::BanChar { user_name, reason } => {
                q.write_ascii_string(user_name)?;
                q.write_ascii_string(reason)?;
            }
            ClientPacket::UnbanChar { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::NPCFollow => {}
            ClientPacket::SummonChar { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::SpawnListRequest => {}
            ClientPacket::SpawnCreature { npc } => {
                q.write_integer(*npc)?;
            }
            ClientPacket::ResetNPCInventory => {}
            ClientPacket::CleanWorld => {}
            ClientPacket::ServerMessage { message } => {
                q.write_ascii_string(message)?;
            }
            ClientPacket::NickToIP { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::IPToNick { ip, ip2, ip3, ip4 } => {
                q.write_byte(*ip)?;
                q.write_byte(*ip2)?;
                q.write_byte(*ip3)?;
                q.write_byte(*ip4)?;
            }
            ClientPacket::GuildOnlineMembers { guild_name } => {
                q.write_ascii_string(guild_name)?;
            }
            ClientPacket::TeleportCreate { mapa, x, y } => {
                q.write_integer(*mapa)?;
                q.write_byte(*x)?;
                q.write_byte(*y)?;
            }
            ClientPacket::TeleportDestroy => {}
            ClientPacket::RainToggle { trueno } => {
                q.write_byte(*trueno)?;
            }
            ClientPacket::SetCharDescription { desc } => {
                q.write_ascii_string(desc)?;
            }
            ClientPacket::ForceMIDIToMap { midi_id, mapa } => {
                q.write_byte(*midi_id)?;
                q.write_integer(*mapa)?;
            }
            ClientPacket::ForceWAVEToMap {
                wave_id,
                mapa,
                x,
                y,
            } => {
                q.write_byte(*wave_id)?;
                q.write_integer(*mapa)?;
                q.write_byte(*x)?;
                q.write_byte(*y)?;
            }
            ClientPacket::RoyalArmyMessage { message } => {
                q.write_ascii_string(message)?;
            }
            ClientPacket::ChaosLegionMessage { message } => {
                q.write_ascii_string(message)?;
            }
            ClientPacket::CitizenMessage { message } => {
                q.write_ascii_string(message)?;
            }
            ClientPacket::CriminalMessage { message } => {
                q.write_ascii_string(message)?;
            }
            ClientPacket::TalkAsNPC { message } => {
                q.write_ascii_string(message)?;
            }
            ClientPacket::DestroyAllItemsInArea => {}
            ClientPacket::AcceptRoyalCouncilMember { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::AcceptChaosCouncilMember { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::ItemsInTheFloor => {}
            ClientPacket::MakeDumb { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::MakeDumbNoMore { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::DumpIPTables => {}
            ClientPacket::CouncilKick { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::SetTrigger { t_trigger } => {
                q.write_byte(*t_trigger)?;
            }
            ClientPacket::AskTrigger => {}
            ClientPacket::BannedIPList => {}
            ClientPacket::BannedIPReload => {}
            ClientPacket::GuildMemberList { guild } => {
                q.write_ascii_string(guild)?;
            }
            ClientPacket::GuildBan { guild_name } => {
                q.write_ascii_string(guild_name)?;
            }
            ClientPacket::BanIP {
                by_ip,
                ip,
                user_name,
                reason,
            } => {
                q.write_boolean(*by_ip)?;
                if *by_ip {
                    for b in ip {
                        q.write_byte(*b)?;
                    }
                } else {
                    q.write_ascii_string(user_name)?;
                }
                q.write_ascii_string(reason)?;
            }
            ClientPacket::UnbanIP {
                banned_ip,
                banned_ip2,
                banned_ip3,
                banned_ip4,
            } => {
                q.write_byte(*banned_ip)?;
                q.write_byte(*banned_ip2)?;
                q.write_byte(*banned_ip3)?;
                q.write_byte(*banned_ip4)?;
            }
            ClientPacket::CreateItem { obj } => {
                q.write_integer(*obj)?;
            }
            ClientPacket::DestroyItems => {}
            ClientPacket::ChaosLegionKick { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::RoyalArmyKick { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::ForceMIDIAll { midi_id } => {
                q.write_byte(*midi_id)?;
            }
            ClientPacket::ForceWAVEAll { wave_id } => {
                q.write_byte(*wave_id)?;
            }
            ClientPacket::RemovePunishment {
                user_name,
                punishment,
                new_text,
            } => {
                q.write_ascii_string(user_name)?;
                q.write_byte(*punishment)?;
                q.write_ascii_string(new_text)?;
            }
            ClientPacket::TileBlockedToggle => {}
            ClientPacket::KillNPCNoRespawn => {}
            ClientPacket::KillAllNearbyNPCs => {}
            ClientPacket::LastIP { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::ChangeMOTD => {}
            ClientPacket::SetMOTD { new_motd } => {
                q.write_ascii_string(new_motd)?;
            }
            ClientPacket::SystemMessage { message } => {
                q.write_ascii_string(message)?;
            }
            ClientPacket::CreateNPC { npc_index } => {
                q.write_integer(*npc_index)?;
            }
            ClientPacket::CreateNPCWithRespawn { npc_index } => {
                q.write_integer(*npc_index)?;
            }
            ClientPacket::NavigateToggle => {}
            ClientPacket::ServerOpenToUsersToggle => {}
            ClientPacket::TurnOffServer => {}
            ClientPacket::CloseGuild => {}
            ClientPacket::TurnCriminal { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::ResetFactions { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::RemoveCharFromGuild { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::RequestCharMail { user_name } => {
                q.write_ascii_string(user_name)?;
            }
            ClientPacket::AlterPassword {
                user_name,
                copy_from,
            } => {
                q.write_ascii_string(user_name)?;
                q.write_ascii_string(copy_from)?;
            }
            ClientPacket::AlterMail {
                user_name,
                new_mail,
            } => {
                q.write_ascii_string(user_name)?;
                q.write_ascii_string(new_mail)?;
            }
            ClientPacket::AlterName {
                user_name,
                new_name,
            } => {
                q.write_ascii_string(user_name)?;
                q.write_ascii_string(new_name)?;
            }
            ClientPacket::ToggleCentinelActivated => {}
            ClientPacket::DoBackUp => {}
            ClientPacket::ShowGuildMessages { guild } => {
                q.write_ascii_string(guild)?;
            }
            ClientPacket::SaveMap => {}
            ClientPacket::ChangeMapInfoPK { is_map_pk } => {
                q.write_boolean(*is_map_pk)?;
            }
            ClientPacket::ChangeMapInfoBackup { do_the_back_up } => {
                q.write_boolean(*do_the_back_up)?;
            }
            ClientPacket::ChangeMapInfoRestricted { t_str } => {
                q.write_ascii_string(t_str)?;
            }
            ClientPacket::ChangeMapInfoNoMagic { nomagic } => {
                q.write_boolean(*nomagic)?;
            }
            ClientPacket::ChangeMapInfoNoInvi { noinvi } => {
                q.write_boolean(*noinvi)?;
            }
            ClientPacket::ChangeMapInfoNoResu { noresu } => {
                q.write_boolean(*noresu)?;
            }
            ClientPacket::ChangeMapInfoLand { t_str } => {
                q.write_ascii_string(t_str)?;
            }
            ClientPacket::ChangeMapInfoZone { t_str } => {
                q.write_ascii_string(t_str)?;
            }
            ClientPacket::SaveChars => {}
            ClientPacket::CleanSOS => {}
            ClientPacket::ShowServerForm => {}
            ClientPacket::Night => {}
            ClientPacket::KickAllChars => {}
            ClientPacket::ReloadNPCs => {}
            ClientPacket::ReloadServerIni => {}
            ClientPacket::ReloadSpells => {}
            ClientPacket::ReloadObjects => {}
            ClientPacket::Restart => {}
            ClientPacket::ResetAutoUpdate => {}
            ClientPacket::ChatColor { r, g, b } => {
                q.write_byte(*r)?;
                q.write_byte(*g)?;
                q.write_byte(*b)?;
            }
            ClientPacket::Ignored => {}
            ClientPacket::CheckSlot { user_name, slot } => {
                q.write_ascii_string(user_name)?;
                q.write_byte(*slot)?;
            }
            ClientPacket::SinDuelo => {}
            ClientPacket::SinDeath => {}
            ClientPacket::Duelo => {}
            ClientPacket::Death => {}
            ClientPacket::SearchObj { user_obj } => {
                q.write_ascii_string(user_obj)?;
            }
            ClientPacket::Beta { arg } => {
                q.write_byte(*arg)?;
            }
        }
        Ok(())
    }
}
