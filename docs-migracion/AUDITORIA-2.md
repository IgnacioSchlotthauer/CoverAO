# Auditoría 2 — Comercio, banco, trabajo, clanes, facciones, party, comandos y cobertura de paquetes

Comparación rama por rama del VB6 (`Servidor/Codigo/`) contra el port Rust
(`server-rs/crates/ao-game/src/`, `ao-protocol`). Antes de marcar algo como
diferencia se revisaron las decisiones y peculiaridades ya documentadas en
`MIGRATION_LOG.md` (D-xxx / R-xxx); lo que ya está registrado ahí como réplica
intencional **no** se cuenta como diferencia.

Criterio general: el VB6 evalúa `And`/`Or` sin cortocircuito. Donde Rust usaba
`&&`/`||` con un lado derecho que puede fallar (`?`, error 9 del VB6) el
comportamiento divergía en el caso límite; esos puntos se corrigieron para
evaluar ambos lados (D-005: error en handler ⇒ `CloseSocket`).

## Diferencias encontradas y corregidas

| ID | Módulo | VB6 | Rust | Diferencia | Corregida | Test |
|---|---|---|---|---|---|---|
| A2-01 | Comercio entre usuarios | `Protocol.bas:1917-1935` `HandleUserCommerceEnd`: `If DestUsu > 0 And UserList(DestUsu).ComUsu.DestUsu = UserIndex` | `comercio.rs` `handle_user_commerce_end` | Con `ComUsu.DestUsu = 0` (cerrar un comercio que nunca se abrió) el VB6 evalúa `UserList(0)` ⇒ error 9 ⇒ cierre de conexión. Rust cortocircuitaba y respondía normalmente. Ahora se evalúa `self.user(dest)?` antes de `dest > 0`. | Sí | `auditoria_paquetes.rs::cada_paquete_tiene_handler_y_no_corta` (ID 16 ⇒ cierre) |
| A2-02 | Trabajo (fundición) | `Trabajo.bas:503` `If ... Amount < necesarios Or ObjData(obji).OBJType <> eOBJType.otMinerales` | `oficios.rs` `do_lingotes` | El `Or` evalúa ambos lados; Rust cortocircuitaba y no consultaba `ObjData(obji)` si faltaba cantidad. Ahora se evalúa siempre (`self.obj(obji)?`). Inalcanzable en la práctica (la rama `FUNDIR_METAL` ya valida el slot), corregido por fidelidad. | Sí | — (rama inalcanzable con paquetes válidos) |
| A2-03 | Party | `clsParty.cls:168` `NuevoMiembro` y `:195` `SaleMiembro`: `While i <= PARTY_MAXMEMBERS And p_members(i).UserIndex ...` | `party.rs` `party_nuevo_miembro`, `party_sale_miembro` | R-062 documenta que con la party llena el `While` lee `p_members(PARTY_MAXMEMBERS + 1)` ⇒ error 9, pero el código Rust cortocircuitaba. Ahora el bucle evalúa ambas condiciones. Inalcanzable normalmente (los llamadores validan cupo). | Sí | — |
| A2-04 | Protocolo / IdleCount | `Protocol.bas:43,500-504` `LAST_CLIENT_PACKET_ID = 244`, `packetID <= LAST_CLIENT_PACKET_ID ⇒ IdleCount = 0` | `protocol.rs` `handle_incoming_data` | Con `cliente_sin_hogar` (D-064) el byte crudo del exe está desplazado en uno para IDs ≥ 74: el 244 crudo del exe es `Death` (245 del servidor) y no debe reiniciar `IdleCount`, pero el chequeo comparaba el byte crudo. Ahora se compara el ID ya traducido con `id_cliente_sin_hogar`. | Sí | `auditoria_paquetes.rs::idle_count_con_numeracion_del_exe` (crudo 243 reinicia, 244/245 no) |

## Revisión por módulo

| # | Módulo VB6 | Rust | Funciones revisadas | Diferencias | Corregidas |
|---|---|---|---|---|---|
| 23 | `Comercio.bas` | `comercio.rs` | `IniciarComercioNPC`, `Comercio` (compra/venta, precio con `Descuento`, `SalePrice`, límites de cantidad, oro máximo), `UpdateNpcInv`, `SalePrice`, `EnviarNpcInv`, `HandleCommerceStart/Buy/Sell/End` (`Protocol.bas:3083-3260, 5058-5150`) | Ninguna fuera de R-044/R-046 (ya replicadas) | — |
| 23 | `mdlCOmercioConUsuario.bas` | `comercio.rs` | `IniciarComercioConUsuario`, `EnviarOferta`, `FinComerciarUsu`, `AceptarComercioUsu`, `HandleUserCommerceOffer/Ok/Reject/End` (`Protocol.bas:1898-2010, 3437-3530`) | A2-01 | Sí |
| 24 | `modBanco.bas` | `banco.rs` | `IniciarDeposito`, `SendBanObj`, `UpdateBanUserInv`, `UserRetiraItem`, `UserReciboItem`, `UserDepositaItem`, `UserDejaObj`, `SendUserBovedaTxt`, `HandleBankStart/End/ExtractItem/Deposit/ExtractGold/DepositGold` (`Protocol.bas:5152, 6159, 6272`) | Ninguna fuera de R-047 | — |
| 25 | `Trabajo.bas` | `oficios.rs`, `trabajo.rs` | `DoPermanecerOculto`, `DoOcultarse`, `DoNavega`, `FundirMineral`, `DoLingotes`, `HerreroConstruirItem`, `CarpinteroConstruirItem`, `DoPescar`, `DoPescarRed`, `DoTalar`, `DoMineria`, `DoMeditar`, `DoRobar`, `RobarObjeto`, `DoDomar`, `HandleWork` (`Protocol.bas:2165`), `HandleCraftBlacksmith/Carpenter` (`:2287/:2319`), `HandleWorkLeftClick` (`:2351-2765`) | A2-02 (resto coincide; R-040/R-049 ya replicadas) | Sí |
| 26 | `clsClan.cls`, `modGuilds.bas` | `clan.rs`, `guilds.rs` | `CrearNuevoClan`, `m_EcharMiembroDeClan`, `m_PuedeSalirDeClan`, `SendGuildLeaderInfo`, `SendGuildDetails`, `SendGuildNews`, `a_AceptarAspirante`, `a_RechazarAspirante`, propuestas de paz/alianza, `r_DeclararGuerra`, elecciones/votos, `HandleCreateNewGuild`, `HandleGuildAcceptPeace` y resto de handlers `Guild*` | Ninguna fuera de R-050..R-059 | — |
| 27 | `ModFacciones.bas` | `facciones.rs` | `EnlistarArmadaReal`, `EnlistarCaos`, `RecompensaArmadaReal/Caos`, `ExpulsarFaccion*`, `TituloReal/Caos`, `HandleEnlist/Information/Reward/LeaveFaction` | Ninguna fuera de R-060/R-061 | — |
| 28 | `mdParty.bas`, `clsParty.cls` | `party.rs` | `CrearParty`, `SolicitarIngresoAParty`, `AprobarIngresoAParty`, `SalirDeParty`, `ExpulsarDeParty`, `TransformarEnLider`, `ObtenerExito`, `BroadCastParty`, `OnlineParty`, `NuevoMiembro`, `SaleMiembro`, `UpdateSumaNivelesElevados`, `HandlePartyKick/SetLeader/AcceptMember/Message` | A2-03 (resto R-062) | Sí |
| 29 | `Protocol.bas` (handlers) | `protocol.rs`, `usercmds.rs`, `gm_a.rs`, `gm_b.rs` | Dispatch completo de los 248 IDs; `HandleRest` (`:4850`), `HandleResucitate` (`:4949`), `HandleHeal` (`:4986`), `HandleGamble` (`:6068`), comandos de GM (privilegios, respuestas a usuarios sin permiso), literales de mensajes de los módulos del alcance (todos presentes en Rust con el mismo texto) | A2-04 (resto: R-067+ ya replicadas) | Sí |

## Cobertura de paquetes cliente → servidor (punto 32)

Prueba automática: `server-rs/crates/ao-server/tests/auditoria_paquetes.rs`.

- `cada_paquete_tiene_handler_y_no_corta`: para cada uno de los 248 IDs del enum
  del servidor crea un personaje (usuario común y Dios), envía el paquete con
  cuerpo mínimo válido (todo ceros/strings vacíos, decodificado completo) y
  verifica que (a) ningún ID cae en "no portado", y (b) el servidor sólo cierra la
  conexión en los casos justificados en la tabla (mismo error que el VB6).
  Con `AUDIT_TABLA=1` imprime la tabla.
- `numeracion_del_exe_sin_hogar`: con `cliente_sin_hogar` los IDs crudos 0..=73
  se decodifican tal cual, 74..=246 como ID+1 (consumiendo el cuerpo completo) y
  el 247 crudo es desconocido (D-064).
- `idle_count_con_numeracion_del_exe`: A2-04.

Todos los paquetes que el cliente espera que se respondan (`CommerceStart`,
`BankStart`, `RequestStats`, `RequestEstadisticas`, `Ping`, `RequestMOTD`,
`RequestGuildLeaderInfo`, `GuildRequestDetails`, `Meditate`, etc.) responden.
Las entradas "-" son paquetes sin respuesta también en el VB6 (acciones sin
efecto con cuerpo vacío, o comandos de GM enviados por un usuario sin privilegios).

Limitación: el `Hunter AO.exe` no coincide con ninguno de los fuentes de cliente
del repo (D-064); sólo se pudo verificar la numeración, no el layout de cada
cuerpo en el exe. Las herramientas `server-rs/tools/cmp_client_server.py` y
`proto_extract.py` sólo reportan falsos positivos conocidos (bucles en
`LoginNewChar`, `IPToNick`, `BanIP`, `UnbanIP`, `ChatColor`) y diferencias
servidor→cliente ya registradas (R-016/R-017).

### Tabla (respuesta al primer paquete con cuerpo mínimo)

| ID servidor | Paquete | Usuario común | Dios | Nota |
|---|---|---|---|---|
| 0 | ConnectAccount | **CIERRA** | **CIERRA** | Paquete de login con cuenta vacía/ya logueado: ErrorMsg + CloseSocket (igual VB6) |
| 1 | CreateNewAccount | **CIERRA** | **CIERRA** | idem |
| 2 | LoginExistingChar | **CIERRA** | **CIERRA** | idem |
| 3 | LoginNewChar | **CIERRA** | **CIERRA** | idem |
| 4 | Talk | - | - |  |
| 5 | Whisper | **CIERRA** | **CIERRA** | Whisper a nick inexistente: `NameIndex` = 0 ⇒ `UserList(0).flags` (`Protocol.bas:1523`) error 9 ⇒ cierre |
| 6 | Walk | PosUpdate | PosUpdate |  |
| 7 | RequestPositionUpdate | PosUpdate | PosUpdate |  |
| 8 | Attack | ConsoleMsg | ConsoleMsg |  |
| 9 | PickUp | ConsoleMsg | ConsoleMsg |  |
| 10 | CombatModeToggle | ConsoleMsg | ConsoleMsg |  |
| 11 | SafeToggle | SafeModeOff | SafeModeOff |  |
| 12 | ResuscitationSafeToggle | ResuscitationSafeOn | ResuscitationSafeOn |  |
| 13 | RequestGuildLeaderInfo | GuildList | GuildList |  |
| 14 | RequestEstadisticas | SendSkills,MiniStats,Atributes | SendSkills,MiniStats,Atributes |  |
| 15 | CommerceEnd | CommerceEnd | CommerceEnd |  |
| 16 | UserCommerceEnd | **CIERRA** | **CIERRA** | A2-01: `DestUsu > 0 And UserList(DestUsu)` evalúa ambos ⇒ error 9 con DestUsu=0 |
| 17 | BankEnd | BankEnd | BankEnd |  |
| 18 | UserCommerceOk | **CIERRA** | **CIERRA** | R-045: `AceptarComercioUsu` sin comercio ⇒ `UserList(0)` ⇒ cierre |
| 19 | UserCommerceReject | ConsoleMsg | ConsoleMsg |  |
| 20 | Drop | - | - |  |
| 21 | CastSpell | - | - |  |
| 22 | LeftClick | - | - |  |
| 23 | DoubleClick | - | - |  |
| 24 | Work | - | - |  |
| 25 | UseSpellMacro | - | - |  |
| 26 | UseItem | **CIERRA** | **CIERRA** | UseItem slot 0 ⇒ `UserList.Invent.Object(0)` error 9 (InvUsuario.bas:920) |
| 27 | CraftBlacksmith | - | - |  |
| 28 | CraftCarpenter | - | - |  |
| 29 | WorkLeftClick | - | - |  |
| 30 | CreateNewGuild | ConsoleMsg | ConsoleMsg |  |
| 31 | SpellInfo | ConsoleMsg | ConsoleMsg |  |
| 32 | EquipItem | - | - |  |
| 33 | ChangeHeading | - | - |  |
| 34 | ModifySkills | - | - |  |
| 35 | Train | - | - |  |
| 36 | CommerceBuy | - | - |  |
| 37 | BankExtractItem | - | - |  |
| 38 | CommerceSell | - | - |  |
| 39 | BankDeposit | - | - |  |
| 40 | ForumPost | - | - |  |
| 41 | MoveSpell | - | - |  |
| 42 | ClanCodexUpdate | - | - |  |
| 43 | UserCommerceOffer | - | - |  |
| 44 | GuildAcceptPeace | ConsoleMsg | ConsoleMsg |  |
| 45 | GuildRejectAlliance | ConsoleMsg | ConsoleMsg |  |
| 46 | GuildRejectPeace | ConsoleMsg | ConsoleMsg |  |
| 47 | GuildAcceptAlliance | ConsoleMsg | ConsoleMsg |  |
| 48 | GuildOfferPeace | ConsoleMsg | ConsoleMsg |  |
| 49 | GuildOfferAlliance | ConsoleMsg | ConsoleMsg |  |
| 50 | GuildAllianceDetails | ConsoleMsg | ConsoleMsg |  |
| 51 | GuildPeaceDetails | ConsoleMsg | ConsoleMsg |  |
| 52 | GuildRequestJoinerInfo | ConsoleMsg | ConsoleMsg |  |
| 53 | GuildAlliancePropList | - | - | R-059: sin clan, array sin dimensionar ⇒ no envía nada (el VB6 tampoco) |
| 54 | GuildPeacePropList | - | - | idem 53 |
| 55 | GuildDeclareWar | ConsoleMsg | ConsoleMsg |  |
| 56 | GuildNewWebsite | - | - |  |
| 57 | GuildAcceptNewMember | ConsoleMsg | ConsoleMsg |  |
| 58 | GuildRejectNewMember | ConsoleMsg | ConsoleMsg |  |
| 59 | GuildKickMember | ConsoleMsg | ConsoleMsg |  |
| 60 | GuildUpdateNews | - | - |  |
| 61 | GuildMemberInfo | ConsoleMsg | ConsoleMsg |  |
| 62 | GuildOpenElections | ConsoleMsg | ConsoleMsg |  |
| 63 | GuildRequestMembership | ConsoleMsg | ConsoleMsg |  |
| 64 | GuildRequestDetails | GuildDetails | GuildDetails |  |
| 65 | Online | ConsoleMsg | ConsoleMsg |  |
| 66 | Quit | ConsoleMsg | ConsoleMsg |  |
| 67 | GuildLeave | ConsoleMsg | ConsoleMsg |  |
| 68 | RequestAccountState | ConsoleMsg | ConsoleMsg |  |
| 69 | PetStand | ConsoleMsg | ConsoleMsg |  |
| 70 | PetFollow | ConsoleMsg | ConsoleMsg |  |
| 71 | TrainList | ConsoleMsg | ConsoleMsg |  |
| 72 | Rest | ConsoleMsg | ConsoleMsg |  |
| 73 | Meditate | CharParticleCreate,MeditateToggle,ConsoleMsg | CharParticleCreate,MeditateToggle,ConsoleMsg |  |
| 74 | Hogar | ConsoleMsg | ConsoleMsg |  |
| 75 | Resucitate | ConsoleMsg | ConsoleMsg |  |
| 76 | Heal | ConsoleMsg | ConsoleMsg |  |
| 77 | Help | ConsoleMsg | ConsoleMsg |  |
| 78 | RequestStats | ConsoleMsg | ConsoleMsg |  |
| 79 | CommerceStart | ConsoleMsg | ConsoleMsg |  |
| 80 | BankStart | ConsoleMsg | ConsoleMsg |  |
| 81 | Enlist | ConsoleMsg | ConsoleMsg |  |
| 82 | Information | ConsoleMsg | ConsoleMsg |  |
| 83 | Reward | ConsoleMsg | ConsoleMsg |  |
| 84 | RequestMOTD | GuildChat | GuildChat |  |
| 85 | UpTime | ConsoleMsg | ConsoleMsg |  |
| 86 | PartyLeave | ConsoleMsg | ConsoleMsg |  |
| 87 | PartyCreate | ConsoleMsg | ConsoleMsg |  |
| 88 | PartyJoin | ConsoleMsg | ConsoleMsg |  |
| 89 | Inquiry | ConsoleMsg | ConsoleMsg |  |
| 90 | GuildMessage | - | - |  |
| 91 | PartyMessage | - | - |  |
| 92 | CentinelReport | - | - |  |
| 93 | GuildOnline | ConsoleMsg | ConsoleMsg |  |
| 94 | PartyOnline | - | - |  |
| 95 | CouncilMessage | - | - |  |
| 96 | RoleMasterRequest | - | - |  |
| 97 | GMRequest | ConsoleMsg | ConsoleMsg |  |
| 98 | bugReport | - | - |  |
| 99 | ChangeDescription | ConsoleMsg | ConsoleMsg |  |
| 100 | GuildVote | ConsoleMsg | ConsoleMsg |  |
| 101 | Punishments | - | - |  |
| 102 | ChangePassword | ConsoleMsg | ConsoleMsg |  |
| 103 | Gamble | ConsoleMsg | ConsoleMsg |  |
| 104 | InquiryVote | ConsoleMsg | ConsoleMsg |  |
| 105 | LeaveFaction | ConsoleMsg | ConsoleMsg |  |
| 106 | BankExtractGold | ConsoleMsg | ConsoleMsg |  |
| 107 | BankDepositGold | ConsoleMsg | ConsoleMsg |  |
| 108 | Denounce | ConsoleMsg | ConsoleMsg |  |
| 109 | GuildFundate | ConsoleMsg | ConsoleMsg |  |
| 110 | PartyKick | ConsoleMsg | ConsoleMsg |  |
| 111 | PartySetLeader | ConsoleMsg | ConsoleMsg |  |
| 112 | PartyAcceptMember | ConsoleMsg | ConsoleMsg |  |
| 113 | Ping | Pong | Pong |  |
| 114 | GMMessage | - | - |  |
| 115 | showName | - | UpdateTagAndStatus | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 116 | OnlineRoyalArmy | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 117 | OnlineChaosLegion | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 118 | GoNearby | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 119 | comment | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 120 | serverTime | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 121 | Where | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 122 | CreaturesInMap | - | - |  |
| 123 | WarpMeToTarget | - | **CIERRA** | /TELEPLOC sin target: mapa 0 ⇒ `MapData(0,…)` error 9 |
| 124 | WarpChar | - | - |  |
| 125 | Silence | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 126 | SOSShowList | - | ShowSOSForm | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 127 | SOSRemove | - | - |  |
| 128 | GoToChar | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 129 | invisible | - | CharacterChange,SetInvisible | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 130 | GMPanel | - | ShowGMPanelForm | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 131 | RequestUserList | - | - |  |
| 132 | Working | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 133 | Hiding | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 134 | Jail | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 135 | KillNPC | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 136 | WarnUser | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 137 | EditChar | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 138 | RequestCharInfo | - | - |  |
| 139 | RequestCharStats | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 140 | RequestCharGold | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 141 | RequestCharInventory | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 142 | RequestCharBank | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 143 | RequestCharSkills | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 144 | ReviveChar | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 145 | OnlineGM | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 146 | OnlineMap | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 147 | Forgive | - | - |  |
| 148 | Kick | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 149 | Execute | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 150 | BanChar | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 151 | UnbanChar | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 152 | NPCFollow | - | - |  |
| 153 | SummonChar | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 154 | SpawnListRequest | - | SpawnList | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 155 | SpawnCreature | - | - |  |
| 156 | ResetNPCInventory | - | - |  |
| 157 | CleanWorld | - | - |  |
| 158 | ServerMessage | - | - |  |
| 159 | NickToIP | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 160 | IPToNick | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 161 | GuildOnlineMembers | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 162 | TeleportCreate | - | - |  |
| 163 | TeleportDestroy | - | - |  |
| 164 | RainToggle | - | RainToggle | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 165 | SetCharDescription | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 166 | ForceMIDIToMap | - | PlayMidi | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 167 | ForceWAVEToMap | - | PlayWave | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 168 | RoyalArmyMessage | - | - |  |
| 169 | ChaosLegionMessage | - | - |  |
| 170 | CitizenMessage | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 171 | CriminalMessage | - | - |  |
| 172 | TalkAsNPC | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 173 | DestroyAllItemsInArea | - | ObjectDelete | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 174 | AcceptRoyalCouncilMember | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 175 | AcceptChaosCouncilMember | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 176 | ItemsInTheFloor | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 177 | MakeDumb | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 178 | MakeDumbNoMore | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 179 | DumpIPTables | - | - |  |
| 180 | CouncilKick | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 181 | SetTrigger | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 182 | AskTrigger | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 183 | BannedIPList | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 184 | BannedIPReload | - | - |  |
| 185 | GuildMemberList | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 186 | GuildBan | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 187 | BanIP | ConsoleMsg | ConsoleMsg |  |
| 188 | UnbanIP | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 189 | CreateItem | - | - |  |
| 190 | DestroyItems | - | - |  |
| 191 | ChaosLegionKick | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 192 | RoyalArmyKick | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 193 | ForceMIDIAll | - | ConsoleMsg,PlayMidi | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 194 | ForceWAVEAll | - | PlayWave | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 195 | RemovePunishment | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 196 | TileBlockedToggle | - | BlockPosition | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 197 | KillNPCNoRespawn | - | - |  |
| 198 | KillAllNearbyNPCs | - | CharacterRemove | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 199 | LastIP | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 200 | ChangeMOTD | - | ShowMOTDEditionForm | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 201 | SetMOTD | - | **CIERRA** | /ZMOTD vacío ⇒ R-098 |
| 202 | SystemMessage | - | ShowMessageBox | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 203 | CreateNPC | - | **CIERRA** | OpenNPC(0) ⇒ `Npclist`/`ObjData(0)` error 9 |
| 204 | CreateNPCWithRespawn | - | **CIERRA** | idem 203 |
| 205 | NavigateToggle | - | NavigateToggle | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 206 | ServerOpenToUsersToggle | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 207 | TurnOffServer | - | **CIERRA** | /APAGAR: cierra el servidor (respuesta esperada) |
| 208 | CloseGuild | ConsoleMsg | ConsoleMsg |  |
| 209 | TurnCriminal | - | - |  |
| 210 | ResetFactions | - | - |  |
| 211 | RemoveCharFromGuild | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 212 | RequestCharMail | - | - |  |
| 213 | AlterPassword | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 214 | AlterMail | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 215 | AlterName | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 216 | ToggleCentinelActivated | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 217 | DoBackUp | - | PauseToggle,ConsoleMsg,PauseToggle | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 218 | ShowGuildMessages | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 219 | SaveMap | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 220 | ChangeMapInfoPK | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 221 | ChangeMapInfoBackup | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 222 | ChangeMapInfoRestricted | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 223 | ChangeMapInfoNoMagic | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 224 | ChangeMapInfoNoInvi | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 225 | ChangeMapInfoNoResu | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 226 | ChangeMapInfoLand | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 227 | ChangeMapInfoZone | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 228 | SaveChars | - | PauseToggle,ConsoleMsg,PauseToggle,ConsoleMsg,PauseToggle | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 229 | CleanSOS | - | - |  |
| 230 | ShowServerForm | - | - |  |
| 231 | night | - | - |  |
| 232 | KickAllChars | - | - |  |
| 233 | ReloadNPCs | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 234 | ReloadServerIni | - | - |  |
| 235 | ReloadSpells | - | - |  |
| 236 | ReloadObjects | - | - |  |
| 237 | Restart | - | - |  |
| 238 | ResetAutoUpdate | - | - |  |
| 239 | ChatColor | - | - |  |
| 240 | Ignored | - | - |  |
| 241 | CheckSlot | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 242 | SinDuelo | ConsoleMsg | ConsoleMsg |  |
| 243 | SinDeath | ConsoleMsg | ConsoleMsg |  |
| 244 | Duelo | ConsoleMsg | ConsoleMsg |  |
| 245 | Death | ConsoleMsg | ConsoleMsg |  |
| 246 | SearchObj | - | ConsoleMsg | Comando de GM: un usuario sin privilegios no recibe respuesta (igual VB6) |
| 247 | Beta | - | - |  |
