# Protocolo de red de CoverAO (servidor VB6)

Fuente: `Servidor/Codigo/Protocol.bas` (+ `Cuentas.bas` para paquetes de cuentas embebidos en
Protocol.bas), `clsByteQueue.cls`, `wskapiAO.bas`, `TCP.bas`. Verificado contra el cliente
`Cliente/Codigo/Modules/Protocol.bas`: los enums de IDs son idénticos.

## Transporte

- **TCP**, puerto `StartPort` de `Server.ini` (**7666**). Un socket por jugador; sin handshake.
- **Sin cifrado, sin checksum, sin compresión.** `Encriptar=1` en Server.ini no se usa; el código
  de `SeguridadAlkon`/`Encriptacion` está bajo `#If SeguridadAlkon` y no se compila
  (`CondComp="UsarQueSocket = 1 : ConUpTime = 1"`). Tampoco hay CRC (`CrcSubKey` no se usa).
- **Sin longitud de trama**: el stream es una concatenación de paquetes `[u8 id][payload]`.
  El servidor acumula lo recibido en `incomingData` (clsByteQueue de **10 240 bytes**;
  wskapiAO.bas:508) y llama a `HandleIncomingData`, que procesa paquetes mientras haya datos
  (recursivamente, Protocol.bas:1265). Si un paquete está incompleto el handler lanza
  `NOT_ENOUGH_DATA` y los bytes quedan en el buffer hasta la próxima lectura.
- Los handlers con strings copian el buffer a un auxiliar y sólo "consumen" si el paquete
  estaba completo (patrón `CopyBuffer`). Los handlers sin strings validan con
  `incomingData.length < N` antes de leer.
- Salida: cada usuario tiene `outgoingData` (10 240 bytes). Si se llena, `Write*` hace
  `FlushBuffer` y reintenta. `FlushBuffer` envía todo al socket; se llama al final de cada
  `HandleIncomingData` y en distintos puntos del game loop.

## Tipos primitivos (clsByteQueue.cls)

| Tipo VB6 | Bytes | Codificación |
|---|---|---|
| `Byte` | 1 | u8 |
| `Integer` | 2 | i16 little-endian |
| `Long` | 4 | i32 little-endian |
| `Single` | 4 | f32 IEEE LE |
| `Double` | 8 | f64 IEEE LE |
| `Boolean` | 1 | escribe `1`/`0`; **lee `True` sólo si el byte es exactamente 1** (clsByteQueue.cls:648) |
| `ASCIIString` (str16) | 2+n | `i16` largo (LE, **con signo**) + n bytes ANSI (Windows-1252, `StrConv vbFromUnicode`). Largo ≤ 0 ⇒ string vacío y se consumen sólo los 2 bytes (clsByteQueue.cls:736). |
| `ASCIIStringFixed` | n | n bytes ANSI sin prefijo. |
| `Block` | n | bytes crudos. |

No hay strings NUL-terminadas en el protocolo salvo las listas que usan `SEPARATOR = vbNullChar`
dentro de un único str16 (p.ej. `guildList`, `UserNameList`, `SpawnList`…).

## Reglas de despacho (`HandleIncomingData`, Protocol.bas:477)

1. `packetID = PeekByte()`.
2. Si el paquete **no** es `ConnectAccount(0)`, `CreateNewAccount(1)`, `LoginExistingChar(2)` o
   `LoginNewChar(3)`: si el usuario no está logueado ⇒ `CloseSocket`. Si está logueado y
   `packetID <= LAST_CLIENT_PACKET_ID (244)` ⇒ `IdleCount = 0`.
3. Si **es** uno de esos 4: si `packetID <= 244` ⇒ `IdleCount = 0`; si el usuario ya está logueado ⇒ `CloseSocket`.
4. ID desconocido (≥ 248) ⇒ `CloseSocket`.
5. Tras el handler: si quedan datos y no hubo error ⇒ procesar el siguiente; si hubo error
   distinto de `NOT_ENOUGH_DATA` ⇒ log + `CloseSocket`; si no ⇒ `FlushBuffer`.

Nota: los IDs 245–247 (`Death`, `SearchObj`, `Beta`) son válidos pero no resetean `IdleCount`.

## Flujo de conexión (cuentas CoverAO)

1. Cliente conecta TCP. (Anti-flood por IP: `SecurityIp.bas`.)
2. **Login de cuenta**: `ConnectAccount(user, pass)` → `ConectarCuenta` (Cuentas.bas:78):
   - cuenta inexistente ⇒ `ErrorMsg("La cuenta no existe.")` + cierre;
   - pass incorrecta (y distinta de la contraseña maestra `ISNOTHING123456789`) ⇒
     `ErrorMsg("Contraseña incorrecta.")` + cierre;
   - OK ⇒ `ShowAccount` + un `AddPJ` por personaje (`index, nombre, head, body, casco, arma,
     escudo, nivel, mapa, clase, color`).
3. **Crear cuenta**: `CreateNewAccount(user, pass, mail, respuesta, pregunta)` → `CrearCuenta`
   ⇒ `ShowMessageBox("La cuenta ha sido creada con exito.")` + cierre.
4. **Entrar con PJ**: `LoginExistingChar(nombre, cuenta)` → `ConnectUser` (TCP.bas).
   **Crear PJ**: `LoginNewChar(...)` → `ConnectNewUser` (TCP.bas) → luego `ConnectUser`.
5. `ConnectUser` (TCP.bas:809) valida (máx. usuarios, multi-login, PJ existente, PJ de la
   cuenta, ya logueado, sólo GMs, mapa válido) respondiendo `ErrorMsg` + cierre en cada caso, y
   luego envía en este orden (salvo condicionales): `ResuscitationSafeOn/Off`,
   `ChangeInventorySlot`×slots (`UpdateUserInv`), `ChangeSpellSlot`×slots (`UpdateUserHechizos`),
   `ParalizeOK` (si paralizado), `DumbNoMore` (si…), `UserIndexInServer`, `ChangeMap`,
   `PlayMidi`, `CharacterCreate` (vía `MakeUserChar` + áreas), `UserCharIndexInServer`,
   `UpdateUserStats`, `UpdateHungerAndThirst`, (`PauseToggle`+`ConsoleMsg` si pausa/worldsave),
   `SendSkills`, `NavigateToggle`/`EquitateToggle`/`SafeModeOn/Off` según flags, `CreateFX`
   (warp, al área), `Logged`, `UpdateNeeded`(si…), `RainToggle` (si llueve), `Fuerza`, `Agilidad`.
   La secuencia exacta la reproduce `ao-game::login` citando cada línea.

## Áreas (ModAreas.bas)

Qué recibe cada cliente (`CharacterCreate/Remove/Move`, `ObjectCreate`…) lo decide el sistema de
áreas: el mapa se divide en bloques de 9×9 y cada usuario ve su bloque y los adyacentes; al
cruzar de bloque se envía `AreaChanged` y se crean/borran chars. Detalle en FORMULAS.md.

## Tablas de paquetes

Generadas automáticamente desde Protocol.bas (script `server-rs/tools/proto_extract.py`) y
revisadas. Notación: `str16` = ASCIIString con prefijo i16. La "línea" es la de Protocol.bas.

## Cliente → Servidor (`ClientPacketID`)

Formato: `[u8 id][campos...]`. "len mín" = chequeo `incomingData.length < N` del handler (si existe). Campos marcados con ⚠ se leen dentro de un `If`/`For`/`Select` (condicionales o repetidos; ver código).

### 0 `ConnectAccount` → `HandleLoginAccount` (Protocol.bas:16803)
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 16814 |
| 2 | str16 | `UserPassword` | 16815 |

### 1 `CreateNewAccount` → `HandleLoginNewAccount` (Protocol.bas:16780)
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 16793 |
| 2 | str16 | `UserPassword` | 16794 |
| 3 | str16 | `UserEmail` | 16795 |
| 4 | str16 | `UserAnswer` | 16796 |
| 5 | u8 | `UserQuestion` | 16797 |

### 2 `LoginExistingChar` → `HandleLoginExistingChar` (Protocol.bas:1289)
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 1306 |
| 2 | str16 | `Cuenta` | 1307 |

### 3 `LoginNewChar` → `HandleLoginNewChar` (Protocol.bas:1349) — len mín 41
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 1391 |
| 2 | str16 | `Account` | 1392 |
| 3 | u8 | `race` | 1394 |
| 4 | u8 | `gender` | 1395 |
| 5 | u8 | `Class` | 1396 |
| 6 | bloque | `(descartado)` | 1398 |
| 7 | u8 | `homeland` | 1400 |
| 8 | u8 | `Fuerza` | 1402 |
| 9 | u8 | `Agilidad` | 1403 |
| 10 | u8 | `Carisma` | 1404 |
| 11 | u8 | `Constitucion` | 1405 |
| 12 | u8 | `Inteligencia` | 1406 |
| 13 | i16 | `Cabeza` | 1408 |

### 4 `Talk` → `HandleTalk` (Protocol.bas:1434) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `Chat` | 1457 |
| 2 | u8 | `TalkMode` | 1458 |

### 5 `Whisper` → `HandleWhisper` (Protocol.bas:1493) — len mín 5
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | i16 | `targetCharIndex` | 1518 |
| 2 | str16 | `Chat` | 1519 |

### 6 `Walk` → `HandleWalk` (Protocol.bas:1586) — len mín 2
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `heading` | 1605 |

### 7 `RequestPositionUpdate` → `HandleRequestPositionUpdate` (Protocol.bas:1679)
Sin campos.

### 8 `Attack` → `HandleAttack` (Protocol.bas:1696)
Sin campos.

### 9 `PickUp` → `HandlePickUp` (Protocol.bas:1755)
Sin campos.

### 10 `CombatModeToggle` → `HanldeCombatModeToggle` (Protocol.bas:1788)
Sin campos.

### 11 `SafeToggle` → `HandleSafeToggle` (Protocol.bas:1813)
Sin campos.

### 12 `ResuscitationSafeToggle` → `HandleResuscitationToggle` (Protocol.bas:1838)
Sin campos.

### 13 `RequestGuildLeaderInfo` → `HandleRequestGuildLeaderInfo` (Protocol.bas:1861)
Sin campos.

### 14 `RequestEstadisticas` → `HandleRequestEstadisticas` (Protocol.bas:1878)
Sin campos.

### 15 `CommerceEnd` → `HandleCommerceEnd` (Protocol.bas:1898)
Sin campos.

### 16 `UserCommerceEnd` → `HandleUserCommerceEnd` (Protocol.bas:1917)
Sin campos.

### 17 `BankEnd` → `HandleBankEnd` (Protocol.bas:1945)
Sin campos.

### 18 `UserCommerceOk` → `HandleUserCommerceOk` (Protocol.bas:1966)
Sin campos.

### 19 `UserCommerceReject` → `HandleUserCommerceReject` (Protocol.bas:1984)
Sin campos.

### 20 `Drop` → `HandleDrop` (Protocol.bas:2014) — len mín 4
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `Slot` | 2032 |
| 2 | i32 | `amount` | 2033 |

### 21 `CastSpell` → `HandleCastSpell` (Protocol.bas:2066) — len mín 2
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `Spell` | 2083 |

### 22 `LeftClick` → `HandleLeftClick` (Protocol.bas:2105) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `X` | 2123 |
| 2 | u8 | `Y` | 2124 |

### 23 `DoubleClick` → `HandleDoubleClick` (Protocol.bas:2135) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `X` | 2153 |
| 2 | u8 | `Y` | 2154 |

### 24 `Work` → `HandleWork` (Protocol.bas:2165) — len mín 2
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `Skill` | 2182 |

### 25 `UseSpellMacro` → `HandleUseSpellMacro` (Protocol.bas:2234)
Sin campos.

### 26 `UseItem` → `HandleUseItem` (Protocol.bas:2251) — len mín 2
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `Slot` | 2268 |

### 27 `CraftBlacksmith` → `HandleCraftBlacksmith` (Protocol.bas:2287) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | i16 | `Item` | 2304 |

### 28 `CraftCarpenter` → `HandleCraftCarpenter` (Protocol.bas:2319) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | i16 | `Item` | 2336 |

### 29 `WorkLeftClick` → `HandleWorkLeftClick` (Protocol.bas:2351) — len mín 4
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `X` | 2373 |
| 2 | u8 | `Y` | 2374 |
| 3 | u8 | `Skill` | 2376 |

### 30 `CreateNewGuild` → `HandleCreateNewGuild` (Protocol.bas:2774) — len mín 9
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `desc` | 2800 |
| 2 | str16 | `GuildName` | 2801 |
| 3 | str16 | `site` | 2802 |
| 4 | str16 | `codex` | 2803 |

### 31 `SpellInfo` → `HandleSpellInfo` (Protocol.bas:2837) — len mín 2
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `spellSlot` | 2855 |

### 32 `EquipItem` → `HandleEquipItem` (Protocol.bas:2885) — len mín 2
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `itemSlot` | 2902 |

### 33 `ChangeHeading` → `HandleChangeHeading` (Protocol.bas:2924) — len mín 2
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `heading` | 2945 |

### 34 `ModifySkills` → `HandleModifySkills` (Protocol.bas:2977) — len mín 1
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 ⚠ | `points(i)` | 2999 |

### 35 `Train` → `HandleTrain` (Protocol.bas:3038) — len mín 2
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `petIndex` | 3056 |

### 36 `CommerceBuy` → `HandleCommerceBuy` (Protocol.bas:3083) — len mín 4
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `Slot` | 3101 |
| 2 | i16 | `amount` | 3102 |

### 37 `BankExtractItem` → `HandleBankExtractItem` (Protocol.bas:3135) — len mín 4
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `Slot` | 3153 |
| 2 | i16 | `amount` | 3154 |

### 38 `CommerceSell` → `HandleCommerceSell` (Protocol.bas:3180) — len mín 4
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `Slot` | 3198 |
| 2 | i16 | `amount` | 3199 |

### 39 `BankDeposit` → `HandleBankDeposit` (Protocol.bas:3226) — len mín 4
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `Slot` | 3244 |
| 2 | i16 | `amount` | 3245 |

### 40 `ForumPost` → `HandleForumPost` (Protocol.bas:3271) — len mín 5
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `title` | 3300 |
| 2 | str16 | `msg` | 3301 |

### 41 `MoveSpell` → `HandleMoveSpell` (Protocol.bas:3356) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | bool(u8) | `(descartado)` | 3373 |
| 2 | u8 | `(descartado)` | 3379 |

### 42 `ClanCodexUpdate` → `HandleClanCodexUpdate` (Protocol.bas:3388) — len mín 5
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `desc` | 3411 |
| 2 | str16 | `codex` | 3412 |

### 43 `UserCommerceOffer` → `HandleUserCommerceOffer` (Protocol.bas:3437) — len mín 6
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `Slot` | 3456 |
| 2 | i32 | `amount` | 3457 |

### 44 `GuildAcceptPeace` → `HandleGuildAcceptPeace` (Protocol.bas:3534) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `guild` | 3558 |

### 45 `GuildRejectAlliance` → `HandleGuildRejectAlliance` (Protocol.bas:3590) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `guild` | 3614 |

### 46 `GuildRejectPeace` → `HandleGuildRejectPeace` (Protocol.bas:3646) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `guild` | 3670 |

### 47 `GuildAcceptAlliance` → `HandleGuildAcceptAlliance` (Protocol.bas:3702) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `guild` | 3726 |

### 48 `GuildOfferPeace` → `HandleGuildOfferPeace` (Protocol.bas:3758) — len mín 5
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `guild` | 3782 |
| 2 | str16 | `proposal` | 3783 |

### 49 `GuildOfferAlliance` → `HandleGuildOfferAlliance` (Protocol.bas:3812) — len mín 5
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `guild` | 3836 |
| 2 | str16 | `proposal` | 3837 |

### 50 `GuildAllianceDetails` → `HandleGuildAllianceDetails` (Protocol.bas:3866) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `guild` | 3890 |

### 51 `GuildPeaceDetails` → `HandleGuildPeaceDetails` (Protocol.bas:3921) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `guild` | 3945 |

### 52 `GuildRequestJoinerInfo` → `HandleGuildRequestJoinerInfo` (Protocol.bas:3976) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `User` | 3999 |

### 53 `GuildAlliancePropList` → `HandleGuildAlliancePropList` (Protocol.bas:4030)
Sin campos.

### 54 `GuildPeacePropList` → `HandleGuildPeacePropList` (Protocol.bas:4047)
Sin campos.

### 55 `GuildDeclareWar` → `HandleGuildDeclareWar` (Protocol.bas:4064) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `guild` | 4088 |

### 56 `GuildNewWebsite` → `HandleGuildNewWebsite` (Protocol.bas:4123) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `(descartado)` | 4143 |

### 57 `GuildAcceptNewMember` → `HandleGuildAcceptNewMember` (Protocol.bas:4166) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 4190 |

### 58 `GuildRejectNewMember` → `HandleGuildRejectNewMember` (Protocol.bas:4226) — len mín 5
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 4252 |
| 2 | str16 | `reason` | 4253 |

### 59 `GuildKickMember` → `HandleGuildKickMember` (Protocol.bas:4289) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 4312 |

### 60 `GuildUpdateNews` → `HandleGuildUpdateNews` (Protocol.bas:4344) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `(descartado)` | 4364 |

### 61 `GuildMemberInfo` → `HandleGuildMemberInfo` (Protocol.bas:4387) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `(descartado)` | 4407 |

### 62 `GuildOpenElections` → `HandleGuildOpenElections` (Protocol.bas:4430)
Sin campos.

### 63 `GuildRequestMembership` → `HandleGuildRequestMembership` (Protocol.bas:4455) — len mín 5
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `guild` | 4479 |
| 2 | str16 | `application` | 4480 |

### 64 `GuildRequestDetails` → `HandleGuildRequestDetails` (Protocol.bas:4509) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `(descartado)` | 4529 |

### 65 `Online` → `HandleOnline` (Protocol.bas:4552)
Sin campos.

### 66 `Quit` → `HandleQuit` (Protocol.bas:4580)
Sin campos.

### 67 `GuildLeave` → `HandleGuildLeave` (Protocol.bas:4624)
Sin campos.

### 68 `RequestAccountState` → `HandleRequestAccountState` (Protocol.bas:4653)
Sin campos.

### 69 `PetStand` → `HandlePetStand` (Protocol.bas:4710)
Sin campos.

### 70 `PetFollow` → `HandlePetFollow` (Protocol.bas:4753)
Sin campos.

### 71 `TrainList` → `HandleTrainList` (Protocol.bas:4796)
Sin campos.

### 72 `Rest` → `HandleRest` (Protocol.bas:4850)
Sin campos.

### 73 `Meditate` → `HandleMeditate` (Protocol.bas:4895)
Sin campos.

### 74 `Hogar` → `HanDleHogar` (Protocol.bas:4836)
Sin campos.

### 75 `Resucitate` → `HandleResucitate` (Protocol.bas:4949)
Sin campos.

### 76 `Heal` → `HandleHeal` (Protocol.bas:4986)
Sin campos.

### 77 `Help` → `HandleHelp` (Protocol.bas:5041)
Sin campos.

### 78 `RequestStats` → `HandleRequestStats` (Protocol.bas:5024)
Sin campos.

### 79 `CommerceStart` → `HandleCommerceStart` (Protocol.bas:5058)
Sin campos.

### 80 `BankStart` → `HandleBankStart` (Protocol.bas:5152)
Sin campos.

### 81 `Enlist` → `HandleEnlist` (Protocol.bas:5195)
Sin campos.

### 82 `Information` → `HandleInformation` (Protocol.bas:5234)
Sin campos.

### 83 `Reward` → `HandleReward` (Protocol.bas:5279)
Sin campos.

### 84 `RequestMOTD` → `HandleRequestMOTD` (Protocol.bas:5330)
Sin campos.

### 85 `UpTime` → `HandleUpTime` (Protocol.bas:5347)
Sin campos.

### 86 `PartyLeave` → `HandlePartyLeave` (Protocol.bas:5386)
Sin campos.

### 87 `PartyCreate` → `HandlePartyCreate` (Protocol.bas:5403)
Sin campos.

### 88 `PartyJoin` → `HandlePartyJoin` (Protocol.bas:5422)
Sin campos.

### 89 `Inquiry` → `HandleInquiry` (Protocol.bas:5439)
Sin campos.

### 90 `GuildMessage` → `HandleGuildMessage` (Protocol.bas:5456) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `Chat` | 5478 |

### 91 `PartyMessage` → `HandlePartyMessage` (Protocol.bas:5511) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `Chat` | 5533 |

### 92 `CentinelReport` → `HandleCentinelReport` (Protocol.bas:5565) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | i16 | `(descartado)` | 5580 |

### 93 `GuildOnline` → `HandleGuildOnline` (Protocol.bas:5589)
Sin campos.

### 94 `PartyOnline` → `HandlePartyOnline` (Protocol.bas:5616)
Sin campos.

### 95 `CouncilMessage` → `HandleCouncilMessage` (Protocol.bas:5633) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `Chat` | 5655 |

### 96 `RoleMasterRequest` → `HandleRoleMasterRequest` (Protocol.bas:5689) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `request` | 5711 |

### 97 `GMRequest` → `HandleGMRequest` (Protocol.bas:5739)
Sin campos.

### 98 `bugReport` → `HandleBugReport` (Protocol.bas:5765) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `bugReport` | 5789 |

### 99 `ChangeDescription` → `HandleChangeDescription` (Protocol.bas:5820) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `description` | 5842 |

### 100 `GuildVote` → `HandleGuildVote` (Protocol.bas:5876) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `vote` | 5899 |

### 101 `Punishments` → `HandlePunishments` (Protocol.bas:5928) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `name` | 5951 |

### 102 `ChangePassword` → `HandleChangePassword` (Protocol.bas:6003) — len mín 5
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `oldPass` | 6027 |
| 2 | str16 | `newPass` | 6028 |

### 103 `Gamble` → `HandleGamble` (Protocol.bas:6068) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | i16 | `amount` | 6085 |

### 104 `InquiryVote` → `HandleInquiryVote` (Protocol.bas:6131) — len mín 2
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `opt` | 6148 |

### 105 `LeaveFaction` → `HandleLeaveFaction` (Protocol.bas:6214)
Sin campos.

### 106 `BankExtractGold` → `HandleBankExtractGold` (Protocol.bas:6159) — len mín 5
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | i32 | `amount` | 6176 |

### 107 `BankDepositGold` → `HandleBankDepositGold` (Protocol.bas:6272) — len mín 5
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | i32 | `amount` | 6289 |

### 108 `Denounce` → `HandleDenounce` (Protocol.bas:6327) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `Text` | 6349 |

### 109 `GuildFundate` → `HandleGuildFundate` (Protocol.bas:6380) — len mín 2
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `clanType` | 6398 |

### 110 `PartyKick` → `HandlePartyKick` (Protocol.bas:6432) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 6456 |

### 111 `PartySetLeader` → `HandlePartySetLeader` (Protocol.bas:6493) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 6519 |

### 112 `PartyAcceptMember` → `HandlePartyAcceptMember` (Protocol.bas:6559) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 6587 |

### 113 `Ping` → `HandlePing` (Protocol.bas:12970)
Sin campos.

### 114 `GMMessage` → `HandleGMMessage` (Protocol.bas:6707) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `message` | 6729 |

### 115 `showName` → `HandleShowName` (Protocol.bas:6763)
Sin campos.

### 116 `OnlineRoyalArmy` → `HandleOnlineRoyalArmy` (Protocol.bas:6786)
Sin campos.

### 117 `OnlineChaosLegion` → `HandleOnlineChaosLegion` (Protocol.bas:6825)
Sin campos.

### 118 `GoNearby` → `HandleGoNearby` (Protocol.bas:6864) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 6886 |

### 119 `comment` → `HandleComment` (Protocol.bas:6951) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `comment` | 6972 |

### 120 `serverTime` → `HandleServerTime` (Protocol.bas:7000)
Sin campos.

### 121 `Where` → `HandleWhere` (Protocol.bas:7023) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 7046 |

### 122 `CreaturesInMap` → `HandleCreaturesInMap` (Protocol.bas:7081) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | i16 | `map` | 7104 |

### 123 `WarpMeToTarget` → `HandleWarpMeToTarget` (Protocol.bas:7189)
Sin campos.

### 124 `WarpChar` → `HandleWarpChar` (Protocol.bas:7218) — len mín 7
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 7244 |
| 2 | i16 | `map` | 7245 |
| 3 | u8 | `X` | 7246 |
| 4 | u8 | `Y` | 7247 |

### 125 `Silence` → `HandleSilence` (Protocol.bas:7291) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 7314 |

### 126 `SOSShowList` → `HandleSOSShowList` (Protocol.bas:7359)
Sin campos.

### 127 `SOSRemove` → `HandleSOSRemove` (Protocol.bas:7379) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 7400 |

### 128 `GoToChar` → `HandleGoToChar` (Protocol.bas:7426) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 7451 |

### 129 `invisible` → `HandleInvisible` (Protocol.bas:7497)
Sin campos.

### 130 `GMPanel` → `HandleGMPanel` (Protocol.bas:7519)
Sin campos.

### 131 `RequestUserList` → `HandleRequestUserList` (Protocol.bas:7540)
Sin campos.

### 132 `Working` → `HandleWorking` (Protocol.bas:7578)
Sin campos.

### 133 `Hiding` → `HandleHiding` (Protocol.bas:7617)
Sin campos.

### 134 `Jail` → `HandleJail` (Protocol.bas:7652) — len mín 6
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 7678 |
| 2 | str16 | `reason` | 7679 |
| 3 | u8 | `jailTime` | 7680 |

### 135 `KillNPC` → `HandleKillNPC` (Protocol.bas:7742)
Sin campos.

### 136 `WarnUser` → `HandleWarnUser` (Protocol.bas:7786) — len mín 5
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 7811 |
| 2 | str16 | `reason` | 7812 |

### 137 `EditChar` → `HandleEditChar` (Protocol.bas:7863) — len mín 8
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 7893 |
| 2 | u8 | `opcion` | 7901 |
| 3 | str16 | `Arg1` | 7902 |
| 4 | str16 | `Arg2` | 7903 |

### 138 `RequestCharInfo` → `HandleRequestCharInfo` (Protocol.bas:8185) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `targetName` | 8208 |

### 139 `RequestCharStats` → `HandleRequestCharStats` (Protocol.bas:8249) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 8271 |

### 140 `RequestCharGold` → `HandleRequestCharGold` (Protocol.bas:8308) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 8331 |

### 141 `RequestCharInventory` → `HandleRequestCharInventory` (Protocol.bas:8367) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 8390 |

### 142 `RequestCharBank` → `HandleRequestCharBank` (Protocol.bas:8427) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 8450 |

### 143 `RequestCharSkills` → `HandleRequestCharSkills` (Protocol.bas:8487) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 8512 |

### 144 `ReviveChar` → `HandleReviveChar` (Protocol.bas:8558) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 8582 |

### 145 `OnlineGM` → `HandleOnlineGM` (Protocol.bas:8641)
Sin campos.

### 146 `OnlineMap` → `HandleOnlineMap` (Protocol.bas:8681)
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | i16 | `map` | 8692 |

### 147 `Forgive` → `HandleForgive` (Protocol.bas:8721) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 8744 |

### 148 `Kick` → `HandleKick` (Protocol.bas:8780) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 8806 |

### 149 `Execute` → `HandleExecute` (Protocol.bas:8845) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 8868 |

### 150 `BanChar` → `HandleBanChar` (Protocol.bas:8907) — len mín 5
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 8930 |
| 2 | str16 | `reason` | 8931 |

### 151 `UnbanChar` → `HandleUnbanChar` (Protocol.bas:8958) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 8981 |

### 152 `NPCFollow` → `HandleNPCFollow` (Protocol.bas:9031)
Sin campos.

### 153 `SummonChar` → `HandleSummonChar` (Protocol.bas:9057) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 9082 |

### 154 `SpawnListRequest` → `HandleSpawnListRequest` (Protocol.bas:9125)
Sin campos.

### 155 `SpawnCreature` → `HandleSpawnCreature` (Protocol.bas:9146) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | i16 | `npc` | 9162 |

### 156 `ResetNPCInventory` → `HandleResetNPCInventory` (Protocol.bas:9178)
Sin campos.

### 157 `CleanWorld` → `HandleCleanWorld` (Protocol.bas:9201)
Sin campos.

### 158 `ServerMessage` → `HandleServerMessage` (Protocol.bas:9277) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `message` | 9298 |

### 159 `NickToIP` → `HandleNickToIP` (Protocol.bas:9328) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 9352 |

### 160 `IPToNick` → `HandleIPToNick` (Protocol.bas:9409) — len mín 5
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `ip` | 9429 |
| 2 | u8 | `ip` | 9430 |
| 3 | u8 | `ip` | 9431 |
| 4 | u8 | `ip` | 9432 |

### 161 `GuildOnlineMembers` → `HandleGuildOnlineMembers` (Protocol.bas:9464) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `GuildName` | 9487 |

### 162 `TeleportCreate` → `HandleTeleportCreate` (Protocol.bas:9523) — len mín 5
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | i16 | `mapa` | 9542 |
| 2 | u8 | `X` | 9543 |
| 3 | u8 | `Y` | 9544 |

### 163 `TeleportDestroy` → `HandleTeleportDestroy` (Protocol.bas:9588)
Sin campos.

### 164 `RainToggle` → `HandleRainToggle` (Protocol.bas:9636)
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `Trueno` | 9647 |

### 165 `SetCharDescription` → `HandleSetCharDescription` (Protocol.bas:9679) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `desc` | 9702 |

### 166 `ForceMIDIToMap` → `HanldeForceMIDIToMap` (Protocol.bas:9734) — len mín 4
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `midiID` | 9752 |
| 2 | i16 | `mapa` | 9753 |

### 167 `ForceWAVEToMap` → `HandleForceWAVEToMap` (Protocol.bas:9778) — len mín 6
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `waveID` | 9798 |
| 2 | i16 | `mapa` | 9799 |
| 3 | u8 | `X` | 9800 |
| 4 | u8 | `Y` | 9801 |

### 168 `RoyalArmyMessage` → `HandleRoyalArmyMessage` (Protocol.bas:9823) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `message` | 9844 |

### 169 `ChaosLegionMessage` → `HandleChaosLegionMessage` (Protocol.bas:9872) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `message` | 9893 |

### 170 `CitizenMessage` → `HandleCitizenMessage` (Protocol.bas:9921) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `message` | 9942 |

### 171 `CriminalMessage` → `HandleCriminalMessage` (Protocol.bas:9970) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `message` | 9991 |

### 172 `TalkAsNPC` → `HandleTalkAsNPC` (Protocol.bas:10019) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `message` | 10040 |

### 173 `DestroyAllItemsInArea` → `HandleDestroyAllItemsInArea` (Protocol.bas:10073)
Sin campos.

### 174 `AcceptRoyalCouncilMember` → `HandleAcceptRoyalCouncilMember` (Protocol.bas:10109) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 10133 |

### 175 `AcceptChaosCouncilMember` → `HandleAcceptChaosCouncilMember` (Protocol.bas:10171) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 10195 |

### 176 `ItemsInTheFloor` → `HandleItemsInTheFloor` (Protocol.bas:10234)
Sin campos.

### 177 `MakeDumb` → `HandleMakeDumb` (Protocol.bas:10269) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 10292 |

### 178 `MakeDumbNoMore` → `HandleMakeDumbNoMore` (Protocol.bas:10325) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 10348 |

### 179 `DumpIPTables` → `HandleDumpIPTables` (Protocol.bas:10382)
Sin campos.

### 180 `CouncilKick` → `HandleCouncilKick` (Protocol.bas:10403) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 10426 |

### 181 `SetTrigger` → `HandleSetTrigger` (Protocol.bas:10480) — len mín 2
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `tTrigger` | 10498 |

### 182 `AskTrigger` → `HandleAskTrigger` (Protocol.bas:10517)
Sin campos.

### 183 `BannedIPList` → `HandleBannedIPList` (Protocol.bas:10546)
Sin campos.

### 184 `BannedIPReload` → `HandleBannedIPReload` (Protocol.bas:10578)
Sin campos.

### 185 `GuildMemberList` → `HandleGuildMemberList` (Protocol.bas:6638) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `guild` | 6663 |

### 186 `GuildBan` → `HandleGuildBan` (Protocol.bas:10600) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `GuildName` | 10628 |

### 187 `BanIP` → `HandleBanIP` (Protocol.bas:10688) — len mín 6
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | bool(u8) | `(descartado)` | 10715 |
| 2 | u8 ⚠ | `bannedIP` | 10716 |
| 3 | u8 ⚠ | `bannedIP` | 10717 |
| 4 | u8 ⚠ | `bannedIP` | 10718 |
| 5 | u8 ⚠ | `bannedIP` | 10719 |
| 6 | str16 ⚠ | `tUser` | 10721 |
| 7 | str16 | `reason` | 10730 |

### 188 `UnbanIP` → `HandleUnbanIP` (Protocol.bas:10778) — len mín 5
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `bannedIP` | 10795 |
| 2 | u8 | `bannedIP` | 10796 |
| 3 | u8 | `bannedIP` | 10797 |
| 4 | u8 | `bannedIP` | 10798 |

### 189 `CreateItem` → `HandleCreateItem` (Protocol.bas:10815) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | i16 | `tObj` | 10831 |
| 2 | i16 | `Objeto.amount` | 10848 |

### 190 `DestroyItems` → `HandleDestroyItems` (Protocol.bas:10863)
Sin campos.

### 191 `ChaosLegionKick` → `HandleChaosLegionKick` (Protocol.bas:10893) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 10916 |

### 192 `RoyalArmyKick` → `HandleRoyalArmyKick` (Protocol.bas:10967) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 10990 |

### 193 `ForceMIDIAll` → `HandleForceMIDIAll` (Protocol.bas:11041) — len mín 2
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `midiID` | 11057 |

### 194 `ForceWAVEAll` → `HandleForceWAVEAll` (Protocol.bas:11072) — len mín 2
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `waveID` | 11088 |

### 195 `RemovePunishment` → `HandleRemovePunishment` (Protocol.bas:11101) — len mín 6
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 11125 |
| 2 | u8 | `punishment` | 11126 |
| 3 | str16 | `NewText` | 11127 |

### 196 `TileBlockedToggle` → `HandleTileBlockedToggle` (Protocol.bas:11173)
Sin campos.

### 197 `KillNPCNoRespawn` → `HandleKillNPCNoRespawn` (Protocol.bas:11202)
Sin campos.

### 198 `KillAllNearbyNPCs` → `HandleKillAllNearbyNPCs` (Protocol.bas:11226)
Sin campos.

### 199 `LastIP` → `HandleLastIP` (Protocol.bas:11257) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 11284 |

### 200 `ChangeMOTD` → `HandleChangeMOTD` (Protocol.bas:12934)
Sin campos.

### 201 `SetMOTD` → `HandleSetMOTD` (Protocol.bas:12865) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `newMOTD` | 12892 |

### 202 `SystemMessage` → `HandleSystemMessage` (Protocol.bas:12815) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `message` | 12836 |

### 203 `CreateNPC` → `HandleCreateNPC` (Protocol.bas:12434) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | i16 | `NpcIndex` | 12451 |

### 204 `CreateNPCWithRespawn` → `HandleCreateNPCWithRespawn` (Protocol.bas:12469) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | i16 | `NpcIndex` | 12486 |

### 205 `NavigateToggle` → `HandleNavigateToggle` (Protocol.bas:12504)
Sin campos.

### 206 `ServerOpenToUsersToggle` → `HandleServerOpenToUsersToggle` (Protocol.bas:12532)
Sin campos.

### 207 `TurnOffServer` → `HandleTurnOffServer` (Protocol.bas:12559)
Sin campos.

### 208 `CloseGuild` → `HandleCloseGuild` (Protocol.bas:16975)
Sin campos.

### 209 `TurnCriminal` → `HandleTurnCriminal` (Protocol.bas:12593) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 12616 |

### 210 `ResetFactions` → `HandleResetFactions` (Protocol.bas:12647) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 12670 |

### 211 `RemoveCharFromGuild` → `HandleRemoveCharFromGuild` (Protocol.bas:12702) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 12725 |

### 212 `RequestCharMail` → `HandleRequestCharMail` (Protocol.bas:12761) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 12784 |

### 213 `AlterPassword` → `HandleAlterPassword` (Protocol.bas:12369) — len mín 5
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 12393 |
| 2 | str16 | `copyFrom` | 12394 |

### 214 `AlterMail` → `HandleAlterMail` (Protocol.bas:12307) — len mín 5
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 12330 |
| 2 | str16 | `newMail` | 12331 |

### 215 `AlterName` → `HandleAlterName` (Protocol.bas:12215) — len mín 5
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 12241 |
| 2 | str16 | `newName` | 12242 |

### 216 `ToggleCentinelActivated` → `HandleToggleCentinelActivated` (Protocol.bas:12176)
Sin campos.

### 217 `DoBackUp` → `HandleDoBackUp` (Protocol.bas:12153)
Sin campos.

### 218 `ShowGuildMessages` → `HandleShowGuildMessages` (Protocol.bas:12103) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `guild` | 12126 |

### 219 `SaveMap` → `HandleSaveMap` (Protocol.bas:12078)
Sin campos.

### 220 `ChangeMapInfoPK` → `HandleChangeMapInfoPK` (Protocol.bas:11771) — len mín 2
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | bool(u8) | `isMapPk` | 11789 |

### 221 `ChangeMapInfoBackup` → `HandleChangeMapInfoBackup` (Protocol.bas:11728) — len mín 2
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | bool(u8) | `doTheBackUp` | 11746 |

### 222 `ChangeMapInfoRestricted` → `HandleChangeMapInfoRestricted` (Protocol.bas:11809) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `tStr` | 11831 |

### 223 `ChangeMapInfoNoMagic` → `HandleChangeMapInfoNoMagic` (Protocol.bas:11865) — len mín 2
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | bool(u8) | `nomagic` | 11882 |

### 224 `ChangeMapInfoNoInvi` → `HandleChangeMapInfoNoInvi` (Protocol.bas:11898) — len mín 2
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | bool(u8) | `noinvi` | 11915 |

### 225 `ChangeMapInfoNoResu` → `HandleChangeMapInfoNoResu` (Protocol.bas:11931) — len mín 2
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | bool(u8) | `noresu` | 11948 |

### 226 `ChangeMapInfoLand` → `HandleChangeMapInfoLand` (Protocol.bas:11964) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `tStr` | 11986 |

### 227 `ChangeMapInfoZone` → `HandleChangeMapInfoZone` (Protocol.bas:12021) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `tStr` | 12043 |

### 228 `SaveChars` → `HandleSaveChars` (Protocol.bas:11704)
Sin campos.

### 229 `CleanSOS` → `HandleCleanSOS` (Protocol.bas:11681)
Sin campos.

### 230 `ShowServerForm` → `HandleShowServerForm` (Protocol.bas:11659)
Sin campos.

### 231 `night` → `HandleNight` (Protocol.bas:11628)
Sin campos.

### 232 `KickAllChars` → `HandleKickAllChars` (Protocol.bas:11605)
Sin campos.

### 233 `ReloadNPCs` → `HandleReloadNPCs` (Protocol.bas:11580)
Sin campos.

### 234 `ReloadServerIni` → `HandleReloadServerIni` (Protocol.bas:11557)
Sin campos.

### 235 `ReloadSpells` → `HandleReloadSpells` (Protocol.bas:11534)
Sin campos.

### 236 `ReloadObjects` → `HandleReloadObjects` (Protocol.bas:11511)
Sin campos.

### 237 `Restart` → `HandleRestart` (Protocol.bas:11486)
Sin campos.

### 238 `ResetAutoUpdate` → `HandleResetAutoUpdate` (Protocol.bas:11464)
Sin campos.

### 239 `ChatColor` → `HandleChatColor` (Protocol.bas:11343) — len mín 4
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `color` | 11361 |

### 240 `Ignored` → `HandleIgnored` (Protocol.bas:11374)
Sin campos.

### 241 `CheckSlot` → `HandleCheckSlot` (Protocol.bas:11395) — len mín 4
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserName` | 11420 |
| 2 | u8 | `Slot` | 11421 |

### 242 `SinDuelo` → `HandleSinDuelo` (Protocol.bas:16763)
Sin campos.

### 243 `SinDeath` → `HandleSinDeath` (Protocol.bas:16749)
Sin campos.

### 244 `Duelo` → `HandleDuelo` (Protocol.bas:16671)
Sin campos.

### 245 `Death` → `HandleDeath` (Protocol.bas:16712)
Sin campos.

### 246 `SearchObj` → `HandleSearchObj` (Protocol.bas:9216) — len mín 3
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | str16 | `UserObj` | 9239 |

### 247 `Beta` → `HandleBeta` (Protocol.bas:16908)
| # | tipo | variable | línea |
|---|---|---|---|
| 1 | u8 | `arg` | 16914 |


## Servidor → Cliente (`ServerPacketID`)

Formato: `[u8 id][campos...]`. Se listan todas las rutinas que emiten el paquete (`Write*` escribe al buffer del usuario, `PrepareMessage*` arma un string para `SendData`).

### 0 `Logged`
- `WriteLoggedMessage` (Protocol.bas:12990)

### 1 `RemoveDialogs`
- `WriteRemoveAllDialogs` (Protocol.bas:13013)

### 2 `RemoveCharDialog`
- `PrepareMessageRemoveCharDialog` (Protocol.bas:16433)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `CharIndex` | 16441 |

### 3 `NavigateToggle`
- `WriteNavigateToggle` (Protocol.bas:13060)

### 4 `EquitateToggle`
- `WriteEquitateToggle` (Protocol.bas:13076)

### 5 `Disconnect`
- `WriteDisconnect` (Protocol.bas:13098)

### 6 `CommerceEnd`
- `WriteCommerceEnd` (Protocol.bas:13121)

### 7 `BankEnd`
- `WriteBankEnd` (Protocol.bas:13144)

### 8 `CommerceInit`
- `WriteCommerceInit` (Protocol.bas:13167)

### 9 `BankInit`
- `WriteBankInit` (Protocol.bas:13190)

### 10 `UserCommerceInit`
- `WriteUserCommerceInit` (Protocol.bas:13213)

### 11 `UserCommerceEnd`
- `WriteUserCommerceEnd` (Protocol.bas:13236)

### 12 `ShowBlacksmithForm`
- `WriteShowBlacksmithForm` (Protocol.bas:13259)

### 13 `ShowCarpenterForm`
- `WriteShowCarpenterForm` (Protocol.bas:13282)

### 14 `NPCSwing`
- `WriteNPCSwing` (Protocol.bas:13305)

### 15 `NPCKillUser`
- `WriteNPCKillUser` (Protocol.bas:13328)

### 16 `BlockedWithShieldUser`
- `WriteBlockedWithShieldUser` (Protocol.bas:13351)

### 17 `BlockedWithShieldOther`
- `WriteBlockedWithShieldOther` (Protocol.bas:13374)

### 18 `UserSwing`
- `WriteUserSwing` (Protocol.bas:13397)

### 19 `UpdateNeeded`
- `WriteUpdateNeeded` (Protocol.bas:13420)

### 20 `SafeModeOn`
- `WriteSafeModeOn` (Protocol.bas:13443)

### 21 `SafeModeOff`
- `WriteSafeModeOff` (Protocol.bas:13466)

### 22 `ResuscitationSafeOn`
- `WriteResuscitationSafeOn` (Protocol.bas:13489)

### 23 `ResuscitationSafeOff`
- `WriteResuscitationSafeOff` (Protocol.bas:13512)

### 24 `NobilityLost`
- `WriteNobilityLost` (Protocol.bas:13535)

### 25 `CantUseWhileMeditating`
- `WriteCantUseWhileMeditating` (Protocol.bas:13558)

### 26 `UpdateSta`
- `WriteUpdateSta` (Protocol.bas:13581)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `IIf(UserList(UserIndex).Stats.MinSta < 0, 0, UserList(UserIndex).Stats.MinSta)` | 13590 |

### 27 `UpdateMana`
- `WriteUpdateMana` (Protocol.bas:13607)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `IIf(UserList(UserIndex).Stats.MinMAN < 0, 0, UserList(UserIndex).Stats.MinMAN)` | 13616 |

### 28 `UpdateHP`
- `WriteUpdateHP` (Protocol.bas:13633)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `IIf(UserList(UserIndex).Stats.MinHP < 0, 0, UserList(UserIndex).Stats.MinHP)` | 13642 |

### 29 `UpdateGold`
- `WriteUpdateGold` (Protocol.bas:13659)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i32 | `UserList(UserIndex).Stats.GLD` | 13668 |

### 30 `UpdateExp`
- `WriteUpdateExp` (Protocol.bas:13685)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i32 | `UserList(UserIndex).Stats.Exp` | 13694 |

### 31 `ChangeMap`
- `WriteChangeMap` (Protocol.bas:13713)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `map` | 13722 |
  | 2 | i16 | `version` | 13723 |
  | 3 | str16 | `MapName` | 13724 |

### 32 `PosUpdate`
- `WritePosUpdate` (Protocol.bas:13741)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | u8 | `UserList(UserIndex).Pos.X` | 13750 |
  | 2 | u8 | `UserList(UserIndex).Pos.Y` | 13751 |

### 33 `NPCHitUser`
- `WriteNPCHitUser` (Protocol.bas:13770)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | u8 | `Target` | 13779 |
  | 2 | i16 | `damage` | 13780 |

### 34 `UserHitNPC`
- `WriteUserHitNPC` (Protocol.bas:13798)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i32 | `damage` | 13809 |

### 35 `UserAttackedSwing`
- `WriteUserAttackedSwing` (Protocol.bas:13827)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `UserList(attackerIndex).Char.CharIndex` | 13836 |

### 36 `UserHittedByUser`
- `WriteUserHittedByUser` (Protocol.bas:13856)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `attackerChar` | 13865 |
  | 2 | u8 | `Target` | 13866 |
  | 3 | i16 | `damage` | 13867 |

### 37 `UserHittedUser`
- `WriteUserHittedUser` (Protocol.bas:13887)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `attackedChar` | 13896 |
  | 2 | u8 | `Target` | 13897 |
  | 3 | i16 | `damage` | 13898 |

### 38 `ChatOverHead`
- `PrepareMessageChatOverHead` (Protocol.bas:16131)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | str16 | `Chat` | 16139 |
  | 2 | i16 | `CharIndex` | 16140 |
  | 3 | u8 | `color And &HFF` | 16143 |
  | 4 | u8 | `(color And &HFF00&) \ &H100&` | 16144 |
  | 5 | u8 | `(color And &HFF0000) \ &H10000` | 16145 |

### 39 `ConsoleMsg`
- `PrepareMessageConsoleMsg` (Protocol.bas:16159)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | str16 | `Chat` | 16167 |
  | 2 | u8 | `console` | 16168 |
  | 3 | u8 | `FontIndex` | 16169 |

### 40 `GuildChat`
- `PrepareMessageGuildChat` (Protocol.bas:16234)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | str16 | `Chat` | 16242 |

### 41 `ShowMessageBox`
- `WriteShowMessageBox` (Protocol.bas:13991)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | str16 | `message` | 14000 |
- `PrepareMessageShowMessageBox` (Protocol.bas:16255)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | str16 | `Chat` | 16263 |

### 42 `UserIndexInServer`
- `WriteUserIndexInServer` (Protocol.bas:14017)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `UserIndex` | 14026 |

### 43 `UserCharIndexInServer`
- `WriteUserCharIndexInServer` (Protocol.bas:14043)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `UserList(UserIndex).Char.CharIndex` | 14052 |

### 44 `CharacterCreate`
- `PrepareMessageCharacterCreate` (Protocol.bas:16467)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `CharIndex` | 16479 |
  | 2 | i16 | `body` | 16480 |
  | 3 | i16 | `Head` | 16481 |
  | 4 | u8 | `heading` | 16482 |
  | 5 | u8 | `X` | 16483 |
  | 6 | u8 | `Y` | 16484 |
  | 7 | i16 | `Weapon` | 16485 |
  | 8 | i16 | `Shield` | 16486 |
  | 9 | i16 | `helmet` | 16487 |
  | 10 | i16 | `FX` | 16488 |
  | 11 | i16 | `FXLoops` | 16489 |
  | 12 | str16 | `name` | 16490 |
  | 13 | u8 | `criminal` | 16491 |
  | 14 | u8 | `privileges` | 16492 |

### 45 `CharacterRemove`
- `PrepareMessageCharacterRemove` (Protocol.bas:16412)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `CharIndex` | 16420 |

### 46 `CharacterMove`
- `PrepareMessageCharacterMove` (Protocol.bas:16556)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `CharIndex` | 16564 |
  | 2 | u8 | `X` | 16565 |
  | 3 | u8 | `Y` | 16566 |

### 47 `ForceCharMove`
- `PrepareMessageForceCharMove` (Protocol.bas:16572)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | u8 | `Direccion` | 16580 |

### 48 `CharacterChange`
- `PrepareMessageCharacterChange` (Protocol.bas:16513)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `CharIndex` | 16524 |
  | 2 | i16 | `body` | 16525 |
  | 3 | i16 | `Head` | 16526 |
  | 4 | u8 | `heading` | 16527 |
  | 5 | i16 | `Weapon` | 16528 |
  | 6 | i16 | `Shield` | 16529 |
  | 7 | i16 | `helmet` | 16530 |
  | 8 | i16 | `FX` | 16531 |
  | 9 | i16 | `FXLoops` | 16532 |

### 49 `CharStatus`
- `PrepareMessageCharStatus` (Protocol.bas:16537)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `CharIndex` | 16541 |
  | 2 | i16 | `Priv` | 16542 |

### 50 `ObjectCreate`
- `PrepareMessageObjectCreate` (Protocol.bas:16388)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | u8 | `X` | 16396 |
  | 2 | u8 | `Y` | 16397 |
  | 3 | i16 | `GrhIndex` | 16398 |
  | 4 | str16 | `IIf(ObjData(ObjIndex).name <> "", ObjData(ObjIndex).name, "")` | 16399 |

### 51 `ObjectDelete`
- `PrepareMessageObjectDelete` (Protocol.bas:16338)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | u8 | `X` | 16346 |
  | 2 | u8 | `Y` | 16347 |

### 52 `BlockPosition`
- `WriteBlockPosition` (Protocol.bas:14276)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | u8 | `X` | 14285 |
  | 2 | u8 | `Y` | 14286 |
  | 3 | bool(u8) | `Blocked` | 14287 |
- `PrepareMessageBlockPosition` (Protocol.bas:16362)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | u8 | `X` | 16370 |
  | 2 | u8 | `Y` | 16371 |
  | 3 | bool(u8) | `Blocked` | 16372 |

### 53 `PlayMidi`
- `PrepareMessagePlayMidi` (Protocol.bas:16278)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | u8 | `midi` | 16286 |
  | 2 | i16 | `loops` | 16287 |

### 54 `PlayWave`
- `PrepareMessagePlayWave` (Protocol.bas:16210)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | u8 | `wave` | 16219 |
  | 2 | u8 | `X` | 16220 |
  | 3 | u8 | `Y` | 16221 |

### 55 `guildList`
- `WriteGuildList` (Protocol.bas:14356)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | str16 | `Tmp` | 14377 |

### 56 `AreaChanged`
- `WriteAreaChanged` (Protocol.bas:14394)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | u8 | `UserList(UserIndex).Pos.X` | 14403 |
  | 2 | u8 | `UserList(UserIndex).Pos.Y` | 14404 |

### 57 `PauseToggle`
- `PrepareMessagePauseToggle` (Protocol.bas:16299)

### 58 `RainToggle`
- `PrepareMessageRainToggle` (Protocol.bas:16317)

### 59 `CreateFX`
- `PrepareMessageCreateFX` (Protocol.bas:16185)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `CharIndex` | 16193 |
  | 2 | i16 | `FX` | 16194 |
  | 3 | i16 | `FXLoops` | 16195 |

### 60 `UpdateUserStats`
- `WriteUpdateUserStats` (Protocol.bas:14493)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `UserList(UserIndex).Stats.MaxHP` | 14502 |
  | 2 | i16 | `IIf(UserList(UserIndex).Stats.MinHP < 0, 0, UserList(UserIndex).Stats.MinHP)` | 14503 |
  | 3 | i16 | `UserList(UserIndex).Stats.MaxMAN` | 14504 |
  | 4 | i16 | `IIf(UserList(UserIndex).Stats.MinMAN < 0, 0, UserList(UserIndex).Stats.MinMAN)` | 14505 |
  | 5 | i16 | `UserList(UserIndex).Stats.MaxSta` | 14506 |
  | 6 | i16 | `IIf(UserList(UserIndex).Stats.MinSta < 0, 0, UserList(UserIndex).Stats.MinSta)` | 14507 |
  | 7 | i32 | `UserList(UserIndex).Stats.GLD` | 14508 |
  | 8 | u8 | `UserList(UserIndex).Stats.ELV` | 14509 |
  | 9 | i32 | `UserList(UserIndex).Stats.ELU` | 14510 |
  | 10 | i32 | `UserList(UserIndex).Stats.Exp` | 14511 |

### 61 `WorkRequestTarget`
- `WriteWorkRequestTarget` (Protocol.bas:14529)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | u8 | `Skill` | 14538 |

### 62 `ChangeInventorySlot`
- `WriteChangeInventorySlot` (Protocol.bas:14556)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | u8 | `Slot` | 14565 |
  | 2 | i16 | `ObjIndex` | 14576 |
  | 3 | str16 | `obData.name` | 14577 |
  | 4 | i16 | `UserList(UserIndex).Invent.Object(Slot).amount` | 14578 |
  | 5 | bool(u8) | `UserList(UserIndex).Invent.Object(Slot).Equipped` | 14579 |
  | 6 | i16 | `obData.GrhIndex` | 14580 |
  | 7 | u8 | `obData.OBJType` | 14581 |
  | 8 | i16 | `obData.MaxHIT` | 14582 |
  | 9 | i16 | `obData.MinHIT` | 14583 |
  | 10 | i16 | `obData.def` | 14584 |
  | 11 | f32 | `SalePrice(obData.Valor)` | 14585 |
  | 12 | u8 | `IIf(SexoPuedeUsarItem(UserIndex, ObjIndex) = True And FaccionPuedeUsarItem(UserIndex, ObjIndex) = True And ClasePuedeUsarItem(UserIndex, ObjIndex) = True, 1, 0)` | 14586 |

### 63 `ChangeBankSlot`
- `WriteChangeBankSlot` (Protocol.bas:14604)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | u8 | `Slot` | 14613 |
  | 2 | i16 | `ObjIndex` | 14620 |
  | 3 | str16 | `obData.name` | 14626 |
  | 4 | i16 | `UserList(UserIndex).BancoInvent.Object(Slot).amount` | 14627 |
  | 5 | i16 | `obData.GrhIndex` | 14628 |
  | 6 | u8 | `obData.OBJType` | 14629 |
  | 7 | i16 | `obData.MaxHIT` | 14630 |
  | 8 | i16 | `obData.MinHIT` | 14631 |
  | 9 | i16 | `obData.def` | 14632 |
  | 10 | i32 | `obData.Valor` | 14633 |

### 64 `ChangeSpellSlot`
- `WriteChangeSpellSlot` (Protocol.bas:14651)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | u8 | `Slot` | 14660 |
  | 2 | i16 | `UserList(UserIndex).Stats.UserHechizos(Slot)` | 14661 |
  | 3 | str16 ⚠ | `Hechizos(UserList(UserIndex).Stats.UserHechizos(Slot)).Nombre` | 14664 |
  | 4 | str16 ⚠ | `"(None)"` | 14666 |

### 65 `atributes`
- `WriteAttributes` (Protocol.bas:14684)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | u8 | `UserList(UserIndex).Stats.UserAtributos(eAtributos.Fuerza)` | 14693 |
  | 2 | u8 | `UserList(UserIndex).Stats.UserAtributos(eAtributos.Agilidad)` | 14694 |
  | 3 | u8 | `UserList(UserIndex).Stats.UserAtributos(eAtributos.Inteligencia)` | 14695 |
  | 4 | u8 | `UserList(UserIndex).Stats.UserAtributos(eAtributos.Carisma)` | 14696 |
  | 5 | u8 | `UserList(UserIndex).Stats.UserAtributos(eAtributos.Constitucion)` | 14697 |

### 66 `BlacksmithWeapons`
- `WriteBlacksmithWeapons` (Protocol.bas:14714)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `Count` | 14740 |
  | 2 | str16 ⚠ | `Obj.name` | 14745 |
  | 3 | i16 ⚠ | `Obj.LingH` | 14746 |
  | 4 | i16 ⚠ | `Obj.LingP` | 14747 |
  | 5 | i16 ⚠ | `Obj.LingO` | 14748 |
  | 6 | i16 ⚠ | `ArmasHerrero(validIndexes(i))` | 14749 |

### 67 `BlacksmithArmors`
- `WriteBlacksmithArmors` (Protocol.bas:14767)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `Count` | 14793 |
  | 2 | str16 ⚠ | `Obj.name` | 14798 |
  | 3 | i16 ⚠ | `Obj.LingH` | 14799 |
  | 4 | i16 ⚠ | `Obj.LingP` | 14800 |
  | 5 | i16 ⚠ | `Obj.LingO` | 14801 |
  | 6 | i16 ⚠ | `ArmadurasHerrero(validIndexes(i))` | 14802 |

### 68 `CarpenterObjects`
- `WriteCarpenterObjects` (Protocol.bas:14820)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `Count` | 14846 |
  | 2 | str16 ⚠ | `Obj.name` | 14851 |
  | 3 | i16 ⚠ | `Obj.Madera` | 14852 |
  | 4 | i16 ⚠ | `ObjCarpintero(validIndexes(i))` | 14853 |

### 69 `RestOK`
- `WriteRestOK` (Protocol.bas:14871)

### 70 `ErrorMsg`
- `PrepareMessageErrorMsg` (Protocol.bas:16619)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | str16 | `message` | 16627 |

### 71 `Blind`
- `WriteBlind` (Protocol.bas:14918)

### 72 `Dumb`
- `WriteDumb` (Protocol.bas:14941)

### 73 `ShowSignal`
- `WriteShowSignal` (Protocol.bas:14965)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | str16 | `ObjData(ObjIndex).texto` | 14974 |
  | 2 | i16 | `ObjData(ObjIndex).GrhSecundario` | 14975 |

### 74 `ChangeNPCInventorySlot`
- `WriteChangeNPCInventorySlot` (Protocol.bas:14995)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | u8 | `Slot` | 15011 |
  | 2 | str16 | `ObjInfo.name` | 15012 |
  | 3 | i16 | `Obj.amount` | 15013 |
  | 4 | f32 | `price` | 15014 |
  | 5 | i16 | `ObjInfo.GrhIndex` | 15015 |
  | 6 | i16 | `Obj.ObjIndex` | 15016 |
  | 7 | u8 | `ObjInfo.OBJType` | 15017 |
  | 8 | i16 | `ObjInfo.MaxHIT` | 15018 |
  | 9 | i16 | `ObjInfo.MinHIT` | 15019 |
  | 10 | i16 | `ObjInfo.def` | 15020 |

### 75 `ShowGuildFundationForm`
- `WriteShowGuildFundationForm` (Protocol.bas:15706)

### 76 `ParalizeOK`
- `WriteParalizeOK` (Protocol.bas:15729)

### 77 `ShowUserRequest`
- `WriteShowUserRequest` (Protocol.bas:15756)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | str16 | `details` | 15766 |

### 78 `TradeOK`
- `WriteTradeOK` (Protocol.bas:15783)

### 79 `BankOK`
- `WriteBankOK` (Protocol.bas:15806)

### 80 `ChangeUserTradeSlot`
- `WriteChangeUserTradeSlot` (Protocol.bas:15831)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `ObjIndex` | 15841 |
  | 2 | str16 | `ObjData(ObjIndex).name` | 15842 |
  | 3 | i32 | `amount` | 15843 |
  | 4 | i16 | `ObjData(ObjIndex).GrhIndex` | 15844 |
  | 5 | u8 | `ObjData(ObjIndex).OBJType` | 15845 |
  | 6 | i16 | `ObjData(ObjIndex).MaxHIT` | 15846 |
  | 7 | i16 | `ObjData(ObjIndex).MinHIT` | 15847 |
  | 8 | i16 | `ObjData(ObjIndex).def` | 15848 |
  | 9 | i32 | `SalePrice(ObjData(ObjIndex).Valor)` | 15849 |

### 81 `SendNight`
- `WriteSendNight` (Protocol.bas:15866)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | bool(u8) | `night` | 15875 |

### 82 `UpdateHungerAndThirst`
- `WriteUpdateHungerAndThirst` (Protocol.bas:15037)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | u8 | `UserList(UserIndex).Stats.MaxAGU` | 15046 |
  | 2 | u8 | `UserList(UserIndex).Stats.MinAGU` | 15047 |
  | 3 | u8 | `UserList(UserIndex).Stats.MaxHam` | 15048 |
  | 4 | u8 | `UserList(UserIndex).Stats.MinHam` | 15049 |

### 83 `MiniStats`
- `WriteMiniStats` (Protocol.bas:15067)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i32 | `UserList(UserIndex).Faccion.CiudadanosMatados` | 15077 |
  | 2 | i32 | `UserList(UserIndex).Faccion.RenegadosMatados` | 15078 |
  | 3 | i32 | `UserList(UserIndex).Faccion.RepublicanosMatados` | 15079 |
  | 4 | i32 | `UserList(UserIndex).Faccion.ArmadaMatados` | 15081 |
  | 5 | i32 | `UserList(UserIndex).Faccion.CaosMatados` | 15082 |
  | 6 | i32 | `UserList(UserIndex).Faccion.MilicianosMatados` | 15083 |
  | 7 | i32 | `UserList(UserIndex).Stats.UsuariosMatados` | 15086 |
  | 8 | i16 | `UserList(UserIndex).Stats.NPCsMuertos` | 15088 |
  | 9 | u8 | `UserList(UserIndex).Clase` | 15090 |
  | 10 | u8 | `UserList(UserIndex).Raza` | 15091 |
  | 11 | u8 | `UserList(UserIndex).genero` | 15092 |
  | 12 | i16 | `UserList(UserIndex).Stats.SkillPts` | 15094 |

### 84 `AddForumMsg`
- `WriteAddForumMsg` (Protocol.bas:15114)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | str16 | `title` | 15123 |
  | 2 | str16 | `message` | 15124 |

### 85 `ShowForumForm`
- `WriteShowForumForm` (Protocol.bas:15141)

### 86 `ShowCorreo`
- `WriteShowCorreo` (Protocol.bas:15157)

### 87 `SetInvisible`
- `PrepareMessageSetInvisible` (Protocol.bas:16106)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `CharIndex` | 16115 |
  | 2 | bool(u8) | `invisible` | 16116 |

### 88 `MeditateToggle`
- `WriteMeditateToggle` (Protocol.bas:15205)

### 89 `BlindNoMore`
- `WriteBlindNoMore` (Protocol.bas:15228)

### 90 `DumbNoMore`
- `WriteDumbNoMore` (Protocol.bas:15251)

### 91 `SendSkills`
- `WriteSendSkills` (Protocol.bas:15274)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | u8 ⚠ | `UserList(UserIndex).Stats.UserSkills(i)` | 15287 |

### 92 `TrainerCreatureList`
- `WriteTrainerCreatureList` (Protocol.bas:15306)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | str16 | `str` | 15326 |

### 93 `guildNews`
- `WriteGuildNews` (Protocol.bas:15346)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | str16 | `guildNews` | 15359 |
  | 2 | str16 | `Tmp` | 15369 |
  | 3 | str16 | `Tmp` | 15380 |

### 94 `OfferDetails`
- `WriteOfferDetails` (Protocol.bas:15398)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | str16 | `details` | 15410 |

### 95 `Pong`
- `WritePong` (Protocol.bas:16058)

### 96 `UpdateTagAndStatus`
- `PrepareMessageUpdateTagAndStatus` (Protocol.bas:16595)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `UserList(UserIndex).Char.CharIndex` | 16605 |
  | 2 | bool(u8) | `isCriminal` | 16606 |
  | 3 | str16 | `Tag` | 16607 |

### 97 `SpawnList`
- `WriteSpawnList` (Protocol.bas:15893)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | str16 | `Tmp` | 15913 |

### 98 `ShowSOSForm`
- `WriteShowSOSForm` (Protocol.bas:15930)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | str16 | `Tmp` | 15950 |

### 99 `ShowMOTDEditionForm`
- `WriteShowMOTDEditionForm` (Protocol.bas:15968)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | str16 | `currentMOTD` | 15978 |

### 100 `ShowGMPanelForm`
- `WriteShowGMPanelForm` (Protocol.bas:15995)

### 101 `UserNameList`
- `WriteUserNameList` (Protocol.bas:16020)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | str16 | `Tmp` | 16041 |

### 102 `AddPJ`
- `WriteAddPj` (Protocol.bas:16845)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | u8 | `index` | 16868 |
  | 2 | str16 | `NameUser` | 16869 |
  | 3 | i16 | `Head` | 16870 |
  | 4 | i16 | `body` | 16871 |
  | 5 | u8 | `casco` | 16872 |
  | 6 | u8 | `Weapon` | 16873 |
  | 7 | u8 | `Shield` | 16874 |
  | 8 | u8 | `Nivel` | 16875 |
  | 9 | i16 | `asd2` | 16876 |
  | 10 | u8 | `Clase` | 16877 |
  | 11 | u8 | `color` | 16878 |

### 103 `ShowAccount`
- `WriteShowAccount` (Protocol.bas:16834)

### 104 `AlianceProposalsList`
- `WriteAlianceProposalsList` (Protocol.bas:15428)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | str16 | `Tmp` | 15449 |

### 105 `PeaceProposalsList`
- `WritePeaceProposalsList` (Protocol.bas:15467)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | str16 | `Tmp` | 15488 |

### 106 `CharacterInfo`
- `WriteCharacterInfo` (Protocol.bas:15519)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | str16 | `charName` | 15532 |
  | 2 | u8 | `race` | 15533 |
  | 3 | u8 | `Class` | 15534 |
  | 4 | u8 | `gender` | 15535 |
  | 5 | u8 | `level` | 15537 |
  | 6 | i32 | `gold` | 15538 |
  | 7 | i32 | `bank` | 15539 |
  | 8 | i32 | `reputation` | 15540 |
  | 9 | str16 | `previousPetitions` | 15542 |
  | 10 | str16 | `currentGuild` | 15543 |
  | 11 | str16 | `previousGuilds` | 15544 |
  | 12 | bool(u8) | `RoyalArmy` | 15546 |
  | 13 | bool(u8) | `CaosLegion` | 15547 |
  | 14 | i32 | `citicensKilled` | 15549 |
  | 15 | i32 | `criminalsKilled` | 15550 |

### 107 `GuildLeaderInfo`
- `WriteGuildLeaderInfo` (Protocol.bas:15571)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | str16 | `Tmp` | 15593 |
  | 2 | str16 | `Tmp` | 15604 |
  | 3 | str16 | `guildNews` | 15607 |
  | 4 | str16 | `Tmp` | 15618 |

### 108 `GuildDetails`
- `WriteGuildDetails` (Protocol.bas:15648)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | str16 | `GuildName` | 15664 |
  | 2 | str16 | `founder` | 15665 |
  | 3 | str16 | `foundationDate` | 15666 |
  | 4 | str16 | `leader` | 15667 |
  | 5 | str16 | `URL` | 15668 |
  | 6 | i16 | `memberCount` | 15670 |
  | 7 | bool(u8) | `electionsOpen` | 15671 |
  | 8 | str16 | `alignment` | 15673 |
  | 9 | i16 | `enemiesCount` | 15675 |
  | 10 | i16 | `AlliesCount` | 15676 |
  | 11 | str16 | `antifactionPoints` | 15678 |
  | 12 | str16 | `temp` | 15687 |
  | 13 | str16 | `guildDesc` | 15689 |

### 109 `Fuerza`
- `WriteFuerza` (Protocol.bas:16894)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | u8 | `UserList(UserIndex).Stats.UserAtributos(1)` | 16897 |

### 110 `Agilidad`
- `WriteAgilidad` (Protocol.bas:16888)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | u8 | `UserList(UserIndex).Stats.UserAtributos(2)` | 16891 |

### 111 `ParticleCreate`
- `PrepareMessageDestParticle` (Protocol.bas:16653)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | u8 | `X` | 16656 |
  | 2 | u8 | `Y` | 16657 |

### 112 `CharParticleCreate`
- `PrepareMessageCreateCharParticle` (Protocol.bas:16644)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `Particle` | 16647 |
  | 2 | i16 | `CharIndex` | 16648 |
- `WriteCreateCharParticle` (Protocol.bas:16900)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `Particle` | 16903 |
  | 2 | i16 | `life` | 16904 |
  | 3 | i16 | `CharIndex` | 16905 |

### 113 `DestParticle`
- `PrepareMessageCreateParticle` (Protocol.bas:16634)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | u8 | `X` | 16637 |
  | 2 | u8 | `Y` | 16638 |
  | 3 | i16 | `Particle` | 16639 |

### 114 `DestCharParticle`
- `PrepareMessageDestCharParticle` (Protocol.bas:16662)

  | # | tipo | expresión | línea |
  |---|---|---|---|
  | 1 | i16 | `Particle` | 16665 |
  | 2 | i16 | `CharIndex` | 16666 |
