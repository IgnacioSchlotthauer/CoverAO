//! Texto escrito en el chat → paquetes (`ProtocolCmdParse.bas`).

use ao_protocol::ClientPacket as C;

use crate::app::*;

fn num<T: TryFrom<i64>>(s: &str) -> Option<T> {
    let s = s.trim();
    if s.is_empty() {
        return None;
    }
    let v: f64 = s.parse().ok()?;
    if v.fract() != 0.0 {
        return None;
    }
    T::try_from(v as i64).ok()
}

fn ipv4(s: &str) -> Option<[u8; 4]> {
    let p: Vec<&str> = s.trim().split('.').collect();
    if p.len() != 4 {
        return None;
    }
    let mut out = [0u8; 4];
    for (i, x) in p.iter().enumerate() {
        out[i] = num::<u8>(x)?;
    }
    Some(out)
}

const MUERTO: &str = "¡¡Estás muerto!!";
/// Pregunta antes de `/RETIRAR` sin cantidad (`LeaveFaction`).
pub const TEXTO_RETIRAR: &str = "¿Seguro que querés retirarte? Si estás en un ejército lo abandonás, y si no pertenecés a ninguno dejás tu ciudadanía y pasás a ser renegado. Para volver a ser ciudadano vas a tener que pagar 100.000 de oro.";
// Ya no queda ningún comando de V0.9 / Imperium sin servidor (REFERENCIA-IMPERIUM §6 #36, #37
// y #47: D-205..D-208). `/BORRARPJ` y `/RECUPERAR` se hacen desde las pantallas de cuenta y de
// entrada: escritos en el chat sólo se explica dónde.

/// Comandos que se mandan tal cual al servidor nuevo (`PaqueteExtraCliente::Comando`, D-175):
/// el servidor los separa y contesta por consola.
pub const COMANDOS_EXTRA: [&str; 28] = [
    // D-607: el staff les habla a todos.
    "AVISO",
    // D-530: la ventana del clan.
    "CLAN",
    "GLOBAL",
    "FMSG",
    // D-465: propuestas de eventos del rango 10 de cada ejército.
    "PROPONER",
    "RETAR",
    "OFERTAR",
    "SUBASTA",
    "CORREO",
    "MUTEGLOBAL",
    // D-531: deja a alguien sin chat de voz (GMs).
    "MUTEVOZ",
    "ACTIVARGLOBAL",
    // D-205 / D-206: amigos y casamiento.
    "ADDAMIGO",
    "DELAMIGO",
    "AMSG",
    "CASAR",
    "ACEPTO",
    "DIVORCIO",
    // D-266: Cazarecompensas.
    "BUSCADOS",
    "OFRECER",
    // D-540: dónde trabajan los que llevan una carga grande.
    "TRABAJADORES",
    // D-550: la tienda; los otros tres son del staff.
    "TIENDA",
    "CREDITOS",
    "DARCREDITOS",
    "DEVOLVER",
    // D-553: el staff le saca la cara propia a alguien (`/CARA` abre su ventana).
    "SACARCARA",
    // D-561: el staff saca el código por mail de una cuenta (perdió el mail).
    "SINCODIGO",
    // D-562: el tutorial guiado.
    "TUTORIAL",
];

/// Pregunta antes de `/TRANSFERIR`.
pub fn texto_transferir(nick: &str, cantidad: i64) -> String {
    format!("¿Transferir {cantidad} monedas de oro de tu banco a {nick}? No se puede deshacer.")
}

impl App {
    /// Mensaje informativo local (`ShowConsoleMsg`, blanco).
    pub fn aviso(&mut self, m: impl Into<String>) {
        self.consola(m, macroquad::prelude::WHITE, false, false, Canal::Chat);
    }

    fn aviso_muerto(&mut self) {
        self.consola_fuente(MUERTO, 3, Canal::Chat);
    }

    /// Procesa una línea escrita en el chat.
    pub fn comando(&mut self, raw: &str) {
        let raw = raw.trim_end();
        if raw.trim().is_empty() {
            return;
        }
        let (cmd, args) = match raw.split_once(' ') {
            Some((c, a)) => (c.trim().to_uppercase(), a.to_string()),
            None => (raw.trim().to_uppercase(), String::new()),
        };
        let hay = !args.trim().is_empty();
        let todos: Vec<String> = if args.is_empty() {
            vec![]
        } else {
            args.split(' ').map(String::from).collect()
        };
        let n = todos.len();
        let muerto = self.user.muerto();
        let a0 = todos.first().cloned().unwrap_or_default();

        if cmd == "/PROBARVENTANA" && std::env::var_os("COVERAO_PRUEBAS").is_some() {
            self.probar_ventana(&a0.to_uppercase());
            // El Enter que mandó el comando no es para la ventana que se acaba de abrir.
            self.ui.enter = false;
            return;
        }
        if let Some(cmd) = cmd.strip_prefix('/') {
            macro_rules! requiere {
                ($uso:expr, $p:expr) => {
                    if hay {
                        self.enviar($p)
                    } else {
                        self.aviso(concat!("Faltan parámetros. Utilice ", $uso, "."))
                    }
                };
            }
            macro_rules! mensaje {
                ($p:expr) => {
                    if hay {
                        self.enviar($p)
                    } else {
                        self.aviso("Escriba un mensaje.")
                    }
                };
            }
            macro_rules! vivo {
                ($p:expr) => {
                    if muerto {
                        self.aviso_muerto()
                    } else {
                        self.enviar($p)
                    }
                };
            }
            let a = args.clone();
            match cmd {
                "ONLINE" => self.enviar(C::Online),
                "CERRARCLAN" => self.enviar(C::CloseGuild),
                "SALIR" => {
                    if self.user.paralizado {
                        self.consola_fuente("No puedes salir estando paralizado.", 2, Canal::Chat);
                    } else {
                        self.reentrar_cuenta = true;
                        self.enviar(C::Quit);
                    }
                }
                "SALIRCLAN" => self.enviar(C::GuildLeave),
                "BALANCE" => vivo!(C::RequestAccountState),
                "QUIETO" => vivo!(C::PetStand),
                "ACOMPAÑAR" | "ACOMPANAR" => vivo!(C::PetFollow),
                "ENTRENAR" => vivo!(C::TrainList),
                "DESCANSAR" => vivo!(C::Rest),
                "MEDITAR" => self.meditar(),
                "RESUCITAR" => self.enviar(C::Resucitate),
                "CURAR" => self.enviar(C::Heal),
                "EST" => self.enviar(C::RequestStats),
                "AYUDA" => self.enviar(C::Help),
                "COMERCIAR" => {
                    if muerto {
                        self.aviso_muerto();
                    } else if self.v.comercio.is_some() || self.v.banco.is_some() || self.v.comercio_usu.is_some() {
                        self.consola_fuente("Ya estás comerciando", 3, Canal::Chat);
                    } else {
                        self.enviar(C::CommerceStart);
                    }
                }
                "BOVEDA" => vivo!(C::BankStart),
                "ENLISTAR" => self.enviar(C::Enlist),
                "INFORMACION" => self.enviar(C::Information),
                "RECOMPENSA" => self.enviar(C::Reward),
                "HOGAR" => self.enviar(C::Hogar),
                "MOTD" => self.enviar(C::RequestMOTD),
                "UPTIME" => self.enviar(C::UpTime),
                "SALIRPARTY" => self.enviar(C::PartyLeave),
                "CREARPARTY" => vivo!(C::PartyCreate),
                "PARTY" => vivo!(C::PartyJoin),
                "ENCUESTA" => {
                    if n == 0 {
                        self.enviar(C::Inquiry);
                    } else if let Some(v) = num::<u8>(&a) {
                        self.enviar(C::InquiryVote { opt: v });
                    } else {
                        self.aviso("Para votar una opcion, escribe /encuesta NUMERODEOPCION, por ejemplo para votar la opcion 1, escribe /encuesta 1.");
                    }
                }
                "CMSG" => mensaje!(C::GuildMessage { chat: a }),
                "PMSG" => mensaje!(C::PartyMessage { chat: a }),
                "CENTINELA" => {
                    if !hay {
                        self.aviso("Faltan parámetros. Utilice /centinela X, siendo X el código de verificación.");
                    } else if let Some(v) = num::<i16>(&a) {
                        self.enviar(C::CentinelReport { clave: v });
                    } else {
                        self.aviso("El código de verificación debe ser numerico. Utilice /centinela X, siendo X el código de verificación.");
                    }
                }
                "ONLINECLAN" => self.enviar(C::GuildOnline),
                "ONLINEPARTY" => self.enviar(C::PartyOnline),
                "BMSG" => mensaje!(C::CouncilMessage { chat: a }),
                "ROL" => {
                    if hay {
                        self.enviar(C::RoleMasterRequest { request: a });
                    } else {
                        self.aviso("Escriba una pregunta.");
                    }
                }
                "GM" => self.enviar(C::GMRequest),
                "_BUG" => {
                    if hay {
                        self.enviar(C::BugReport { bug_report: a });
                    } else {
                        self.aviso("Escriba una descripción del bug.");
                    }
                }
                "DESC" => vivo!(C::ChangeDescription { description: a }),
                "VOTO" => requiere!("/voto NICKNAME", C::GuildVote { vote: a }),
                "PENAS" => requiere!("/penas NICKNAME", C::Punishments { name: a }),
                "CONTRASEÑA" | "CONTRASENA" => {
                    if n >= 2 {
                        // C-308: lo mismo que Opciones > Cuenta; sin `clave_pedida` se seguía usando la vieja al reconectar.
                        let (vieja, nueva) = (todos[0].clone(), todos[1].clone());
                        if let Some(e) = crate::cuenta::validar_cambio_clave(&[vieja.clone(), nueva.clone(), nueva.clone()]) {
                            self.aviso(e);
                        } else {
                            self.clave_pedida = Some(nueva.clone());
                            self.enviar_con_clave(C::ChangePassword { old_pass: vieja, new_pass: nueva });
                        }
                    } else {
                        self.aviso("Utilice /contraseña CLAVEVIEJA CLAVENUEVA.");
                    }
                }
                "APOSTAR" => {
                    if muerto {
                        self.aviso_muerto();
                    } else if !hay {
                        self.aviso("Faltan parámetros. Utilice /apostar CANTIDAD.");
                    } else if let Some(v) = num::<i16>(&a) {
                        self.enviar(C::Gamble { amount: v });
                    } else {
                        self.aviso("Cantidad incorrecta. Utilice /apostar CANTIDAD.");
                    }
                }
                "RETIRAR" => {
                    if muerto {
                        self.aviso_muerto();
                    } else if n == 0 {
                        // Dejar el ejército (o, con el servidor nuevo, hacerse renegado) no
                        // tiene vuelta atrás: se pregunta antes de mandar `LeaveFaction`.
                        self.v.confirmar = Some((TEXTO_RETIRAR.to_string(), AlConfirmar::DejarFaccion));
                    } else if let Some(v) = num::<i32>(&a) {
                        self.enviar(C::BankExtractGold { amount: v });
                    } else {
                        self.aviso("Cantidad incorrecta. Utilice /retirar CANTIDAD.");
                    }
                }
                "DEPOSITAR" => {
                    if muerto {
                        self.aviso_muerto();
                    } else if !hay {
                        self.aviso("Faltan paramtetros. Utilice /depositar CANTIDAD.");
                    } else if let Some(v) = num::<i32>(&a) {
                        self.enviar(C::BankDepositGold { amount: v });
                    } else {
                        self.aviso("Cantidad incorecta. Utilice /depositar CANTIDAD.");
                    }
                }
                "DENUNCIAR" => {
                    if hay {
                        self.enviar(C::Denounce { text: a });
                    } else {
                        self.aviso("Formule su denuncia.");
                    }
                }
                // En el battle los clanes se fundan con el nombre y nada más (D-522).
                "FUNDARCLAN" if self.battle.activo => {
                    self.comando_extra(if hay { format!("CLAN FUNDAR {a}") } else { "CLAN".into() })
                }
                // D-612: el clan es del ejército en el que está; lo que falte lo dice el servidor.
                "FUNDARCLAN" => self.enviar(C::GuildFundate { clan_type: ao_protocol::clan::FUNDAR_DE_MI_EJERCITO }),
                "FUNDARCLANGM" => self.enviar(C::GuildFundate { clan_type: 3 }),
                "ECHARPARTY" => requiere!("/echarparty NICKNAME", C::PartyKick { user_name: a }),
                // C-272 (D-584).
                "GRUPO" if !hay => self.v.party = true,
                "GRUPO" => self.comando_extra(format!("GRUPO {a}")),
                "INVITAR" => self.comando_extra(format!("GRUPO INVITAR {a}")),
                "PARTYLIDER" => requiere!("/partylider NICKNAME", C::PartySetLeader { user_name: a }),
                "ACCEPTPARTY" => requiere!("/acceptparty NICKNAME", C::PartyAcceptMember { user_name: a }),
                "GMSG" => mensaje!(C::GMMessage { message: a }),
                "SHOWNAME" => self.enviar(C::ShowName),
                "ONLINEREAL" => self.enviar(C::OnlineRoyalArmy),
                "ONLINECAOS" => self.enviar(C::OnlineChaosLegion),
                "IRCERCA" => requiere!("/ircerca NICKNAME", C::GoNearby { user_name: a }),
                "REM" => {
                    if hay {
                        self.enviar(C::Comment { comment: a });
                    } else {
                        self.aviso("Escriba un comentario.");
                    }
                }
                "HORA" => self.enviar(C::ServerTime),
                "DONDE" => requiere!("/donde NICKNAME", C::Where { user_name: a }),
                "NENE" => {
                    if hay {
                        match num::<i16>(&a) {
                            Some(m) => self.enviar(C::CreaturesInMap { map: m }),
                            None => self.aviso("Mapa incorrecto. Utilice /nene MAPA."),
                        }
                    } else {
                        let m = self.mundo.mapa;
                        self.enviar(C::CreaturesInMap { map: m });
                    }
                }
                "TELEPLOC" => self.enviar(C::WarpMeToTarget),
                "TELEP" => {
                    let mal = "Valor incorrecto. Utilice /telep NICKNAME MAPA X Y.";
                    let mapa = self.mundo.mapa;
                    if hay && n >= 4 {
                        match (num::<i16>(&todos[1]), num::<u8>(&todos[2]), num::<u8>(&todos[3])) {
                            (Some(m), Some(x), Some(y)) => {
                                self.enviar(C::WarpChar { user_name: todos[0].clone(), map: m, x, y })
                            }
                            _ => self.aviso(mal),
                        }
                    } else if n == 3 {
                        if let (Some(m), Some(x), Some(y)) = (num::<i16>(&todos[0]), num::<u8>(&todos[1]), num::<u8>(&todos[2])) {
                            self.enviar(C::WarpChar { user_name: "YO".into(), map: m, x, y });
                        } else if let (Some(x), Some(y)) = (num::<u8>(&todos[1]), num::<u8>(&todos[2])) {
                            self.enviar(C::WarpChar { user_name: todos[0].clone(), map: mapa, x, y });
                        } else {
                            self.aviso(mal);
                        }
                    } else if n == 2 {
                        match (num::<u8>(&todos[0]), num::<u8>(&todos[1])) {
                            (Some(x), Some(y)) => self.enviar(C::WarpChar { user_name: "YO".into(), map: mapa, x, y }),
                            _ => self.aviso(mal),
                        }
                    } else {
                        self.aviso("Faltan parámetros. Utilice /telep NICKNAME MAPA X Y.");
                    }
                }
                "SILENCIAR" => requiere!("/silenciar NICKNAME", C::Silence { user_name: a }),
                "SHOW" => match a0.to_uppercase().as_str() {
                    "SOS" => self.enviar(C::SOSShowList),
                    "INT" => self.enviar(C::ShowServerForm),
                    _ => {}
                },
                "IRA" => requiere!("/ira NICKNAME", C::GoToChar { user_name: a }),
                "INVISIBLE" => self.enviar(C::Invisible),
                "PANELGM" => self.enviar(C::GMPanel),
                "TRABAJANDO" => self.enviar(C::Working),
                "OCULTANDO" => self.enviar(C::Hiding),
                "CARCEL" => {
                    let p: Vec<&str> = a.split('@').collect();
                    if !hay {
                        self.aviso("Faltan parámetros. Utilice /carcel NICKNAME@MOTIVO@TIEMPO.");
                    } else if p.len() != 3 {
                        self.aviso("Formato incorrecto. Utilice /carcel NICKNAME@MOTIVO@TIEMPO.");
                    } else if let Some(t) = num::<u8>(p[2]) {
                        self.enviar(C::Jail { user_name: p[0].into(), reason: p[1].into(), jail_time: t });
                    } else {
                        self.aviso("Tiempo incorrecto. Utilice /carcel NICKNAME@MOTIVO@TIEMPO.");
                    }
                }
                "RMATA" => self.enviar(C::KillNPC),
                "ADVERTENCIA" => match a.split_once('@') {
                    Some((u, m)) if hay => self.enviar(C::WarnUser { user_name: u.into(), reason: m.into() }),
                    _ if hay => self.aviso("Formato incorrecto. Utilice /advertencia NICKNAME@MOTIVO."),
                    _ => self.aviso("Faltan parámetros. Utilice /advertencia NICKNAME@MOTIVO."),
                },
                // P-17: `/MOD` solo abre el panel de GM (si el servidor dice que es GM).
                "MOD" if !hay => self.pedir_gm_mod(),
                // C-251: `/CARA` solo muestra las que faltan hacer; con un nombre, la ventana para ponérsela.
                "CARA" if !hay => self.comando_extra("CARA PENDIENTES"),
                "CARA" => self.abrir_cara(a.trim()),
                // C-252: la cara propia, con una foto.
                "FOTO" => self.pedir_foto(),
                "MOD" => {
                    if hay && n >= 3 {
                        let op = match todos[1].to_uppercase().as_str() {
                            "ORO" => 1,
                            "EXP" => 2,
                            "BODY" => 3,
                            "HEAD" => 4,
                            "CIU" => 5,
                            "CRI" => 6,
                            "LEVEL" => 7,
                            "CLASE" => 8,
                            "SKILLS" => 9,
                            "SKILLSLIBRES" => 10,
                            "NOB" => 11,
                            "ASE" => 12,
                            "SEX" => 13,
                            "RAZA" => 14,
                            "PART" => 15,
                            _ => 0,
                        };
                        if todos[1].eq_ignore_ascii_case("VELOCIDAD") {
                            // D-417: no es un `EditChar` del VB6; va al servidor nuevo.
                            self.comando_extra(format!("VELOCIDAD {} {}", todos[0], todos[2]));
                        } else if op > 0 {
                            let arg2 = todos.get(3).cloned().unwrap_or_default();
                            self.enviar(C::EditChar { user_name: todos[0].clone(), opcion: op, arg1: todos[2].clone(), arg2 });
                        } else {
                            self.aviso("Comando incorrecto.");
                        }
                    } else {
                        self.aviso("Faltan parámetros.");
                    }
                }
                "INFO" => requiere!("/info NICKNAME", C::RequestCharInfo { target_name: a }),
                "STAT" => requiere!("/stat NICKNAME", C::RequestCharStats { user_name: a }),
                "BAL" => requiere!("/bal NICKNAME", C::RequestCharGold { user_name: a }),
                "INV" => requiere!("/inv NICKNAME", C::RequestCharInventory { user_name: a }),
                "BOV" => requiere!("/bov NICKNAME", C::RequestCharBank { user_name: a }),
                "SKILLS" => requiere!("/skills NICKNAME", C::RequestCharSkills { user_name: a }),
                "REVIVIR" => requiere!("/revivir NICKNAME", C::ReviveChar { user_name: a }),
                "ONLINEGM" => self.enviar(C::OnlineGM),
                "ONLINEMAP" => {
                    if hay {
                        match num::<i16>(&a0) {
                            Some(m) => self.enviar(C::OnlineMap { map: m }),
                            None => self.aviso("Mapa incorrecto."),
                        }
                    } else {
                        let m = self.mundo.mapa;
                        self.enviar(C::OnlineMap { map: m });
                    }
                }
                "PERDON" => requiere!("/perdon NICKNAME", C::Forgive { user_name: a }),
                "ECHAR" => requiere!("/echar NICKNAME", C::Kick { user_name: a }),
                "EJECUTAR" => requiere!("/ejecutar NICKNAME", C::Execute { user_name: a }),
                "BAN" => match a.split_once('@') {
                    Some((u, m)) if hay => self.enviar(C::BanChar { user_name: u.into(), reason: m.into() }),
                    _ if hay => self.aviso("Formato incorrecto. Utilice /ban NICKNAME@MOTIVO."),
                    _ => self.aviso("Faltan parámetros. Utilice /ban NICKNAME@MOTIVO."),
                },
                "UNBAN" => requiere!("/unban NICKNAME", C::UnbanChar { user_name: a }),
                "SEGUIR" => self.enviar(C::NPCFollow),
                "SUM" => requiere!("/sum NICKNAME", C::SummonChar { user_name: a }),
                "CC" => self.enviar(C::SpawnListRequest),
                "RESETINV" => self.enviar(C::ResetNPCInventory),
                "LIMPIAR" => self.enviar(C::CleanWorld),
                "RMSG" => mensaje!(C::ServerMessage { message: a }),
                "NICK2IP" => requiere!("/nick2ip NICKNAME", C::NickToIP { user_name: a }),
                "IP2NICK" => {
                    if !hay {
                        self.aviso("Faltan parámetros. Utilice /ip2nick IP.");
                    } else if let Some(ip) = ipv4(&a) {
                        self.enviar(C::IPToNick { ip: ip[0], ip2: ip[1], ip3: ip[2], ip4: ip[3] });
                    } else {
                        self.aviso("IP incorrecta. Utilice /ip2nick IP.");
                    }
                }
                "ONCLAN" => {
                    if hay {
                        self.enviar(C::GuildOnlineMembers { guild_name: a });
                    } else {
                        self.aviso("Utilice /onclan nombre del clan.");
                    }
                }
                "CT" => {
                    if hay && n == 3 {
                        match (num::<i16>(&todos[0]), num::<u8>(&todos[1]), num::<u8>(&todos[2])) {
                            (Some(m), Some(x), Some(y)) => self.enviar(C::TeleportCreate { mapa: m, x, y }),
                            _ => self.aviso("Valor incorrecto. Utilice /ct MAPA X Y."),
                        }
                    } else {
                        self.aviso("Faltan parámetros. Utilice /ct MAPA X Y.");
                    }
                }
                "DT" => self.enviar(C::TeleportDestroy),
                "LLUVIA" => self.enviar(C::RainToggle { trueno: 0 }),
                "LLUVIA2" => self.enviar(C::RainToggle { trueno: 2 }),
                "TRUENO" => self.enviar(C::RainToggle { trueno: 1 }),
                "SETDESC" => self.enviar(C::SetCharDescription { desc: a }),
                "FORCEMIDIMAP" => {
                    let uso = "Utilice /forcemidimap MIDI MAPA, siendo el mapa opcional.";
                    if !hay {
                        self.aviso(uso);
                    } else if n == 1 {
                        match num::<u8>(&a0) {
                            Some(m) => self.enviar(C::ForceMIDIToMap { midi_id: m, mapa: 0 }),
                            None => self.aviso("Midi incorrecto. Utilice /forcemidimap MIDI MAPA, siendo el mapa opcional."),
                        }
                    } else {
                        match (num::<u8>(&a0), num::<i16>(&todos[1])) {
                            (Some(m), Some(mapa)) => self.enviar(C::ForceMIDIToMap { midi_id: m, mapa }),
                            _ => self.aviso("Valor incorrecto. Utilice /forcemidimap MIDI MAPA, siendo el mapa opcional."),
                        }
                    }
                }
                "FORCEWAVMAP" => {
                    let uso = "Utilice /forcewavmap WAV MAP X Y, siendo los últimos 3 opcionales.";
                    if hay && n == 1 {
                        match num::<u8>(&a0) {
                            Some(w) => self.enviar(C::ForceWAVEToMap { wave_id: w, mapa: 0, x: 0, y: 0 }),
                            None => self.aviso(uso),
                        }
                    } else if n == 4 {
                        match (num::<u8>(&a0), num::<i16>(&todos[1]), num::<u8>(&todos[2]), num::<u8>(&todos[3])) {
                            (Some(w), Some(m), Some(x), Some(y)) => {
                                self.enviar(C::ForceWAVEToMap { wave_id: w, mapa: m, x, y })
                            }
                            _ => self.aviso(uso),
                        }
                    } else {
                        self.aviso(uso);
                    }
                }
                "REALMSG" => mensaje!(C::RoyalArmyMessage { message: a }),
                "CAOSMSG" => mensaje!(C::ChaosLegionMessage { message: a }),
                "CIUMSG" => mensaje!(C::CitizenMessage { message: a }),
                "CRIMSG" => mensaje!(C::CriminalMessage { message: a }),
                "TALKAS" => mensaje!(C::TalkAsNPC { message: a }),
                "MASSDEST" => self.enviar(C::DestroyAllItemsInArea),
                "ACEPTCONSE" => requiere!("/aceptconse NICKNAME", C::AcceptRoyalCouncilMember { user_name: a }),
                "ACEPTCONSECAOS" => {
                    requiere!("/aceptconsecaos NICKNAME", C::AcceptChaosCouncilMember { user_name: a })
                }
                "PISO" => self.enviar(C::ItemsInTheFloor),
                "ESTUPIDO" => requiere!("/estupido NICKNAME", C::MakeDumb { user_name: a }),
                "NOESTUPIDO" => requiere!("/noestupido NICKNAME", C::MakeDumbNoMore { user_name: a }),
                "DUMPSECURITY" => self.enviar(C::DumpIPTables),
                "KICKCONSE" => requiere!("/kickconse NICKNAME", C::CouncilKick { user_name: a }),
                "TRIGGER" => {
                    if hay {
                        match num::<u8>(&a).filter(|t| *t <= 6) {
                            Some(t) => self.enviar(C::SetTrigger { t_trigger: t }),
                            None => self.aviso("Numero incorrecto. Utilice /trigger NUMERO."),
                        }
                    } else {
                        self.enviar(C::AskTrigger);
                    }
                }
                "BANIPLIST" => self.enviar(C::BannedIPList),
                "BANIPRELOAD" => self.enviar(C::BannedIPReload),
                "MIEMBROSCLAN" => requiere!("/miembrosclan GUILDNAME", C::GuildMemberList { guild: a }),
                "BANCLAN" => requiere!("/banclan GUILDNAME", C::GuildBan { guild_name: a }),
                "BANIP" => {
                    if n >= 2 {
                        let motivo = a[a0.len() + 1..].to_string();
                        match ipv4(&a0) {
                            Some(ip) => self.enviar(C::BanIP { by_ip: true, ip, user_name: String::new(), reason: motivo }),
                            None => self.enviar(C::BanIP { by_ip: false, ip: [0; 4], user_name: a0.clone(), reason: motivo }),
                        }
                    } else {
                        self.aviso("Faltan parámetros. Utilice /banip IP motivo o /banip nick motivo (si el nick lleva espacios, con + en su lugar).");
                    }
                }
                "UNBANIP" => {
                    if !hay {
                        self.aviso("Faltan parámetros. Utilice /unbanip IP.");
                    } else if let Some(ip) = ipv4(&a) {
                        self.enviar(C::UnbanIP { banned_ip: ip[0], banned_ip2: ip[1], banned_ip3: ip[2], banned_ip4: ip[3] });
                    } else {
                        self.aviso("IP incorrecta. Utilice /unbanip IP.");
                    }
                }
                "CI" => {
                    if hay {
                        // Como `ProtocolCmdParse`: `/CI objeto [cantidad]`, 1 si no se dice.
                        let cant = if n > 1 { todos.get(1).and_then(|c| num::<i16>(c)) } else { Some(1) };
                        match (num::<i16>(&a0), cant) {
                            (Some(o), Some(c)) => self.enviar_crear_item(o, c),
                            _ => self.aviso("Objeto incorrecto. Utilice /ci OBJETO."),
                        }
                    }
                }
                "DEST" => self.enviar(C::DestroyItems),
                "NOCAOS" => requiere!("/nocaos NICKNAME", C::ChaosLegionKick { user_name: a }),
                "NOREAL" => requiere!("/noreal NICKNAME", C::RoyalArmyKick { user_name: a }),
                "FORCEMIDI" => {
                    if !hay {
                        self.aviso("Faltan parámetros. Utilice /forcemidi MIDI.");
                    } else if let Some(m) = num::<u8>(&a0) {
                        self.enviar(C::ForceMIDIAll { midi_id: m });
                    } else {
                        self.aviso("Midi incorrecto. Utilice /forcemidi MIDI.");
                    }
                }
                "FORCEWAV" => {
                    if !hay {
                        self.aviso("Faltan parámetros. Utilice /forcewav WAV.");
                    } else if let Some(m) = num::<u8>(&a0) {
                        self.enviar(C::ForceWAVEAll { wave_id: m });
                    } else {
                        self.aviso("Wav incorrecto. Utilice /forcewav WAV.");
                    }
                }
                "BORRARPENA" => {
                    let p: Vec<&str> = a.splitn(3, '@').collect();
                    if !hay {
                        self.aviso("Faltan parámetros. Utilice /borrarpena NICK@PENA@NuevaPena.");
                    } else if p.len() == 3 {
                        match num::<u8>(p[1]) {
                            Some(pena) => self.enviar(C::RemovePunishment {
                                user_name: p[0].into(),
                                punishment: pena,
                                new_text: p[2].into(),
                            }),
                            None => self.aviso("Formato incorrecto. Utilice /borrarpena NICK@PENA@NuevaPena."),
                        }
                    } else {
                        self.aviso("Formato incorrecto. Utilice /borrarpena NICK@PENA@NuevaPena.");
                    }
                }
                "BLOQ" => self.enviar(C::TileBlockedToggle),
                "MATA" => self.enviar(C::KillNPCNoRespawn),
                "MASSKILL" => self.enviar(C::KillAllNearbyNPCs),
                "LASTIP" => requiere!("/lastip NICKNAME", C::LastIP { user_name: a }),
                "MOTDCAMBIA" => self.enviar(C::ChangeMOTD),
                "SMSG" => mensaje!(C::SystemMessage { message: a }),
                "ACC" => {
                    if !hay {
                        self.aviso("Faltan parámetros. Utilice /acc NPC.");
                    } else if let Some(v) = num::<i16>(&a0) {
                        self.enviar(C::CreateNPC { npc_index: v });
                    } else {
                        self.aviso("Npc incorrecto. Utilice /acc NPC.");
                    }
                }
                "RACC" => {
                    if !hay {
                        self.aviso("Faltan parámetros. Utilice /racc NPC.");
                    } else if let Some(v) = num::<i16>(&a0) {
                        self.enviar(C::CreateNPCWithRespawn { npc_index: v });
                    } else {
                        self.aviso("Npc incorrecto. Utilice /racc NPC.");
                    }
                }
                "NAVE" => self.enviar(C::NavigateToggle),
                "HABILITAR" => self.enviar(C::ServerOpenToUsersToggle),
                "APAGAR" => self.enviar(C::TurnOffServer),
                "CONDEN" => requiere!("/conden NICKNAME", C::TurnCriminal { user_name: a }),
                "RAJAR" => requiere!("/rajar NICKNAME", C::ResetFactions { user_name: a }),
                "RAJARCLAN" => requiere!("/rajarclan NICKNAME", C::RemoveCharFromGuild { user_name: a }),
                "LASTEMAIL" => requiere!("/lastemail NICKNAME", C::RequestCharMail { user_name: a }),
                "APASS" => match a.split_once('@') {
                    Some((x, y)) if hay => self.enviar(C::AlterPassword { user_name: x.into(), copy_from: y.into() }),
                    _ if hay => self.aviso("Formato incorrecto. Utilice /apass PJSINPASS@PJCONPASS."),
                    _ => self.aviso("Faltan parámetros. Utilice /apass PJSINPASS@PJCONPASS."),
                },
                "AEMAIL" => match a.split_once('-') {
                    Some((x, y)) if hay && !x.is_empty() => {
                        self.enviar(C::AlterMail { user_name: x.into(), new_mail: y.into() })
                    }
                    _ if hay => self.aviso("Formato incorrecto. Utilice /aemail NICKNAME-NUEVOMAIL."),
                    _ => self.aviso("Faltan parámetros. Utilice /aemail NICKNAME-NUEVOMAIL."),
                },
                "ANAME" => match a.split_once('@') {
                    Some((x, y)) if hay => self.enviar(C::AlterName { user_name: x.into(), new_name: y.into() }),
                    _ if hay => self.aviso("Formato incorrecto. Utilice /aname ORIGEN@DESTINO."),
                    _ => self.aviso("Faltan parámetros. Utilice /aname ORIGEN@DESTINO."),
                },
                "SLOT" => match a.split_once('@') {
                    Some((x, y)) if hay => match num::<u8>(y) {
                        Some(s) => self.enviar(C::CheckSlot { user_name: x.into(), slot: s }),
                        None => self.aviso("Formato incorrecto. Utilice /slot NICK@SLOT."),
                    },
                    _ if hay => self.aviso("Formato incorrecto. Utilice /slot NICK@SLOT."),
                    _ => self.aviso("Faltan parámetros. Utilice /slot NICK@SLOT."),
                },
                "CENTINELAACTIVADO" => self.enviar(C::ToggleCentinelActivated),
                "DOBACKUP" => self.enviar(C::DoBackUp),
                "SHOWCMSG" => requiere!("/showcmsg GUILDNAME", C::ShowGuildMessages { guild: a }),
                "BUSCAR" => {
                    if hay && !a0.is_empty() {
                        self.enviar(C::SearchObj { user_obj: a0.clone() });
                    }
                }
                "GUARDAMAPA" => self.enviar(C::SaveMap),
                "MODMAPINFO" => {
                    if n > 1 {
                        let v = todos[1].clone();
                        match a0.to_uppercase().as_str() {
                            "PK" => self.enviar(C::ChangeMapInfoPK { is_map_pk: v == "1" }),
                            "BACKUP" => self.enviar(C::ChangeMapInfoBackup { do_the_back_up: v == "1" }),
                            "RESTRINGIR" => self.enviar(C::ChangeMapInfoRestricted { t_str: v }),
                            "MAGIASINEFECTO" => self.enviar(C::ChangeMapInfoNoMagic { nomagic: v == "1" }),
                            "INVISINEFECTO" => self.enviar(C::ChangeMapInfoNoInvi { noinvi: v == "1" }),
                            "RESUSINEFECTO" => self.enviar(C::ChangeMapInfoNoResu { noresu: v == "1" }),
                            "TERRENO" => self.enviar(C::ChangeMapInfoLand { t_str: v }),
                            "ZONA" => self.enviar(C::ChangeMapInfoZone { t_str: v }),
                            _ => {}
                        }
                    } else {
                        self.aviso("Faltan parametros. Opciones: PK, BACKUP, RESTRINGIR, MAGIASINEFECTO, INVISINEFECTO, RESUSINEFECTO, TERRENO, ZONA");
                    }
                }
                "GRABAR" => self.enviar(C::SaveChars),
                "BORRAR" => {
                    if a0.eq_ignore_ascii_case("SOS") {
                        self.enviar(C::CleanSOS);
                    }
                }
                "NOCHE" => self.enviar(C::Night),
                "ECHARTODOSPJS" => self.enviar(C::KickAllChars),
                "RELOADNPCS" => self.enviar(C::ReloadNPCs),
                "RELOADSINI" => self.enviar(C::ReloadServerIni),
                "RELOADHECHIZOS" => self.enviar(C::ReloadSpells),
                "RELOADOBJ" => self.enviar(C::ReloadObjects),
                "REINICIAR" => self.enviar(C::Restart),
                "AUTOUPDATE" => self.enviar(C::ResetAutoUpdate),
                "CHATCOLOR" => {
                    if hay && n >= 3 {
                        match (num::<u8>(&todos[0]), num::<u8>(&todos[1]), num::<u8>(&todos[2])) {
                            (Some(r), Some(g), Some(b)) => self.enviar(C::ChatColor { r, g, b }),
                            _ => self.aviso("Valor incorrecto. Utilice /chatcolor R G B."),
                        }
                    } else if !hay {
                        self.enviar(C::ChatColor { r: 0, g: 255, b: 0 });
                    } else {
                        self.aviso("Faltan parámetros. Utilice /chatcolor R G B.");
                    }
                }
                "IGNORADO" => self.enviar(C::Ignored),
                "PING" => self.ping(true),
                "VOZ" => {
                    self.v.voz = Some(Default::default());
                    self.ui.enter = false;
                }
                "DUELO" => self.enviar(C::Duelo),
                "DEATH" => self.enviar(C::Death),
                "SALIRDUELO" => self.enviar(C::SinDuelo),
                "SALIRDEATH" => self.enviar(C::SinDeath),
                // Del cliente nuevo.
                "FPS" => self.mostrar_fps = !self.mostrar_fps,
                "MENSAJES" => {
                    self.v.mensajes_rapidos = Some(self.mensajes_rapidos());
                    self.ui.foco = Some(crate::ui::id("mensaje.0"));
                }
                // D-465: con texto, el canal del Consejo del ejército (rango 10); solo, un consejo.
                "CONSEJO" if hay => self.comando_extra(format!("CONSEJO {a}")),
                "CONSEJO" => {
                    let i = self.v.consejo.map(|i| i + 1).unwrap_or_else(|| macroquad::rand::gen_range(0, self.consejos().len()));
                    self.v.consejo = Some(i % self.consejos().len());
                    // Escrito, el mismo Enter lo cerraba antes de verse.
                    self.ui.enter = false;
                }
                // D-175..D-179: comandos del servidor nuevo, en un paquete extra.
                "GLOBAL" | "FMSG" if !hay => self.aviso("Escriba un mensaje."),
                "TRANSFERIR" => match a.trim().rsplit_once(' ') {
                    Some((nick, c)) if !nick.trim().is_empty() => match num::<i64>(c) {
                        Some(v) if v > 0 => {
                            let nick = nick.trim().to_string();
                            self.v.confirmar = Some((texto_transferir(&nick, v), AlConfirmar::Extra(format!("TRANSFERIR {nick} {v}"))));
                        }
                        _ => self.aviso("Cantidad incorrecta. Utilice /transferir NICKNAME CANTIDAD."),
                    },
                    _ => self.aviso("Faltan parámetros. Utilice /transferir NICKNAME CANTIDAD (frente a un banquero)."),
                },
                "RETAR" if !hay => self.aviso("Faltan parámetros. Utilice /retar NICKNAME [ORO]."),
                "SUBASTAR" => {
                    let precio = todos.first().and_then(|x| num::<i64>(x));
                    let item = self.inv_sel.and_then(|i| self.inv.get(i).map(|it| (i, it.clone()))).filter(|(_, it)| !it.vacio());
                    match (precio, item) {
                        (None, _) => self.aviso("Faltan parámetros. Elegí un objeto del inventario y escribí /subastar PRECIO [CANTIDAD]."),
                        (_, None) => self.aviso("Primero elegí en el inventario el objeto que querés subastar."),
                        (Some(p), Some((i, it))) => {
                            let cant = todos.get(1).and_then(|x| num::<i64>(x)).unwrap_or(it.cantidad as i64);
                            self.comando_extra(format!("SUBASTAR {} {cant} {p}", i + 1));
                        }
                    }
                }
                // D-205: /AMIGOS abre la ventana (y el servidor contesta también por consola).
                "AMIGOS" => self.abrir_amigos(),
                // D-350: /FAMILIAR abre el panel; con argumentos va al servidor.
                "FAMILIAR" if !hay => self.abrir_familiar(),
                "FAMILIAR" => self.comando_extra(format!("FAMILIAR {}", a.trim())),
                // C-199: la guía de la clase (sólo del cliente).
                "GUIA" | "GUÍA" => self.abrir_guia(),
                // D-460: sacar del libro el hechizo elegido.
                "OLVIDAR" => self.olvidar_hechizo_elegido(),
                // D-417: velocidad de caminata del staff (el servidor contesta si no es GM).
                "VELOCIDAD" => self.comando_extra(format!("VELOCIDAD {}", a.trim()).trim().to_string()),
                "ADDAMIGO" | "DELAMIGO" | "CASAR" | "ACEPTO" if !hay => self.aviso(format!("Faltan parámetros. Utilice /{} NICKNAME.", cmd.trim_start_matches('/'))),
                "AMSG" if !hay => self.aviso("Escriba un mensaje."),
                "DIVORCIO" => {
                    self.v.confirmar = Some(("¿Seguro que querés divorciarte? No se puede deshacer.".into(), AlConfirmar::Extra("DIVORCIO".into())));
                }
                c if crate::quests::COMANDOS.contains(&c) => self.comando_extra(format!("{c} {a}").trim().to_string()),
                // C-224: sin nada abre la ventana; con algo ("/RANKING kd mago"), esa tabla.
                "RANKING" if self.battle.activo && !hay => self.abrir_ranking(),
                "RANKING" if self.battle.activo => {
                    self.v.ranking = None;
                    self.comando_extra(format!("RANKING {a}"));
                }
                // C-228: sin nada abre la ventana de colas.
                "COLA" if self.battle.activo && !hay => self.abrir_cola(),
                "TITULOS" if self.battle.activo && !hay => self.abrir_titulos(),
                "ATRIBUTOS" if self.battle.activo && !hay => self.abrir_atributos(),
                // C-223: los del battle, sólo conectado al battle.
                c if self.battle.activo && crate::battle::COMANDOS.contains(&c) => {
                    self.comando_extra(format!("{c} {a}").trim().to_string())
                }
                c if COMANDOS_EXTRA.contains(&c) => self.comando_extra(format!("{c} {a}").trim().to_string()),
                "BORRARPJ" => self.aviso("Los personajes se borran desde la pantalla de la cuenta: salí con /SALIR, elegí el personaje y tocá \"Borrar\"."),
                "RECUPERAR" => self.aviso("La contraseña se recupera desde la pantalla de entrada, con \"¿Olvidaste tu contraseña?\" y tu respuesta secreta."),
                _ => self.aviso("Comando desconocido. Escribí /AYUDA para ver la ayuda del servidor."),
            }
            return;
        }

        if let Some(nick) = cmd.strip_prefix('\\') {
            if muerto {
                self.aviso_muerto();
                return;
            }
            let nombre = nick.replace('+', " ");
            if nombre.is_empty() || nick.is_empty() {
                return;
            }
            if let Some(ci) = self.a_la_vista(&nombre) {
                self.enviar(C::Whisper {
                    target_char_index: ci,
                    chat: args,
                });
            } else {
                self.aviso("No ves a nadie con ese nombre: el susurro sólo le llega a quien tenés cerca. Si el nombre lleva espacios, poné + en su lugar. A todos tus amigos les escribís con /AMSG.");
            }
            return;
        }
        if let Some(t) = raw.strip_prefix('-') {
            if muerto {
                self.aviso_muerto();
            } else {
                self.enviar(C::Talk {
                    chat: t.to_string(),
                    talk_mode: 2,
                });
            }
            return;
        }
        if let Some(t) = raw.strip_prefix(';') {
            self.enviar(C::Talk {
                chat: t.to_string(),
                talk_mode: 3,
            });
            return;
        }
        // C-239: sin prefijo va al canal elegido en el selector.
        use crate::mensajes::Destino;
        let chat = raw.to_string();
        match self.canal_elegido() {
            Destino::Normal => self.enviar(C::Talk { chat, talk_mode: 1 }),
            Destino::Gritar if muerto => self.aviso_muerto(),
            Destino::Gritar => self.enviar(C::Talk { chat, talk_mode: 2 }),
            Destino::Global => self.comando_extra(format!("GLOBAL {raw}")),
            Destino::Gm => self.comando_extra(format!("AVISO {raw}")),
            Destino::Faccion => self.comando_extra(format!("FMSG {raw}")),
            Destino::Clan => self.enviar(C::GuildMessage { chat }),
            Destino::Grupo => self.enviar(C::PartyMessage { chat }),
        }
    }

    pub fn ping(&mut self, manual: bool) {
        if self.ping_enviado.is_some() && !manual {
            return;
        }
        self.ping_enviado = Some(macroquad::prelude::get_time());
        self.ping_manual = manual;
        self.enviar(C::Ping);
    }

    pub fn meditar(&mut self) {
        if self.user.min_man == self.user.max_man && !self.user.meditando {
            return;
        }
        if self.user.muerto() {
            self.aviso_muerto();
            return;
        }
        self.enviar(C::Meditate);
    }
}

impl App {
    /// Sólo para probar el aspecto de las ventanas sin armar la situación en el juego (con la
    /// variable de entorno `COVERAO_PRUEBAS`): `/PROBARVENTANA HERRERO|CARPINTERO|COMERCIO|
    /// LIDER|FUNDAR|ENTRENADOR|PAZ|INFO|PETICION|BOVEDA|ESTADISTICAS|PARTY|...` (la lista completa
    /// la da el comando sin argumento). Los botones mandan los paquetes de verdad.
    pub(crate) fn probar_ventana(&mut self, que: &str) {
        use ao_protocol::server::{CarpItem, SmithItem};
        let smith = |n: &str, h, p, o, i| SmithItem {
            name: n.into(),
            ling_h: h,
            ling_p: p,
            ling_o: o,
            index: i,
        };
        match que {
            "HERRERO" => {
                self.v.armas_herrero = vec![smith("Daga", 5, 0, 0, 15), smith("Espada Larga", 20, 0, 0, 2), smith("Hacha de Bárbaro", 40, 5, 0, 124)];
                self.v.armaduras_herrero = vec![smith("Casco de Hierro", 15, 0, 0, 131), smith("Escudo de Tortuga", 20, 0, 0, 128)];
                self.v.herrero = Some(Default::default());
            }
            "CARPINTERO" => {
                self.v.objetos_carp = vec![CarpItem { name: "Flecha".into(), madera: 1, index: 553 }, CarpItem { name: "Arco Simple".into(), madera: 40, index: 478 }, CarpItem { name: "Barca".into(), madera: 1000, index: 474 }];
                self.v.carpintero = Some(Default::default());
            }
            "COMERCIO" => {
                let mut c = VComercioUsu { cantidad: "1".into(), ..Default::default() };
                c.oferta_otro = self.inv.iter().find(|i| !i.vacio()).cloned();
                self.v.comercio_usu = Some(c);
            }
            "LIDER" => {
                self.v.lider = Some(VLider { clanes: vec!["Legion".into(), "Los Nix".into()], miembros: vec!["Rustico".into()], solicitudes: vec!["Pepe".into()], noticias: "Bienvenidos".into(), ..Default::default() });
            }
            "FUNDAR" => self.v.fundar = Some(Default::default()),
            "ENTRENADOR" => {
                self.v.lista = Some(VLista { titulo: String::new(), items: vec!["Lobo".into(), "Gallo Salvaje".into()], sel: None, scroll: 0, tipo: TipoLista::Entrenador });
            }
            "PAZ" => {
                self.v.lista = Some(VLista { titulo: "Ofertas de paz".into(), items: vec!["Legion".into()], sel: None, scroll: 0, tipo: TipoLista::Propuestas { alianza: false } });
            }
            "INFO" => self.v.info = Some(("Detalles del Clan".into(), vec!["Nombre: Legion".into(), "Fundador: Rustico".into(), String::new(), "Codex:".into(), "Respetar a los compañeros.".into()])),
            "PETICION" => self.v.peticion = Some("Quiero entrar al clan porque me gusta pescar.".into()),
            "BOVEDA" => self.v.banco = Some(VBanco { cantidad: "1".into(), ..Default::default() }),
            "ESTADISTICAS" => self.v.estadisticas = true,
            "PARTY" => self.v.party = true,
            "FORO" => {
                self.v.foro = vec![
                    ("Vendo armadura de placas".into(), "Vendo armadura de placas completas +1.\r\nPrecio a convenir, estoy siempre en Nix.".into()),
                    ("Busco clan".into(), "Soy mago nivel 30, busco clan activo.".into()),
                    ("Bienvenidos".into(), "Este es el foro de la ciudad.".into()),
                ];
                self.abrir_foro();
            }
            "CORREO" => {
                let carta = |e: &str, t: &str, leida, obj_index, cantidad, grh, n: &str, oro| ao_protocol::Carta {
                    emisor: e.into(),
                    fecha: "12/12/2026 18:30:00".into(),
                    texto: t.into(),
                    leida,
                    obj_index,
                    cantidad,
                    grh,
                    obj_nombre: n.into(),
                    oro,
                };
                self.v.correo = Some(VCorreo {
                    cartas: vec![
                        carta("Rustico", "Te mando las pociones que me pediste. Suerte en el dungeon.", false, 38, 20, 538, "Poción Roja", 0),
                        carta("Banco", "Pepe te transfirió 5000 monedas de oro a tu cuenta del banco.", true, 0, 0, 0, "", 0),
                        carta("Subastador", "¡Ganaste la subasta de 1 Espada Larga por 12000 monedas de oro!", false, 2, 1, 528, "Espada Larga", 0),
                    ],
                    sel: Some(0),
                    con_servidor: true,
                    ..Default::default()
                });
            }
            "GMMOD" => crate::gm_mod::demo(self, "0"),
            "PANELGM" => {
                self.abrir_panel_gm();
                if let Some(p) = self.v.panel_gm.as_mut() {
                    p.usuarios = vec!["Rustico".into(), "Pepe".into(), "Morgolock".into()];
                }
            }
            "MOTD" => self.v.motd = Some(VMotd { texto: format!("Bienvenidos a {NOMBRE_JUEGO}~255~255~255~1~0\nRespetá las reglas~244~244~0~0~0"), ..Default::default() }),
            "PREGUNTA" => {
                self.v.pregunta = Some(VPregunta { titulo: "/CARCEL a Pepe".into(), pasos: vec!["Escriba el motivo de la pena.".into()], plantilla: "/REM {0}".into(), ..Default::default() })
            }
            "CONFIRMAR" => self.v.confirmar = Some((TEXTO_RETIRAR.into(), AlConfirmar::Comando("/FPS".into()))),
            "COMERCIONPC" => {
                self.v.npc_inv = self.inv.iter().filter(|i| !i.vacio()).take(12).cloned().collect();
                self.v.comercio = Some(VComercio { cantidad: "1".into(), ..Default::default() });
            }
            "CANTIDAD" => self.v.cantidad = Some((Cantidad::TirarOro, "1".into())),
            "OPCIONES" => self.abrir_opciones(),
            "SALIR" => self.v.confirmar_salir = true,
            "AMIGOS" => self.abrir_amigos(),
            "FAMILIAR" => self.abrir_familiar(),
            "GUIA" => self.abrir_guia(),
            "RANKING" => crate::ranking::demo(self, "0"),
            "COLA" => crate::partidas::demo_cola(self, "0"),
            "TITULOS" => crate::titulos::demo(self),
            "MAPA" => self.v.mapa = true,
            "MAPALOCAL" => self.v.mapa_local = true,
            "MACRO" => self.abrir_macro(0),
            "MENSAJES" => self.v.mensajes_rapidos = Some(self.mensajes_rapidos()),
            "CONSEJO" => self.v.consejo = Some(1),
            "SOLICITUD" => self.v.solicitud_clan = Some(("Legion".into(), "Quiero entrar al clan.".into())),
            "MENSAJE" => self.mensaje("No tenés suficiente maná para lanzar el hechizo."),
            "CARTEL" => self.v.cartel = Some(("Sastrería de Illiandor. Acá se venden vestimentas, confeccionadas por los mejores sastres de la región, para todas las clases y razas. Entrá con respeto y con el oro en la mano.".into(), 501)),
            "MENUCANAL" => self.v.menu_destino = true,
            "CODIGO" => self.probar_codigo("2"),
            "TUTORIAL" => crate::tutorial::demo(self, ""),
            "CODIGO3" => self.probar_codigo("3"),
            "CODIGO4" => self.probar_codigo("4"),
            "CODIGO5" => self.probar_codigo("5"),
            "CODIGO6" => self.probar_codigo("6"),
            "QUESTS" => {
                use ao_protocol::extra::{InfoQuest, ObjetivoQuest};
                let obj = |t: &str, h, n| ObjetivoQuest { texto: t.into(), hecho: h, total: n };
                let q = |n, nom: &str, e, o| InfoQuest { numero: n, nombre: nom.into(), desc: "Los lobos atacan a los granjeros del camino al norte de la ciudad. Ayudalos.".into(), estado: e, objetivos: o, premio: "800 monedas de oro, 1500 de experiencia, Poción Roja x10".into(), requisitos: "Nivel 3 a 20".into(), entregar_a: "Markman".into(), se_entrega_aca: true };
                let qs = vec![q(1, "Cazar lobos", 1, vec![obj("Matar lobos", 4, 10)]), q(2, "Pieles para el sastre", 0, vec![obj("Juntar pieles de lobo", 0, 5)]), q(3, "El bandido del puente", 2, vec![])];
                self.recibir_quests("Markman".into(), true, qs);
            }
            "OFICIO" => {
                use ao_protocol::extra::{oficio, MaterialReceta, Receta};
                let m = |o, n: &str, c| MaterialReceta { obj: o, nombre: n.into(), cantidad: c };
                let rec = vec![
                    Receta { index: 38, nombre: "Poción Roja".into(), materiales: vec![m(0, "Raíz", 2), m(0, "Frasco", 1)] },
                    Receta { index: 37, nombre: "Poción Azul".into(), materiales: vec![m(0, "Flor", 3), m(0, "Frasco", 1)] },
                ];
                self.abrir_oficio(oficio::ALQUIMIA, rec);
            }
            "NOCHE" => self.mundo.noche = !self.mundo.noche,
            "MONTAR" => self.user.montando = !self.user.montando,
            _ => self.aviso("HERRERO, CARPINTERO, COMERCIO, COMERCIONPC, LIDER, FUNDAR, ENTRENADOR, PAZ, INFO, PETICION, BOVEDA, ESTADISTICAS, PARTY, FORO, CORREO, PANELGM, MOTD, PREGUNTA, CONFIRMAR, CANTIDAD, OPCIONES, SALIR, AMIGOS, FAMILIAR, RANKING, COLA, TITULOS, MAPA, MAPALOCAL, MACRO, MENSAJES, CONSEJO, SOLICITUD, MENSAJE, CARTEL, MENUCANAL, QUESTS, OFICIO, NOCHE o MONTAR."),
        }
    }
}

/// El personaje de `l` con ese nombre (en mayúsculas), con clan o sin él.
fn con_ese_nombre<'a>(mut l: impl Iterator<Item = (i16, &'a str)>, nombre: &str) -> Option<i16> {
    let con_clan = format!("{nombre} <");
    l.find(|(_, n)| {
        let n = n.to_uppercase();
        n == nombre || n.starts_with(&con_clan)
    })
    .map(|(ci, _)| ci)
}

impl App {
    /// El personaje a la vista con ese nombre (en mayúsculas).
    pub(crate) fn a_la_vista(&self, nombre: &str) -> Option<i16> {
        con_ese_nombre(self.mundo.personajes.iter().map(|(&ci, p)| (ci, p.nombre.as_str())), nombre)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn susurro_a_la_vista() {
        let l = [(3i16, "Pepe"), (5, "Ana María <Los Rojos>")];
        let quien = |n: &str| super::con_ese_nombre(l.iter().copied(), n);
        assert_eq!(quien("PEPE"), Some(3));
        assert_eq!(quien("ANA MARÍA"), Some(5));
        assert_eq!(quien("ANA"), None);
        assert_eq!(quien("JUAN"), None);
    }

    use super::*;

    #[test]
    fn numeros() {
        assert_eq!(num::<u8>("12"), Some(12));
        assert_eq!(num::<u8>("300"), None);
        assert_eq!(num::<i16>("-5"), Some(-5));
        assert_eq!(num::<i32>("x"), None);
        assert_eq!(ipv4("1.2.3.4"), Some([1, 2, 3, 4]));
        assert_eq!(ipv4("1.2.3"), None);
    }
}
