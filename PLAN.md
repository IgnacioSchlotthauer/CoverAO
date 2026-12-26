# Plan de migración del servidor CoverAO (VB6 → Rust)

Convenciones: `[ ]` pendiente, `[x]` hecho y probado, `[~]` parcial, `[B]` BLOQUEADO (motivo en
MIGRATION_LOG.md). "Dep:" = tareas de las que depende. "Hecho cuando:" = criterio de terminado.
Regla general para cada tarea: `cargo build`, `cargo test` y `cargo clippy -- -D warnings`
pasan en `server-rs/`, y se commitea con `fase-N: descripción`.

Rama: ver MIGRATION_LOG.md (decisión D-001).

---

## Fase 0 – Relevamiento y plan
- [x] 0.1 Inventario de `Servidor/` → `docs-migracion/INVENTARIO.md`
- [x] 0.2 Protocolo (248 paquetes C→S, 115 S→C) → `docs-migracion/PROTOCOLO.md`
- [x] 0.3 Formatos (INI x2 semánticas, .csm, charfiles, cuentas, clanes) → `docs-migracion/FORMATOS.md`
- [x] 0.4 Fórmulas con `archivo:línea` → `docs-migracion/FORMULAS.md` (+ `formulas/*.md`)
- [x] 0.5 Este plan + `MIGRATION_LOG.md`

## Fase 1 – Esqueleto
- [x] 1.1 Workspace `server-rs/` con crates `vb6compat`, `ao-data`, `ao-protocol`, `ao-game`, `ao-server`.
  Hecho cuando: compila vacío, clippy limpio.
- [x] 1.2 `server.toml` (ruta de datos, puerto 7666 por defecto, flags de compatibilidad, overrides
  de intervalos) + carga con serde. Dep: 1.1. Hecho cuando: test que parsea el ejemplo.
- [x] 1.3 Logging con `tracing` (stdout + archivo diario con `[log] dir`, D-058). Dep: 1.1.
- [x] 1.4 Copiar scripts de extracción (`tools/proto_extract.py`, `tools/csm_check.py`) a `server-rs/tools/`.

### vb6compat (Dep: 1.1) — cada ítem con tests de valores conocidos
- [x] V.1 `Integer`/`Long`/`Byte` checked ops que devuelven `Err(Overflow)` (error 6) + helpers.
- [x] V.2 `CInt`/`CLng`/`CByte` (redondeo bancario, rango, error 6), `Int`, `Fix`, `Round`.
- [x] V.3 `\` (división entera con redondeo previo de operandos), `/`, `Mod` (signo del dividendo, redondeo previo).
- [x] V.4 `Rnd`/`Randomize` (LCG 24 bits: `x = (x*&H43FD43FD + &HC39EC3) And &HFFFFFF`, semilla inicial &H50000) y `RandomNumber` (Matematicas.bas:49).
- [x] V.5 Strings 1-indexadas: `Mid$`, `Left$`, `Right$`, `InStr`, `UCase$`/`LCase$` (Latin-1), `Trim$`, `Len`, `ReadField` (General.bas).
- [x] V.6 `Val()` exacto (espacios intermedios, &H, exponentes), `Str$`, `CStr` de números.
- [x] V.7 Conversión Windows-1252 ↔ String (encoding_rs) para red y archivos.
- [x] V.8 INI estilo `GetPrivateProfileString`/`WritePrivateProfileString` (lectura y escritura in-place).
- [x] V.9 INI estilo `clsIniReader` (mismo quicksort + búsqueda binaria; sección faltante ⇒ "0").
- [x] V.10 Resolución de rutas case-insensitive.
- [x] V.11 Arrays con límites declarados (`VbArray<T>` con lbound/ubound, índice fuera ⇒ error 9).
- [x] V.12 `Boolean` numérico (-1/0), `IIf`, comparaciones de strings binarias (UTF-16).
- [x] V.13 `GetTickCount` (u32 ms envolvente, como Long con signo).

## Fase 2 – Datos (Dep: vb6compat V.7–V.10)
- [x] 2.1 `Server.ini` → `ServerIni` (todos los campos de LoadSini). Test: valores reales.
- [x] 2.2 Mapas `.csm` (1..NumMaps) → `MapData`/`MapInfo` + `mapaN.dat`. Test: los 851 cargan;
  conteos de bloqueados/NPCs/TE del mapa 1 y 2 coinciden con lo leído a mano.
- [x] 2.3 `obj.dat` (con decodificación UTF-16) → `ObjData` completo. Test: NumObjs, 5 objetos puntuales.
- [x] 2.4 `NPCs.dat` → plantillas de NPC (OpenNPC, completado en `ao-game/src/npc.rs`). Test: 278 secciones, 3 NPCs puntuales.
  Hecho: lector `clsIniReader` (`GameData.npcs_dat`). `OpenNPC` escribe directo sobre `Npclist`,
  así que se porta en `ao-game` junto con el tipo `npc` (Fase 4/5.3) con sus tests.
- [x] 2.5 `Hechizos.dat` → `tHechizo`. Test: NumeroHechizos y 3 hechizos puntuales.
- [x] 2.6 `Balance.dat`, `Ciudades.dat`, `Head.dat`, herrería/carpintería, `Invokar.dat`,
  `Help.dat`, `Motd.ini`, `BanIps.dat`, `NombresInvalidos.txt`, `consultas.dat`, `triggers.dat`.
  (`Head.dat` y `triggers.dat` no los lee el servidor; `Help.dat`/`consultas.dat`/`AreasStats.dat`
  se leen en tiempo de juego con GetVar y se portan con su módulo.)
- [x] 2.7 Charfiles: carga (`LoadUserInit`+`LoadUserStats`) y guardado (`SaveUser`) con semántica
  WriteVar. Test de ida y vuelta: cargar los 19 .chr reales, guardarlos en un temp, recargarlos ⇒ iguales;
  y diff textual mínimo vs original.
- [x] 2.8 Cuentas `.cnt` (crear, conectar, AddUserInAccount, IsPJOfAccount). Test ida y vuelta.
- [x] 2.9 Clanes `guilds/` (carga LoadGuildsDB + escritura; resto en `clan.rs`, 5.10). Test con datos reales.
  Hecho: `LoadGuildsDB` (encabezados). El resto de clsClan lee/escribe con GetVar en tiempo de
  juego y va con 5.10.
- [x] 2.10 Test global: cargar TODO `Servidor/` sin errores.

## Fase 3 – Protocolo (Dep: V.7)
- [x] 3.1 `ByteQueue` equivalente a clsByteQueue (capacidad 10240, NOT_ENOUGH_DATA/SPACE, strings i16).
- [x] 3.2 IDs de `ClientPacket` (248) y `ServerPacket` (115) con los mismos valores (`id()`).
- [x] 3.3 Decodificación de los 248 paquetes cliente (estructura `ClientPacket`), con chequeos de
  longitud mínima idénticos a los handlers. Test: round-trip de todos + bytes de ejemplo.
- [x] 3.4 Codificación de los 115 paquetes servidor (`ServerPacket`). Test: bytes exactos derivados
  del VB6 (p.ej. `ChatOverHead` con color RGB partido en 3 bytes).
- [x] 3.5 Sin cifrado/checksum (verificado: `SeguridadAlkon` no compilado). Documentado.

## Fase 4 – Servidor mínimo jugable (Dep: 2.x, 3.x)
- [x] 4.1 Red tokio: listener, slots de usuario (1..MaxUsers), buffers in/out, cierre. BanIps al
  aceptar y "servidor lleno". (Anti-flood SecurityIp: ver 6.2.)
- [x] 4.2 Game loop single-thread (como VB6) con canal de eventos de red y timers `GameTimer`
  (40 ms) y `PasarSegundo` (1000 ms). Resto de timers de frmMain: con sus módulos en Fase 5/6.
- [x] 4.3 Cuentas: ConnectAccount / CreateNewAccount.
- [x] 4.4 Login (`ConnectUser`) y creación de PJ (`ConnectNewUser`) fieles.
- [x] 4.5 Áreas (ModAreas) + MakeUserChar/EraseUserChar/CharacterMove + NPCs visibles.
- [x] 4.6 Movimiento (`MoveUserChar`, `LegalPos`, tile exits/warps con `DoTileEvents`).
  (Warp de mascotas: hecho en 5.13.)
- [x] 4.7 Chat: Talk (normal/gritar/global), Whisper.
- [x] 4.8 Salida (`/SALIR` con cuenta regresiva, desconexión, guardado, `Logged=0`).
- [x] 4.9 Test de integración (`crates/ao-server/tests/fake_client.rs`): cliente falso crea
  cuenta, crea PJ, camina y habla; un segundo cliente lo ve aparecer, hablar y moverse.

## Fase 5 – Lógica de juego (un commit por sub-fase; cada fórmula con test citando archivo:línea)
- [x] 5.1 Combate cuerpo a cuerpo y a distancia (SistemaCombate.bas). Dep: 4.x.
  (`combate.rs`; handlers Attack/CombatModeToggle/SafeToggle/ResuscitationSafeToggle. El
  disparo con arco llega por `WorkLeftClick` en 5.9.)
- [x] 5.2 Hechizos (modHechizos.bas). Dep: 5.1. (`hechizos.rs`, `LookatTile` en `gamelogic.rs`,
  títulos en `facciones.rs`; handlers CastSpell/LeftClick/SpellInfo/MoveSpell y WorkLeftClick
  para Proyectiles y Magia. `NpcLanzaSpellSobre*` quedan listos para la IA de 5.3.)
- [x] 5.3 NPCs e IA (AI_NPC.bas, MODULO_NPCs.bas, PathFinding.bas, praetorians.bas). Dep: 5.1, 5.2.
  (`ai_npc.rs`, `pathfinding.rs`; timers TIMER_AI/npcataca en `net.rs`. Pretorianos no
  portados: no existen en NPCs.dat, D-028. Test de humo `ao-server/tests/ia_npc.rs`.)
- [x] 5.4 Muerte/resurrección. Dep: 5.1. (`muerte.rs`: UserDie, MuereNpc, DarVida,
  RevivirUsuario, reputación y expulsiones de facción. La resurrección por hechizo va en 5.2.)
- [x] 5.5 Inventario, equipamiento, objetos (InvUsuario.bas). Dep: 4.x. (`inv.rs`; handlers
  PickUp/Drop/UseItem/EquipItem.)
- [x] 5.6 Skills, experiencia, niveles (CheckUserLevel, SubirSkill). Dep: 5.1. (`niveles.rs`;
  ModifySkills/asignación de skillpoints queda para 5.15.)
- [x] 5.7 Comercio NPC y entre usuarios. Dep: 5.5. Hecho: `comercio.rs` (Comercio.bas,
  mdlCOmercioConUsuario.bas y handlers CommerceStart/Buy/Sell/End, UserCommerceOffer/Ok/Reject/End),
  `logs.rs` (LogDesarrollo, logVentaCasa, Ban). Tests de precios, comercio seguro en el cliente
  falso y compra/venta a un NPC real (`tests/comercio_banco.rs`).
- [x] 5.8 Banco. Dep: 5.5. Hecho: `banco.rs` (modBanco.bas, BankStart/End/Deposit/ExtractItem,
  BankDepositGold/ExtractGold, `SendUserBovedaTxt` para /BOV). Test sobre un banquero real.
- [x] 5.9 Trabajo (minería, tala, pesca, fundición, herrería, carpintería, domar, robar, ocultarse, navegar, montar). Dep: 5.5, 5.6.
  Hecho: `oficios.rs` (resto de Trabajo.bas + handlers Work, CraftBlacksmith/Carpenter, Meditate y
  las ramas de oficio de WorkLeftClick), `acciones.rs` (Acciones.bas: DoubleClick, puertas, carteles,
  foros/ForumPost, correo, fogatas, NPC tipo 18). Tests: fórmulas, puerta y herrería sobre datos
  reales, meditar/ocultarse/robar en el cliente falso. Pendiente para 5.15: llamar `DoMeditar`,
  `DoPermanecerOculto` y `LimpiarMundo` desde los timers.
- [x] 5.10 Clanes. Dep: 2.9.
  Hecho: `clan.rs` (clsClan.cls: archivos `guilds\guildsinfo.inf`, `-members.mem`,
  `-solicitudes.sol`, `-propositions.pro`, `-relaciones.rel`, `-votaciones.vot` en `save_dir`) y
  `guilds.rs` (modGuilds.bas completo + handlers RequestGuildLeaderInfo, CreateNewGuild,
  ClanCodexUpdate, 44–64, GuildLeave, GuildMessage, GuildOnline, GuildVote, GuildFundate,
  GuildMemberList). Enganches: ConnectUser (m_ConectarMiembroAClan, SendGuildNews,
  a_ObtenerRechazoDeChar), ResetUserSlot (ResetGuildInfo), SendData ToGuildMembers/ToDiosesYclan,
  RefreshCharStatus/MakeUserChar (tag del clan), CheckUserLevel (expulsión a nivel 25). Tests:
  helpers puros y `tests/clanes.rs` (fundar, aspirar, aceptar, guerra/paz, salir, recarga).
  Pendiente: GM `GuildOnlineMembers` (161), `GuildBan` (186), `CloseGuild` (208),
  `RemoveCharFromGuild` (211), `ShowGuildMessages` (218) van con 5.14 (`gm_escucha_clan` ya está);
  `m_ValidarPermanencia` (tPiqueteC), `v_RutinaElecciones` (DoBackUp) y los usos de
  `GuildFounder`/`GuildAlignment` en ModFacciones quedaron conectados al mergear (5.11/5.15b).
- [x] 5.11 Facciones. Dep: 5.1.
  Hecho: `facciones.rs` (EnlistarCaos/Milicia/ArmadaReal, Recompensa*, tablas matados*,
  vestimentas por clase/raza) + handlers 81 Enlist, 82 Information, 83 Reward, 105 LeaveFaction.
  Test `tests/facciones.rs`. El chequeo de fundador de clan neutro y la expulsión del clan neutro
  usan `modGuilds` desde el merge de 5.10.
- [x] 5.12 Party. Dep: 5.6.
  Hecho: `party.rs` (clsParty + mdParty completos, `World::parties`), handlers 86-88, 91, 94,
  110-112; `ObtenerExito`/`ActualizarSumaNivelesElevados`/`CantMiembros` conectados en combate,
  muerte y niveles; `SalirDeParty` y `DoAdminInvisible` al cerrar el usuario. Test `tests/party.rs`.
- [x] 5.13 Mascotas. Dep: 5.3.
  Hecho: `mascotas.rs` (WarpMascotas real, TiempoInvocacion, Expresar, handlers 35 Train,
  69 PetStand, 70 PetFollow, 71 TrainList + WriteTrainerCreatureList). Test `tests/mascotas.rs`.
  (`tiempo_invocacion` se llama desde el GameTimer desde 5.15a.)
- [x] 5.14 Comandos de GM (~130 paquetes). Dep: casi todo.
  - [x] 5.14a GM 114-175. Hecho: `gm_a.rs` (GMMessage..AcceptChaosCouncilMember: 62 handlers,
    más FindLegalPos, BanCharacter/UnBan, LogGM, SendUser*Txt*, DoFollow, ResetNpcInv,
    ItemNoEsDeMapa, EnviarSpawnList) y `ayuda.rs` (cCola). Test `tests/gm_a.rs`.
  - [x] 5.14b GM 176-238: `gm_b.rs` (ItemsInTheFloor … ResetAutoUpdate, CloseGuild 208,
    GuildBan 186, BanIP/UnbanIP, MOTD, MODMAPINFO, reloads, /APAGAR con apagado del loop de red).
    Hecho: test `tests/gm_b.rs`. Centinela conectado (D-056); DumpIPTables/ShowServerForm sin efecto (D-054).
- [x] 5.15 Resto: timers de efectos (hambre/sed/regeneración/veneno/frío/lluvia), centinela,
  encuestas, foro, correo, duelos/death, apuestas, MOTD, estadísticas, worldsave/backup.
  - [x] 5.15a GameTimer por usuario: `efectos.rs` (EfectoParalisisUser, EfectoCegueEstu,
    EfectoLava, EfectoFrio, EfectoVeneno, EfectoInvisibilidad, DuracionPociones, HambreYSed,
    Sanar, RecStamina, Intemperie, EfectoLluvia, fin de descanso) + DoMeditar,
    DoPermanecerOculto, TiempoInvocacion y DoResucitar llamados desde `game_timer`.
    Test `tests/efectos.rs`.
  - [x] 5.15b Timers de minuto/FX: `worldsave.rs` (AutoSave: DoBackUp/WorldSave/GrabarMapa/
    BackUPnPc cada `MinutosWs`, ReSpawnOrigPosNpcs + LimpiarMundo cada 16 min, PurgarPenas,
    Encarcelar, CheckIdleUser, numusers.log; tPiqueteC; FX con sonidos de mapa; KillLog) y
    timers en `net.rs`. tLluvia/tLluviaEvent no se habilitan nunca en el original (R-065).
    Test `tests/worldsave.rs`. `v_RutinaElecciones` en DoBackUp y `m_ValidarPermanencia` en
    tPiqueteC conectados tras el merge de 5.10.
  - [x] 5.15c Centinela: `centinela.rs` (CallUserAttention cada 5 s desde `auditoria_timer`,
    PasarMinutoCentinela en AutoSave, ResetCentinelaInfo en DoBackUp, CentinelaUserLogout en
    CloseSocket, CentinelaSendClave en LookatTile, paquete 92). Test `tests/centinela.rs`.
  - [x] 5.15d Resto de comandos de usuario (`usercmds.rs`): IDs 14, 25, 34, 68, 72, 74-78, 84,
    85, 89, 95-99, 101-104, 108, 113 y 239-247 (incluye `cCola` de ayuda en `ayuda.rs`,
    `ConsultasPopulares`, apuestas, duelos/deathmatch, `/BUSCAR`, `/SLOT`, Beta). Test
    `tests/usercmds.rs`.

## Fase 6 – Robustez
- [x] 6.1 Validación de paquetes (igual o más estricta), límite de buffer de entrada 10240.
  Decodificación con NotEnoughData/ID desconocido ⇒ CloseSocket; test `tests/fuzz.rs`
  (miles de paquetes al azar como usuario y GM, sin pánicos).
- [x] 6.2 Anti-flood equivalente (SecurityIp D-038 + intervalos por acción de modNuevoTimer +
  IdleLimit/IntervaloParaConexion).
- [x] 6.3 Guardado periódico (IntervaloWS) y al cerrar; apagado limpio SIGTERM/Ctrl+C (D-039).
- [x] 6.4 Manejo de desconexiones abruptas (Closed/ReadError ⇒ CerrarUsuario, igual que wskapiAO).
- [x] 6.5 Test de carga: 200 clientes falsos 5 min moviéndose y peleando sin pánicos (medir CPU/RAM).
  Hecho: `tools/loadtest.sh` (D-059); 200/200, 0 cortes, 0 pánicos, CPU media 8 % de un núcleo,
  RSS 282 MiB (`server-rs/deploy/medicion-carga-200.txt`).

## Fase 7 – Despliegue
- [x] 7.1 Dockerfile multi-stage (`server-rs/Dockerfile`; build, arranque, login, guardado y
  `docker stop` probados).
- [x] 7.2 systemd + `deploy/install-ubuntu.sh` (usuario sin privilegios, ufw, logrotate, backup cron).
  Probado en contenedor Ubuntu 24.04 con systemctl simulado y `--sin-ufw`; falta un VPS real.
- [x] 7.3 Instrucciones Windows (`server-rs/deploy/WINDOWS.md`).
- [x] 7.4 `deploy/COSTOS.md` con mediciones reales.
- [x] 7.5 `deploy/CLIENTE.md` (IP/puerto fijos en `frmConnect.frm` Form_Load; portproxy sin recompilar).

## Fase 8 (opcional) – Cliente Rust
- [x] 8.1 Planificar (Fases 0–7 terminadas). Plan:
  Cliente VB6: ~65 000 líneas en `.bas` y 89 formularios. Usa DirectX 8 (`dx8vb.dll`), Winsock
  (`MSWINSCK.OCX`/`CSWSK32.OCX`) y OCX de interfaz. Recursos: `Cliente/Graficos/*.bmp` (2363
  archivos, 316 MB), `Recursos/` (`Graficos.iao`, `Mapas.iao`, mapas `.csm`, `WAV/`) e
  `Init/*.ind` (`graficos.ind`, `cabezas.ind`, `personajes.ind`, `fxs.ind`, `armas.dat`,
  `escudos.dat`, `Cascos.ind`).
  Crate nuevo `ao-client` en `server-rs/` (sin tocar los crates del servidor salvo reutilizar
  `ao-protocol`, `ao-data` y `vb6compat` como dependencias de sólo lectura). Ventana y render 2D
  con `winit` + `wgpu` (o `macroquad`), audio con `rodio`.
  - [x] 8.2 Parsers de recursos del cliente: `graficos.ind` (Grh y animaciones), `cabezas.ind`,
    `personajes.ind`, `fxs.ind`, armas/escudos/cascos y BMP con color key. Test: conteos y valores
    puntuales contra el código de carga de `Cliente/Codigo` (`CargarGrhData`, `CargarCabezas`, …).
  - [x] 8.3 Mapas del cliente (`.csm` de `Recursos/`, capas 1-4 y triggers) reutilizando el
    parser de `ao-data` si el formato coincide. Test: mapa 1 contra el servidor.
  - [x] 8.4 Motor de tiles (`TileEngine.bas`): cámara de 17×13, capas, personajes y animaciones a
    la velocidad del original, sin interfaz. Test: captura del mapa 1 comparada a ojo.
  - [x] 8.5 Red: conexión, cuenta, crear y elegir personaje, `Protocol.bas` del cliente (handlers
    de los 115 paquetes servidor→cliente) sobre `ao-protocol`. Test contra `ao-server` local.
  - [x] 8.6 Interfaz mínima jugable: consola, inventario, hechizos, stats, teclas de
    `BindKeys.bin`. Después: comercio, banco, clanes, party y formularios de GM.
  - [x] 8.7 Sonido y música (`WAV/`, MIDI) y partículas (`Particles.ini`).
  Criterio de terminado de cada ítem: test o captura documentada y `cargo test`/`clippy` en verde.
  Hecho: es el cliente que usan los jugadores (`ao-client`, con macroquad), con la interfaz clásica
  y parches automáticos. Detalle en `docs-migracion/CLIENTE-RUST.md` y las entradas C-xxx de
  `MIGRATION_LOG.md`.
