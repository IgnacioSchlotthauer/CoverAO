# MIGRATION_LOG

Decisiones, dudas, diferencias detectadas con el original y bloqueos. Formato: `D-xxx` decisión,
`R-xxx` rareza del original (se replica salvo que se indique), `B-xxx` bloqueo.

## Decisiones

- **D-001 Rama.** La consigna pide trabajar en `rust-migration`; el entorno donde corre esta sesión
  sólo permite publicar en `claude/sweet-lovelace-ym0n01`. Se trabaja y commitea en
  `claude/sweet-lovelace-ym0n01` (que cumple el rol de `rust-migration`); para tener la rama con
  el nombre pedido basta `git branch rust-migration origin/claude/sweet-lovelace-ym0n01`.
- **D-002 Sin cifrado.** `SERVER.VBP` compila con `CondComp="UsarQueSocket = 1 : ConUpTime = 1"`;
  `SeguridadAlkon` no está definido, así que no hay cifrado ni checksum. `Encriptar=1` y
  `CrcSubKey` de Server.ini no tienen efecto. El port no implementa cifrado.
- **D-003 Rutas case-insensitive.** Windows no distingue mayúsculas; el código pide `Mapa1.csm`,
  `Obj.dat`, `Ciudades.dat` y en disco hay `mapa1.csm`, `obj.dat`, `Ciudades.Dat`. El port
  resuelve cada ruta buscando sin distinguir mayúsculas.
- **D-004 obj.dat en UTF-16.** `Servidor/Dat/obj.dat` está en UTF-16LE con BOM. El VB6 lo lee con
  `clsIniReader` (`Line Input` ANSI), lo que en Windows real no funcionaría (probablemente el
  servidor en producción tenía una versión ANSI y el archivo se convirtió al subirlo). El port
  detecta BOM UTF-16/UTF-8 y decodifica; sin BOM usa Windows-1252. No se modifica el archivo.
- **D-005 Errores de runtime VB6.** El proyecto compila con chequeos de overflow y de límites
  activos (`OverflowCheck=0`/`BoundsCheck=0` en el .vbp = casillas "Remove…" desmarcadas). Un
  desborde de Integer lanza error 6, que normalmente atrapa el `On Error` de la rutina (muchas
  usan `On Error Resume Next` o `GoTo Errhandler` con log). Estrategia: `vb6compat` ofrece
  aritmética "checked" que devuelve `Err(VbError::Overflow)`; cada rutina portada propaga el
  error hasta el punto equivalente al `On Error` del original y hace lo mismo que él (abortar la
  rutina y loguear, o continuar con la siguiente sentencia). Donde el efecto sobre el juego sea
  nulo se simplifica y se documenta en el código.
- **D-006 RNG.** No hay `Randomize` en todo el servidor ⇒ `Rnd` arranca siempre en la semilla
  por defecto de VB6. El port implementa el LCG de VB6 exacto con la misma semilla inicial; la
  secuencia sólo coincidirá si el orden de eventos coincide (imposible en general por timing),
  pero la distribución y los rangos de `RandomNumber` son idénticos.
- **D-007 Backdoors y cheats del original (se replican, desactivables).** Ver R-001/R-002. Como
  la consigna permite ser "igual o más estricto" en validación, se agregan flags en
  `server.toml` (`compat.master_password_enabled`, `compat.beta_packet_enabled`) con default
  **igual al original (activados)** y se recomienda desactivarlos en producción.

- **D-008 Locale numérico.** El servidor corría en Windows con configuración regional española
  (separador decimal `,`). `Val()` no depende del locale (siempre `.`), pero `CInt("..")`/
  `CLng("..")`/`CDbl("..")` sí. Los datos reales sólo tienen enteros en esos campos; el port
  acepta tanto `,` como `.` como separador decimal en las conversiones estrictas.
- **D-009 `vbNullString` en `WriteVar`.** Pasar `vbNullString` a `WritePrivateProfileString`
  borra la clave (p.ej. `HandleCloseGuild`, y `SaveUser` con `Desc` nunca asignada: por eso
  `ETER.chr` no tiene `Desc=`). El port modela el valor como `Option<&str>`.
- **D-010 Fin de línea LF.** Los `.dat`/`.ini`/`.chr` del repo están normalizados a LF por git
  (en el Windows original eran CRLF). `Line Input` de VB6 no corta en un LF suelto, lo que haría
  ilegibles esos archivos con `clsIniReader`. El port corta línea en CR, CRLF **y LF**
  (`line_input_split`); la versión estricta queda como `line_input_split_strict`. Al escribir
  archivos nuevos se usa CRLF (como `WritePrivateProfileString` y `Print #`); al modificar uno
  existente se conserva su fin de línea.
- **D-011 Archivos de datos que el VB6 escribe.** Además de Charfile/Cuentas/guilds/logs, el VB6
  escribe en `Dat/apuestas.dat`, `Dat/AreasStats.dat`, `Dat/BanIps.dat`, `Server.ini`
  (récord de usuarios), `WorldBackUp/`, etc. Como `Servidor/` no se puede modificar, esas
  escrituras van a `save_dir` (copiando el original la primera vez) y las lecturas prefieren la
  copia de `save_dir` si existe (`DataPaths::state_read`/`state_write`).
- **D-012 `CStr` de decimales.** `CStr`/`Format` usan el separador decimal regional; por defecto
  `,` (Windows en español), configurable con `vb6compat::strings::set_decimal_separator`. `Str$`
  siempre usa `.`. Afecta p.ej. `EXP=` en charfiles si la experiencia tuviera decimales (los
  charfiles reales sólo tienen enteros).
- **D-013 Errores de carga.** Se replica el manejo de errores de cada loader: `LoadOBJData` y
  `CargarHechizos` cortan la carga en el primer error (MsgBox); `CargarMapa` deja el mapa a medio
  cargar; las rutinas sin `On Error` abortan y `Main` (`On Error Resume Next`) sigue con la
  siguiente. Los errores se juntan en `GameData::load_errors` y se loguean (no hay MsgBox).
- **D-014 Lectura de charfile todo-o-nada.** `ConnectUser` no tiene `On Error`: un error en
  `LoadUserInit`/`LoadUserStats` aborta el login. `CharFile::load` devuelve `Err` y el juego
  aborta el login igual. `SaveUser` sí persiste lo escrito antes de un error (cada `WriteVar` era
  inmediato).
- **D-015 `vbNullString` en charfiles.** `GetValue` de clsIniReader devuelve `vbNullString` si la
  clave no existe; `SaveUser` lo pasa a `WriteVar` y la clave se borra (`Desc`, `Email`). Se
  modelan como `Option<String>`.

- **D-016 Un único task de juego.** El VB6 procesa todo (Winsock y timers) en el hilo de la
  ventana. El port tiene un task tokio dueño del `World`; cada socket tiene un lector (lecturas de
  hasta 8192 bytes, como `wskapiAO`) y un escritor, comunicados por canales. Los timers
  `GameTimer` (40 ms) y `Auditoria`/`PasarSegundo` (1000 ms) son `tokio::time::interval` con
  `MissedTickBehavior::Skip` (un Timer de VB6 tampoco acumula ticks perdidos).
- **D-017 EOF = FD_CLOSE.** Un `read` que devuelve 0 se trata como `FD_CLOSE` (ConnID=-1 y luego
  `CloseSocketSL`+`Cerrar_Usuario` si estaba logueado, o `CloseSocket` si no). Un error de lectura
  se trata como el error de `recv` del original.
- **D-018 Paquetes todavía no portados.** Mientras se avanza la Fase 5, los paquetes que tienen
  decoder pero no handler se consumen y se ignoran (log `debug`). El original los procesaría.
- **D-019 Sin `Randomize`.** El código VB6 no llama nunca a `Randomize`, así que `Rnd` arranca
  siempre con la semilla por defecto del runtime. El port tampoco siembra el LCG.
- **D-020 `login_estricto` (opcional, apagado por defecto).** El original no comprueba contraseña
  en `LoginExistingChar`/`LoginNewChar`: alcanza con saber el nombre de la cuenta (ver R-024). Con
  `[compat] login_estricto = true`, la cuenta pedida debe ser la autenticada con contraseña en esa
  misma conexión (`ConnectAccount`); si no, se rechaza con el mensaje "no es de su cuenta".
- **D-021 Errores de `Write*`.** Si un `Write*` desborda el buffer de salida (10240), el VB6
  atrapa el error en el `Write*` y descarta ese paquete. El port hace lo mismo (`send::write`).
- **D-022 Contraseña maestra en `PasarSegundo`.** Al terminar la cuenta regresiva de `/SALIR`,
  el VB6 vuelve a mostrar el panel de cuenta llamando a `ConectarCuenta` con la contraseña
  maestra. El port habilita la contraseña maestra sólo para esa llamada, aunque
  `master_password_enabled = false`.
- **D-023 `GetTickCount` con base de 1 h.** El reloj del mundo arranca en 3.600.000 ms para que
  los contadores de intervalos en 0 (`TimerPuedeAtacar`, etc.) no bloqueen la primera acción
  como pasaría en una PC recién encendida. Equivale a un servidor Windows con >1 h de uptime.
- **D-024 Módulos de 5.1.** Combate (`combate.rs`), inventario (`inv.rs`), muerte/reputación/
  facciones (`muerte.rs`), niveles/skills (`niveles.rs`), navegación/monturas/fogata
  (`trabajo.rs`) e intervalos (`nuevotimer.rs`). Se portaron juntos porque se llaman entre sí
  (UserDañoNpc → MuereNpc → CheckUserLevel → QuitarNewbieObj → WarpUserChar...).
- **D-025 Stubs temporales.** `mdParty.ObtenerExito`/`ActualizarSumaNivelesElevados` (sin
  parties, `PartyIndex` siempre 0 hasta 5.12), `CrearClanPretoriano` (5.3), expulsión de clan a
  nivel 25 y nombre de clan en `RefreshCharStatus` (5.10). Todos loguean `warn` si se alcanzan.
- **D-026 Estadísticas en disco.** `Statistics.UserLevelUp`/`StoreFrag` sólo escriben
  `logs\statistics.log`/frags; no se portan (sin efecto de juego).
- **D-027 Fase 5.2 (hechizos).** `CentinelaNPCIndex` existe en `World` pero vale siempre 0
  hasta portar `modCentinela` (5.15); por eso la rama de `LookatTile` que reenvía la clave del
  centinela no se alcanza. `LogCheating` se emite con `tracing` (target `cheating`).
  `HandleWorkLeftClick` ya maneja Proyectiles y Magia; los oficios (pesca, robo, tala, minería,
  doma, fundición, herrería) se completan en 5.9. `MoveSpell` reutiliza los campos `unused`
  (dirección) y `unused2` (slot) del paquete ya definido en `ao-protocol`.

- **D-028 Fase 5.3 (IA de NPCs).** `praetorians.bas` (IA de pretorianos, ~2000 líneas) no se
  porta: los NPCs 900-904 no existen en `Dat/NPCs.dat` de CoverAO, así que `OpenNPC` nunca puede
  crearlos y `esPretoriano` siempre da 0. Si apareciera uno, `TIMER_AI` lo saltea con un `warn`.
  `TIMER_AI` y `npcataca` corren en la capa de red con los intervalos de Server.ini
  (`IntervaloNpcAI`, `IntervaloNpcPuedeAtacar`); con intervalo 0 no disparan, como un Timer de VB6.

- **D-029 Fase 5.7 (comercio) y logs a archivo.** `LogDesarrollo`, `logVentaCasa` y `Ban` escriben
  en `<save_dir>/logs/` con los mismos nombres de archivo y formato de línea que el VB6 (además de
  un evento `tracing`). La escritura de `NPCs.dat` al comprar una llave (`Comercio.bas:118`) va a
  `<save_dir>/Dat/NPCs.dat`: nunca se toca `Servidor/`. Si `save_dir` = `data_dir` el efecto es
  idéntico al original. Un error de E/S en un log sólo se reporta (el VB6 no tenía handler en
  `LogDesarrollo`, pero cortar el comercio por un log fallido no tiene efecto de juego deseable).

- **D-030 Foros.** `AccionParaForo`/`HandleForumPost` leen y escriben `foros\<ForoID>.for` en la
  carpeta de guardado (`App.Path` de escritura), con el mismo formato (`Print #` al escribir,
  `Input #` al leer, `[INFO] CantMSG`).

- **D-031 Clanes: archivos.** Todo `guilds\*` se lee y escribe en `<save_dir>/guilds/` (sembrado
  desde `Servidor/guilds/`; si falta un archivo en `save` y existe en `data` se copia antes de
  escribirlo). Los charfiles (`GUILD`, `FACCIONES` del fundador expulsado) van por
  `paths.charfile`. Como el VB6, cada acceso hace `GetVar`/`WriteVar` sobre el archivo; un error de
  E/S al escribir sólo se reporta. `WriteVar(..., vbNullString)` borra la clave (como
  `WritePrivateProfileString` con NULL); un `String` vacío deja `clave=`.
- **D-032 Clanes: fechas.** `Date` se graba `dd/mm/aaaa`; `DateAdd("d", 1, Now)` de las elecciones
  se graba como `CStr(Date)` es-AR (`dd/mm/aaaa hh:mm:ss`, sin hora a medianoche) y se vuelve a leer
  con el mismo formato para `IsDate`/`CDate`. `CStr(Boolean)` de los logs de clanes es
  `True`/`False`.
- **D-033 Clanes: parámetros ByRef.** Se replican los que tienen efecto visible: `GuildIndex(nombre)`
  pasa el nombre del llamador a mayúsculas (mensajes de guerra/paz, `GuildDetails` y "Espera prontas
  noticias del líder de X" muestran el nombre en mayúsculas); el saneo de `\ / .` de
  `GetGuildIndexFromChar`/`m_EstadoPermiteEntrarChar` se aplica al nombre que se sigue usando.
  `ExpulsarMiembro` pasa `Nombre` a mayúsculas sólo si existe el charfile (afecta el log).
- **D-034 Clanes: estado en memoria.** `guilds(1 To 1000)` es `World::guilds` (`Vec<Clan>`,
  `CANTIDADDECLANES` = su largo; slot vacío ⇒ error 91, índice fuera de 1..1000 ⇒ error 9). Los
  recorridos completos de `m_Iterador_ProximoUserIndex`, `Iterador_ProximoGM` e
  `Iterador_ProximaRelacion` se hacen sobre copias (siempre se iteraban hasta el final y vuelven a
  0); el de propuestas sí conserva su estado entre llamadas (R-052). `Statistics.ParseChat` de
  `/CMSG` no se porta (sólo estadísticas).
- **D-036 Auditoria_Timer.** `ActualizaEstadisticasWeb` no se porta: sólo actualiza estadísticas
  para la web, sin efecto en el juego. `centinelaActivado` arranca en `False` como en el VB6 (sólo
  lo cambia el comando de GM `/CENTINELAACTIVADO`).
- **D-037 Archivos de estado de usercmds.** `Dat\apuestas.dat`, `Dat\consultas.dat` y
  `logs\votaron.dat` se leen con `state_read` (copia de guardado si existe, si no el original) y
  se escriben en la carpeta de guardado. `Statistics.ParseChat` (`/BMSG`, `/DENUNCIAR`) no se porta.
- **D-050 Comandos de GM 176-238 (`ao_game::gm_b`).** Se encadenan en el `other =>` del
  dispatcher tras `handle_guild_packet`. `LogGM` escribe `logs\<Nombre>.log` en la carpeta de
  guardado. Las escrituras del VB6 en `App.Path` (`Dat\BanIps.dat`, `Dat\Motd.ini`,
  `Maps\mapaN.dat`, charfiles, `guilds\`) van a `paths.save` (D-011/D-029); los `.dat` de mapa
  se leen al arrancar desde `data`, así que los `/MODMAPINFO` sólo persisten en la copia guardada.
- **D-051 Nombres con rutas.** En los comandos que arman `CharPath & nombre & ".chr"` (o
  `guilds\<clan>-members.mem`), un nombre con `\`, `/` o `..` se trata como charfile inexistente
  (el VB6 permitía salir de la carpeta). Más estricto que el original.
- **D-052 `/APAGAR`.** `Unload frmMain` ⇒ `gmb_unload_frm_main`: `CloseSocket` de todas las
  conexiones (guarda a los logueados), `Main.log` "server cerrado." y `World::gmb.apagar_pedido`;
  el loop de red de ao-server termina y `main` sale como con SIGTERM.
- **D-053 `Shell`.** `/REINICIAR` (`launcher.exe`) y `/AUTOUPDATE` (`autoupdater\aoau.exe`) no
  ejecutan programas: si el archivo no existe en `data` (caso de CoverAO) se devuelve el error 53
  igual que el VB6; si existe se loguea, `/AUTOUPDATE` responde "TID: 0" y `/REINICIAR` apaga.
- **D-054 Sin efecto.** `/DUMPIPTABLES` (tablas de SecurityIp no portadas) y `/SHOW INT`
  (formulario) sólo hacen lo que no depende de la UI (el `LogGM`).
- **D-055 `/RELOADSINI`.** Recarga `Server.ini` reaplicando los intervalos de `server.toml`;
  `MaxUsers` no cambia (el VB6 sólo lo usa si valía 0). `/RELOADNPCS`, `/RELOADHECHIZOS` y
  `/RELOADOBJ` recargan `NPCs.dat`, `Hechizos.dat` y `obj.dat` en `GameData`.
- **D-056 Centinela.** `/CENTINELAACTIVADO` chequea privilegios y llama a
  `toggle_centinela_activado`, conectado al centinela de 5.15c al mergear (invierte
  `centinela_activado`, limpia el estado, quita el NPC y avisa a los admins).
- **D-057 `Ayuda` (SOS).** `World::ayuda` es la cola `cCola` (`ao_game::ayuda`); `/BORRAR SOS`
  hace `Ayuda.Reset`. `DeNoche` vive en `World::gmb.de_noche`.

- **D-038 SecurityIp.** Se porta la tabla `IP_INTERVALOS` (una conexión nueva por IP cada 1000 ms,
  el resto se cierra antes de asignar slot; se vacía en `LimpiarMundo`). `IPSecuritySuperaLimite
  Conexiones` no se usa en el original. Se puede desactivar con `[compat] limite_conexiones_ip =
  false` (necesario para pruebas de carga desde una sola IP).
- **D-039 Apagado.** SIGTERM/Ctrl+C hacen lo mismo que cerrar `frmMain` (`Form_Unload`: `CloseSocket`
  a todos los conectados, que los guarda, y "server cerrado." en `Main.log`). Desvío: además se
  cierran (y guardan) los usuarios logueados sin conexión en cuenta regresiva de salida, que el
  VB6 perdía. El proceso espera 300 ms para que salgan los últimos paquetes.
- **D-040 GM: nombres en rutas.** Los comandos de GM arman `CharPath & nombre & ".chr"` con el
  nombre que manda el cliente (varios sin quitar `\`/`/`). El port nunca usa un nombre con `\`,
  `/`, `:` o `..` para armar una ruta: la lectura da "no existe" y la escritura se ignora con un
  warning (más estricto que el original). `LogGM` con un nombre así tampoco escribe.
- **D-041 GM: LogGM.** `LogGM` escribe `logs\<Nombre>.log` en la carpeta de guardado (D-029), con
  el mismo formato `Date & " " & time & " " & texto`.
- **D-042 GM: no portado.** `Statistics.ParseChat` de `/GMSG` (estadísticas no portadas) se omite;
  `/TRABAJANDO` marca `(*)` al usuario que revisa el centinela (conectado al mergear). La cola `Ayuda` es `ayuda::Cola` (compartida con el
  resto de los handlers).
- **D-058 Logs a archivo.** `[log] dir` (opcional) agrega a stdout un archivo por día
  `ao-server.log.AAAA-MM-DD` (`tracing-appender`). Los logs del juego con formato VB6
  (`logs\*.log` en `save_dir`) no cambian. `Sub Main` escribe "server iniciado 0.12.116" en
  `Main.log` al quedar escuchando (General.bas:476-480; versión de `SERVER.VBP`).
- **D-059 Test de carga en dos pasadas.** Todos los personajes nuevos aparecen en Nix (mapa 34,
  40, 87) y el anti-"telefrag" de `ConnectUser` (R-103) expulsa al que esté ahí si el 3x3 está
  lleno. 200 clientes entrando seguidos lo saturan. `loadtest ... preparar` crea los personajes
  de a uno, los aleja (confirmando con `PosUpdate`) y sale; la pasada medida entra con los
  personajes ya guardados en posiciones repartidas. El servidor no cambia.
- **D-060 Configuración de producción.** `deploy/server.toml` (Docker y systemd) desactiva
  `master_password_enabled` y `beta_packet_enabled`: son puertas traseras visibles en el código
  público del VB6 (cualquier cuenta con `ISNOTHING123456789`, nivel 50 instantáneo). El
  comportamiento del juego no cambia; `server.toml.example` sigue igual al original.
- **D-061 Firewall.** `install-ubuntu.sh` deja entrar sólo el puerto del juego y SSH (`ufw limit`,
  `--ssh-puerto`): cerrar SSH dejaría al administrador sin acceso al VPS. `--sin-ufw` no toca el
  firewall.

- **D-062 Prueba con el cliente original.** El `Hunter AO.exe` compilado que trae el repo
  (`Cliente/Codigo/CODIGO/Forms/`, mismo `frmConnect` que el código) se corrió con Wine 9 contra
  el servidor en Rust. Funcionaron crear cuenta, conectar, crear personaje, entrar, hablar,
  caminar, `/SALIR` con guardado y volver a entrar, sin ninguna advertencia del servidor
  (`server-rs/tools/cliente-wine.sh`). Hallazgo de distribución: los `.ini` de `Cliente/Init`
  están en LF en el repo y el cliente necesita CRLF (`deploy/CLIENTE.md`).
- **D-063 ufw en servidores compartidos y pipeline.** En un VPS con nftables propio, k3s y
  Docker, activar `ufw` con `deny incoming` dejó sin acceso a las webs (522 de Cloudflare), y el
  7666 seguía cerrado por la tabla `production_filter` de nftables. `install-ubuntu.sh` ahora sólo
  activa `ufw` en un servidor limpio; si ufw ya estaba activo agrega el puerto, y si detecta otro
  firewall o servicios publicados no lo activa y avisa qué abrir. Despliegue automático:
  `.github/workflows/servidor.yml` compila, prueba y manda binario + datos por SSH a
  `coverao-deploy` (clave atada con `command=`), que reinicia y vuelve al binario anterior si no
  arranca (`deploy/PIPELINE.md`).

## Rarezas del original (se replican)

- **D-035** `ModAreas.AreasOptimizacion` (AutoSave) sólo ajusta el tamaño de arrays de áreas y
  guarda promedios en `Dat\AreasStats.dat`; no tiene efecto de juego y no se porta.
  `aClon.VaciarColeccion` (anti-clones por IP) no tiene estado en el port.
  `WorldSave` escribe `WorldBackUp\MapaN.{Map,Inf,dat}` y `Dat\bkNPCs.dat` en el directorio de
  guardado; los `.Map`/`.Inf` (formato viejo) no se vuelven a leer, igual que en CoverAO.
- **R-001** `ConectarCuenta` (Cuentas.bas:90) acepta la contraseña maestra `ISNOTHING123456789`
  para cualquier cuenta.
- **R-002** Paquete `Beta` (ID 247, Protocol.bas `HandleBeta`): cualquier usuario logueado puede
  subirse a nivel 50 con todas las skills en 100 (arg=1) o resetear stats (arg=2).
- **R-003** Mapas `.csm` con bytes sobrantes al final (629 de 873): basura de escrituras previas,
  ignorada por el VB6 y por el port.
- **R-004** Mapas sin `mapaN.dat` quedan con `Pk = True` (`Pk = (Val("") = 0)`).
- **R-005** `ReadBoolean` sólo devuelve True si el byte es exactamente 1.
- **R-006** Strings de red con largo negativo se leen como vacías consumiendo sólo 2 bytes.
- **R-007** `LAST_CLIENT_PACKET_ID = 244` pero hay 248 paquetes; 245–247 no resetean `IdleCount`.
- **R-008** `Server.ini` usa comentarios en línea (`IntervaloWS=180 'Cantidad de minutos`);
  funciona porque luego se aplica `Val()`.

- **R-009** `ReadField` (General.bas:501) con un número de campo mayor a la cantidad de campos
  "da la vuelta": `ReadField(4, "1-58-45", "-")` = `"1"`, `ReadField(3, "408-50", "-")` = `"408"`.
- **R-010** `kezetorz.chr` (sólo `Head`/`Body`) no se puede cargar: `CInt("")` da error 13 y
  el login de ese personaje falla, igual que en el VB6.
- **R-011** `SaveUser` escribe `FACCIONES/Republicano` dos veces y `CaosMatados`/`ArmiMatados`/
  `MiliMatados`, que `LoadUserInit` nunca lee (se pierden al reconectar).
- **R-012** `LoadUserStats` carga `MaxAGU`/`MinAGU`/`MaxHAM`/`MinHAM` (Integer) con `CByte`:
  valores > 255 dan error 6 y abortan el login.
- **R-013** `CargarBackUp` sólo toma el `.dat` (MapInfo) de `WorldBackUp\`; los tiles salen
  siempre de `Maps\MapaN.csm`.
- **R-014** `LoadOBJData`: `StaffDamageBonus` se pisa con `CuantoAumento`; `Clave` se lee dos
  veces; `def = (MinDef + MaxDef) / 2` con redondeo bancario.
- **R-015** `SonidosMapas` es `As New`: `LoadSoundMapInfo` corre dos veces al arrancar (una en
  `Class_Initialize`). Ningún `MapaN.dat` real tiene `[SONIDOS]`.
- **R-016** `WriteCreateCharParticle` (servidor) escribe 3 Integer (`Particle`, `life`,
  `CharIndex`) pero el cliente (`HandleCharParticle`) lee 2: se desincroniza el stream. El port
  manda los mismos bytes (variantes `CharParticleCreate` y `CharParticleCreateAlt`).
- **R-017** IDs cruzados en el servidor: `PrepareMessageCreateParticle` escribe el ID
  `DestParticle` (113) y `PrepareMessageDestParticle` el ID `ParticleCreate` (111). Las variantes
  del port llevan el nombre del **ID** que viaja; el juego usa la que usaba cada rutina VB6.
- **R-018** Consumo parcial ante paquetes incompletos: `HandleDrop` chequea `length < 4` pero lee
  6 bytes (con 4-5 bytes consume ID+slot y lanza NOT_ENOUGH_DATA); `HandleOnlineMap`,
  `HandleRainToggle` y `HandleBeta` no chequean el largo (consumen el ID). Replicado en
  `ao_protocol::decode_client`.
- **R-019** `HandleCreateItem` (/CI) lee la cantidad sólo si el usuario es GM y el objeto es
  válido; si no, esos 2 bytes se interpretan como el próximo paquete. El decoder sólo toma el
  objeto y el handler lee la cantidad de la cola en el mismo punto que el VB6.
- **R-020** `HandleLoginNewChar` sale sin consumir el paquete si `PuedeCrearPersonajes = 0` o
  `ServerSoloGMs <> 0`; `HandleIncomingData` lo reprocesaría en recursión infinita (desborde de
  pila). El port cierra la conexión en ese caso. Con el `Server.ini` real no ocurre.

- **R-021** `ModAreas`: los IDs de área no son únicos entre filas/columnas (se calculan igual que
  el original); se replica el cálculo tal cual, con sus colisiones.
- **R-022** `PasarSegundo` (al terminar `/SALIR`) llama a `CloseUser` y no a `CloseSocket`, así
  que `NumUsers` no se decrementa: el contador de usuarios online crece con cada salida por
  `/SALIR`. Se replica; `[compat] corregir_fuga_numusers = true` lo corrige.
- **R-023** `MakeUserChar` hace `bCr = criminal(UserIndex)` con `bCr As Byte`; si `criminal`
  devuelve True (-1) da error 6 (Overflow), que se atrapa y termina en `CloseSocket`: un
  renegado/criminal es expulsado al entrar en el área de otro o al loguear (el proyecto compila
  con chequeo de desborde, D-005). Se replica; `[compat] corregir_overflow_criminal = true` usa
  1 en vez de -1.
- **R-024** `HandleLoginExistingChar` no pide contraseña: alcanza con que el PJ sea de la cuenta
  nombrada (`IsPJOfAccount`). Ver D-020.
- **R-025** Las estadísticas de `ParseChat` (`frmStats`) no se portan (sólo UI).

- **R-026** `ClasePuedeUsarItem` ignora `ClaseTipo` (termina siempre en `True`); sólo
  `ClaseProhibida` restringe. Se corrigió el port de `WriteChangeInventorySlot` que lo asumía
  siempre `True`.
- **R-027** `Obj.CantidadSkill` (pasajes) nunca se carga: el chequeo de navegación del pasaje
  compara contra 0 y nunca rechaza.
- **R-028** (corregido: D-647) `ExpulsarFaccion*` llama `Desequipar(UserIndex, EscudoEqpObjIndex)`: pasa el
  ObjIndex como slot `Byte` (si > 255 ⇒ error 6, si ≤ 25 desequipa otro slot). Se replica.
- **R-029** `TirarTodosLosItemsNoNewbies` carga `MiObj.amount = ObjIndex` (sólo afecta la
  búsqueda de `Tilelibre`). Se replica.
- **R-030** `DoHandInmo`: `If res < TieneObjetos(869, 1, UserIndex) Then Exit Sub` compara 0
  con 0/-1, nunca sale: los guantes paralizan aunque no se tenga el objeto 869.
- **R-031** `EquiparInvItem` con runas: tras teletransportar a Nix evalúa `muerto = 1` con
  `muerto` String vacío ⇒ error 13 (logueado, no se actualiza el slot).
- **R-032** `NpcDañoNpc`: `LenB(.flags.AttackedBy)` de un Integer siempre vale 2, así que
  `Hostile` se restaura siempre.
- **R-033** `UsuarioImpacto` no protege la división `100*Def/(Def+Tac)`: con ambos skills en 0 y
  escudo equipado, un golpe fallado da error 6 y corta el paquete (cierra la conexión).
  `NpcImpacto` sí lo protege.
- **R-034** `CheckUserLevel`: la distribución de vida de promedio entero usa
  `DistribucionSemienteraVida(1)` como primer escalón. Al llegar a nivel 50 el siguiente ciclo
  sale con `Exit Sub` sin dar los skillpoints ni `WriteUpdateUserStats`.
- **R-035** `MuereNpc` con `GiveGLD > 100001` y sin usuario (`UserIndex = 0`) ⇒ error 9: no se
  tiran ítems ni hay respawn (logueado).

- **R-036** `PuedeLanzar` con `NeedAnillo > 0`: si el anillo equipado tiene *menos* poder del
  requerido devuelve `True` sin chequear skill, stamina ni maná (el mensaje está comentado).
- **R-037** `HechizoEstadoUsuario` (Estupidez) y `NpcLanzaSpellSobreUser` cargan la duración de
  la estupidez en `Counters.Ceguera` (con `IntervaloParalizado` y `IntervaloInvisible`).
- **R-038** `HechizoPropUsuario`: los bloques de maná y stamina usan el `daño` que haya quedado
  de los bloques anteriores (0 si no hubo ninguno). El daño PvP *suma* el `DañoMagico` del arma
  de la víctima. Revivir calcula un `daño` con el arma que nunca usa.
- **R-039** Hechizos que bajan Agilidad/Fuerza: `UserAtributos = UserAtributos - daño` se asigna a
  un Byte antes del piso `MINATRIBUTOS`; si da negativo es error 6 (corta el paquete).
- **R-040** `WorkLeftClick` con proyectiles contra NPCs: el chequeo de distancia usa `And`
  (sólo rechaza si ambos ejes están fuera de rango). `NpcLanzaSpellSobreUser` con `SubeHP = 1`
  avisa "te ha quitado" aunque cure. Remover parálisis de un NPC ajeno que no es guardia no hace
  nada ni avisa.

- **R-041** `Rodeado` consulta cuatro veces el mismo tile `(X + 1, Y)`; `PuedeNpc` no chequea
  límites (error 9 ⇒ el manejador de `NPCAI` quita y respawnea al NPC). `FindDirection` en
  diagonal SE es la única rama que puede caer al bloque final.
- **R-042** PathFinding: coordenadas invertidas, `TmpArray` global que sólo se reinicia en una
  ventana de ±30 dentro de `InMapBounds` (los bordes quedan con `DistV = 0`), `steps` que nunca
  aumenta (no hay límite de pasos) y una cola de 1000 posiciones sin reciclar. Se replica todo.
- **R-043** IA: `AiNpcAtacaNpc` usa `RANGO_VISION_Y` también para el eje X; `IrUsuarioCercano`
  vuelve `AdminPerseguible = True` a todo usuario en rango que no persigue; `HostilMalvadoAI`
  lanza un hechizo *y además* intenta el golpe en el mismo turno; `PersigueCiudadano` no mira
  `AdminPerseguible`.

- **R-044** Comercio: el precio de compra es `CLng(Valor / Descuento * Cantidad + 0.5)`; como
  `CLng` redondea al par, un precio exacto `n` da `n` si `n` es par y `n+1` si es impar (no es
  un "techo" estricto). La venta usa `Fix(Single * Integer)`. Si se compra más de
  `MAX_INVENTORY_OBJS` el usuario es baneado (aviso global, `BanDetail.dat`, desconexión).
  El log por "mucha cantidad" exige exactamente 1000 unidades.
- **R-045** `AceptarComercioUsu` (mdlCOmercioConUsuario.bas:160) llama `FinComerciarUsu(Otro)`
  sólo cuando `Otro` es *inválido* ⇒ `UserCommerceOk` sin comercio en curso da error 9 y el
  usuario es desconectado. Aceptar sin haber ofrecido nada (`ComUsu.Objeto = 0`) también da
  error 9 al leer `Invent.Object(0)`. En la venta al NPC, un slot > 25 da error 9 antes del
  chequeo de `LBound/UBound` (que es inalcanzable). El segundo log de "mucha cantidad" de lo que
  da el usuario invierte los nombres.
- **R-046** `HandleCommerceSell` no exige `flags.Comerciando` (la compra sí): se puede vender a
  cualquier NPC comerciante targeteado, a cualquier distancia. Una armadura `Real`/`Caos` vendida
  al NPC `SR`/`SC` saltea los chequeos restantes (incluido el de Consejero) por la cadena `ElseIf`.

- **R-047** Banco: `UserRetiraItem`/`UserDepositaItem` tragan cualquier error (slot fuera de rango ⇒
  no pasa nada, ni siquiera `BankOK`). `HandleBankDepositGold` mira la distancia (≤10) antes que el
  tipo de NPC; `HandleBankExtractGold` al revés. `BankExtractItem`/`BankDeposit` no miran
  distancia ni `flags.Comerciando`. Retirar/depositar oro no aplica el tope `MAXORO`.

- **R-048** `Accion` (Acciones.bas) corre con `On Error Resume Next`. NPC tipo 18 con facción 1
  mira los asesinatos de `UserList(tempIndex)` (el índice del NPC) y le pone `Rango = 0` a ese
  usuario; si el índice no es un usuario válido el `If` falla y por `Resume Next` se ejecuta su
  cuerpo (mensaje de /PERDON). `AccionParaRamita` con Supervivencia 0-1 deja `Suerte = 0` y
  `RandomNumber(1, 0)` siempre da 1 (siempre prende). Un tile vecino fuera del mapa se trata como
  vacío (aproximación: el original seguiría ejecutando líneas con errores).
- **R-049** Trabajo: `DoMeditar` calcula la tabla de `Suerte` pero no la usa (siempre recupera
  `PorcentajeRecuperoMana`%); `DoPescarRed` no suma `Counters.Trabajando` ni chequea zona segura;
  `DoDomar` consume `RandomNumber(1,5)` y `RandomNumber(1,3)` aunque no hagan falta (VB evalúa
  ambos lados de `And`/`Or`); en `DoRobar` el oro robado es `Integer`; `DoLingotes` usa
  `TargetObjInvSlot` y `TargetObjInvIndex` por separado; `HerreroConstruirItem` evalúa ambos
  chequeos de `PuedeConstruir And PuedeConstruirHerreria` (puede mostrar "No tenes suficientes
  lingotes" aunque el ítem no sea de herrería).
- **R-050** `clsClan.AnularPropuestas` tiene `Exit Sub` dentro del primer `For`: sólo mira el
  primer elemento de las propuestas de paz (o, si no hay, el primero de las de alianza); una
  propuesta en otra posición queda pendiente en memoria aunque el archivo diga `Pendiente=0`.
- **R-051** `GetMemberList` con 0 miembros hace `ReDim list(-1)` ⇒ error 9 (cierra la conexión del
  que lo pidió, p.ej. un líder de un clan vacío que abre `GuildLeaderInfo`).
- **R-052** `Iterador_ProximaPropuesta` comparte el iterador entre paz y alianza y no lo reinicia
  tras el último elemento: `r_ListaDePropuestas` pedido dos veces seguidas obtiene 0 la segunda vez
  y `guilds(0)` da error 9 (se cierra la conexión); la tercera vez funciona.
- **R-053** `m_ValidarPermanencia`: la guarda `GuildIndex > CANTIDADDECLANES And GuildIndex <= 0`
  nunca es verdadera; al cambiar la alineación el recorrido de miembros empieza en `ML(1)` (saltea
  el primero) y termina leyendo `ML(UBound + 1)` ⇒ error 9 (en `ConnectUser` aborta ese login).
- **R-054** `m_EstadoPermiteEntrar` para clanes de la Legión exige `esArmada` (no `esCaos`):
  ningún PJ online puede entrar ni permanecer; al conectarse el fundador el clan pasa a Neutro.
- **R-055** Controles faltantes: `ChangeCodexAndDesc` (ClanCodexUpdate) no exige ser líder y graba
  los codex desde `Codex0` (el primero no se ve en `GuildDetails`, que lee 1..8);
  `a_RechazarAspirante` tampoco exige ser líder. `AceptarAlianza` le avisa al otro clan "ha firmado
  la paz".
- **R-056** `SendGuildNews` no incrementa el índice de aliados: todos se escriben en `allies(0)`
  (sólo se ve el último aliado).
- **R-057** `CreateNewGuild` usa `FundandoGuildAlineacion` sin reiniciarlo: si no se pasó por
  `/FUNDARCLAN` vale 0, `PuedeFundarUnClan` no entra en ningún `Case` y el clan se crea con
  alineación 0 (texto vacío).
- **R-058** `m_ListaDeMiembrosOnline`: por la precedencia de `<>` sobre `And` la condición queda
  `i <> UserIndex And (EsUser Or Privilegios)`: se listan todos los miembros en línea menos uno
  mismo (incluidos dioses y admins).
- **R-059** `Write*ProposalsList` con el array sin dimensionar (el usuario no está en un clan):
  `LBound` da error 9 después de escribir el ID del paquete y el `Errhandler` lo traga, así que al
  cliente le llega un byte suelto (104/105) sin el string. Se replica con `write_raw`.
- **R-060** Facciones: `RecompensaMilicia` usa la tabla `matadosArmada` (25, 35, ...) en vez de
  `matadosMilicia`, que queda sin uso; las sumas de matados son `Integer` (desborde → error 6);
  una clase sin caso en el `Select Case` de vestimentas (p. ej. Ladrón, Pescador) recibe
  `ObjIndex = 0`, que se pasa igual a `MeterItemEnInventario`.
- **R-061** Handlers de facción: `HandleInformation` distingue NPC `Faccion = 0` (mensaje real) de
  cualquier otro valor (mensaje caos), aunque los nobles reales usen `Faccion = 1`;
  `HandleLeaveFaction` llama `ExpulsarFaccionReal(UserIndex)` sin el opcional (`= True`), así que
  al retirarse de la Armada se muestra "¡Has sido expulsado de las tropas reales!.".
- **R-062** Party: `UpdateSumaNivelesElevados` usa exponente 1.75 fijo en vez de
  `ExponenteNivelParty`; `SaleMiembro` resta el nivel del usuario que sale (y, al disolver, lo
  resta una vez por cada miembro), así que la suma de niveles puede desviarse; los `While` de
  `NuevoMiembro`/`SaleMiembro` evalúan `p_members(6)` cuando no encuentran lugar → error 9;
  `ObtenerExito` divide por la suma `Single` (si queda en 0 → error 11); `p_expTotal` es `Long`
  (desborde → error 6). `HandlePartyAcceptMember` evalúa `UserPuedeEjecutarComandos` aunque el
  líder esté muerto (VB no hace cortocircuito en `And`), así que pueden salir los dos mensajes.
  La experiencia de party sólo se reparte al salir, al disolver o en `ActualizaExperiencias`
  (`/GRABAR`, reinicio), porque `PARTY_EXPERIENCIAPORGOLPE = False`.
- **R-063** (la mascota ya no se pierde: D-647) Mascotas: en `WarpMascotas` las variables `iMinHP`, `PetRespawn` y `PetTiempoDeVida`
  son de procedimiento y arrastran el valor de la mascota anterior (una mascota guardada sin NPC
  puede reaparecer con la vida de la anterior); si `SpawnNpc` devuelve 0 se escribe
  `Npclist(0).Stats.MinHP` antes del aviso → error 9 y el aviso nunca sale. `HandleTrain` no
  chequea distancia ni si el usuario está muerto.
- **R-064** GameTimer: `Sanar` cura `RandomNumber(2, Porcentaje(MaxSta, 5))` (usa la stamina
  máxima, no la vida); el chequeo de triggers de `Sanar`/`RecStamina` une tres igualdades con
  `And` y nunca corta; `EfectoVeneno` no pone `MinHP` en 0 antes de `UserDie`; `EfectoLava` usa
  `IntervaloFrio`. Cualquier error en el recorrido sale de `GameTimer_Timer` (`On Error GoTo
  hayerror`) y los usuarios restantes no se procesan en ese tick (ni se les hace `FlushBuffer`):
  se replica.
- **E-001 (error de port corregido)** `HayAgua` leía `graphic[1]`/`graphic[2]` (capas 2 y 3) en vez
  de `Graphic(1)`/`Graphic(2)` (`graphic[0]`/`graphic[1]`): pesca, navegación y `LegalPos` con
  agua daban resultados distintos del original. Corregido en 5.15 con un test que recorre los
  mapas reales.
- **R-065** Timers: `tLluvia` y `tLluviaEvent` están en `Enabled = False` en frmMain y `Main` no
  los habilita, así que en CoverAO nunca llueve sola ni corre `EfectoLluvia` (sólo `/LLUVIA` de GM
  cambia `Lloviendo`). `ReSpawnOrigPosNpcs`+`LimpiarMundo` corren cada 16 minutos (el contador
  llega a 15 y se resetea en la vuelta siguiente). `WorldSave` borra `bkNpc.dat` pero escribe
  `bkNPCs.dat`, que nunca se limpia. `GrabarMapa` borra de memoria las fogatas (`otFuego`) sin
  avisar a los clientes. En `ReproducirSonidosDeMapas` el sonido suena si `flags Xor Lluvia`
  (lloviendo) o `flags Xor ninguna` (sin lluvia) es distinto de 0: sin lluvia, los sonidos con
  `Flags=0` nunca suenan.
- **R-066** Centinela: `NPC_CENTINELA_TIERRA` y `NPC_CENTINELA_AGUA` valen 16, que en el `NPCs.dat`
  de CoverAO es "Herrero General Ullathorpe" (se usa igual). La clave es `RandomNumber(1, 32000)`
  y el plazo es de 2 llamadas a `PasarMinutoCentinela` (la primera elige, así que el usuario tiene
  entre 1 y 2 minutos). Al banear se escribe `FLAGS Ban=1` y `PENAS Cant/P<n>` en el charfile, se
  pone `flags.Ban = 1` y se cierra el socket (que resetea el slot). Si el revisado se desconecta
  se limpia el estado. Un usuario que responde sin ser el revisado sólo genera log.
- **R-067** Comandos de usuario (Protocol.bas):
  - `/HOGAR` llama `WarpUserChar(1, UserIndex, 34, 40, 87)`: mueve al **usuario 1** al **mapa
    UserIndex** (34, 40). Se replica; con un UserIndex mayor que la cantidad de mapas da error 9
    y se cierra la conexión del que lo pidió.
  - `RequestAccountState` con el timbero: la condición `Not Privilegios And User` sólo deja pasar
    a quien no tiene el bit User (GMs); `earnings As Integer` desborda con los valores reales de
    `apuestas.dat` (≈7,3 millones) y el error cierra la conexión del GM.
  - `ModifySkills`: sumar puntos que lleven un skill por encima de 255 da Overflow a mitad del
    recorrido (con los skills anteriores ya modificados).
  - `doVotar`: si no existe `logs\votaron.dat` (no viene en `Servidor/`), el error se loguea y
    la respuesta al usuario es un mensaje vacío. Los votos se guardan con `Str$` (" 241").
  - `/DUELO` y `/DEATH`: `MapaDuelo` y `MapaDeath` son el mapa 1, el mismo desde el que hay que
    pedirlo; la sala "llena" se mide con `NumUsers` del mapa 1 (= 2 o = 15 exactos).
  - `/BUSCAR`: lista el objeto salvo que tenga `Caos`, `Milicia` y `Real` > 0 a la vez, pero
    cuenta todas las coincidencias.
  - `Beta` (cualquier usuario: nivel 50 y skills 100, o reset a nivel 1) se atiende salvo
    `beta_packet_enabled = false` (D-007).
- **R-090** GM 176-238: `/BANIPRELOAD`, `/BANIPLIST`, `/CI`, `/DEST`, `/BLOQ`, `/MATA`,
  `/MASSKILL`, `/ACC`, `/RACC` y los `/MODMAPINFO PK|BACKUP` usan el chequeo "no User/Consejero/
  SemiDios[/RoleMaster]", así que un RoleMaster Admin no puede pero un Consejero+Dios tampoco; se
  replica cada máscara tal cual.
- **R-091** `/CI` sin los 2 bytes de cantidad: `ReadInteger` da NotEnoughData, que
  `HandleIncomingData` sólo hace `FlushBuffer`; no se crea el objeto y los bytes quedan en la cola.
- **R-093** `BanCharacter` online: "No podes banear a alguien de mayor jerarquia" no corta: se
  banea igual. Si el baneado tiene el mismo rango que el GM, se banea y desconecta al GM y el
  resto de la rutina sigue sobre el slot reseteado (`LogGM` a `logs\.log`, pena con nombre vacío).
  `/BANIP` recorre todos los conectados con esa IP (incluido el propio GM).
- **R-094** `LogBan` (ban de un online) escribe `logs\BanDetail.log`, mientras `Ban` y
  `LogBanFromName` escriben `logs\BanDetail.dat`.
- **R-095** `/MATA` loguea el nombre del NPC después de `QuitarNPC`.
- **R-096** `/MODMAPINFO MAGIASINEFECTO|INVISINEFECTO|RESUSINEFECTO 1`: los campos son `Byte` y se
  les asigna `True` (-1) ⇒ error 6 tras el `LogGM` (cierra la conexión del GM). Con 0 se graba
  "False" en el `.dat`.
- **R-097** `/LASTIP`: el segundo reemplazo busca `\` y reemplaza `/`, así que `/` nunca se quita.
- **R-098** `/ZMOTD` vacío: `Split("")` devuelve un array vacío y `ReDim MOTD(1 To 0)` da error 9
  (después del `LogGM`). `/MOTDCAMBIA` con el MOTD sin cargar da error 9.
- **R-099** (con `clanes_con_roles` ya no ocurre: D-647) `/CERRARCLAN`: `m_DesconectarMiembroDelClan(.name, ...)` pasa el nombre a un
  parámetro Integer ⇒ error 13. Antes ya se borraron `-members.mem`/`-solicitudes.sol`, las claves
  de `guildsinfo.inf` y del charfile y se expulsó al líder; nunca se recarga `LoadGuildsDB` ni se
  muestra "Clan eliminado" y se cierra la conexión del usuario.
- **R-100** `/MODMAPINFO PK` graba `Pk=1` para PK, pero `CargarMapa` hace `Pk = (val(Pk) = 0)`:
  al recargar queda invertido.
- **R-101** `/NOCHE` (sólo "MARAXUS") recorre `1 To NumUsers` en vez de `LastUser` y
  `EnviarNoche` manda `SendNight` dos veces (con y sin el filtro de zona CAMPO/CIUDAD).
- **R-102** `/REINICIAR` (sólo "MARAXUS"): hace DoBackUp, ActualizaExperiencias y GuardarUsuarios
  y luego `Shell launcher.exe` da error 53 (no existe en CoverAO): el servidor no se reinicia y se
  cierra la conexión del GM.

- **R-070** `/DONDE`: por precedencia (`T And (D Or A) <> 0` = `T And True`) un Dios/Admin ve la
  posición de cualquiera, y un consejero/semidiós la de usuarios, consejeros y semidioses.
- **R-071** `HandleCreaturesInMap` agrupa NPCs comparando por prefijo
  (`Left$(List(j), Len(nombre)) = nombre`): "Lobo" se suma a la línea de "Lobo Gris". Los NPCs
  inactivos que conservan `Pos.map` caen en "Otros Npcs".
- **R-072** `/TELEP` (`HandleWarpChar`): un consejero sólo puede moverse a sí mismo (con otro
  nombre `tUser` queda en 0 y responde "Usuario offline.").
- **R-073** `/MOD` (`HandleEditChar`): un RoleMaster sólo puede lo que permite su otro rango; un
  Admin/Dios sin RM puede todo. `eo_Part` está permitido pero cae en "Comando no permitido.";
  el log escribe `UNKOWN`.
- **R-074** `/MOD CRI|CIU` con un valor > 32767 da error 6: `CiudadanosMatados`/`RenegadosMatados`
  son Integer y `MAXUSERMATADOS` es 65000 (el handler falla y se cierra la conexión).
- **R-075** `/MOD LEVEL` manda `UpdateUserStats` al GM y no al editado (también si está offline),
  y no recalcula `ELU`. `/MOD SKILLS` no topea en 100.
- **R-076** `/MOD RAZA`: compara el argumento en mayúsculas con `"Orco"`, así que nunca se puede
  poner raza Orco.
- **R-077** `BanCharacter` online: si el baneado tiene mayor jerarquía avisa pero lo banea igual.
  Con igual jerarquía también banea al GM y lo desconecta; el `LogGM` y la pena se escriben
  después con `.name` del GM ya desconectado.
- **R-078** `LogBan` (ban online) escribe `logs\BanDetail.log`; `LogBanFromName` (offline),
  `UnBan` y `/STAT` usan `BanDetail.dat`.
- **R-079** Ban offline: un charfile sin la clave `[FLAGS] Ban` (`""` <> `"0"`) cuenta como "ya se
  encuentra baneado".
- **R-080** `/EJECUTAR`: `Not X And User And Not t = ui` deja que un GM se ejecute a sí mismo.
- **R-081** `/SUM` de criatura (`HandleSpawnCreature`): el `LogGM` lee `SpawnList(npc)` aunque
  el índice sea inválido (error 9 si está fuera de `0 To N`; con 0 loguea "Sumoneo ").
- **R-082** `ForceMIDIToMap` con `midiID = 0` manda la música del mapa del GM al mapa pedido, y
  convierte `MapInfo.Music` con `CByte` (un valor no numérico da error 13).
- **R-083** `SendUserInvTxtFromChar`/`SendUserBovedaTxtFromChar` (`On Error Resume Next`): una
  línea `ObjN` vacía no cambia `ObjInd`/`ObjCant`, que conservan el valor del slot anterior.
- **R-084** `SendUserStatsTxtOFF` (`ConUpTime = 1`) y `SendUserMiniStatsTxtFromChar` convierten
  claves del charfile con `CLng`/`CByte`/`CInt` sin `On Error`: una clave vacía corta el handler.
- **R-085** `/STAT` offline lee `BannedBy` del charfile en la sección `[<nombre>]` (vacío) y el
  motivo de `BanDetail.dat`.
- **R-086** Penas (`/CARCEL`, `/ADVERTENCIA`, ban, unban): `Cant` se lee en un Byte (error 6 con
  más de 255 penas); `Count + 1` es Integer y no desborda.
- **R-103** Anti-"telefrag" de `ConnectUser` (TCP.bas:980-1029): si el lugar donde entra un
  personaje está ocupado, busca sólo en el 3x3 alrededor; si no hay lugar, cierra la conexión del
  usuario que estaba ahí. El aviso "Alguien se ha conectado donde te encontrabas..." sólo se manda
  si ese usuario estaba comerciando (`ComUsu.DestUsu > 0`): en el caso normal se lo desconecta
  sin mensaje.

## Diferencias inevitables / no portadas

- UI de formularios (frmMain, frmServidor, systray, IPC de estadísticas): se reemplazan por logs y
  por la config. Los botones de frmServidor que tienen efecto de juego (recargar, backup, apagar)
  se exponen como comandos GM existentes o señales.
- Rutas con `\` del VB6 se traducen a rutas nativas.

## Bloqueos

- **B-001 Push a GitHub (RESUELTO: se reconectó GitHub y la rama se publicó).** `git push` a `origin` devolvía 403: la app de Claude no tiene acceso
  de escritura al repositorio `IgnacioSchlotthauer/CoverAO`. Los commits quedan en la rama local
  `claude/sweet-lovelace-ym0n01`. Para publicarlos: conectar GitHub en
  https://claude.ai/connect-github (e instalar la Claude GitHub App en el repo) y hacer push.

## D-064 — El `Hunter AO.exe` distribuido no tiene el paquete `Hogar`

El ejecutable que viene en `Cliente/Codigo/CODIGO/Forms/Hunter AO.exe` (el único cliente
compilado del repo) es de una versión distinta del fuente: su enum `ClientPacketID` no tiene
`Hogar` (ID 74 en el fuente). Del 0 al 73 los IDs coinciden; desde el 74 el exe manda el ID
del fuente menos 1. Se midió capturando lo que manda el exe para ~35 comandos (`/PING`,
`/ONLINE`, clic en el minimapa → `WarpChar` llega como 123, etc.). `/HOGAR` no manda nada.

Efecto con la numeración del fuente: casi cualquier acción "avanzada" (clic en el minimapa,
`/PING`, comandos de GM, etc.) se interpreta como otro paquete, se lee mal y el servidor
cierra la conexión (el jugador vuelve al login o el cliente se cierra).

Decisión: opción `[compat] cliente_sin_hogar` (por defecto `true` en `server.toml`): si el
primer byte de un paquete del cliente es ≥ 74 se le suma 1 antes de decodificar
(`ao_protocol::decode_client_compat`). Con un cliente compilado del fuente hay que ponerla en
`false`. `GameOptions::default()` y los tests usan la numeración del fuente.

## D-065 — `/SALIR`: el panel de cuenta va un segundo después del `Disconnect`

Al terminar la cuenta regresiva de `/SALIR`, el VB6 manda `Disconnect` y en el mismo
`PasarSegundo` llama a `ConectarCuenta` (General.bas:1227-1234). Con el `Hunter AO.exe`
distribuido, si los dos llegan juntos el cliente se cae dentro de `msvbvm60` (su
`HandleDisconnect` descarga todos los formularios, incluido el de la cuenta, mientras llega el
panel). Probado con el cliente real en Wine: con el panel en el `PasarSegundo` siguiente vuelve
a la pantalla de personajes sin caerse.

Opción `[compat] cuenta_diferida_al_salir` (por defecto `true` en `server.toml`, `false` en
`GameOptions::default()` y en los tests, que siguen el VB6). Se descarta si la conexión cambió
o el usuario volvió a entrar en ese segundo. No es 100 %: en una de varias salidas seguidas el
cliente se cayó igual (posible problema del propio cliente o de Wine; falta probar en Windows).

## D-066 — Nombre del mapa al cambiar de mapa

`WarpUserChar` (Modulo_UsUaRiOs.bas:1368) llama a `WriteChangeMap` con
`MapInfo(.Pos.map).Name` antes de actualizar `.Pos`: el cliente muestra el nombre (y usa la
versión) del mapa **anterior**. Los jugadores lo ven como "los nombres de mapa se invierten"
(p. ej. al salir de Catacumbas). Se replica por defecto en `GameOptions` y los tests; la opción
`[compat] corregir_nombre_mapa` (por defecto `true` en `server.toml`) manda el del mapa nuevo.

## Cliente: música muda en el paquete

El exe busca `Midi\N.mid` y `Mp3\`, que no están en el repo. `armar-cliente.py` agrega MIDIs
mudos 1..100 para que activar la música no falle por archivos faltantes (no verificado en
Windows: en Wine no hay sonido real).

## D-067 — Vida mínima por nivel (mago que pierde vida al subir)

Reporte de jugadores: un mago perdía vida máxima al subir de nivel hasta quedar en -1, y el
sacerdote no lo podía revivir. Causa (fiel al VB6): en la creación cada atributo arranca en 6;
`CheckUserLevel` (Modulo_UsUaRiOs.bas:412) usa `Promedio = ModVida(clase) - (21 - Constitución) * 0.5`
y con `ModVida(Mago)=7` y Constitución 6 el promedio es -0.5, así que los aumentos son +1, 0,
-1 o -2. `RevivirUsuario` (Modulo_UsUaRiOs.bas:95-104) pone `MinHP = Constitución` recortado a
`MaxHP`, que con `MaxHP` negativo deja al personaje con vida negativa.

Opción `[compat] vida_minima_por_nivel` (por defecto 1 en `server.toml`; 0 = VB6):
- al subir de nivel, el aumento de vida no baja de ese mínimo;
- al entrar al juego, si la vida máxima quedó por debajo de `15 + (nivel-1) * mínimo`, se sube a
  ese valor (y, si está vivo con la vida en 0 o menos, se llena). Queda en el log del servidor.
Tests: `auditoria_combate.rs` (mago Constitución 6 con y sin la opción, reparación).

## D-068 — `datos-editados/`: cambios de datos sin tocar `Servidor/`

`Servidor/` sigue sin modificarse. Los cambios de datos van en `datos-editados/` (misma forma que
`Servidor/`), que el pipeline y `install-ubuntu.sh` copian **encima** de los datos originales al
desplegar. Es la carpeta por defecto del editor de datos, así que lo que se edita ahí se publica con
un push.

Primer cambio: 14 pergaminos que existían en `obj.dat` pero ningún NPC vendía (Celeridad, Fuerza,
Torpeza, Debilidad, Estupidez, Llamado Musical, Llamado a la Naturaleza y los de clase) se agregan a
los magos: Ullathorpe (46), Lindos (61), Nix (47), Nueva Esperanza (104), Arghal (156) e
Illiandor (157).

Hallazgos sobre los datos originales (no son bugs del servidor; el VB6 se comporta igual):
- `NPCs.dat` dice `NumNPCs=620` pero tiene 277 secciones. Los mapas piden 21 números que no existen
  (318 apariciones, sobre todo el 609 en los mapas 746-796 y el 598 en 113-114 y 754-757); 598 y 599
  están comentados (`'[NPC598]`). `OpenNPC` devuelve 0 y no aparece nada, igual que en el VB6.
- 50 de los 123 bichos hostiles no tienen `GiveGLD` (animales, elementales, etc.): no dan oro por
  diseño. Los que sí tienen dan `GiveGLD × 40` (FileIO.bas:2015) al piso, o al bolsillo si pasa de
  100.001 (MODULO_NPCs.bas:691).

## D-069 — Oro para los bichos que no daban (pedido del dueño del juego)

30 bichos hostiles sin `GiveGLD` reciben uno proporcional a su vida: la mediana de `GiveGLD/MaxHP`
de los bichos con vida parecida (entre la mitad y el doble) que sí daban oro. Quedan afuera las
invocaciones y familiares (los de `NumNpc` en Hechizos.dat y los marcados `'Invocado`/`'FAMILIAR`,
para que no se pueda farmear oro invocando), el Lobo y el Zombie mágicos y el Bardo de las ciudades.
Va en `datos-editados/Dat/NPCs.dat`; `Servidor/` no se toca.

## D-070 — Ciudades, comerciantes y guardias de facción (pedido del dueño del juego)

Todo en `datos-editados/` (Servidor/ sin tocar); detalle de cada cambio en
`docs-migracion/ORDEN-CIUDADES-log.json`.
- Facciones: los guardias del Caos (13, 110, 111) tenían `NpcType=2` (GuardiaReal) y por eso
  defendían como guardias reales; pasan a 8 (Guardiascaos), como en el AO original. Los 6 y 49 se
  llaman "Guardia de la Sagrada Orden"; el 138 es de la Milicia Republicana.
- Guardias por ciudad según su Noble: Sagrada Orden en Ullathorpe, Nix, Banderbill, Arghâl y la
  Avanzada Imperial; Milicia en Suramei, Illiandor, Lindos y la zona republicana; Caos en Orac,
  Ruinas Caóticas, Kerthon e Infierno. Rinkel, Nueva Esperanza y Tiama quedan neutrales.
- 23 comerciantes nuevos para que cada ciudad tenga uno de cada tipo.
- Números de NPC inexistentes en los mapas reemplazados por el más parecido según el contexto
  (249 apariciones); 598/599 y los del mapa 355 y 851 quedan como estaban.
- Salidas arregladas: Orac 180 (77,53), Castillo Maldito 818 → 827 y Lindos 64 → 572.
- Los mapas editados van al parche del cliente sólo si el original del cliente era igual al del
  servidor (7 de los 53 tienen gráficos distintos en el cliente y se dejan).

## D-071 — La runa se usa estando muerto (pedido del dueño del juego)

En el VB6 la runa (`otRuna` = 38) sólo se atiende en `EquiparInvItem` (InvUsuario.bas:799-838):
exige zona segura y lleva siempre a Nix (34, 40, 87). Pero `HandleEquipItem`
(Protocol.bas:2905) corta a los muertos ("Dead users can't equip items") y `UseInvItem` no tiene
`Case otRuna`, así que **muerto no hay forma de usarla**, y el cliente nuevo ni siquiera manda
`EquipItem` estando muerto (sólo `UseItem`). En el AO clásico la runa es justamente la forma de
volver a la ciudad muerto. Además el VB6, tras el viaje, cae en `If muerto = 1` con
`muerto As String` vacío (error 13, logueado por el `Errhandler`).

`[compat] runa_muerto` (por defecto `true` en `server.toml`; `GameOptions` por defecto `false`):
- La runa se atiende con `UseItem` (tecla U, doble clic del cliente nuevo) y con `EquipItem`
  (exe viejo), también muerto. Por `EquipItem` toma el intervalo de usar, así el doble clic
  (`EquipItem` + `UseItem`) no viaja dos veces.
- Vivo sigue exigiendo zona segura (como el VB6); muerto anda desde cualquier mapa.
- No anda navegando (el VB6 dejaba al usuario con `Navegando = 1` en tierra) ni preso
  (`Counters.Pena > 0`: la cárcel es zona segura y el VB6 dejaba salir con la runa).
- Destino: vivo, el punto de su ciudad de hogar (el VB6 siempre Nix 34, 40, 87; hoy es lo mismo,
  y se quita el error 13). Muerto (pedido del dueño del juego): al lado del
  sacerdote (`NPCtype = Revividor`, el más cercano al punto de la ciudad) de su ciudad de hogar,
  en la posición legal libre más cercana (`ClosestLegalPos`), para que lo resucite. La ciudad de
  hogar es `UserList.Hogar`; en el VB6 `eCiudad` sólo tiene `cNix = 1` (Declares.bas:116), el
  cliente siempre manda `homeland = 1` y `/HOGAR` también lleva a Nix, así que hoy es siempre
  Nix (`[NIX]` de Ciudades.dat). Si no hay sacerdote, al punto de la ciudad.
- No resucita y no se gasta.

## D-072 — La poción violeta cura el veneno (pedido del dueño del juego)

Referencia: `docs-migracion/REFERENCIA-AO.md` §2.3. En AO (ao-libre `InvUsuario.bas:1897-1902`,
`otCuraVeneno`) la poción violeta (`TipoPocion = 5`: objetos 166 y 890) cura el envenenamiento y
se consume siempre. El VB6 de CoverAO la cambió (InvUsuario.bas:1136-1146): sólo saca la parálisis
y, si no estás paralizado, dice "Solo puedes utilizarla si estas paralizado" sin gastarla; el veneno
sólo se curaba con hechizo o muriendo. El `Case 7` "Remover Parálisis" (InvUsuario.bas:1152-1165)
nunca hace nada: un `Exit Sub` antes del código. Y el obj 893 "Poción de Remover Parálisis
(Alquimia)" tiene `TipoPocion=5` en Obj.dat. No es un problema del cliente (manda `UseItem`).

`[compat] pocion_violeta_cura_veneno` (por defecto `true` en `server.toml`):
- `TipoPocion 5`: cura el veneno ("Te has curado del envenenamiento.") sin exigir parálisis y se
  gasta siempre, como en AO. Ya no saca la parálisis.
- `TipoPocion 7`: se ejecuta el código inalcanzable del VB6 (saca la parálisis y se gasta; si no
  estás paralizado avisa y no se gasta).
- La poción cuyo nombre contiene "Remover Par" (obj 893) se trata como `TipoPocion 7` aunque
  Obj.dat diga 5 (no se copia Obj.dat entero a `datos-editados/` por un solo valor).
Con `false`, el VB6 tal cual. Tests en `ao-server/tests/auditoria_items.rs`.

## D-073 — `/HOGAR` muerto vuelve al sacerdote de la ciudad de hogar

**Reemplazada por D-074** (pedido del dueño del juego): `/HOGAR` ya no teletransporta.
`corregir_hogar` se sigue aceptando en `server.toml` pero no tiene efecto.

`HanDleHogar` (Protocol.bas:4836-4847) llama `WarpUserChar(1, UserIndex, 34, 40, 87)` con los
argumentos corridos: mueve al **usuario 1** al mapa `UserIndex`. El port lo replicaba (R-067,
`usercmds.rs`). `[compat] corregir_hogar` (por defecto `true`): el muerto va al lado del sacerdote
de su ciudad de hogar (`llevar_al_sacerdote`, lo mismo que la runa muerto, D-071), salvo preso.
Sin la demora de AO 0.13 (`(distancia+1)×20` s, tope 60): queda para cuando el dueño lo pida.
Con el exe distribuido `/HOGAR` no es alcanzable (D-064); el cliente nuevo sí lo manda.

## D-074 — `/HOGAR` elige la ciudad del sacerdote como hogar (pedido del dueño del juego)

"/HOGAR se utiliza para cuando clickeás un sacerdote: que la ciudad donde está el sacerdote pase a
ser donde te lleva cuando tirás la runa." Deshace D-073. `[compat] hogar_sacerdote` (por defecto
`true` en `server.toml`; `GameOptions` por defecto `false` = `HanDleHogar` del VB6, R-067):
- Hace falta tener seleccionado (último NPC cliqueado, `flags.TargetNPC`, como `/RESUCITAR`) un
  sacerdote (`NPCtype = Revividor`; los `NpcType = 9` de los datos son demonios y no cuentan) a 10
  baldosas o menos (la distancia que usa el VB6 para resucitar y curar, Protocol.bas:4949/4986).
  Si no: "Primero hacé clic en un sacerdote.". Vivo o muerto, no mueve al personaje.
- La ciudad del sacerdote: la `Ciudad=` de su mapa en `Dat/CiudadesFaccion.dat` (D-075) buscada
  entre las secciones de `Dat/Ciudades.Dat` (sin mirar mayúsculas ni tildes), o si no la ciudad de
  Ciudades.Dat con ese `MAPA`. Así una ciudad de varios mapas (Lindos 62/63/64, Banderbill
  58-61...) resuelve a la misma. Un sacerdote fuera de toda ciudad (dungeons, arenas) se
  rechaza: "Este sacerdote no pertenece a ninguna ciudad.". Si no: "Tu nuevo hogar es X.".
- `Hogar` guarda el número de sección de Ciudades.Dat (1 = `[NIX]`, el `cNix` del VB6), en la
  misma clave `INIT/Hogar` del charfile, que el VB6 lee como Byte. Los personajes existentes
  tienen 1 y siguen en Nix; un valor fuera de rango cuenta como Nix. Los nuevos siguen naciendo en
  Nix (el cliente manda `homeland = 1`).
- `datos-editados/Dat/Ciudades.Dat`: se agregan al final (el VB6 sólo lee `[NIX]`) Suramei (6),
  Illiandor (7), Rinkel (8), Nueva Esperanza (9), Tiama (10), Orac (11), Avanzada Imperial (12) y
  Avanzada Republicana (13), con el punto dos baldosas al sur de su sacerdote. Las cinco del VB6
  (NIX, Ullathorpe, Banderbill, Lindos, Arghal) quedan con los mismos números.
- La runa (D-071) usa ese hogar: vivo va al punto de la ciudad; muerto, al lado de su sacerdote
  (si el mapa del punto no tiene, el de otro mapa de la misma ciudad, p. ej. la abadía de Lindos).
Tests: `ao-server/tests/ciudades.rs` (con `datos-editados/` encima).

## D-075 — Ciudades por facción: zonas seguras y guardias (pedido del dueño del juego)

"Dependiendo qué alineación tenés, algunas ciudades son seguras y en las inseguras los guardias
deberían atacarte." `[compat] ciudades_faccion` (por defecto `true`; `false` = VB6). Tabla nueva
editable `datos-editados/Dat/CiudadesFaccion.dat` (cp1252): `[MAPAn] Faccion=Real|Milicia|Caos|
Neutral`, `Ciudad=`, `Segura=0` opcional. Sin el archivo no cambia nada. Facciones según los
guardias y Nobles de D-070 (`ORDEN-CIUDADES-log.json`):
- Sagrada Orden (Real): Ullathorpe 1, Nix 34, Banderbill 58-61/364/844, Arghâl 150/151/156,
  Avanzada Imperial 770.
- Milicia: Suramei 183/184/185/449, Illiandor 179/194, Lindos 62/63/64, Avanzada Republicana 815;
  la zona republicana 806-824 con `Segura=0` (sus guardias son de la Milicia, pero no protege).
- Caos: Orac 180/181/258, Ruinas Caóticas 793, Fortaleza Kerthon 838, Infierno 239.
- Neutral: Rinkel 20/99/100/101, Nueva Esperanza 112, Tiama 218.

Bando del jugador como lo muestra `LookatTile` (GameLogic.bas:756-800): Armada o `Ciudadano` =
Real; Fuerzas del Caos o `Renegado` = Caos; Milicia o `Republicano` = Milicia (al enlistarse el VB6
pone `Ciudadano`/`Renegado`/`Republicano` en 0, ModFacciones.bas:28-29, por eso hay que mirar las
dos cosas). El VB6 no protege a los newbies de los guardias ni en `PuedeAtacar`: se deja igual.
- **PvP** (`PuedeAtacar`, después de los chequeos del VB6 y antes del trigger 4): si la víctima
  está en un mapa `Segura` de su facción, o en uno neutral, "Esta es una zona segura, aqui no
  podes atacar otros usuarios." (el mensaje de `MapInfo.Pk = False`). Cuenta sólo la víctima: el
  de la ciudad puede atacar al intruso. En una ciudad enemiga se lo puede atacar.
- **Guardias** (`GuardiasAI`, `PersigueCriminal`, `PersigueCiudadano`): un guardia (`NpcType` 2 u
  8) en un mapa con facción Real, Milicia o Caos ataca y persigue a los de las otras dos facciones
  (Sagrada Orden: renegados y republicanos; Milicia: renegados y ciudadanos; Caos: ciudadanos y
  republicanos), además de al que lo atacó, como el VB6. En mapas sin facción, como el VB6
  (`esRene` / `Not esRene`; ojo: el guardia del caos ataca a los del Caos, que tienen
  `Renegado = 0`).
- **Runa vivo**: además de `MapInfo.Pk = False` (VB6), sirve en baldosas de zona segura (trigger 4)
  y donde el jugador está protegido por la ciudad. Hoy todos los mapas tienen `Pk=0` (inseguros),
  así que sin esto la runa vivo no se podía usar en ningún lado.
- **Cliente**: `ao-publicar datos-cliente` agrega a cada mapa de `coverao-datos.json` `faccion`
  (`Real`/`Milicia`/`Caos`/`Neutral`, vacío si no es de ninguna), `ciudad` y `ciudad_segura`.
Tests: `ao-server/tests/ciudades.rs`, `ao-publicar` (`faccion_de_las_ciudades`).

## D-076 — Vida por nivel con Constitución mínima 16 (opción (a) aprobada por el dueño)

`CheckUserLevel` (Modulo_UsUaRiOs.bas:412): `Promedio = ModVida - (21 - Constitución) * 0.5`; con
Constitución 6 (la de creación) un mago tiene promedio -0.5. `[compat] constitucion_minima_vida`
(por defecto 16; 0 = VB6) usa `max(Constitución, 16)`: con Constitución ≤ 16 el promedio es `ModVida - 2.5` (mago 4.5, guerrero 7.5). El piso de
D-067 sigue. Al entrar, si la opción está activa, la vida máxima pasa a `15 + (nivel-1) ×
promedio` (redondeado) **sólo si es mayor** que la actual (nunca baja a nadie); la vida actual no
pasa de la máxima y se llena si está vivo con 0 o menos (como `reparar_vida_maxima`). Queda en el
log ("D-076: ..."). Ejemplo: mago nivel 19 con Constitución 6 → 15 + 18 × 4.5 = 96.
Tests: `ao-server/tests/ciudades.rs` (`vida_*`).

## D-077 — `corregir_overflow_criminal` activado por defecto

R-023 expulsaba a los renegados al entrar o al cruzarse con otro jugador. Con las ciudades por
facción (D-075) los renegados son una facción jugable, así que el arreglo pasa a venir activado
(serde y `Default`); `false` vuelve al VB6. El mapa del mundo muestra la facción de cada ciudad y
si es segura (campos `faccion`, `ciudad`, `ciudad_segura` de `coverao-datos.json`).

## D-078 — Resucitar con el sacerdote fallaba a veces

Tres causas en el VB6, las tres reproducidas por el port:
1. `Accion` (Acciones.bas:17) sólo mira la baldosa exacta del clic. El sprite del NPC ocupa también
   la baldosa de arriba y `LookatTile` sí la considera (GameLogic.bas:706), pero el doble clic / clic
   derecho sobre la cabeza del sacerdote no hacía nada.
2. `RevivirUsuario` (Modulo_UsUaRiOs.bas:86) reinicia `IntervaloRevive` en cada clic: si el jugador
   sigue haciendo clic, la espera de 5 s no termina nunca.
3. El sacerdote pone `MinHP = MaxHP` estando muerto y `DarVida` después la baja a la Constitución:
   revive con muy poca vida.

`[compat] corregir_resucitar` (por defecto `true`; `false` = VB6): `Accion` toma el NPC de la
baldosa de abajo si en la del clic no hay ninguno, otro clic mientras se resucita no reinicia la
espera, el sacerdote avisa "El sacerdote te está resucitando..." y revive con la vida llena.
Test: `ao-server/tests/auditoria_combate.rs` (`resucitar_con_el_sacerdote`).

## D-079 — Validar los atributos de creación

`ConnectNewUser` (TCP.bas:332-342) suma `ModRaza` a lo que mande el cliente y sólo rechaza si la
Fuerza queda en 0. Los dos clientes reparten 40 puntos sobre una base de 6 con tope 18 por atributo
(`frmCrearPersonaje.frm:1775-1789` y `:2070-2076`; `ao-client/src/pantallas.rs`), sin obligar a
gastarlos todos. `[compat] validar_atributos_creacion` (por defecto `true`; `false` = VB6): cada
valor entre 6 y 18 y la suma no más de 70; si no, "Atributos inválidos." (el mensaje que el VB6 ya
usa para la Fuerza 0) y no se crea el personaje (queda en el log `hack`).
Test: `ao-server/tests/auditoria_items.rs` (`atributos_de_creacion_validados`).

## D-080 — Probabilidad de drop por objeto y drops en los NPC hostiles

`OpenNPC` pone `ProbTirar = 9` a cada `ObjN` (MODULO_NPCs.bas:797-806) y casi ningún NPC hostil
tenía objetos. `[compat] drop_probabilidad_por_objeto` (por defecto `true`; `false` = VB6): un
tercer campo `ObjN=idx-cant-prob` (en %, 0..100) da la probabilidad de ese objeto; sin el campo,
9 %. El VB6 lee sólo los dos primeros campos, así que el archivo nuevo es compatible (ojo: el
`ReadField(3, …)` del VB6 con dos campos vuelve a empezar y devuelve el primero; por eso se
cuentan los guiones). `BackUPnPc` guarda el tercer campo si no es 9.
Datos: `datos-editados/Dat/NPCs.dat`, 119 NPC con drops (fauna: pieles y carne; no muertos:
minerales y pociones; orcos, bandidos y similares: pociones, hierro, lingotes; jefes, golems y
dragones: lingotes y pociones en cantidad). El Ent (NPC592) tenía `Item1=58-10` (nunca se leía):
pasa a `Obj1`. `ao-publicar datos-cliente` muestra la probabilidad de cada objeto (`prob / 100`).
Tests: `ao-server/tests/ciudades.rs` (`drops_con_probabilidad_por_objeto`), `ao-publicar`.

## D-081 — `otMapas` deja de valer 38

`otRuna = 38` y `otMapas = 38` (Declares.bas:539-541). Ningún código usa `otMapas` y los dos
objetos con `ObjType=38` (854 y 606) son runas, así que en Rust `OT_MAPAS` pasa a 37 (libre).
Sin cambios de comportamiento ni de datos. Test: `auditoria_items.rs` (`runa_y_mapas_no_comparten_tipo`).

## D-082 — Distribución de vida de AO 0.13

`CheckUserLevel` (Modulo_UsUaRiOs.bas:436-445): con promedio entero el mago tiene un caso aparte
(33/33/34 % de +1/0/-1, el TODO dice "sacar en la 0.13") y el resto usa
`DistribucionSemienteraVida(1)` en vez de `DistribucionEnteraVida(1)`. `[compat]
distribucion_vida_013` (por defecto `true`) aplica la corrección de AO 0.13 (ao-server
Modulo_UsUaRiOs.bas:663). `datos-editados/Dat/Balance.dat`: `[DISTRIBUCION]` E = 10/20/40/20/10 y
S = 10/40/40/10 (ao-server Balance.dat:154-165). Se combina con D-076 (Constitución mínima 16) y
D-067 (piso de vida por nivel): un mago con Constitución ≤ 16 tiene promedio 4.5 y gana 6/5/4/3
con 10/40/40/10 %. Tests: `ao-game niveles` (`aumento_hp_correccion_013`), `ciudades.rs`
(`distribucion_de_vida_013`, `vida_*`).

## D-083 — Poción Anti-Estupidez

`TipoPocion = 9` (obj 896) no tiene `Case` en `UseInvItem` (InvUsuario.bas:1084-1167). `[compat]
pocion_anti_estupidez` (por defecto `true`): como la `TipoPocion=9` de AO20 y el hechizo
`RemoverEstupidez`, saca la estupidez (`DumbNoMore`, "Te has curado de la estupidez.") y se gasta
siempre. La 8 ("Portal", obj 895) sigue sin hacer nada (D-646 la sacó de la alquimia): en AO20 la 8 es anticeguera, que no
coincide con el nombre, y ningún NPC vende ni la 895 ni la 896 (sólo un GM puede crearlas; no hay
alquimia), así que no hay que sacarlas de ninguna venta.
Test: `auditoria_items.rs` (`anti_estupidez_cura_la_estupidez`, `pociones_sin_case_en_el_vb6_no_hacen_nada`).

## D-084 — Tope de las pociones de atributo

Las pociones amarilla y verde (InvUsuario.bas:1086-1113) sólo topean en `MAXATRIBUTOS` (35).
`[compat] tope_pociones_atributo` (por defecto `true`): además, no más del doble del atributo
original (`UserAtributosBackUP`), como AO 0.13 (ao-server InvUsuario.bas:1824, :1847). Con el
backup en 0 no se topea. Test: `auditoria_items.rs` (`pociones_de_atributo_con_tope_doble`).

## D-085 — Oro de un NPC muerto sin usuario

`NPCTirarOro` con `GiveGLD > 100001` (MODULO_NPCs.bas:709-710) suma el oro a
`UserList(UserIndex)`; con `UserIndex = 0` da error 9 y `MuereNpc` corta antes de tirar los
objetos y del respawn. `[compat] oro_npc_sin_usuario_al_piso` (por defecto `true`): lo tira al
piso en pilas de 10.000. Test: `ciudades.rs` (`oro_de_npc_sin_usuario_cae_al_piso`).

## D-086 — Chequeos de AO 0.13 al enlistarse

`EnlistarArmadaReal`/`EnlistarMilicia`/`EnlistarCaos` (ModFacciones.bas:9-240) no tienen tope de
reenlistadas, aunque los GMs y los clanes escriben `FACCIONES/Reenlistadas = 200` al echar a
alguien en forma definitiva (Protocol.bas:10937, :11011) y `/INFO` muestra `Reenlistadas`,
`NivelIngreso`, `MatadosIngreso` y `FechaIngreso` (Modulo_UsUaRiOs.bas:860-874), que nadie
escribía. `[compat] facciones_013` (por defecto `true`), como AO 0.13 (ao-server
ModFacciones.bas `EnlistarArmadaReal`, `EnlistarCaos`):
- Armada: no entra quien mató ciudadanos ("Has asesinado gente inocente, no aceptamos asesinos en
  las tropas reales!"); Milicia: ídem con republicanos; Caos: sin este chequeo (como 0.13).
- Más de 4 reenlistadas: "Has sido expulsado de … demasiadas veces!"; con 200, el mensaje de la
  expulsión definitiva.
- Al entrar suma una reenlistada en el charfile y la primera vez guarda `NivelIngreso`,
  `FechaIngreso` (`aaaa-m-d`) y `MatadosIngreso`.
Los requisitos propios de CoverAO (15/10/30 muertes, niveles 25/25/40) no cambian.
Test: `ao-server/tests/facciones.rs` (`armada_real_reenlistadas_y_ciudadanos_matados`).

## D-087 — Fin de comercio entre usuarios sin comercio

`HandleUserCommerceEnd` evalúa `UserList(.ComUsu.DestUsu)` aunque `DestUsu = 0` (Protocol.bas:1929,
AUDITORIA-2 A2-01): error 9, log y desconexión. El cliente lo manda al cerrar la ventana aunque el
otro ya haya terminado. `[compat] ignorar_fin_comercio_sin_comercio` (por defecto `true`): sin
comercio en curso se ignora. Tests: `ciudades.rs` (`fin_de_comercio_sin_comercio_se_ignora`),
`auditoria_paquetes.rs`.

## D-088 — Los sacerdotes no atienden a los enemigos de su ciudad

Con ciudades por facción (D-075), un renegado podía resucitar en el sacerdote de una ciudad de la
Sagrada Orden. `[compat] sacerdotes_faccion` (por defecto `true`; sólo con `ciudades_faccion`): el
sacerdote de una ciudad de facción no resucita (doble clic, `Accion`, Acciones.bas; `/RESUCITAR`,
Protocol.bas:4949), no cura (`/CURAR`, :4986) ni acepta `/HOGAR` (D-074) de los enemigos de la
ciudad, con la misma tabla que los guardias: Sagrada Orden → renegados y republicanos; Milicia →
renegados y ciudadanos; Caos → ciudadanos y republicanos. Las neutrales atienden a todos. Mensaje:
"El sacerdote no atiende a los enemigos de <ciudad>.". Test: `ciudades.rs` (`sacerdote_no_atiende_a_enemigos`).

## D-089 — Hogar por defecto según la facción

`[compat] hogar_por_faccion` (por defecto `true`; con `hogar_sacerdote` y `ciudades_faccion`): si
el `Hogar` del personaje no existe en `Ciudades.Dat` o es una ciudad de una facción enemiga, la
runa (vivo o muerto) usa la ciudad de su facción: renegado → Rinkel, Sagrada Orden (ciudadano o
Armada) → Nix, Milicia (republicano o miliciano) → Illiandor, Fuerzas del Caos → Orac (la ciudad
del Caos de `Ciudades.Dat`; tiene sacerdote). El `Hogar` guardado no cambia. Como todos los
personajes nacen con hogar Nix, un renegado vuelve a Rinkel y un republicano a Illiandor sin
tener que elegir. Test: `ciudades.rs` (`hogar_por_defecto_segun_faccion`).

## D-090 — Faltas de ortografía en mensajes

Se corrigen sin opción (sólo texto): "deves estar en Zona Segura" → "debes" (InvUsuario.bas:802),
"Has asesino ciudadanos" → "Has asesinado" (Acciones.bas:126, :138), "¡¡Hás sido resucitado/curado!!"
→ "Has".

## C-001 — Cliente nuevo: atajos, fabricar N, contraseña, colores, mapa, cursores y login

Cambios de comportamiento del cliente nuevo (`ao-client`) respecto del VB6 (fila 67 de
`PLANES.md`, REFERENCIA-AO §3 #5, #13, #14):

- **Modificadores de raza** del formulario de creación: salen de `Balance.dat [MODRAZA]` (con el
  editado encima), que `ao-publicar datos-cliente` agrega como `razas` a `Init/coverao-datos.json`;
  sin el archivo se usan los mismos valores embebidos. El viejo tenía una tabla fija que no
  coincidía con el servidor. El formulario además no deja mandar atributos fuera de 6..18 o que
  sumen más de 70 (D-079).
- **Barra de atajos 1-0** (como AO20): objetos e hechizos arrastrados a 10 cuadros; la tecla los
  usa/equipa/prepara. No choca con los macros F1-F11 (si una tecla 1-0 está asignada a otra
  acción, gana esa). Se guardan por personaje en `coverao.toml`.
- **Fabricar N** en herrería/carpintería: el servidor fabrica de a uno (`CraftBlacksmith` /
  `CraftCarpenter`), así que el cliente manda N pedidos espaciados 0,9 s (`INT_MACRO_TRABAJO`) y
  corta con "No tenés suficientes...", sin energía, muerto o con *Detener*.
- **Cambio de contraseña** en Opciones → Cuenta (`ChangePassword`). El servidor (VB6 y Rust)
  guarda `UCase$(nueva)` y el login compara exacto: el cliente avisa que hay que entrar en
  mayúsculas. Queda para el servidor decidir si compara sin distinguir mayúsculas.
- **Colores de los nombres** por facción, en una tabla (`mundo::COLORES_NOMBRE`): renegado gris,
  ciudadano y Armada Real azul, Caos rojo, Milicia/República naranja, staff amarillo (el viejo
  pintaba la Armada verde-amarillo y usaba otro verde para el GM en `CharStatus`). Con
  `UpdateTagAndStatus` criminal, un imperial o miliciano pasa a gris. Los colores de la pantalla
  de la cuenta usan la misma tabla.
- **Mapa del mundo** con pestañas (Superficie, Inframundo, Dungeons, Otros lugares) en vez de los
  dos íconos del `Mapa.frm`; nombres de ciudades con su facción; lista de dungeons con nivel
  aproximado (estimado con la vida de las criaturas) y el panel de criaturas y drops.
- **Cursores** propios según la acción (guantelete de `MAIN.cur`, mira de hechizo, de
  proyectiles, de trabajo con la herramienta, robar, domar, NPC, objeto, arrastrar); Opciones →
  Video vuelve al del sistema.
- **Pantalla de conexión**: botones con las imágenes *over/apretado* del `frmConnect` en vez de un
  recuadro genérico, campos sobre las cajas del fondo, ojo para ver la contraseña, avisos dentro
  del panel, estado del servidor (conexión TCP de prueba cada 15 s, sin mandar nada) y versión.
  Crear cuenta y crear personaje con el estilo medieval; botones de la cuenta con sus imágenes.
- Al usar un objeto de tipo mapa se abre el mapa del lugar con `ObjType` 37 (D-081), no 36
  (pasajes).

## D-091 — Cambiar la contraseña la dejaba en mayúsculas

`HandleChangePassword` (Protocol.bas:6027-6041) guarda `UCase$(nueva)` y el login compara la
contraseña exacta: después de cambiarla había que entrar escribiéndola en MAYÚSCULAS.
`[compat] contrasena_respeta_mayusculas` (por defecto `true`; `false` = VB6) guarda la nueva como se
escribió; la actual se sigue comparando sin distinguir mayúsculas, como el VB6.

## D-092 — Bajarse del barco sólo al lado de la costa

`UseInvItem` `Case otBarcos` (InvUsuario.bas:1347-1353) exige agua al lado para subir, pero con
`Or .flags.Navegando = 1` deja bajar en cualquier lado y el jugador queda parado en el agua.
`[compat] desembarcar_en_costa` (por defecto `true`; `false` = VB6): navegando, hace falta una
baldosa de tierra libre al lado (`LegalPos(..., PuedeAgua=False, PuedeTierra=True)`); si no, "¡Debes
acercarte a la costa para bajar del barco!". Test: `auditoria_items.rs`
(`bajar_del_barco_solo_en_la_costa`).

## D-093 — Color de nombre de los NPC de las ciudades por facción

`MakeNPCChar` (MODULO_NPCs.bas:457) manda `privileges = 0`: todos los NPC con nombre blanco.
`[compat] colores_npc` (por defecto `true`): guardias (por la facción de su ciudad, o la propia si el
mapa no tiene) y NPC no hostiles de una ciudad por facción mandan 12 (Sagrada Orden), 13 (Caos) o 14
(Milicia): el código de usuario + 10, para que el cliente nuevo distinga NPC de jugadores. El cliente
viejo no conoce esos valores (`Select Case .Priv`, TileEngine.bas:313) y los deja en blanco, con
sonido de pasos como a cualquier NPC. Las criaturas hostiles quedan en blanco. El cliente nuevo pinta
los renegados en un gris más oscuro (135) para que no se confundan con el blanco.
Test: `ciudades.rs` (`colores_de_nombre_de_los_npc`).

## C-002 — El agua del barco se apilaba

El cliente pide `SND_NAVEGANDO` (50.wav, ~1,9 s) en cada paso del barco (`DoPasosFx`,
TileEngine.bas:505); el viejo tenía un límite de buffers de DirectSound, el nuevo los superponía
sin límite y aturdía. Ahora los sonidos continuos (el 50) no se relanzan mientras suenan (la
duración sale del encabezado del `.wav`) y ningún efecto arranca dos veces en menos de 80 ms.

## C-003 — Cliente nuevo: faltantes de REFERENCIA-IMPERIUM (lado cliente)

Sólo `server-rs/crates/ao-client/`. Módulos nuevos: `gm.rs`, `foro.rs`, `zonas.rs`, `pantalla.rs`.
Las ventanas nuevas usan el estilo de la clásica (formulario de Windows en el clásico exacto,
medieval en el mejorado) con los controles en las posiciones del `.frm`.

**Paquetes (§2.1)**
- `ForumPost`: `frmForo` completo (lista de títulos, leer, *Dejar Mensaje* con título y texto de
  hasta 450 letras, como `Left$(…, 450)`). Antes el foro era un texto de sólo lectura.
- `ShowGMPanelForm` / `RequestUserList`: `frmPanelGm` con sus seis solapas y los 77 botones del
  formulario. Cada botón escribe el comando y lo pasa por el intérprete del chat (como
  `ParseUserCommand` en el viejo); los `InputBox` y los "¿Seguro…?" son ventanas propias. El
  `ComboBox` de usuarios es un campo más una lista desplegable; *Actualizar* manda
  `RequestUserList` (el servidor sólo lista usuarios comunes, no GM). No se copió que *Cerrar*
  mande `CreateNPC(581)` (resto de una prueba) ni el botón "Particulas Eter" (sin código). La
  solapa *Player* separa los grupos 8 px en vez de 16 para que el panel (565 px + título en el
  viejo) entre en 800×600. `/BORRARPENA` pide también el texto nuevo (el comando lo exige).
- `ShowMOTDEditionForm` / `SetMOTD`: `frmCambiaMotd` (texto de varias líneas, ocho colores,
  negrita / cursiva, validación de los cinco `~` por línea como `cmdOk_Click`).
- `SendNight`: el mundo se tiñe con (170, 170, 170), el `m_Color_Noche` de `clsMeteorologic`, en
  1,5 s. El `HandleSendNight` del cliente viejo no hacía nada.
- `ParticleCreate` / `DestParticle`: los nombres están cruzados en el VB6
  (Protocol.bas:16634-16660): el 113 (`DestParticle`, que arma `PrepareMessageCreateParticle` con
  posición y número) **crea** la partícula y el 111 (`ParticleCreate`, que arma
  `PrepareMessageDestParticle` sólo con la posición) la **saca**. El cliente nuevo hacía lo
  contrario con el 113 e ignoraba el 111. Ningún servidor (VB6 ni Rust) los manda hoy.
- `EquitateToggle`: montado no se camina a baldosas con trigger 1, 2, 4 o ≥ 20 (`LegalPos`,
  TileEngine.bas:684-688; antes el personaje "rebotaba"), no suenan los pasos propios
  (`DoPasosFx`), y se ve "Montando" en el estado.
- `ShowCorreo`: abre `frmCorreo` (igual al viejo, con el borrador y el objeto a adjuntar). Como en
  el viejo, no puede enviar ni recibir: no hay paquetes de correo en el protocolo. La ventana lo
  dice.

**Ventanas del cliente viejo (§4)**: además de las de arriba, `frmMessageTxt` (10 mensajes
predefinidos en `[juego] mensajes`; `/MENSAJES` o el menú del chat; Alt+Mayús+1…0 los dicen: en
el viejo el formulario no tenía con qué dispararlos y Alt+número ya lanza hechizos), `frmtip`
(consejo al entrar, con "Mostrar próxima vez" = `[juego] consejos`; `/CONSEJO`), los enlaces del
`frmLauncher` en la pantalla de conexión (`[juego] web`, `foro`, `manual`; sólo `http(s)://`, se
abren con `rundll32 url.dll` / `xdg-open`) y *Editar códice* / *Editar web* del clan en la
interfaz nueva.

**§6**: #5 `/RETIRAR` sin cantidad pregunta antes de mandar `LeaveFaction`; #17 montura; #20
foro; #32 panel de GM, MOTD y lista de usuarios; #33 web y códice; #45 noche y partículas; #46
aviso al entrar o salir de una ciudad segura / enemiga (con `faccion` / `ciudad_segura` de
`coverao-datos.json` y el bando según el color del propio nombre; mismas reglas que
`ao-game/src/ciudades.rs`); #48 mensajes, consejo y enlaces; #49 se quitó `/BETA`.

**Pantalla completa sin bordes** (Opciones → Video; `[video] sin_bordes`): miniquad 0.4.11 sólo
tiene `set_fullscreen`. En Windows su pantalla completa ya es una ventana `WS_POPUP` del tamaño
exacto del monitor, y por cubrirlo al píxel el sistema la presenta como exclusiva (por eso se
congela al compartirla). El modo nuevo deja la misma ventana sin decoración un píxel más alta que
el monitor donde está, con la API de Windows (`pantalla.rs`). En Linux/X11 la pantalla completa de
miniquad ya es una ventana sin bordes (`_NET_WM_STATE_FULLSCREEN`): los dos modos son iguales.
**No se pudo ejecutar en Windows** (el Wine del entorno no arranca): compila para
`x86_64-pc-windows-gnu` y hay que probarlo en una máquina real.

**Versión del parche** en la pantalla de conexión: `Cliente vX · Parche <texto> (n.º <versión>)`
de `version-cliente.json` (lo escribe el actualizador); la ayuda emergente dice cuándo se instaló.
Sin el archivo: "Parche: sin datos".

**Necesita servidor / protocolo** (el cliente contesta "/X todavía no está disponible en este
servidor" en vez de "comando desconocido"): correo (#21), subastas (#22), reto (#29),
transferir oro (#31), casamiento (#36), amigos (#37), chat global y de facción (#38), borrar
personaje y recuperar cuenta (#47), velocidad de monturas (#42), cascos y escudos de herrería
(#43). Alquimia y sastrería (#25, #26) andan sin tocar el cliente si el servidor reusa
`ShowCarpenterForm` / `CarpenterObjects` (la ventana diría "Carpintero").

## D-094 — Alineación como Imperium / CoverAO V0.9 (REFERENCIA-IMPERIUM §6 #1-#7, #15, #52, #53)

En el VB6 de este repo nadie tiene alineación (los tres estados civiles quedan en 0), nadie puede
ser imperial ni renegado y enlistarse es inalcanzable (REFERENCIA-IMPERIUM §3.1-3.2). `[compat]
alineacion` (por defecto `true`; `GameOptions` `false` = VB6). Cuando las fuentes difieren se sigue
CoverAO V0.9 (`V09/`); lo tomado de InmortalAO (`INM/`) se indica. Código: `ao-game/src/alineacion.rs`.
- **Nacer (#1):** al entrar (`ConnectUser`), un personaje con los seis estados en 0 recibe el de su
  ciudad de hogar según `CiudadesFaccion.dat`: Milicia → republicano, Caos → renegado, cualquier
  otra (Sagrada Orden, neutral o sin hogar válido) → ciudadano (V09/TCP.bas:501-506: Illiandor →
  republicano, si no imperial). Vale para los recién creados y para **los personajes existentes**
  (casi todos tienen hogar Nix ⇒ ciudadanos; los que eligieron con `/HOGAR` una ciudad republicana
  o del Caos quedan republicanos o renegados). Se registra en el log (`alineacion`). Los GM no se
  tocan (conservan el color de GM). `ConnectNewUser` además limpia el estado civil, que
  `ResetFacciones` (TCP.bas:1226) dejaba heredado del usuario anterior del slot, y un personaje
  nuevo con hogar distinto de Nix nace en su ciudad (el VB6 lo dejaba en el mapa 0, TCP.bas:961).
  No se nace en el Dungeon Newbie como en V0.9.
- **Muertes (#2):** `ContarMuerte` suma además `RenegadosMatados`, `CiudadanosMatados` y
  `RepublicanosMatados` (V09/Modulo_UsUaRiOs.bas:1480-1500). Como V0.9, no cuenta si el matador
  tiene más de 10 niveles sobre el muerto ni si el muerto está desnudo.
- **Convertidor y perdón (#3, #4):** el doble clic al NPC `NpcType 18` es `EntrarImperial` /
  `EntrarRepublica` de V0.9 (V09/ModFacciones.bas:39-146): sólo renegados (no Fuerzas del Caos),
  sin clan, cuesta **100.000 de oro** (hay que tenerlos; V0.9 pide "más de"), cambia el hogar a
  Nix / Illiandor. De InmortalAO (INM/Acciones.bas:286-322): pone en 0 las muertes de gente de ese
  bando, para que D-086 no impida enlistarse. Reemplaza el chequeo sobre el índice del NPC (R-048)
  y el texto de `/PERDON`.
- **Renegado (#5):** `/RETIRAR` sin ejército (no hace falta Noble): ciudadano o republicano de
  nivel 15+ y sin clan pasa a renegado, hogar Rinkel (V09/Protocol.bas:15529-15570). Como el
  cliente no pregunta, hay que escribirlo dos veces en menos de un minuto. Con ejército sigue el
  VB6 (frente al Noble; V0.9 lo permite en cualquier lado).
- **Propio bando (#6):** `PuedeAtacar` bloquea (ciudadano o Armada) ↔ (ciudadano o Armada) y
  (republicano o Milicia) ↔ (republicano o Milicia) con el mensaje de `/RETIRAR`; `DoRobar` igual.
  A diferencia de V0.9 el chequeo va **después** del de zona de pelea, para que en arenas y duelos
  se pueda. Renegados y Caos se atacan entre sí. No se tocó `PuedeAyudar` (hechizos de ayuda).
  Como el ataque permitido ya es a un enemigo, `UsuarioAtacadoPorUsuario` y `DoRobar` dejan de
  expulsar de la Armada (el VB6 expulsaba por pegarle a un republicano), y `NPCAtacado` sólo
  considera a los guardias (el VB6 expulsaba por pegarle a cualquier criatura sin `Alineacion`).
  Con eso el #53 (expulsado por agresión queda ciudadano) deja de ser alcanzable.
- **Enlistarse (#7):** el Caos exige ser renegado y deja limpio el estado civil; la Milicia pide 15
  y cuenta a los del Caos (V09/ModFacciones.bas:257-269; el VB6 10, sin Caos), también en
  `/RECOMPENSA`. Armada sin cambios (15, nivel 25). Niveles 25/25/40.
- **#52:** los beneficios de ataque en mapas fijos (58-60, 151, 156) de `PuedeAtacar` no cuentan.
- **#15:** resuelto por #1 (todos los no-GM tienen alineación al entrar).
Tests: `ao-server/tests/alineacion.rs`.

## D-095 — Salas de `/DUELO` y `/DEATH` (REFERENCIA-IMPERIUM #9)

`MapaDuelo = MapaDeath = 1` (Declares.bas:32-33): la sala era Ullathorpe. `[compat] arenas_duelo`
(`true`), `mapa_duelo` (840) y `mapa_death` (841): arenas de 9 celdas que no tenían uso. Se entra
desde cualquier zona segura (la regla de la runa, D-075) en vez de "sólo desde el mapa 1"; no
preso (`Prision.map` 47, no el 66), navegando, montado, comerciando ni estando en la otra sala.
Posición alrededor de (50, 50). Cupos, niveles y mensajes del VB6 (ahora "llena" cuenta sólo a los
de la sala). El derrotado del duelo vuelve muerto a su origen sin tirar el inventario; el que
muere en el deathmatch queda eliminado: vuelve vivo a su origen y `EnDeath = 0`
(Modulo_UsUaRiOs.bas:1119-1123 revivía en la sala para siempre). Desconectarse en la sala guarda
la posición de origen; si un personaje quedó guardado adentro entra en su ciudad. `en_duelo` /
`en_death` se limpian al entrar (el VB6 no los resetea nunca: los heredaba el siguiente usuario
del slot). Datos: zona de pelea (trigger 6) en las celdas de 840 y 841 y se quitan las entradas
caminando desde 836 y 837 (dejaban trabado).

## D-096 — `/APOSTAR` con el Timbero (#10)

`eNPCType.Timbero = 7` (Protocol.bas:6094), pero los `NpcType` de `NPCs.dat` siguen la tabla de
Imperium (Declares.bas:322-335): 7 son los piratas y el Timbero (NPC 144) es 12. `[compat]
timbero_apuestas`: acepta 12 y no 7.

## D-097 — Errores de `ModFacciones.bas` (#11, #12, #13)

`[compat] corregir_facciones`: la Milicia da a enanos y gnomos la 1589 (no la 1587 imperial,
ModFacciones.bas:128-132); `RecompensaMilicia` usa `matadosMilicia` (20..70) y no `matadosArmada`
(:307); `RecompensaCaos` suma renegados, Armada, ciudadanos, milicianos y republicanos
(V09/ModFacciones.bas:567) y no la suma copiada de la Armada (:341); las clases sin `Case` (Ladrón
y trabajadoras, :63-65) reciben la ropa del Mercenario (decisión propia: V0.9 tampoco les da nada).
V0.9 conserva los dos errores de la Milicia; se corrigen igual porque el documento los pide.

## D-098 — El newbie sale a su ciudad (#14)

`QuitarNewbieObj` manda a Nix (InvUsuario.bas:112-119; el `Warp` a Ullathorpe de
Modulo_UsUaRiOs.bas:612-617 queda inalcanzable). `[compat] newbie_a_su_ciudad`: a la ciudad de
hogar, o la de la facción si no le sirve (D-089). **Ojo:** en los `.csm` `Restringir` son 4
caracteres ("Si"/"No") y el código compara con "NEWBIE", así que hoy ningún mapa dispara esto
salvo que un GM lo marque; queda pendiente decidir si "Si" debe contar como NEWBIE.

## D-099 — `/HOGAR` muerto regresa al sacerdote (#16b)

`[compat] hogar_muerto_regresa`: muerto y sin un sacerdote seleccionado a 10 baldosas, `/HOGAR`
lleva al sacerdote de la ciudad de hogar (`RegresarHogar`, V09/Protocol.bas:15592-15600); no desde
la cárcel ni desde una sala. Con sacerdote seleccionado sigue eligiendo hogar (D-074).

## D-100 — Equitación y Navegación suben por uso (#18)

`[compat] skills_montar_navegar`: un paso de cada 20 (al azar) montado o navegando llama a
`SubirSkill`. Sin referencia en la familia; el VB6 no los sube nunca.

## D-101 — Hechizos "Materializar" (#19)

`[compat] hechizo_materializar`: `Tipo = 7` (55 Comida, 60 Bebida) crea una unidad de
`IndiceDeItem` (1 manzana, 43 botella de agua; campo nuevo en `ao-data`) en la baldosa elegida si
está libre (INM/modHechizos.bas:2105-2146).

## D-102 — Veterinaria (#23)

`[compat] veterinaria_cura`: el doble clic a la Veterinaria (`NpcType 11`) cura a las mascotas
activas del usuario. Sin familiares (#35).

## D-103 — Morir en la ciudad propia no tira el inventario (#30)

`[compat] sin_drop_en_ciudad_propia`: si la ciudad protege al muerto (D-075: la de su facción o
una neutral) no se tira nada, como el `Pk = False` de V0.9 (V09/Modulo_UsUaRiOs.bas:1339).

## D-104 — Pasajes de su puerto (#44)

`[compat] pasajes_validar_puerto`: el pirata se reconoce por `NpcType = 7` y el pasaje tiene que
ser de los que ese pirata vende. No se compara `Desde` con el mapa porque es el mapa de la ciudad
y no siempre el del muelle (Rinkel: `desde=20`, pirata en el 99).

## D-105 — Datos de REFERENCIA-IMPERIUM (#8, #16a, #24, #28)

Sólo `datos-editados/`:
- `NPCs.dat`: el Vendedor General (80, presente en todas las ciudades) vende la runa 606;
  textos de los convertidores 171/173 (perdón por 100.000), y de los NPC sin sistema para que no
  prometan nada: Subastador 164, Cazarecompensas 117, gobernadores 150-153, Malvor 170;
  Veterinaria 121 ("hazme doble clic").
- Convertidores cerca del sacerdote: 171 en Nix 34 (19,60) y Banderbill 59 (17,15); 173 en
  Illiandor 194 (61,70) y Suramei 184 (65,35). Siguen en Rinkel.
- Mapas: 840/841 y 836/837 (D-095); 238 con tres teleports de vuelta a 248 (34,84); 355 con sus
  cuatro bordes enlazados a 126, 354, 342 y 387 (espejo de las entradas). 861 y 868 no se tocan:
  `NumMaps=851`, el servidor no los carga. 237, 745 y 751 siguen aislados (sin entrada).

## D-106 — Dungeons newbie restringidos y hogar elegido al crear

- `Restringir` en el `.csm` es `String * 4`: "NEWBIE" no entra y el VB6 nunca restringe un mapa
  (InvUsuario.bas:114, GameLogic.bas:98, Modulo_UsUaRiOs.bas:614). Los 19 mapas con "Si" no son
  newbies (Marabel, Cristal, Fârzhé, Krôwh, Fóltherg...), así que "Si" no se interpreta. Ahora
  "NEWB" (los 4 primeros caracteres) cuenta como NEWBIE (`ao-data maps.rs`) y sólo los dos
  dungeons newbie lo tienen: `datos-editados/Maps/mapa37.csm` y `mapa208.csm` (copia del
  original con los bytes 114..118 en "NEWB"). V0.9 hace lo mismo con `Zona = NEWBIE` en el mapa 37.
  Efecto: sólo entran newbies (y GMs), y al dejar de ser newbie adentro se lo lleva a su ciudad (D-098).
- El cliente nuevo elige la ciudad de origen al crear (`HOGARES` en `ao-client pantallas.rs`):
  Nix (ciudadano), Illiandor (republicano) o Rinkel (renegado). Con `alineacion`, un hogar fuera
  de Ciudades.Dat es Nix, y el que elige una ciudad neutral nace renegado (los personajes viejos
  con hogar neutral siguen ciudadanos, D-094). El cliente viejo sigue mandando siempre Nix.
- Tests: `alineacion.rs` `se_nace_con_la_alineacion_del_hogar`, `solo_los_dungeons_newbie_son_para_newbies`.

## D-107 — Montar en tierra

`UseInvItem`/`otMonturas` (InvUsuario.bas:1326-1342) copia la condición del barco: sólo monta con
agua al lado (`LegalPos(..., True, False)`) y si no dice "No puedes montar en el mar.". Lejos del
agua era imposible montar. `[compat] montar_en_tierra` (por defecto sí): se monta en cualquier
lado salvo navegando, como V0.9 (`DoEquita`, que además no deja en `Trigger >= 20`, igual que acá).
Test: `auditoria_items.rs` `montar_lejos_del_agua`.

## D-108 — La "Caña de Pesca" de CoverAO pesca

El VB6 pesca con `CAÑA_PESCA = 543` y `RED_PESCA = 138` (Declares.bas), pero en el `obj.dat` de
CoverAO el 543 no existe y la caña es el **881** ("Caña de Pesca"; V0.9 usa el mismo número).
Usar la caña no hacía nada (ni el cursor de trabajo) y clickear el agua con ella equipada decía
que no tenías herramienta. `[compat] cana_de_pesca` (por defecto sí): el 881 se trata como la caña
en `UseInvItem` y en `WorkLeftClick` (`DoPescar` sin red). Test: `trabajo_herramientas.rs`
`cana_de_pesca_de_coverao`, `red_de_pesca_pesca`.

## D-109 — Los yacimientos de CoverAO se minan

`WorkLeftClick`/Minería pide `ObjType = otYacimiento (22)`, pero los yacimientos de `obj.dat`
(188-191, 228-235) tienen `ObjType=20` con `MineralIndex`: minar siempre decía "Ahí no hay ningún
yacimiento.". `[compat] yacimientos_por_mineral` (por defecto sí): también es yacimiento un
objeto con `MineralIndex > 0`. Test: `yacimientos_de_coverao_se_minan`.

## D-110 — Avisos al trabajar

En el VB6 usar una herramienta sin equiparla pedía el click igual y después fallaba en silencio
(`WorkLeftClick` sale si el arma no es la herramienta, sin mensaje); "No has pescado nada" y
compañía salen una sola vez por `UltimoMensaje`, así que fallar dos veces seguidas no decía nada; y
`FundirMetal` usa el objeto que el jugador **miró** antes (`TargetObj`), no el del click, así que
fundir clickeando la fragua sin haberla mirado decía que no había fragua. `[compat] avisos_trabajo`
(por defecto sí): "Antes de usar la herramienta deberías equipártela." al usar una herramienta sin
equipar; con el arma equivocada dice qué hay que equipar ("Para pescar tenés que tener equipada la
caña o la red de pesca.", hacha, piquete); los mensajes de fallo se repiten cada 3 s; fundir mira
el tile del click (`LookatTile`) antes; el cliente nuevo muestra "Haz click sobre el yunque..." /
"sobre la criatura..." para los otros `WorkRequestTarget`. Tests: `avisos_de_herramienta`,
`no_pescar_nada_se_repite`, `fundir_en_la_fragua_del_clic`.

## D-111 — El herrero y el carpintero listan sólo lo que se construye

`ArmasHerrero.dat`, `ArmadurasHerrero.dat` y `ObjCarpintero.dat` de CoverAO apuntan a objetos sin
`SkHerreria`/`SkCarpinteria` ("Puerta abierta", "Escalera hacia abajo"...) y repiten (las cinco
"Dagas" son la 402); `HandleCraft*` los rechaza sin decir nada, así que la ventana mostraba basura
y con poco skill sólo basura. `[compat] recetas_validas` (por defecto sí): se saltean los objetos
inexistentes, sin skill de fabricación, sin nombre y los repetidos, y si no queda nada se avisa
"Todavía no sabés fabricar nada: necesitás más skill de Herrería/Carpintería." en vez de abrir la
ventana vacía. Los datos (qué receta apunta a qué) no se tocaron. Test: `recetas_validas`.

## D-112 — Posiciones de la party para el cliente nuevo

El VB6 no manda dónde están los compañeros de party (V0.9/Imperium los dibujan en el minimapa con
un paquete propio). Paquete nuevo `PosicionesParty` (ID 251, `ao_protocol::extra`): los otros
miembros con nombre, mapa, x, y. **Sólo** lo reciben las conexiones que saludaron como cliente
nuevo con versión ≥ 2 (`VERSION_CLIENTE_NUEVO` pasó a 2; el servidor guarda la versión del
saludo en `User::cliente_nuevo_version`); el exe VB6 y un cliente nuevo viejo (versión 1) nunca
ven el ID, que para ellos es desconocido y cortaría la conexión. Se manda en `PasarSegundo` sólo
cuando la lista cambió (al salir de la party, una lista vacía una vez). `[compat]
posiciones_party` (por defecto sí). Tests: `party.rs` `posiciones_party_solo_al_cliente_nuevo`,
`ao-protocol` `extra::tests`.

## C-004 — Barra de atajos en la esquina, sin números

Los 10 cuadros de atajos (1-0) estaban centrados abajo sobre la vista, con el número dibujado en
cada uno. Ahora son dos filas de 5 (1-5 arriba, 6-0 abajo) en la esquina de abajo a la derecha de
la vista, sin número: son espacios para soltar cosas; las teclas siguen igual y el número sale en
la ayuda al pasar el mouse. Test: `atajos.rs` `barra_en_la_esquina`.

## C-005 — "Consejo" volvía a aparecer aunque se destildara

Con dos clientes abiertos en la misma carpeta (o uno que quedó abierto) el último en guardar
`coverao.toml` pisaba lo que había guardado el otro con su copia vieja de la configuración (p. ej.
`consejos = true`). Ahora el cliente recuerda cómo estaba el archivo cuando lo leyó y al guardar
fusiona: lo que él cambió gana, lo demás se toma del disco (`Config::fusionar`). Además el guardado
reintenta el renombrado (antivirus/OneDrive en Windows lo traban) y, si no puede escribir, lo dice
en la consola una vez en vez de fallar callado. Test: `config.rs` `dos_clientes_no_se_pisan`.

## C-006 — Compañeros de party en el minimapa y el mapa del mundo

Con `PosicionesParty` (D-112) el cliente dibuja a los otros miembros de la party: punto verde en el
minimapa (con el nombre al pasar el mouse) y punto verde con el nombre en el mapa del mundo; los
que están en otra pestaña (inframundo, dungeon) se listan arriba ("Grupo en otro lado: ...").

## D-120 — Guardias defensores en las ciudades por facción (pedido del dueño del juego)

"Necesito que los guardias sean más defensores, que te ataquen cuando llegás a la ciudad, debido
a que los estás invadiendo, que también tiren hechizos, todo de manera equilibrada." Antes (VB6 +
D-075, medido en `ao-server/tests/guardias.rs`): `GuardiasAI` sólo pega al que está **al lado**;
los de `Movement` 5 y 2 (Sagrada Orden: 6, 49, 81-87) caminan hacia el enemigo que ven
(`PersigueCriminal`, 8×6 baldosas) y tiran hechizos sólo ahí, pero los de la Milicia (138,
`Movement` 12) y los del Caos (13, 110, 111, `Movement` 11) no tienen `Case` en `NPCAI`: **no se
mueven ni tiran hechizos nunca**. Ningún guardia avisa a otro ni vuelve a su lugar (se queda donde
terminó la persecución). Muertos: nunca; GMs: no si no son `AdminPerseguible`; newbies: sí.

`[compat] guardias_defensores` (por defecto `true`; sólo con `ciudades_faccion`): en un mapa con
facción Real, Milicia o Caos los guardias (`NpcType` 2 y 8, sin amo, no estáticos) usan
`ao-game/src/guardias.rs` en vez de `GuardiasAI` y del `Select Case .Movement`:
- **Detección:** el intruso (enemigo de la ciudad según D-075, o el que atacó al guardia) visible,
  vivo, no GM y no newbie, dentro de `RangoX`×`RangoY` (8×6, el área de visión del NPC) y a
  `Correa` o menos de su puesto. Al primero que lo descubre le llega "¡Estás invadiendo
  <ciudad>! La guardia de <facción> te descubrió." (como mucho cada 30 s).
- **Ayuda:** el que lo descubre llama a los guardias de su facción a `RadioAlerta` (10) o menos,
  los más cercanos primero, hasta `MaxGuardias` (3) detrás del mismo intruso; ningún otro guardia
  lo toma aunque lo vea (el que fue atacado sí responde siempre).
- **Persecución:** `FindDirection` (y, si no da dirección por `Rodeado`/R-041, el paso más directo
  libre); al lado pega con `NpcAtacaUser`. Sólo mientras el intruso siga a `Correa` (14) o menos
  del **puesto** (la baldosa donde apareció) y cerca del guardia.
- **Vuelta:** si el intruso se aleja, muere, se oculta, se vuelve invisible, se desconecta o deja
  de ser enemigo, el guardia vuelve caminando a su puesto (hasta 150 pasos) y recupera el
  movimiento de antes de que lo atacaran (`RestoreOldMovement`). Sin intrusos: los de `Movement`
  2 siguen al azar pero sin alejarse más de 3 baldosas del puesto; los demás, quietos.
- **Hechizos:** ver D-121. El guardia sigue teniendo un solo turno de ataque cada
  `IntervaloNpcPuedeAtacar` (1600 ms): golpe y hechizo lo comparten (`CanAttack`).
- Mientras no haya usuarios en el mapa la IA no corre (como el VB6): un guardia que quedó lejos
  vuelve cuando entra alguien.

Valores en la sección nueva `[DEFENSA]` de `datos-editados/Dat/CiudadesFaccion.dat` (no es un
mapa: el servidor, `ao-publicar` y el editor sólo leen `[MAPAn]` como ciudades): `RangoX=8`,
`RangoY=6`, `Correa=14`, `RadioAlerta=10`, `MaxGuardias=3`, `IntervaloHechizo=5000`,
`ProbInmovilizar=20`, `DuracionInmovilizar=1500`, `AtacaNewbies=0`. Sin la sección se usan esos
mismos valores (`ao_data::ciudades::DefensaGuardias`). Fuera de las ciudades por facción (por
ejemplo los guardias imperiales de 761-779 y 846) todo sigue como el VB6.

## D-121 — Hechizos y golpes de los guardias de facción (`NPCs.dat`)

Sólo `datos-editados/Dat/NPCs.dat`. Hechizos existentes de `Hechizos.dat`:
- Guerreros (6 y 49 Sagrada Orden, 13 Caos, 138 Milicia): `LanzaSpells=2`, `Sp1=7` (Proyectil
  eléctrico, 14-22), `Sp2=24` (Inmovilizar); golpe `MinHIT=20` `MaxHIT=35` (antes 115-250,
  150-250 y 100-100).
- Sacerdotes, druidas y magos (81-87 imperiales, 110 y 111 del Caos): `Sp1=92` (Misil mágico,
  25-35), `Sp2=24`; golpe 15-25 (antes 100-100). Antes tenían Implosión (90), "HechizoNPCC"
  (60-100), Paralizar (9, 20 s) o Tormenta de fuego.
- `PoderAtaque=800` en todos (antes 400, 1500 o nada en el 49, que pegaba el 10 %): las tres
  facciones quedan iguales.
`NpcLanzaUnSpell` del VB6 elige al azar entre los `LanzaSpells` (50 % de inmovilizar). Con D-120
el guardia elige: el de inmovilizar sólo el `ProbInmovilizar` % (20) de las veces, nunca si el
intruso está al lado (sirve para que no escape) ni si ya está inmovilizado; si no, uno de daño.
Como mucho un hechizo cada `IntervaloHechizo` (5 s) por guardia, sólo si lo ve. La inmovilización
de un guardia dura `DuracionInmovilizar` (1,5 s) en vez de `IntervaloParalizado` × 40 ms (20 s).
El objeto 651 sigue protegiendo de los hechizos de los NPC. Daño mágico con la defensa mágica de
casco y anillo de `NpcLanzaSpellSobreUser`, sin cambios.

## D-122 — Cuentas de equilibrio de los guardias

Medido en `guardias.rs` (`equilibrio_contra_un_nivel_25`): 60 s de juego con `TIMER_AI` cada
380 ms y `npcataca` cada 1600 ms, personaje quieto. Vida a nivel 25 que da el juego (Balance.dat,
Constitución 10 → 16 por D-076): guerrero 199, mago 124 (clérigo 165). Equipo: guerrero con Cota
de Mallas (15-20), Escudo de Hierro (7) y Almete de Hierro (10-15); mago con Túnica de Mago (8-12).

| Vida que sacan por segundo | 1 guardia al lado | 3 al lado | 3 a distancia (sólo hechizos) |
|---|---|---|---|
| Antes, guardia 6 (VB6) contra guerrero / mago | 87 / 94 (muere en 2,3 s / 1,3 s) | — | 0 |
| Antes, sacerdote 81 (VB6) contra guerrero / mago | 45 / 52 | 110 / 124 | 0 |
| Antes, Milicia 138 / Caos 13 (VB6) | 0 (no se mueven) | 0 | 0 |
| Ahora, guerrero 6 contra mago | 9 (≈ 13 s) | 28 (≈ 4,4 s) | 8 (≈ 15 s) |
| Ahora, mago 86 contra mago | 10 (≈ 13 s) | 26 (≈ 4,7 s) | 15 (≈ 8 s) |
| Ahora, 3 guardias contra el guerrero | — | 15-16 (≈ 12-13 s) | 9-16 |

Cuenta esperada por guardia: un turno cada 1,6 s; cada 5 s uno de esos turnos es hechizo (18 de
media el guerrero, 30 el mago; el 20 % inmoviliza en vez de dañar) y los otros ~2 son golpes de
27,5 (guerrero) o 20 (mago) de media menos la armadura (≈ 10 la túnica en el cuerpo, ≈ 24 cota +
escudo, ≈ 12 el almete en la cabeza) y con ≈ 85-90 % de acierto. Huyendo, tres guardias le sacan
a un mago 9-16 de vida por segundo: 8-15 s para salir de la correa (14 baldosas) o tomar pociones.
El test exige: un guardia solo > 8 s contra el mago; tres al lado > 3 s contra el mago y > 8 s
contra el guerrero; tres a distancia > 6 s contra el mago; y que pegue (> 3 de vida por segundo).

Tests: `ao-server/tests/guardias.rs` (datos, el VB6 con la opción apagada, detección a 8×6,
persecución con correa y vuelta al puesto, ayuda hasta `MaxGuardias`, sin newbies/muertos/GMs/los
suyos, intervalo de hechizos y duración de la inmovilización, equilibrio), `ao-data ciudades.rs`
(`parsea_defensa`).

## D-130 — Editor de datos: objetos nuevos con formulario por tipo (pedido del dueño del juego)

"Faltan crear ítems que después voy a ir pensando ideas, pero necesito que esté completamente
listo esto." Antes el editor sólo copiaba un objeto o creaba uno vacío con `Name=Nuevo`, y el
formulario mostraba las claves que tuviera el registro sin decir cuáles usa el servidor para cada
tipo. Ahora `ao-dateditor/src/fichas.rs` tiene una ficha por tipo (arma, armadura, casco, escudo,
poción, invisibilidad, comida, bebida, pergamino, flechas, nudillos, anillo, montura, barco,
pasaje, instrumento, material, piel, mineral, llave, libro) armada leyendo `ao-data/src/objs.rs`
(qué claves se parsean para cada `ObjType`) y `ao-game` (`inv.rs`, `combate.rs`, `hechizos.rs`:
qué se usa al equipar/usar): explicación en castellano, si un objeto nuevo funciona solo
(`Completo`/`Parcial`), qué se ve equipado, claves obligatorias/recomendadas/opcionales con nota,
plantilla con valores de un objeto real y número de ejemplo. `POST /api/nuevo` acepta
`plantilla` (id de ficha) y `nombre`. La página muestra tarjetas por tipo ("+ Nuevo objeto (elegir
tipo)") y agrupa el formulario en Básico / lo que usa este tipo / claves que este tipo no usa.
Guía: `server-rs/deploy/CREAR-ITEMS.md`.

## D-131 — Correcciones de las ayudas de `obj.dat` en el editor

Revisadas contra el servidor: `SubTipo` sólo vale en el tipo 3 (0 armadura, 1 casco, 2 escudo);
los tipos 16 y 17 no se equipan (`EquiparInvItem` no tiene `Case` para ellos); 21, 47, 48, 49 y 37
no hacen nada; 38 es la runa. `TipoPocion` lista sólo los que hacen algo (1 agilidad, 2 fuerza,
3 vida, 4 maná, 5 veneno, 6 liderazgo, 7 parálisis, 9 estupidez; 8 no tiene `Case`). `ClaseTipo`
= 1 desactiva la revisión de clases prohibidas; `RazaTipo`/`RazaEnana` explicados por tamaño.
`DefensaMagica` sólo cuenta en cascos y anillos; `MinHP`/`MaxHP`, `EfectoMagico`,
`CuantoAumento`/`CuantoAumenta` fuera de báculos/anillos y `MinSkill` de monturas no los lee el
servidor (marcados "sin uso").

## D-132 — Vista previa y buscador de gráficos en el editor de datos

`ao-dateditor` abre `Cliente/` (opción `--cliente`, por defecto al lado de `Servidor/`) con
`ao-recursos`: `Init/graficos.ind`, `personajes.ind`, `Cascos.ind`, `armas.dat`, `escudos.dat` y
`Graficos/*.bmp`. `GET /api/grh?n=` devuelve el PNG de un gráfico (primer cuadro) y
`GET /api/equipado?tipo=arma|casco|escudo|ropaje&n=` el de lo que se ve equipado (mirando al
sur). `GET /api/galeria` lista los valores que usan los objetos del juego (con sus nombres) para
el buscador. Sin `Cliente/` el editor funciona igual, sin imágenes.

## D-133 — Íconos nuevos: `cliente-editado/` y `ao-publicar graficos-nuevos`

`POST /api/grafico-nuevo` (botón "Subir PNG nuevo…") recibe un PNG/BMP/JPG de hasta 256×256, lo
convierte al formato de `Cliente/Graficos` (BMP 24 bits, negro puro = transparente: lo
transparente queda negro y el negro opaco pasa a 8,8,8) y lo guarda en
`cliente-editado/Graficos/<archivo>.bmp` (archivo = el mayor existente + 1; hoy 19052) con una
línea `grh=archivo,x,y,ancho,alto,colorMinimapa ; nombre` en `cliente-editado/graficos-nuevos.txt`
(Windows-1252). El número de gráfico es el siguiente al último de `graficos.ind` (32012 → 32013),
hasta 32767 porque `GrhIndex` es `Integer`. `Cliente/` no se toca. Al armar el parche
(`.github/workflows/servidor.yml`, job del cliente) `ao-publicar graficos-nuevos --cliente
cliente-publicar --nuevos ../cliente-editado` (`ao-recursos/src/nuevos.rs`) copia los `.bmp` y
agrega los registros al final de `Init/graficos.ind` y un `Long` por gráfico a `Init/minimap.dat`
(que tiene uno por gráfico, en orden). Falla en vez de duplicar si ya están. El workflow se dispara
también con `cliente-editado/**`. Sólo íconos de un cuadro; animaciones nuevas quedan pendientes.
El cliente VB6 no recibe el parche.

## D-134 — Validaciones de objetos que bloquean el guardado

`validar.rs` `validar_objeto`: error si falta nombre o tipo, `GrhIndex` ≤ 0 o que no existe en el
cliente (con `Cliente/` abierto, incluidos los subidos), falta una clave obligatoria de la ficha
del tipo, poción 1-3 sin `MinModificador`/`MaxModificador` (1-2 además sin `DuracionEfecto`),
`TipoPocion` desconocido, pergamino con `HechizoIndex` que no existe, `Anim`/`NumRopaje` fuera de
los índices del cliente. Avisos: tipo que no hace nada, claves recomendadas que faltan.
`POST /api/guardar` ahora rechaza un cambio que deja el registro con un error que antes no tenía
(compara `validar_registro` antes y después sobre una copia del documento), así los objetos viejos
con datos raros se pueden seguir editando. `NumOBJs` lo sube `nuevo` (sin cambios).

## D-135 — Agregar un objeto a un NPC con probabilidad

`POST /api/agregar-a-npc {npc, obj, cantidad, prob}` agrega `ObjN=obj-cant[-prob]` (formato de
D-080) y sube `NROITEMS`; revisa que el objeto se cargue, que el NPC exista, que no lo tenga ya,
máximo 25 (`MAX_INVENTORY_SLOTS`), cantidad 1..10000 y probabilidad 1..100; avisa si el NPC no
comercia ni se puede matar. El editor de la lista `Obj#` de NPCs tiene ahora la columna "prob. %".

## D-136 — Efecto de las pociones en los datos del cliente

`ao-publicar datos_cliente.rs` `efecto()` describía mal los tipos 5-9: ahora 5 "Cura el veneno"
(o "Quita la parálisis" si el nombre dice "remover par", como el servidor), 6 liderazgo,
7 "Quita la parálisis", 9 "Quita la estupidez". Es el texto del tooltip del cliente nuevo
(`Init/coverao-datos.json`), junto con `Texto` del objeto como descripción.

## D-137 — Test de punta a punta de un objeto nuevo

`ao-server/tests/crear_item.rs`: con `ao_dateditor::api::manejar` (lo que llama la página) crea
una espada, una poción y una armadura desde las plantillas sobre una copia de `datos-editados/`,
comprueba que el guardado se bloquea con un arma sin daño o un `TipoPocion` inválido y que
`NumOBJs` quedó en el último, pone la espada como drop del murciélago (15 %) y la poción a la venta
en el alquimista; arma la carpeta de datos como el despliegue (`Servidor/` + `datos-editados/` +
lo editado), carga el mundo, le da los objetos a un personaje y los equipa/usa por protocolo
(arma visible y daño, cuerpo de la armadura, la poción cura 77 y se gasta), revisa el inventario
del comerciante y lo que genera `ao-publicar datos-cliente` (nombre, descripción, efecto, drop con
probabilidad). Otro test sube un PNG, lo usa como ícono y lo aplica con `nuevos::aplicar` sobre una
copia de `Cliente/Init`. Sin `Cliente/` (CI del servidor) ese se saltea; `graficos.rs`
`alta_de_iconos_y_publicacion` prueba lo mismo con un cliente de mentira.

## D-140 — Pergaminos que enseñaban el hechizo equivocado (AUDITORIA-3 #1)

El VB6 de este repo es más viejo que sus datos (V0.9): en `Hechizos.dat` el 30 es "Te Violo"
(10.000 de daño) y el 31 "Curacion", pero los pergaminos de V0.9 "Ceguera" (541) y "Estupidez"
(542) apuntan a 30 y 31. Revisados todos los `ObjType=24` contra el nombre del hechizo: sólo esos
dos estaban cruzados. Corregido en datos (`datos-editados/Dat/Hechizos.dat`, nuevo, copia de
`Servidor/Dat/Hechizos.dat`): 30 = "Ceguera" y 31 = "Estupidez" con los valores de V0.9
(`Tipo=2`, `Ceguera=1`/`Estupidez=1`, maná, skill, palabras). Además el 6 "Hame Hame Jhaa"
(pergamino 197, a la venta) hacía 5.656 a 5.565 de daño: vuelve al daño de V0.9 (Saeta Ígnea,
7 a 14); el nombre se dejó porque es el del objeto en `obj.dat` (cliente). 1282 "Adivinación" →
99 "Remover Invisibilidad" y 1121/1122 (diferencias de "el/al", "Leomund/o") son el mismo hechizo.
Test: `auditoria3.rs` `cada_pergamino_ensena_el_hechizo_de_su_nombre`,
`el_pergamino_ceguera_deja_ciego_y_no_mata`.

## D-141 — `/CURAR` y resurrección con NPC hostiles (`sacerdotes_no_hostiles`, #2)

Los demonios 543, 572 y 596 tenían `NpcType=9` (resucitador newbie del VB6) y `/CURAR` los usaba
de sacerdote gratis. Datos: `NpcType=0`. Servidor (`[compat] sacerdotes_no_hostiles`): un NPC
hostil nunca hace de sacerdote (`usercmds.rs` `sacerdote()`, `acciones.rs`), y el resucitador
newbie sólo cura a newbies en `/CURAR` (como resucita). Test: `curar_con_un_demonio_seleccionado_no_cura`.

## D-142 — Instrumentos mágicos de bardos y druidas (`instrumentos_v09`, #3)

El VB6 pedía el anillo 696 (laúd) / 208 (flauta) equipado para resucitar y para los bonus; en el
`obj.dat` V0.9 esos números son otra cosa. Con la opción, el instrumento se busca en el
inventario con los números de V0.9 (`LAUD_V09 = 469`, `FLAUTA_V09 = 540`, `consts.rs`) para los
bonus de daño/maná, y la resurrección no exige instrumento (V0.9 no lo pide). `hechizos.rs`
`tiene_laud_magico`/`tiene_flauta_magica`. Test: `bardos_y_druidas_resucitan_sin_instrumento`,
`el_laud_de_v09_equipado_da_el_bonus` (D-342: desde el paso 2.1 del plan de combate el laúd y
la flauta tienen que estar equipados en el lugar del anillo).

## D-143 — Clases prohibidas con nombres de V0.9 (`clases_prohibidas_v09`, #4)

86 objetos usan `CPn=CAZARECOMPENSAS`/`DRAKKAR`, que en este juego son GLADIADOR/MERCENARIO;
además `CP=X` (sin número) en V0.9 quiere decir "sólo X". `ao-data objs.rs`
`clase_prohibida_v09` (`clase_v09`, `clases_prohibidas_v09`): alias, números sueltos, `CP=`
exclusivo, `CP1..CP30` sin cortar en huecos. `inv.rs` `clase_puede_usar_item` lo usa con la
opción, y también al usar un pergamino ("Tu clase no puede aprender este hechizo."). Los datos del
cliente (`ao-publicar datos_cliente.rs`) muestran la misma lista. Test:
`mercenarios_y_gladiadores_respetan_las_clases_prohibidas`, `los_pergaminos_de_clase_son_solo_para_su_clase`,
`ao-data` `clases_prohibidas_v09_del_obj_dat`.

## D-144 — Susurrar a un NPC desconectaba (`susurro_sin_destino`, #5)

`handle_whisper` hacía `char_index_to_user_index(..)?` y el error (char de un NPC) cerraba la
conexión. Con la opción responde "Usuario inexistente." y sigue. Test: `susurrar_a_un_npc_no_desconecta`.

## D-145 — Hechizos de V0.9 que no hacían nada (`hechizos_v09`, #6)

`ao-data spells.rs` lee `HechizoDeArea`, `AreaEfecto`, `Sanacion`, `Resucita`, `Metamorfosis`,
`Body`, `Head`, `Desencantar`, `ResucitaFamiliar`. `ao-game/src/hechizos_v09.rs` (nuevo):
- Área: radio `max(1, AreaEfecto/2)` alrededor del objetivo; los de ayuda tocan usuarios (no a
  criminales, en silencio) y mascotas propias; los de daño, a todos menos el lanzador, NPC no
  atacables y mascotas propias. Reusa `hechizo_prop_*`/`hechizo_estado_*`, cobra una vez, dice
  las palabras una vez (`World::palabras_dichas`). 71 "Pregonar" pasa a ser de área en datos.
- Sanación: además de curar quita veneno, parálisis, ceguera y estupidez.
- Resucita (54 Resurrección, con `Revivir=1` agregado en datos): revive con maná, energía, sed y
  hambre llenos.
- Metamorfosis (V0.9 no la implementa; tomada de InmortalAO): cambia el cuerpo sin arma/escudo/
  casco, no se puede montando/navegando/transformado ni cambiar el equipo transformado; dura
  `IntervaloInvisible*2`, se quita al morir y se guarda el personaje con el cuerpo real.
  `ExtraHit`/`ExtraDef`/`Asusta` no se implementaron.
- Desencantar (de InmortalAO): quita ceguera, estupidez, parálisis, veneno y la metamorfosis.
- Fuera de la venta (datos): 1168 "Resucitar familiar" (V0.9 sólo muestra la animación; no hay
  familiares), 1106 "Prevención del mal" y 1107 "Arma mágica" (V0.9 tampoco los implementa).
Tests: `tormenta_de_fuego_pega_en_area`, `circulo_curativo_cura_a_los_de_alrededor_y_sanar_quita_estados`,
`metamorfosis_cambia_el_cuerpo_y_vuelve`, `desencantar_quita_la_ceguera_y_la_metamorfosis`,
`resurreccion_revive_con_mana_y_energia`.

## D-146 — Resistencia mágica (`resistencia_magica`, #7)

`ResistenciaMagica` de los objetos "(RM)" no se leía. `objs.rs` la lee; `hechizos.rs`
`reducir_dano_magico` resta la de casco, escudo, armadura, anillo y montura y después
`(skill Resistencia Mágica + 1) / 4` % (Imperium Clásico; V0.9 sólo sube la skill), en el daño de
hechizos de usuarios y de NPC; la skill sube al recibir daño mágico (`subir_resistencia`). Test:
`la_resistencia_magica_de_los_objetos_resta_dano`.

## D-147 — Yunque y fragua en Rinkel, Arghâl y Avanzada Imperial (#8)

Datos (`datos-editados/Maps/`, editado con `ao_recursos::csm`): fragua (385) y yunque (384) en
`mapa20` (16,16)/(20,16), `mapa151` (80,45)/(84,45) y `mapa770` (65,28)/(69,28), en baldosas
libres cerca de los herreros. Test: `yunques_fraguas_y_vendedores_de_caballos`.

## D-148 — Vendedores de caballos (#8)

Había un solo NPC 147 en todo el mundo (`mapa218`). Agregado en `mapa20` (49,49), `mapa34`
(23,60), `mapa59` (22,30), `mapa184` (68,35) y `mapa194` (63,70). Mismo test.

## D-149 — Correcciones de `NPCs.dat` (#9)

- 114 Carcelero: la descripción prometía `/CUANTO` (no existe) y era `NpcType=8`: descripción
  nueva y tipo 0.
- 612: `Sp1=102` (no existe) → 78. 42: `NROITEMS` 10 → 11 (el 11.º no se cargaba). 597 Rey Dragón:
  sin el `1182` inexistente. 52: `NROITEMS` 18 → 14. 9 Granjero: `Obj3` duplicado vendía la
  Espada Larga (2) en vez de la sandía/fruta 22.
- 80 Vendedor general: fuera 650 Mapa, 1330 Anillo de las Penumbras, 1329 Anillo Espectral y
  886 Costurero (inútiles o sin sistema).
Test: `npcs_dat_sin_hechizos_ni_objetos_inexistentes`.

## D-150 — Las seis skills sin uso

Investigado en V0.9: Resistencia Mágica sólo sube (implementada, D-146, con reducción de daño).
Música ("Suerte") y Botánica no tienen uso en V0.9: quedan sin uso. Arrojadizas: en V0.9 son las
armas con `Proyectil=2` (aquí `SubTipo=5`, p. ej. Daga Arrojadiza 576/671); necesita un ataque a
distancia nuevo con consumo de munición: pendiente. Alquimia y Sastrería necesitan los sistemas
de objetos de druida/sastre (`ObjDruida.dat`, `ObjSastre.dat`) y sus ventanas: pendientes.

## D-160 — Listas de herrería y carpintería de V0.9 (AUDITORIA-3, herrería/carpintería)

`ArmasHerrero.dat`, `ArmadurasHerrero.dat` y `ObjCarpintero.dat` de `Servidor/Dat/` apuntaban a
números de otra versión de `obj.dat` (el código VB6 del repo es más viejo que sus datos). Las tres
rehechas en `datos-editados/Dat/` con los objetos de este `obj.dat` (numeración V0.9), revisando
cada uno: existe, tiene `SkHerreria` + lingotes o `SkCarpinteria` + `Madera`, y es del tipo que
corresponde. Herrero, armas (28): la daga 15, las herramientas (hacha 127, piquete 187, serrucho 198,
martillo 389, tijeras 885, olla 887) y todas las armas/nudillos con lingotes, ordenadas por skill. Herrero,
armaduras (46): 31 armaduras + 6 cascos + 9 escudos (los cascos y escudos van en la misma lista,
como V0.9: el paquete `BlacksmithArmors` del VB6 alcanza; fuera el 657 Escudo Real, sin
materiales). Carpintero (22): caña 881, red 138, arcos, flechas, barcas 474-476 y demás (fuera el
879, barca repetida). El servidor sigue mostrando sólo lo que el personaje puede construir
(`recetas_validas`, D-111). Test: `listas_de_herreria_y_carpinteria_validas`,
`el_herrero_fabrica_cascos_y_herramientas` (`ao-server/tests/oficios_v09.rs`).

## D-161 — Herramientas por propiedad (`[compat] herramientas_por_propiedad`)

Antes el juego reconocía hacha, piquete, caña, red, martillo y serrucho sólo por su número
(`consts.rs`), así que una herramienta nueva hecha en el editor no servía. Campo nuevo de
`obj.dat` `Herramienta=` (`ao-data/src/objs.rs::herramienta`): 1 hacha, 2 piquete, 3 caña, 4 red,
5 martillo, 6 serrucho, 7 tijeras, 8 olla, 9 costurero. `ao-game/src/oficios_v09.rs::herramienta_de`
decide qué herramienta es un objeto: con la opción encendida primero mira el campo y después los
números originales; apagada, sólo los números del VB6. Lo usan el doble clic (`inv.rs`), el clic de
trabajo (`oficios.rs`: talar, minar, pescar, herrería, carpintería) y el aviso de "necesitás la
herramienta". En `datos-editados/Dat/obj.dat` las herramientas originales llevan el campo (127,
187, 881, 138, 389, 198, 885, 887, 886). La red 138 con el campo se comporta como red (antes el VB6
la trataba como caña). Test: `herramientas_por_propiedad`.

## D-162 — Botánica: las tijeras juntan raíces (`[compat] alquimia_sastreria`)

Corrige D-150: en V0.9 Botánica sí se usa (`DoBotanica`). Con las tijeras (885) equipadas, doble
clic y clic en un árbol a 2 pasos o menos, en zona insegura: gasta energía (2 druida, 4 el resto),
chance según la skill (`suerte_trabajo`) y da 1-6 raíces (888) al druida, 1-2 al resto; sube
Botánica. Test: `las_tijeras_juntan_raices`.

## D-163 — Alquimia (`[compat] alquimia_sastreria`)

Como V0.9 (`Modalquimia`, `druidaConstruirItem`): `Dat/ObjDruida.dat` (nuevo, 9 pociones con
`SkPociones` y `Raices`), herramienta la olla (887, equipada). Doble clic en la olla abre la lista
(sólo pociones con `SkPociones <= skill / modificador`; modificador 1 druida, 3 el resto); fabricar
pide la skill sin modificador, las raíces y 30 de energía; no falla (V0.9 no tiene chance de fallo:
la skill limita la lista); sube Alquimia, sonido 42. El cliente VB6 no tiene ventana: recibe un
aviso para pasarse al cliente nuevo. La lista viaja en el paquete extra `RecetasOficio` (ID 240,
`ao-protocol/src/extra.rs`, sólo a clientes nuevos versión ≥ 3) y el pedido de fabricar reusa
`CraftCarpenter` (el servidor mira primero la lista del carpintero y después las de druida/sastre).
Test: `alquimia_con_la_olla`.

## D-164 — Sastrería (`[compat] alquimia_sastreria`)

Como V0.9 (`ModSastreria`, `SastreConstruirItem`): `Dat/ObjSastre.dat` (nuevo, 21 prendas con
`SkSastreria` y pieles), herramienta el costurero (886), modificador 1 sastre / 3 el resto, 50 de
energía. Materiales: `PielLobo` (414), `PielOsoPardo` (415), `PielOsoPolar` (1145) — leídos tal
cual el nombre de la clave (V0.9 tenía cruzadas las de oso pardo y polar al cargar). Las pieles
las tiran lobos y osos y las vende el Vendedor general (NPC 80); tijeras y olla las vende el
Alquimista (NPC 14). Test: `sastreria_con_el_costurero`.

## D-165 — Armas arrojadizas (`[compat] arrojadizas`)

Como V0.9 (`WorkLeftClick`, caso Armas arrojadizas): las armas con `SubTipo=5` (Daga Arrojadiza
576, 671...) no pegan cuerpo a cuerpo ("No podés usar así esta arma."); doble clic pide el blanco
como el arco y el clic tira una daga de la pila equipada (se desequipa al acabarse), con los
intervalos del arco, 1-10 de energía, poder de ataque con la skill Armas arrojadizas y el
modificador de proyectiles de la clase; sube la skill contra NPC y usuarios.
`ao-game/src/arrojadizas.rs`. Test: `armas_arrojadizas_a_distancia`.

## D-166 — Datos para los oficios nuevos

`datos-editados/Dat/obj.dat` (copia del de `Servidor/`, UTF-16 con BOM y CRLF como el original):
`Herramienta=` en las herramientas (D-161); martillo 389 con `LingH=8`/`SkHerreria=12` (tenía 0) para
que el herrero lo haga; `Texto` en tijeras, olla, costurero y raíz; `PielLobo=446` del objeto 32 → 6
(error de tipeo). `NPCs.dat`: el Vendedor general (80) vuelve a vender el costurero (886), como en
V0.9 (D-149 lo había sacado porque no había sastrería).

## D-167 — Editor de datos: herramientas, alquimia y sastrería

`ao-dateditor`: campos nuevos `Herramienta` (lista con los 9 valores), `SkPociones`, `Raices`,
`SkSastreria`, `PielLobo`, `PielOsoPardo`, `PielOsoPolar`; `SubTipo` explica el 5 (arrojadiza);
fichas: arma (Herramienta, SubTipo 5 y texto nuevo), poción (alquimia), armadura y casco
(sastrería); archivos nuevos `ObjDruida.dat` y `ObjSastre.dat` en "Otros archivos" (con plantilla
si no existen) con el nombre del objeto en la ayuda de cada `Index`.

## C-010 — Ventanas de alquimia y sastrería

`ao-client/src/oficios.rs`: al llegar `RecetasOficio` se abre la ventana (clásica con el estilo de
la del carpintero, y nueva con la lista, materiales y cantidad), con "Construir" que manda
`CraftCarpenter` (con cantidad, como el carpintero). Se cierra con Esc/✕ y no deja usar ítems por
macro mientras está abierta.

## C-011 — Cursor y macro para arrojadizas y botánica

`cursores.rs`/`hud.rs`: el pedido de blanco de Armas arrojadizas (skill 5) usa el cursor y el
intervalo del arco; el de Botánica (skill 21) el cursor de trabajo. Los mensajes de "elegí el
blanco" y la macro de trabajo incluyen botánica.
## D-108 — Normalización y limpieza de datos-editados (pedido del dueño del juego)

- `datos-editados/` va en Windows-1252 con LF (CiudadesFaccion.dat estaba en CRLF); el
  `.gitattributes` lo mantiene así aunque se edite en Windows (`.csm` y `obj.dat` son binarios).
- NPCs.dat: NROITEMS corregido en 80, 52 y 42; Obj2 del Granjero 9 (estaba escrito Obj3 dos
  veces); MinHIT/MaxHIT invertidos en 93, 135, 136, 137 y 532; MaxHP del Esqueleto 514 = 40; el
  Hechicero de Tierra 612 lanza Terremoto (78) en vez del 102 inexistente; el Rey Dragón 597
  tira la Armadura de Dragón Rojo (481) en vez del 1182 inexistente.
- Mapas: fuera las apariciones de 598/599 (Vaca y Gallo loco, comentados en NPCs.dat; 49
  lugares en 113, 114, 156, 158, 754-757 y 850); los 7 números inexistentes del 355 pasan a
  Hombre lobo (616); salidas a (0,0) fuera del área caminable quitadas en 113, 172 y 188; Pintura
  con cantidad 0 en el 60 → 1. El 851 (sin entrada) queda como estaba.
- 20 (Rinkel) y 801 llevan los gráficos del cliente (y en el 20 sus bloqueos) para que el parche
  se los mande sin cambiarles el aspecto a los jugadores.
- ObjCarpintero.dat: fuera la "Flauta Mágica" (Index=208, objeto inexistente); 30 objetos.
- Herramientas: `ao-publicar mapas-cliente` decide qué mapas editados van al cliente;
  `tools/revisar_datos.py` corre en el pipeline y frena si la edición agrega errores; los
  editores rechazan `--escribir-en-repo`.

## D-175 — Chat global y de facción (`[compat] chat_global`, REFERENCIA-IMPERIUM #38)

El VB6 no tiene chat global para jugadores. Como InmortalAO / IAO Clon (`HandleGlobalMessage`,
`HandleChatFaccion`, `HandleGlobalStatus`), en `ao-game/src/sociales.rs`:
- `/GLOBAL texto`: a todos los conectados en la consola 3 (la pestaña "Global" del cliente nuevo;
  el cliente viejo también lo muestra), `[Global] Nick: texto`, fuente `FONTTYPE_GLOBAL` (la de GM
  para los GMs). Nivel mínimo 5, 10 s entre mensajes, no repetir el mismo texto en 60 s, 200
  caracteres, sin `~` (los colores del cliente) y no estando muerto. Queda en `logs/Global.log`.
- `/FMSG texto`: a los del mismo ejército (Armada Real, Legión Oscura o Milicia), 3 s entre
  mensajes, misma consola.
- GMs: `/MUTEGLOBAL nick [minutos]` (10 por defecto, 0 lo levanta; dura aunque salga y vuelva a
  entrar, hasta reiniciar el servidor) y `/ACTIVARGLOBAL` (prende/apaga el global para los
  jugadores). Ambos en el log del GM. Los GMs no tienen intervalo ni nivel mínimo.

**Protocolo (vale para D-175..D-179):** el ejecutable VB6 ignora los comandos que no conoce, así
que estos llegan sólo del cliente nuevo, en paquetes cliente → servidor nuevos
(`ao_protocol::PaqueteExtraCliente`, `extra.rs`): 252 `Comando { texto }` (el comando sin la barra;
el servidor lo separa), 253 `CorreoEnviar` y 254 `CorreoAccion`. El servidor los acepta sólo de
una conexión que saludó como cliente nuevo con versión ≥ 3 (`VERSION_CLIENTE_NUEVO` pasa de 2 a 3)
y ya logueada; de cualquier otra el ID es desconocido y se corta, como hace el VB6
(`protocol.rs` `paquete_extra_cliente`). Servidor → cliente: 254 `CorreoBandeja` y 255
`CorreoAviso` (sólo a clientes nuevos versión ≥ 3; el 251 `PosicionesParty` y el 240 de los
oficios no cambian). Todo lo demás son mensajes de consola comunes.
Tests: `ao-server/tests/sociales.rs` (`chat_global_y_de_faccion`, `sin_la_opcion_o_con_el_cliente_viejo`)
y `ao-protocol` `extras_del_cliente`, `correo_ida_y_vuelta`.

## D-176 — Transferir oro (`[compat] transferir_oro`, #31)

V0.9 `HandleTransferGOLD` (Protocol.bas:15799): `/TRANSFERIR nick cantidad` pasa oro del banco
propio al banco del otro, esté conectado o no (desconectado: `STATS/BANCO` del charfile). Como en
V0.9, entre 1 y `MAXORO`, no a uno mismo, al personaje que existe y con el oro en el banco.
Distinto: hay que tener seleccionado un banquero a 10 baldosas o menos (V0.9 lo hacía desde la
ventana del banco), no se pasa si la cuenta del otro superaría `MAXORO`, queda en
`logs/Transferencias.log` y, con el correo, el otro recibe una carta del "Banco" (V0.9 sólo decía
"ve a un correo local" sin mandar nada). El cliente nuevo pregunta antes de mandarlo (C-041).
Test: `transferir_oro_conectado_y_desconectado`.

## D-177 — Correo (`[compat] correo`, #21)

Port de `V09/mod_Correos.bas` + `HandleEnviarCorreo`/`HandlePacketsCorreo`/`WriteCorreoList`
(`ao-game/src/correo.rs`). El buzón (`AccionParaCorreo`) manda `ShowCorreo` y, al cliente nuevo,
la bandeja (`CorreoBandeja`: emisor, fecha, texto, leída, objeto, cantidad, gráfico y nombre del
objeto, oro). Como V0.9: hasta 10 cartas por bandeja, enviar cuesta 1750 monedas, un objeto
adjunto, se manda aunque el destinatario esté desconectado y al entrar se avisa si hay cartas sin
leer (`CorreoAviso` + mensaje). Distinto de V0.9:
- Las cartas no van en el charfile ni en `UserList`: cada personaje tiene `Correo/<NOMBRE>.txt` en
  la carpeta de guardado, que se lee y escribe en cada operación (temporal + renombrar), así una
  carta a alguien conectado o desconectado nunca se pisa al guardar el personaje.
- También se adjunta oro; texto hasta 400 caracteres; no se adjuntan objetos de newbie ni los que
  no se caen al morir (`ItemSeCae`).
- Borrar una carta con adjuntos sin retirar no se permite (V0.9 los perdía); retirar con el
  inventario lleno deja el objeto en la carta (V0.9 lo tiraba al piso) y el oro no pasa de `MAXORO`.
- **Dónde se abre** (corregido en D-661: sí hay buzones, faltaban en obj.dat): en los mapas de CoverAO no hay buzones. `otCorreo = 48` en obj.dat son dos
  puentes (1336/1337) que ningún mapa pone, y el `OBJ34 "Correo"` es `ObjType=25` (un foro). Así
  que, además del buzón, `/CORREO` con un banquero seleccionado (a 10 baldosas o menos) abre la
  bandeja; enviar, retirar y pedir la bandeja exigen seguir a 3 baldosas de donde se abrió.
- Las cartas del sistema (banco, subastador) entran aunque la bandeja esté llena (hasta 40).
- El cliente viejo en un buzón recibe la ventana vieja (que no hace nada) y un mensaje con cuántas
  cartas tiene.
Queda en `logs/Correo.log`. Test: `correo_con_objeto_y_oro_aunque_no_este`.

## D-178 — Reto 1 contra 1 (`[compat] retos`, #29)

`Retos.bas` de Imperium Clásico (`SendFight`/`AcceptFight`/`UserDieFight`) reducido a dos jugadores,
sobre la sala de duelos de D-095 (`ao-game/src/retos.rs`). `/RETAR nick [oro]` desafía (hasta
10.000.000); el otro acepta con `/RETAR` al que lo desafió dentro de 60 s, con la apuesta del que
retó. Los dos tienen que estar vivos, no ser GMs, tener el oro encima y cumplir las reglas para
entrar a la sala (zona segura, no presos, no navegando ni montados ni comerciando, D-095), y la
sala tiene que estar vacía. Se descuenta la apuesta y van a (48, 50) y (52, 50) de la sala. El
primero que muere pierde: el ganador cobra el pozo (al banco si no le entra encima), se anuncia a
todos y los dos vuelven a donde estaban (el derrotado muerto y sin perder el inventario, como en
`/DUELO`). Desconectarse es rendirse. A los 5 minutos es empate: se devuelve la apuesta. Mientras
dura, nadie más entra a la sala (`/DUELO` la ve llena) ni se sale con `/SALIRDUELO`. Queda en
`logs/Retos.log`. Test: `reto_con_apuesta`.

## D-179 — Subastas (`[compat] subastas`, #22)

El Subastador (`NpcType = 16`, NPC 164, en 12+ ciudades) no hacía nada. Base: la subasta simple de
IAO Clon (`mod_subastas.bas`): una a la vez, anuncio a todos, `/SUBASTAR precio` y `/OFERTAR monto`,
cierre por tiempo (`ao-game/src/subastas.rs`). Lo que allá está roto (devuelve el oro usando el
índice del usuario como cantidad, pierde el objeto si el dueño no está) se resuelve con el correo
(necesita `correo`):
- `/SUBASTAR precio [cantidad]` con un objeto elegido en el inventario del cliente nuevo (que manda
  `SUBASTAR slot cantidad precio`), frente al Subastador (3 baldosas), nivel 10. El objeto sale del
  inventario (IAO Clon lo tomaba del piso). Mismos objetos que el correo.
- `/OFERTAR monto` desde cualquier lado, con oro encima: la primera desde el precio inicial, las
  siguientes un 5 % más (mínimo 1). El oro de la oferta superada vuelve por carta del "Subastador".
  Una oferta en los últimos 30 s estira la subasta a 30 s. No se oferta en la propia.
- Dura 3 minutos (avisos a los 60 y 10 s). Al cerrar: el objeto por carta al ganador y el oro por
  carta al vendedor; sin ofertas, el objeto vuelve por carta al vendedor. Funciona aunque estén
  desconectados.
- `/SUBASTA` dice qué se subasta, la mejor oferta, el tiempo y la oferta mínima.
- La subasta en curso se guarda en `Subastas/actual.txt` (cada cambio y cada 15 s) y sigue después
  de reiniciar. Queda en `logs/Subastas.log`.
- `datos-editados/Dat/NPCs.dat`: la descripción del Subastador explica los comandos (decía "Las
  subastas están suspendidas hasta nuevo aviso.").
Test: `subasta_con_entrega_por_correo`.

## C-020 — Opciones (interfaz clásica) proporcionada y ordenada

Pedido del dueño: "En Opciones todos los diálogos y textos están desproporcionados y desordenada
la UI". `clasica_ventanas.rs` `op_jugabilidad`, `op_audio`, `op_video`:
- *Jugabilidad*: dos marcos del mismo alto arriba (*Interfaz* y *General*, antes uno de 8 casillas
  y dos marcos de alturas distintas al lado), el servidor en una sola fila y los seis botones de
  *Información* en una grilla de 3 × 2 del mismo ancho (antes 4 + 2, con "Mensajes predefinidos"
  apretado). "Ayuda (/AYUDA)" pasa a "Ayuda"; cada botón tiene su ayuda. Las dos rutas de
  carpetas que ocupaban dos renglones van a la ayuda de la nota de abajo. *Mapa*, *Ayuda*,
  *Mensajes* y *Consejo* guardan y cierran Opciones (el mapa quedaba abajo de Opciones).
- *Video*: las notas pasan de 10 a 11 px (eran ilegibles), los tres modos de pantalla a 20 px de
  separación (estaban a 18, pegados a la nota) y los dos marcos de arriba del mismo alto.
- *Audio*: se suma *Efecto de navegación* (C-021) y un marco *Probar* con un botón que suena con
  el volumen elegido sin aceptar; la nota de la música dentro del marco.
- Cancelar, la X y Escape devuelven el tamaño de la ventana si se probó otro con los botones
  de *Tamaño de la ventana* (cambiaban en el momento y quedaban aunque se cancelara).
Capturas (antes/después, 800×600): `scratchpad/c090/d01-op-jug.png` → `d11-op-jug.png`,
`d02-op.png` → `d12-op-audio.png`, `d03-op.png` → `d13-op-video.png`; a 1024×768 `o01-1024.png`
y clásico exacto `p01-exacto-op.png`.

## C-021 — "Nombre en el mapa" y "Efecto de navegación" (del `frmOpciones` viejo)

Faltaban en las dos interfaces (AUDITORIA-3, fila 23). `config.rs`: `juego.nombre_mapa` (por
defecto sí) muestra el nombre del mapa al entrar, arriba al medio de la vista, 4 s con
desvanecido (`App::cartel_mapa`, `juego.rs` `ChangeMap`, `hud.rs` `dibujar_mundo`);
`sonido.navegacion` (por defecto sí) apaga el `SND_NAVEGANDO` (50) de cada paso del barco
(`sonido.rs`). Siguen sin hacerse el volumen de sonidos ambientales (el cliente no tiene sonidos
ambientales) y el reproductor de MIDI (no hay música, fila 24).

## C-022 — Lo de abajo de una ventana no muestra su ayuda ni se resalta

Con Opciones (o cualquier ventana) abierta, el nombre del objeto del piso bajo el mouse ("Yunque")
o la ayuda del minimapa ("Ullathorpe") aparecían encima de la ventana. `hud.rs`
`pantalla_juego`: si el mouse está sobre una ventana (o hay una modal), el HUD se dibuja con el
mouse fuera de la pantalla (salvo arrastrando un atajo). Captura: `d01-op-jug.png` (antes, con
"Yunque") → `d11-op-jug.png`.

## C-023 — Escape cierra todas las ventanas (AUDITORIA-3, fila 22)

`ventanas.rs`: Escape cerraba sólo si ningún campo tenía el cursor, así que no cerraba fundar
clan, la solicitud de ingreso, la party con el nombre escrito ni Opciones → *Cuenta*. Ahora cierra
igual (y suelta el cursor). Se suman fundar clan y solicitud a las que se cierran de a una, y el
comercio con NPC, la bóveda y el comercio entre usuarios, que se cierran como su botón de salir
(`CommerceEnd`, `BankEnd`, `UserCommerceEnd`). La pregunta y la confirmación ya lo hacían.

## C-024 — El Enter que acepta una ventana ya no abre el chat

"Cantidad a dejar" + Enter tiraba el objeto **y** abría el chat (el Enter llegaba también al juego
porque la ventana ya se había cerrado cuando se leía el teclado del juego). `hud.rs`: si al
empezar el cuadro había una ventana modal, un mensaje o un campo con el cursor, ese cuadro no
atiende las teclas del juego. Capturas: `r02.png` (antes, chat abierto) → `r04.png`.

## C-025 — Textos: faltas, inglés y tildes (AUDITORIA-3, fila 21)

- Clases: "Clerigo", "Ladron", "Paladin", "Nigromonte" → "Clérigo", "Ladrón", "Paladín",
  "Nigromante" (`app.rs` `CLASES`; el índice no cambia).
- Clanes: "GuildNews" → "Noticias del clan", "Editar Codex o Descripcion" → "Editar códice o
  descripción", "Web site del clan"/"Oficial Web Site"/"Ingrese la direccion del site:" →
  "Sitio web del clan"/"Dirección del sitio web del clan:", "El clan cuenta con 1 miembros" →
  "1 miembro", "Peticion" → "Petición"; detalles: "Fecha de creación", "Sitio web"; info de
  personaje: "Género".
- "¡Nivel maximo!" (interfaz nueva) → "¡Nivel máximo!".
- Panel GM: solapas "Message/Player/Me/World" → "Mensajes/Jugador/Yo/Mundo".
- *Asignar acción* decía que la tecla se cambia en Opciones → *Teclas*; es en → *Macros*.
- Menú: *Quests* y *Torneos* dicen "Las quests/Los torneos todavía no están disponibles en
  CoverAO." (antes "No disponible en este servidor.").
- Cuenta: *Borrar personaje* decía "No habilitado"; ahora explica que todavía no se puede y que
  se pida a un administrador.

## C-026 — Nombres de teclas legibles

`teclas.rs` `nombre_visible`: en Opciones → *Teclas*/*Macros* "NumPor" se ve "* (numérico)",
"Num5" "5 (numérico)", "ControlDerecho" "Control derecho", "RePag" "Re Pág"... (en
`coverao.toml` se sigue guardando el nombre de siempre). Las ayudas de los íconos de modo combate
y seguro dicen si están activados y con qué tecla (la configurada, no una fija). Test:
`nombres_visibles`.

## C-027 — Lista de hechizos: flechas, barra y lugares vacíos

`clasica.rs` `clasica_hechizos`: las flechas de `cmdMoverHechi` (subir/bajar el hechizo elegido)
eran zonas invisibles sobre el fondo; ahora se dibujan (grises si no se puede mover) con su
ayuda. Una barra fina a la derecha muestra que la lista sigue (35 lugares, se ven 13). Los
lugares vacíos dicen "(Vacío)" en gris en vez de "(None)". Captura: `g02z.png` → `g03z.png`.

## C-028 — Consola clásica

`hud.rs` `dibujar_consola`: las solapas *Combate* y *Global* vacías explican qué va ahí (parecían
rotas); leyendo mensajes viejos con la rueda aparece "▼ hay mensajes más nuevos" abajo a la
derecha (clic vuelve al final) y hablar también vuelve al final. Capturas: `h01-combate.png` →
`t01-menu-hover.png`, `h03-scroll.png`.

## C-029 — Estadísticas: repartir skills

`clasica_ventanas.rs` `v_estadisticas_clasica`: las flechitas de 13 × 7 px se iluminan bajo el
mouse (con ayuda), Shift suma o resta de a 10, y *Guardar* se marca cuando hay skills repartidos
sin guardar. Captura: `t02-stats.png`.

## C-030 — Botones del menú y del clima

Los seis botones del *Menú* (Grupo, Estadísticas, Clanes, Quests, Torneos, Opciones) están
dibujados en `Menu.jpg` y no cambiaban al pasar el mouse: ahora se resaltan. La imagen del clima
(abajo, entre los macros y el panel) dice la hora y si llueve. Capturas: `t01-menu-hover.png`,
`t03-clima.png`.

## C-031 — Opciones → Macros: elegir la acción desde la lista

Clic en la acción de un macro guarda las opciones y abre *Asignar acción* de ese macro (antes
sólo con clic derecho en el cuadro del juego). *Teclas 1 a 0* avisa en su ayuda que la barra de
atajos se queda sin teclas. Capturas: `d16-macros.png`, `d17-macro2.png`.

## C-032 — Pantallas de entrada

- *Crear cuenta*: la cruz roja de "Recordar cuenta" del fondo asomaba detrás de la ventana como
  si estuviera marcada (`a03-crear.png` → `a13-crear.png`).
- *Crear personaje*: el marco "Mascota o familiar" del fondo tenía campos vacíos que no hacían
  nada; ahora dice "No disponible", como en Estadísticas (`b04-crearpj.png` → `b14-crearpj.png`).

## C-040 — Ventana de correo con el servidor (cierra lo pendiente de C-003)

`ao-client/src/foro.rs` `v_correo`: la bandeja que manda el servidor (las nuevas con `*`, las que
traen algo con `+`), la carta elegida con remitente, fecha y texto, el objeto (gráfico, nombre y
cantidad) y el oro adjuntos; elegir una carta la marca leída (`CorreoAccion LEER`), *Borrar* (sólo
sin adjuntos) y *Guardar Item* (retira objeto y oro). Para enviar: destinatario, mensaje, objeto
del inventario con cantidad y un campo nuevo de oro; *Enviar* manda `CorreoEnviar`
(`preparar_carta`, con test) y el botón avisa el costo. El título muestra las cartas sin leer
(`CorreoAviso`). `/PROBARVENTANA CORREO` la muestra con cartas de ejemplo.

## C-041 — Comandos nuevos del chat

`comandos.rs`: `/GLOBAL`, `/FMSG`, `/RETAR`, `/OFERTAR`, `/SUBASTA`, `/CORREO`, `/MUTEGLOBAL` y
`/ACTIVARGLOBAL` se mandan tal cual en `PaqueteExtraCliente::Comando`; `/TRANSFERIR nick cantidad`
pregunta antes ("¿Transferir N monedas de oro de tu banco a X? No se puede deshacer.",
`AlConfirmar::Extra`); `/SUBASTAR precio [cantidad]` usa el objeto elegido en el inventario.
Salen de `SIN_SERVIDOR` (quedan casamiento, amigos, borrar personaje y recuperar cuenta). Con la
pestaña "Global" de la consola elegida, lo que se escribe sin prefijo va al chat global.

## D-190 — Misiones: `Dat/Quests.dat` (`[compat] quests`, REFERENCIA-IMPERIUM #34)

V0.9 no tiene misiones; la base es la idea de `modQuestIAO` de IAO Clon / InmortalAO (NPC que la da,
objetivos de matar y traer, premio de oro, experiencia y objetos), en un formato `.dat` propio que
se edita a mano o con el editor de datos (`ao-data/src/quests.rs`, `load_quests`):
`[INIT] NumQuests`; por misión `[QUESTn]` con `Nombre`, `Desc`, `NPC` (el que la da), `Mapa` (mapas
donde la ofrece, `1-34`; vacío = todos), `NivelMin`, `NivelMax`, `Faccion` (0 cualquiera, 1 Imperio:
ciudadanos y Armada; 2 República: republicanos y Milicia; 3 Caos: renegados y Legión), `Requiere` (otra misión antes), `Repetible`, `Matar1..5=npc-cant`,
`Traer1..5=obj-cant`, `Hablar=npc`, `Entregar=npc` (vacío = el mismo), `Oro`, `Exp`,
`Obj1..3=obj-cant` y `Fin`. Los problemas salen en el log de carga como `LoadQuests`: sin
`Nombre`, sin `NPC` o sin objetivos la misión no se usa; un número mal escrito vale 0; un NPC u
objeto que no existe (`QuestDb::revisar`) sólo se avisa. `GameData::quests`.
Test: `quests_dat_carga_sin_problemas` (y `lee_el_formato` en ao-data).

## D-191 — Misiones: los NPCs que las dan y el paquete 245 `Quests`

Los NPCs de tipo 13 ("presentador de misiones": Aleroy 150, Markman 151, Namatuflê 152, Johnson 153
y Malvor 170, puestos desde siempre en los mapas sin hacer nada) con doble clic mandan
`PaqueteExtra::Quests { npc, abrir, quests }` (servidor→cliente **245**, versión mínima 4; el 244
queda libre): cada misión con estado (disponible, en curso, lista para entregar, hecha, bloqueada
con el motivo), objetivos con progreso, premio, requisitos y a quién se entrega. Se ven las que ese
NPC da en ese mapa y las del diario que se entregan ahí. Con el cliente viejo el NPC dice "...las
misiones se ven con el cliente nuevo de CoverAO." Las acciones van por el comando de texto (252):
`QUEST` (diario, desde cualquier lado), `QUEST ACEPTAR n`, `QUEST ENTREGAR n`, `QUEST ABANDONAR n`
(las dos primeras a 4 baldosas del NPC elegido). Máximo 5 activas. `ao-game/src/quests.rs`.

## D-192 — Misiones: contar muertes, charlas y objetos

`muere_npc` → `quest_al_matar` suma la criatura a cada misión activa que la pide (avisa "Misión «X»:
Lobo 3/10." y, cuando se completa todo, manda la ventana sin abrirla para que el cliente actualice).
Sólo cuenta quien la mata (sin reparto de party). Doble clic sobre el NPC de `Hablar` (tipo 14
"objetivo de misión", o cualquiera) lo marca. `Traer` se revisa al entregar: se sacan los objetos
del inventario con `quitar_objetos` (el mismo de los oficios). El premio: oro (lo que no
entra va al banco), experiencia (con subida de nivel) y objetos (si no entran, no se entrega y
avisa). Todo queda en `logs/Quests.log`. Test: `mision_de_matar_hablar_y_traer`.

## D-193 — Misiones: charfile, primer juego de 12 y NPCs en el mapa

El charfile guarda `[QUESTS]` (`Activas=N`, `ActivaN=num;muertes,...;hablo`, `Hechas=1,2`). Sólo
se escribe si la sección se leyó al entrar (`cargadas`), así un personaje recién creado o un
servidor con `quests = false` no borra lo que había. Test: `el_avance_se_guarda_en_el_charfile`,
`sin_la_opcion_o_con_el_cliente_viejo`.
`datos-editados/Dat/Quests.dat`, 12 misiones (premios pensados para el nivel: en los primeros
niveles alcanzan para pociones y equipo básico, no reemplazan el cazar): Ullathorpe (Markman,
mapa 1: murciélagos, lobos, leña, el Señor de las Sombras del dungeon newbie), Nix (Aleroy, mapa 34:
serpientes, carta para Markman, dungeon newbie, pieles en el 181), escorpiones repetible (mapa 20),
arañas gigantes (Namatuflê, nivel 20) y las avanzadas de facción (Johnson, Imperio y República,
nivel 35). Markman se agregó en Ullathorpe (mapa 1, 53-28, junto al sacerdote) y Aleroy en Nix
(mapa 34, 17-52); `NPCs.dat`: la descripción de los presentadores invita al doble clic.

## D-195 — Torneos (`[compat] torneos`, REFERENCIA-IMPERIUM #39)

Eliminación directa 1 contra 1 en la sala de duelos (D-095, `sala_duelo`), con anuncios "Torneo> ..."
para todos en la consola (`ao-game/src/torneos.rs`):
- GM: `/TORNEO CREAR cupos [inscripción] [premio] [nivelmin] [nivelmax]` (2 a 32 cupos),
  `/TORNEO EMPEZAR` (corta la inscripción) y `/TORNEO CANCELAR` (devuelve las inscripciones; al
  desconectado, al banco).
- Jugadores: `/TORNEO` (cómo va), `/PARTICIPAR` (paga la inscripción, nivel, vivo, no preso) y
  `/SALIRTORNEO` (en la inscripción, devuelve el oro; después, abandona).
- 3 minutos de inscripción (avisos a 60 y 10 s), cruces al azar, el impar pasa solo. Cada pelea:
  aviso, 10 s, los dos curados a la sala (48-50 y 52-50); el que muere pierde (vuelve como en el
  reto, sin perder nada); a los 3 minutos gana el de más vida (en proporción). No presentarse
  (desconectado, muerto, preso, navegando, comerciando, en otra sala) es perder; salir del juego
  también. El campeón se lleva premio + pozo de inscripciones (`logs/Torneos.log`).
Tests: `torneo_con_rondas_y_premio`, `torneo_cancelado_o_sin_jugadores`.

## D-196 — Torneo automático (`[compat] torneo_cada_minutos`)

Si no hubo torneo en `torneo_cada_minutos` (240 en deploy; 0 lo apaga) se abre uno solo: 8 cupos,
1.000 de inscripción, 25.000 de premio, nivel 15. Con menos de 2 anotados se cancela.

## D-197 — La sala de duelos queda reservada durante el torneo

Mientras hay torneo en curso, `/RETAR` y entrar a la sala de duelos dicen "La sala de duelos está
reservada para el torneo en curso." Si al llamar una pelea la sala tiene un reto viejo, espera.

## D-198 — Editor de datos: misiones

`ao-dateditor`: `Dat/Quests.dat` aparece en "Otros archivos" ("Misiones"), con la explicación de cada
clave (NPC y objetos con su nombre), el botón "Nueva misión (copia de la última)" (`/api/nuevo` sube
`NumQuests`) y la prueba de carga con los problemas de `load_quests`. Guía para el dueño:
`server-rs/deploy/QUESTS.md`.

## C-050 — Ventana de misiones

`ao-client/src/quests.rs`: al recibir `Quests` con `abrir` se abre una ventana de 540×400: a la
izquierda la lista con el estado ("Disponible", "En curso", "¡Lista!", "Hecha", "Bloqueada"), a la
derecha la descripción, los objetivos con su avance (en verde los cumplidos), el premio, los
requisitos y a quién se entrega; botones *Aceptar*, *Entregar*, *Abandonar* (pregunta antes) y
*Cerrar*. Sin `abrir` sólo actualiza la ventana si está abierta. Test: `detalle_de_una_mision`.

## C-051 — Botones y comandos de misiones y torneos

Interfaz clásica: los botones "Quests" y "Torneos" del menú (que decían "no disponible", C-025)
mandan `QUEST` (abre el diario) y `TORNEO`. Interfaz nueva: dos medios botones "Misiones" y
"Torneo". `/QUEST`, `/QUESTS`, `/TORNEO`, `/PARTICIPAR` y `/SALIRTORNEO` se mandan tal cual.

## D-205 — Amigos (`[compat] amigos`, REFERENCIA-IMPERIUM #37)

Como el sistema de amigos de V0.9 (`MAXAMIGOS = 5`, pedido y aceptación de los dos lados, aviso al
entrar y salir —mensajes 239/240 de su `Locale`—, lista con mapa de los conectados), con los
nombres de comando que pide el cliente: `/ADDAMIGO nombre` manda el pedido (vence a los 2 minutos;
si el otro ya te lo había pedido, los agrega a los dos), `/DELAMIGO nombre` quita de las dos
listas (o rechaza un pedido), `/AMIGOS` muestra la lista (conectados con mapa y nivel) y
`/AMSG texto` les escribe a los amigos conectados (V0.9 usa `/FMSG`, que acá ya es el chat de
facción de D-175). Hasta 5 amigos. Persistente en la carpeta de guardado: `Amigos/<NOMBRE>.txt`
(un nombre por línea; se escribe a un `.tmp` y se renombra). Al entrar o salir un personaje, sus
amigos conectados reciben "Tu amigo X se ha conectado/desconectado." y la lista actualizada.
`ao-game/src/vinculos.rs`. Tests: `amigos_pedido_aviso_y_borrado` (`ao-server/tests/vinculos.rs`),
`listas_y_parejas_de_texto`.

## D-206 — Casamiento (`[compat] casamiento`, REFERENCIA-IMPERIUM #36)

Como `modCasamiento` de V0.9: con un sacerdote (NPC `Revividor`) elegido a 5 baldosas o menos,
`/CASAR nombre` le propone casamiento a alguien que esté al lado (distancia ≤ 2, los dos vivos, de
distinto género —la regla de V0.9 se mantiene— y ninguno casado). El otro recibe la pregunta
(paquete 243 `PreguntaServidor`; con el cliente viejo, el aviso por consola) y contesta `/ACEPTO
nombre` (vence a los 2 minutos). Al casarse se avisa a todo el servidor ("¡X y Y se casaron en
<mapa>!"), suena el efecto 161 de V0.9 en el mapa y queda en `logs/Casamientos.log`. Beneficio de
V0.9: no se puede atacar a la pareja ("No podés atacar a tu pareja.", en `puede_atacar`) y al hacer
clic se ve "<Casado con X>". `/DIVORCIO` desde cualquier lado, aunque la pareja no esté conectada.
Persistente en `Casamientos.txt` de la carpeta de guardado. La pareja también viaja en la lista de
amigos. Test: `casamiento_con_sacerdote_y_divorcio`.

## D-207 — Borrar personaje desde la cuenta (`[compat] borrar_personaje`)

Comando de cuenta `BORRARPJ nombre|clave` (paquete 252, aceptado sin personaje en juego, sólo con
la cuenta autenticada): pide la contraseña exacta de la cuenta (3 errores cierran la conexión), que
el personaje sea de la cuenta, que no esté conectado y que no esté en un clan. No borra nada: el
charfile se **mueve** a `Borrados/<NOMBRE>-<AAAAMMDD-HHMMSS>.chr` de la carpeta de guardado (y su
correo y lista de amigos al lado), se corre la lista de personajes de la cuenta, se lo quita de las
listas de amigos y del casamiento y queda en `logs/PersonajesBorrados.log`. Para devolverlo, un GM
copia el `.chr` de vuelta a `Charfile/` y lo agrega a la cuenta. El cliente recibe la cuenta de
nuevo y "El personaje X fue borrado.". `ao-game/src/cuentas_cliente.rs`. Test:
`borrar_personaje_desde_la_cuenta`.

## D-208 — Recuperar la contraseña con la respuesta secreta (`[compat] recuperar_cuenta`)

V0.9 recupera la cuenta con un código PIN elegido al crearla (`frmRecuperarCuenta`); el servidor
no manda correos. Nuestras cuentas ya guardan `Pregunta` y `Respuesta` (pantalla de crear cuenta),
así que no hace falta correo: `RECUPERAR cuenta` (antes de entrar) contesta con la pregunta
secreta; `RECUPERAR cuenta|respuesta|nueva` cambia la contraseña si la respuesta coincide (sin
distinguir mayúsculas ni espacios de los costados). 5 errores por IP o por cuenta la bloquean 15
minutos; todo queda en `logs/RecuperarCuenta.log` y la conexión se cierra después de contestar.
Las cuentas sin respuesta guardada no se pueden recuperar así: sigue el camino de siempre (un GM
edita `Password` en el `.cnt`). Test: `recuperar_la_contrasena_con_la_respuesta_secreta`.

## D-209 — Protocolo del cliente nuevo, versión 4

`VERSION_CLIENTE_NUEVO` = 4. Servidor → cliente: **241** `ListaAmigos` (amigos con conectado, mapa,
nombre del mapa y nivel; pedidos; pareja), **242** `OroBanco` (long) y **243** `PreguntaServidor`
(texto y el comando que se manda si el jugador acepta). El 244 sigue libre (el 245 es `Quests`,
D-191). Cliente → servidor: se reusa el 252 `Comando`, que ahora también se acepta sin personaje
para `BORRARPJ` y `RECUPERAR` (cualquier otro paquete extra antes de entrar cierra la conexión).
Test: `amigos_banco_y_pregunta_ida_y_vuelta` (ao-protocol).

## D-210 — El oro de la bóveda en la ventana (`[compat] oro_boveda`)

Al abrir la bóveda y cada vez que cambia el oro depositado (depositar, retirar, `/TRANSFERIR`) el
servidor manda `OroBanco` al cliente nuevo. Antes sólo se veía por consola. Test:
`oro_de_la_boveda_y_sin_las_opciones` (también comprueba que sin las opciones no sale nada).

## C-060 — Ventana de amigos

`ao-client/src/amigos.rs`: `/AMIGOS`, el botón "Amigos" de la interfaz nueva (comparte lugar con
"Party") y el ítem "Amigos" del menú del chat de la clásica abren la ventana: la pareja (con
*Divorciarse*, pregunta antes), los amigos (● los conectados, con mapa y nivel; ○ los desconectados) con
*Susurrar*, *Quitar* (pregunta antes) y *Actualizar*, los pedidos de amistad con *Aceptar* y
*Rechazar*, un campo para pedir amistad y otro para escribirles a todos (`/AMSG`). Se actualiza sola
cuando llega la lista. `PreguntaServidor` abre la ventana de sí o no y manda el comando al aceptar.
`/ADDAMIGO`, `/DELAMIGO`, `/AMSG`, `/CASAR`, `/ACEPTO` y `/DIVORCIO` se mandan por el 252
(`/DIVORCIO` pregunta antes). `SIN_SERVIDOR` de `comandos.rs` ya no existe. Test: `filas_y_comandos`.

## C-061 — El oro en la bóveda

Las ventanas de bóveda de las dos interfaces muestran "Oro depositado: N" (clásica: en la tira de
oro, junto al de la billetera) con lo último que mandó el servidor (D-210).

## C-062 — Borrar personaje

En la pantalla de la cuenta, *Borrar* (con un personaje elegido) abre una ventana que pide escribir
el nombre del personaje y la contraseña de la cuenta; el botón sólo se habilita si el nombre
coincide. Manda `BORRARPJ` y la cuenta vuelve con la lista nueva. Test: `borrar_y_recuperar`.

## C-063 — Recuperar la contraseña y la contraseña al volver

"¿Olvidaste la contraseña?" de la pantalla de conectar abre *Recuperar contraseña*: nombre de la
cuenta → *Ver mi pregunta* (conecta, manda `RECUPERAR cuenta` y muestra la pregunta) → respuesta,
contraseña nueva dos veces → *Cambiar la contraseña*. El resultado sale en el aviso de la pantalla
de conectar. Al volver de la pantalla de la cuenta al login (*Salir*, cierre de la conexión) la
contraseña se borra (`volver_al_login`); *Recordar cuenta* sólo guarda el nombre, como siempre.

## C-064 — Opciones de la interfaz nueva: Cuenta e Información

La ventana de Opciones de la interfaz nueva suma la solapa **Cuenta** (cambiar la contraseña, la
misma función que la clásica) y en *Juego* los botones de información de la clásica (*Mapa del
juego*, *Ayuda*, *Página web*, *Cambiar contraseña* —lleva a la solapa Cuenta—, *Mensajes predefinidos*, *Ver un consejo*), con la función
`op_informacion` compartida (`clasica_ventanas.rs`). AUDITORIA-3 fila 23.

## C-070 — Crear cuenta y personaje: mensajes claros

Prueba de juego con un jugador nuevo. En *Crear cuenta*, "Respuesta muy corta" pasa a decir cuántas
letras hacen falta ("Respuesta secreta muy corta: tiene que tener al menos 11 letras.") y el aviso de
éxito sale en verde ("...con éxito. Ya podés conectarte.") en vez del rojo de los errores. En *Crear
personaje*: "Nombre invalido." explica qué se acepta (sólo letras sin acentos ni ñ, y espacios), el
de skills dice cuántos puntos quedan y cómo repartirlos, y **no deja crear el personaje con puntos de
atributos sin repartir** (el VB6 dejaba crear un personaje con todo en 6 sin avisar).

## C-071 — Aviso de modo combate y consejos para el personaje nuevo

Un jugador nuevo que aprieta Control frente a una criatura sólo veía, perdido en la consola, "No estás
en modo de combate, presiona la tecla C...". Ahora, cuando el servidor manda ese aviso (o el de NPC
"Debes estar en modo de combate...") o una criatura le pega estando fuera de modo combate, el HUD
muestra 8 s abajo de la vista "No estás en modo combate: apretá C para poder atacar." (con la tecla
configurada), y el mensaje también va a la solapa Combate. `CONSEJOS` suma dos al principio (modo
combate y Newbie Dungeon); el primer consejo de un personaje recién creado es siempre el de combate.

## C-072 — Consejos al azar de verdad

`macroquad::rand` no se sembraba, así que "un consejo al azar" era siempre el mismo. `main` lo siembra
con la hora.

## C-073 — Aviso de muerto

"Estás muerto..." ahora dice cómo resucitar: "Hacé doble clic en un sacerdote para resucitar (o usá
la runa)."

## C-074 — Aviso de ciudad enemiga para newbies

Al entrar a una ciudad de otra facción un newbie (nivel 1 a 12) leía que los guardias lo iban a atacar,
pero con `AtacaNewbies=0` (D-120) no lo atacan. Ahora el aviso dice que no es zona segura y que los
guardias lo van a atacar cuando deje de ser newbie. Tests en `zonas.rs`.

## C-075 — Control + letra en los campos de texto

Ctrl+A (y cualquier Ctrl+letra) escribía la letra en el campo. Se ignora el carácter cuando está Ctrl
sin Alt (AltGr, que llega como Ctrl+Alt, sigue escribiendo @, # y demás).

## D-220 — Crear party: el aviso dice qué falta

"No tenés suficiente carisma y liderazgo" no decía cuánto hace falta. Ahora: "Tu carisma y liderazgo
no son suficientes para liderar una party: carisma C × liderazgo L = N, hace falta 100 o más (subí la
skill Liderazgo)." La regla (carisma × liderazgo ≥ 100) no cambia. Test:
`prueba_juego::crear_party_sin_liderazgo_dice_que_falta`.

## D-221 — Test de carga con el protocolo nuevo y las opciones nuevas

`loadtest` saluda como cliente nuevo (`hola_cliente_nuevo`), decodifica con `decode_server` y salta
los `PaqueteExtra` (antes un extra lo hacía perder el hilo). Las acciones suman chat global, crear,
unirse y dejar party, `/CORREO`, `/FMSG` y meditar; con `LOADTEST_NIVEL` en `preparar` manda `Beta`
para subir de nivel (el chat global pide nivel 5). `tools/loadtest.sh` arma el directorio de datos
combinando `Servidor/` y `datos-editados/` (como producción) y prende `beta_packet_enabled`.

## D-222 — `/SALIR` descuenta el usuario online (`corregir_fuga_numusers` prendido)

El test de carga dejó `logs/numusers.log` en 399 con 200 conectados: la fuga de `NumUsers` del VB6
(R-022) estaba replicada y apagada en `deploy/server.toml`. Como el login compara `NumUsers` con
`MaxUsers` (550), tras 550 salidas con `/SALIR` (el botón de volver al panel de cuenta) el servidor
rechazaba a todos con "ha alcanzado el maximo de usuarios" hasta reiniciarlo. `[compat]
corregir_fuga_numusers` pasa a `true` por defecto y en `deploy/server.toml`. Test:
`prueba_juego::salir_descuenta_el_usuario_online`.

## D-230 — Entrar sin expulsar a nadie (`[compat] entrada_sin_expulsar`, R-103)

El anti-"telefrag" de `ConnectUser` (TCP.bas:980-1029) sólo mira el 3x3 del lugar donde entra el
personaje y, si está lleno, cierra la conexión del que está parado ahí (D-059: con muchos
personajes nuevos en Nix echaba a los que esperaban). Con la opción, si el 3x3 está lleno se busca
la casilla legal más cercana en anillos de radio creciente (dentro de cada anillo, la de menor
distancia; mismo criterio de agua o tierra que el VB6, sin usuarios, NPCs ni portales) y no se
expulsa a nadie. Sólo si el mapa entero está lleno queda el comportamiento del VB6. `true` por
defecto y en `deploy/server.toml`. Test: `prueba_juego_b::entrar_con_el_3x3_lleno_no_expulsa`
(también sin la opción).

## D-231 — Party entre facciones: el que pidió entrar se entera (`[compat] party_aviso_rechazo`)

El VB6 (`AprobarIngresoAParty`, mdParty.bas:264) le dice el motivo sólo al líder ("Los miembros
republicanos no entran a una party con bandos diferentes."); el que pidió entrar esperaba sin saber
nada. Con la opción: al pedir con `/PARTY`, si el bando no es compatible con algún miembro se le
contesta enseguida "No podés entrar a la party de X: motivo" y no queda la solicitud; si es
compatible, el líder recibe "N quiere entrar a tu party. Para aceptarlo escribí /ACCEPTPARTY N"; y
si al aceptar no se puede (bando, distancia, party llena) el que pidió recibe "X no pudo aceptarte
en la party: motivo" (con el bando incompatible se borra la solicitud). No hay comando para
rechazar: el líder simplemente no acepta. `party.rs` (`razon_bando_party`, extraído de
`party_puede_entrar` sin cambiar la regla). Test: `prueba_juego_b::party_entre_facciones_avisa_al_que_pide`.

**Misiones y party (decisión, sin cambio).** Las muertes de los miembros de la party **no**
cuentan para las misiones de los demás: en IAO Clon (`MODULO_NPCs.bas` `MuereNpc`, `modQuestIAO`)
sólo suma el que mata (`UserList(UserIndex).Quest.CantidadMatada`), InmortalAO no tiene misiones e
Imperium tampoco. Se mantiene D-192 ("sólo cuenta quien la mata"), como ya dice el encabezado de
`Quests.dat`.

## D-232 — Malvor (170): Cueva de ladrones y tres misiones

Malvor, el líder del Gremio de Ladrones (`NpcType = 13`), no estaba en ningún mapa (ni en los de
CoverAO ni en los de V0.9; D-191 lo daba por puesto). Se lo agrega en la **Cueva de ladrones**
(`datos-editados/Maps/mapa257.csm`, 44-22, al fondo de la cueva; se entra desde el Sendero del
Norte, mapa 68), donde no había ningún NPC. `Dat/Quests.dat` (NumQuests 15) suma tres misiones
con `Mapa=257`, todas de los alrededores: **13 "Competencia desleal"** (nivel 10+, 10 Bandidos 530
del Sendero del Norte), **14 "Asesinos a sueldo"** (nivel 15+, requiere la 13, 8 Asesinos 531) y
**15 "Un recado para el puerto"** (nivel 12+, requiere la 13, hablar con el pirata del Puerto de
Rinkel, NPC 116 en el mapa 99, y volver). Premios en la escala de las demás. `NPCs.dat`: la
descripción de Malvor invita al doble clic. Test: `prueba_juego_b::malvor_da_misiones_en_la_cueva_de_ladrones`.

## D-233 — Mutes del chat global persistentes y `/TRANSFERIR` sin GMs

Los mutes de `/MUTEGLOBAL` (D-175) ya seguían al reconectarse (van por nombre en el estado del
mundo) pero se medían con `tactual()` y se perdían al reiniciar. Ahora guardan el fin en segundos
Unix y se escriben en `MutesGlobal.dat` de la carpeta de guardado (`NOMBRE=fin`, se lee la
primera vez que se usa el chat; el archivo se borra cuando no queda ninguno vigente). Además los
GMs (consejero en adelante) no pueden usar `/TRANSFERIR` ("Los administradores no pueden transferir
oro."), como en V0.9. Las dos cosas son de sistemas que el VB6 no tiene, así que van con
`chat_global` / `transferir_oro` sin opción nueva. Test:
`prueba_juego_b::mute_global_persistente_y_gm_sin_transferir`.

## D-234 — Textos: "clic", ayuda y bienvenida

Los mensajes del servidor que decían "hace click", "haz click", "hacer click" y "clickear" (algunos
con la codificación rota del VB6: "tenás", "sobre ál") quedan con "clic" y el voseo del resto de
los mensajes del servidor: "Primero tenés que seleccionar un personaje: hacé clic izquierdo sobre
él." (`banco.rs`, `comercio.rs`, `facciones.rs`, `gm_a.rs`, `inv.rs`, `mascotas.rs`, `party.rs`,
`trabajo.rs`, `usercmds.rs`). `datos-editados/Dat/NPCs.dat`: el Centinela, "Hazme clic derecho".
`datos-editados/Dat/Help.dat` (lo que contesta `/AYUDA`): sin los links de alkon y
argentumonline; 11 líneas con los comandos reales (básicos, sacerdote, comercio y banco, party,
clanes y facciones, arenas, los del cliente nuevo, `/GM` y `/DENUNCIAR`). `datos-editados/Dat/Motd.ini`
(bienvenida): tres líneas con color sobre `/AYUDA`, el cliente nuevo y `/GM`. Test:
`prueba_juego_b::textos_de_ayuda_y_bienvenida` (comprueba que cada `/COMANDO` de la ayuda exista).

## D-235 — Newbie Dungeon: zona segura de verdad

Al entrar al Newbie Dungeon (mapas 37 y 208) desde Nix el cliente nuevo decía "Saliste de la zona
segura" mientras el cartel de la entrada invita a entrar "sin temor". La regla real era la del
aviso: sin `MapaN.dat` el mapa queda `Pk` (VB6) y fuera de `CiudadesFaccion.dat`, así que los
newbies se podían matar entre ellos. En V0.9 el mapa es seguro (`battle_mode = 3` ⇒
`MapInfo.Pk = False`, FileIO.bas `CargarMapa`). Se agregan `[MAPA37]` y `[MAPA208]` a
`datos-editados/Dat/CiudadesFaccion.dat` como `Faccion=Neutral`, `Ciudad=Newbie Dungeon`: nadie
puede atacar a otro jugador ahí (como en V0.9, morir ahí no tira el inventario) y el cliente nuevo,
con el `coverao-datos.json` que arma `ao-publicar`, avisa "Entraste a Newbie Dungeon (ciudad
neutral): zona segura" o nada si viene de una ciudad segura. No es una ciudad de `Ciudades.Dat`:
no da hogar. Test: `prueba_juego_b::newbie_dungeon_es_zona_segura`; `ciudades::pvp_segun_la_faccion_de_la_ciudad`
y `ao-publicar` `faccion_de_las_ciudades` usan ahora el mapa 68 como "mapa sin facción".

**Chat de NPCs repetido en consola ("[Gallo Salvaje]2"), sin cambio en el servidor.** Es el daño
que el servidor manda sobre la cabeza de la criatura (`WriteChatOverHead` en rojo con el número,
como el VB6: `write_dano_over_head`, combate.rs). El cliente nuevo copia a la consola todo
`ChatOverHead` como `[nombre]texto` (`ao-client/src/juego.rs`, `S::ChatOverHead`), también los
números de daño. Se arregla en el cliente (no copiar a la consola los diálogos de daño o los de
NPCs que son sólo números); queda reportado.

## D-236 — Arma inicial por clase (`[compat] arma_inicial_por_clase`)

El VB6 (`ConnectNewUser`) le da a todas las clases el "Martillo de Piedra (Newbies)" (574), así que
el mago nacía con un martillo. CoverAO V0.9 (`RellenarInventario`, `Dat/NACIMIENTO.ini`, slot 3)
da: báculo 1356 a magos y nigromantes, daga 460 a asesinos, ladrones, bardos y druidas, nudillos
1354 al gladiador, arco 1355 al cazador y el martillo al resto. Los números coinciden con el
`obj.dat` de CoverAO. Con la opción se usa esa tabla; el cazador además nace con 500 "Flecha
(Newbies)" (1357) equipadas en el slot 7 (V0.9 da 1500). El resto del inventario inicial no cambia.
`true` por defecto y en `deploy/server.toml`. Test: `prueba_juego_b::arma_inicial_por_clase`.

## D-250 — Hechizo 53 "Portal planar" (`[compat] portal_planar`)

En `Hechizos.dat` del VB6 el 53 invocaba al "Hechicero de Viento" (NPC 611) sin `Cant`: no salía
nada y cobraba el maná (AUDITORIA-3, fila 15). En CoverAO V0.9 es `Tipo=5` (`uCreateTelep`,
`modHechizos.bas HechizoTerrenoEstado` → `CrearPortal`): el mago elige una baldosa libre, a los 5
segundos aparece el portal (objeto 672, salida de baldosa a Intermundia 49-50-50) y a los 15 se
cierra. Se migra igual en `ao-game/src/hechizos_portal.rs`: un portal por mago ("Debes esperar N
segundos"), no se abre en zona segura (trigger 4, `Seguro=1`, mapas no `Pk`), cárcel ni en el
destino; si el mago se desconecta, muere o cambia de mapa antes de que abra, se cancela ("El portal
se ha cerrado."). Los portales del mapa se cierran antes de grabarlo (`worldsave.rs`) para no
dejar el objeto y la salida guardados. `[HECHIZO53]` de `datos-editados/Dat/Hechizos.dat` queda como
en V0.9 (Opercure Dimentia, 2300 de maná, 300 de energía, 100 de skill, `TeleportMap/X/Y`), que
`ao-data/src/spells.rs` ahora lee. Sin la opción, `Tipo=5` no hace nada (como el VB6).
Tests: `punta_a_punta::portal_planar_lleva_a_intermundia`, `portal_planar_se_cancela_si_el_mago_se_va`,
`portal_planar_apagado`.

## D-251 — `EfectoMagico`, `CuantoAumento`, `QueSkill` y `QueAtributo` de obj.dat (`[compat] efecto_magico`)

Son claves de `obj.dat` (no de `Hechizos.dat`) que el VB6 no leía (AUDITORIA-3, fila 10). Se leen en
`ao-data/src/objs.rs` y se aplican como V0.9 (`eMagicType`, `InvUsuario.bas`/`SistemaCombate.bas`/
`modHechizos.bas`) en `ao-game/src/hechizos_objetos.rs`:
- 2 (`ModificaAtributos`): al equipar el anillo suma `CuantoAumento` al atributo `QueAtributo` y
  lo saca al desequipar (avisa Fuerza/Agilidad al cliente).
- 3 (`ModificaSkill`): suma `CuantoAumento` a la skill `QueSkill` mientras está equipado (se usa en
  las tiradas de skill y sube el tope de `/SKILLS` libres a 100 + bonus).
- 6 (`AumentaGolpe`): suma `CuantoAumento` al golpe cuerpo a cuerpo contra criaturas.
- 14 (`DañoMagico`, armas): suma `CuantoAumento` al daño de los hechizos contra usuarios. Contra
  criaturas no se suma de nuevo: el VB6 ya carga `CuantoAumento` como `StaffDamageBonus`
  (`FileIO.bas:753`) y lo usa ahí; tampoco se suma al mago con `StaffAffected` (ya lo usa).
- 16 (`Silencio`): no dice las palabras mágicas.
En este `obj.dat` los anillos mágicos son `ObjType=18` (en V0.9, 21). El resto de los valores no
hacen nada en V0.9 tampoco y quedan sin efecto. La RM de la montura sólo cuenta si se está montado.
El editor de datos muestra los cuatro campos con su descripción y la lista de efectos.
Tests: `punta_a_punta::anillos_suman_skill_y_atributo`, `efectos_magicos_de_combate`, `efecto_magico_apagado`.

## D-252 — Montar y navegar como V0.9 (`[compat] montar_navegar_v09`)

Las pruebas de D-253 encontraron que el VB6 no leía `MinSkill` de las monturas (`OT_MONTURAS`):
cualquiera montaba. Con la opción se lee y se exige `Equitación`, no se puede montar en dungeons
ni sobre triggers de evento (>= 20) ("No puedes montar aquí."), al subir al barco se desmonta y al
bajar de la montura se limpia la montura equipada (antes la RM seguía contando). Al montar o
embarcar se pierde la invisibilidad (V0.9 `DoEquita`/`DoNavega` → `Hacervisible`).
Tests: `punta_a_punta::montar_y_desmontar`, `no_se_monta_en_dungeon`, `barco_y_montura`,
`montar_y_navegar_como_el_vb6` (opción apagada).

## D-253 — Pruebas de punta a punta de oficios, navegación, montura, banco y skills

`ao-server/tests/punta_a_punta.rs` maneja el `World` por el protocolo con `datos-editados`
superpuesto: pescar con caña y con red en agua, talar, minar en yacimientos, navegar (subir y
bajar sólo junto a la costa, pedir skill), montar y desmontar, banco (depositar y retirar ítems y
oro, persistencia al reconectar) y asignar skills libres. Lo que falló se arregló en D-251/D-252.

## D-254 — Editor de datos: validaciones de hechizos, clases y razas

`ao-dateditor/src/validar.rs`: `Hechizos.dat` avisa nombre vacío, `Tipo` faltante o desconocido,
invocaciones sin `NumNpc` o con un NPC inexistente o `Cant` < 1, portal sin `Target=4` o
`TeleportX/Y` fuera del mapa, `IndiceDeItem` inexistente, `Sube*` sin mínimo/máximo, área,
metamorfosis sin `Body` y campos fuera de rango (`campos.rs`). `Balance.dat` (`validar_balance`):
modificadores de clase faltantes, negativos o fuera de tope, `MODVIDA` <= 0, `MODRAZA` fuera de
±10, `DISTRIBUCION` que no suma 100 y `PorcentajeRecuperoMana` fuera de 0..100. La pantalla de
balance muestra la lista de problemas y marca las celdas; guardar con errores nuevos se rechaza,
como en los otros archivos. Tests: `ao-dateditor/tests/validaciones.rs` y unitarios de `validar.rs`.

## C-140 — Ventanas modales: el teclado no llega al juego

Con la ventana de consejo abierta, C cambiaba el modo combate y Enter abría el chat (y lo que se
escribía se interpretaba como teclas del juego). `Ventanas::alguna_modal()` (`app.rs`) ahora cuenta
también el consejo (`frmtip`), los mensajes predefinidos y el MOTD, así que bloquean el teclado y los
clics del HUD como el resto de las modales. Enter acepta el consejo (`foro.rs`) sin abrir el chat. Se
revisaron las demás modales (cantidad, opciones, confirmar, pregunta, salir, fundar clan, solicitud,
editor de macro): todas estaban en la lista.

## C-141 — Escape cierra sólo la ventana de arriba

Escape cerraba todas las ventanas no modales a la vez y el orden de dibujo era fijo (Quests, abierta
última, quedaba debajo de Party y Escape la cerraba igual). Ahora hay un orden de apilado
(`Ventanas::orden`, enum `Vid` en `app.rs`): la última abierta queda arriba, un clic en una ventana
la trae al frente, se dibujan en ese orden (las de abajo no reciben el mouse donde las tapa otra) y
Escape cierra sólo la de arriba (`cerrar_ventana` en `ventanas.rs`, que manda `CommerceEnd`,
`BankEnd` o `UserCommerceEnd` cuando corresponde). Las modales siguen primero: Escape cierra la modal
antes que cualquier otra.

## C-142 — El personaje no queda tapado por árboles y techos

Los techos (capa 4) ya se desvanecían al estar bajo techo como en el VB6 (`RoofAlphaCalculate`). Ni
el VB6 ni V0.9 dibujan los árboles semitransparentes, así que no se inventó eso: cuando un gráfico de
capa 3 dibujado después del personaje (o un techo todavía visible) se superpone con él, se vuelve a
dibujar la silueta del personaje encima al 55 % de opacidad (`mundo.rs`, `ALFA_SILUETA`); el nombre
ya se dibujaba arriba de todo. No se dibuja si está invisible o muerto.

## C-143 — Crear personaje: sin etiquetas fantasma en "Mascota"

El panel "Mascota" tapaba las etiquetas de la imagen de fondo con un rectángulo al 97 % y se veían
tenues. Ahora el rectángulo es opaco (`pantallas.rs`).

## C-144 — Girar contra un bloqueo o un NPC espera al servidor

El cliente ya replicaba `LegalPos`/`MoveTo` (no adelanta el paso si la casilla está bloqueada, con
agua sin barca o con otro personaje), pero al chocar cambiaba el rumbo local y mandaba
`ChangeHeading`. El servidor rechaza el giro en algunos casos (paralizado), y el personaje quedaba
mirando a un lado en el cliente y a otro para el resto. Ahora el rumbo se cambia cuando llega el
`CharacterChange` del servidor y el pedido no se repite si es el mismo en menos de medio segundo
(`hud.rs`, `mover`). Queda la carrera inevitable con un NPC que se mueve justo en ese momento (el
servidor corrige con `PosUpdate`). Se verificó que los mapas del cliente (`Recursos/mapa*.csm`) y del
servidor tienen las mismas casillas bloqueadas.

## C-145 — Anuncios de torneo también en la pestaña Chat

Las líneas del canal Global que empiezan con "Torneo>" se ven también en la pestaña Chat/General
(`Linea::tambien_chat`, `global_tambien_en_chat` en `app.rs`). De paso, el ajuste de línea de la
consola mide con la fuente negrita cuando la línea es negrita (`ui::envolver_ex`): antes esas líneas
se salían del borde. Test `torneo_tambien_en_chat`.

## C-146 — Pantalla completa sin bordes de fábrica (Alt+Enter)

`[video] sin_bordes` es `true` de fábrica y la migración a la versión 3 de `coverao.toml` lo prende
también en archivos viejos (test `migra_a_sin_bordes`). Ninguno de los modos cambia la resolución
del monitor (miniquad 0.4 usa una ventana `WS_POPUP` del tamaño del monitor, nunca
`ChangeDisplaySettings`), así que compartir pantalla no se traba. En Windows, volver de sin bordes a
ventana restaura el estilo con marco de forma nativa (`win::con_bordes`, centrada en el área de
trabajo, test `ventana_centrada_al_volver`), pasar de completa a sin bordes sale antes de la
completa, y `win::sin_bordes` restaura la ventana si estaba maximizada. En Opciones > Video, elegir
"Ventana" ya no olvida qué completa usa Alt+Enter. Compila para `x86_64-pc-windows-gnu`; no se pudo
probar en un Windows real.

## C-147 — Sonidos ambientales: lluvia y fogata

Como `RenderSounds` del VB6: con lluvia suena en bucle `lluviain.wav` bajo techo y `lluviaout.wav`
afuera; al parar la lluvia suenan `lluviainend`/`lluviaoutend`; cerca de una fogata (grh 1521, ±8
casillas en x y ±6 en y) suena `fuego.wav` en bucle, más fuerte cuanto más cerca (`hud.rs`,
`sonidos_ambiente`; `sonido.rs`, bucles con `ambiente`). La música por mapa del VB6 (`PlayMIDI` desde
`Recursos\MIDI\`) no se puede replicar: `Cliente/` no trae ningún archivo MIDI (sólo WAV y dos MP3) y
no hay sintetizador MIDI en el cliente. La música suena si se ponen archivos `Musica/<número>.ogg` o
`.wav` con el número del MIDI del mapa (ya soportado).

## C-148 — Botones que no hacían nada

Recorrida de inventario, hechizos, opciones (todas las solapas), estadísticas, comercio, banco,
party, clanes y mapa. Arreglos: "Lanzar" e "Info" de Conjuros (clásica y nueva) avisan "Elegí un
hechizo de la lista." o "Ese casillero no tiene ningún hechizo." en vez de no hacer nada; en la lista
de clanes, "Solicitar Ingreso" y "Detalles" quedan deshabilitados sin clan elegido, igual que los
tres "Detalles" de la administración del clan, "Luchar" del entrenador, "Detalles/Aceptar/Rechazar"
de propuestas de paz y alianza y "Ofrecer" del comercio entre usuarios sin objeto elegido (como ya
hacían Party y la interfaz nueva). En Estadísticas, "Caídas en batalla" y "Estado" no muestran valor:
el VB6 tampoco los llenaba y `MiniStats` no trae esos datos.

## C-160 — `/CI` manda la cantidad

El servidor (como el VB6, `WriteCreateItem`) lee un `Integer` de cantidad después del número de
objeto, pero `ClientPacket::CreateItem` sólo lleva el objeto: el paquete quedaba incompleto y el
GM no recibía nada. `/CI objeto [cantidad]` (cantidad 1 si se omite) se manda con
`App::enviar_crear_item`, que agrega los dos bytes al mismo envío (`Red::enviar_con_cola`).
Probado en pantalla con un personaje Dios: antes sólo salía el mensaje, ahora los objetos caen al
piso.

## C-161 — Un diálogo modal tapa el mouse de las ventanas de abajo

Con una ventana no modal abierta (por ejemplo "Noticias" de la administración del clan), un modal
encima ("Sitio web del clan") dejaba que la ventana de abajo recibiera los clics: el texto se
escribía en Noticias y "Aceptar" apretaba "Actualizar", que guardaba la dirección como noticia del
clan. `dibujar_no_modal` ahora les tapa el mouse a todas las no modales mientras hay un modal
(`alguna_modal()`), y un clic con un modal abierto no trae ninguna ventana al frente.

## C-162 — Info y listas pedidas al servidor salen al frente

Si la ventana de Info o de Lista ya estaba abierta (las noticias del clan que llegan al entrar), la
respuesta de "Detalles", "Lista de clanes", criaturas del entrenador, etc. se cargaba en esa ventana
pero quedaba detrás de la que la pidió. `juego.rs` trae `Vid::Info` (GuildNews, CharacterInfo,
GuildDetails) o `Vid::Lista` (GuildList, TrainerCreatureList, SpawnList, ShowSOSForm,
UserNameList, propuestas de alianza y de paz) al frente al recibir el paquete.

## C-163 — La consola no se borra al recibir `Logged`

El servidor manda el mensaje del día, "Amigos conectados" y "Tenés N carta(s) sin leer" antes de
`Logged`, y el cliente borraba la consola al recibirlo, así que el jugador nunca los veía. Ahora se
borra al mandar `LoginExistingChar`/`LoginNewChar` (`pantallas.rs`).

## C-164 — Las teclas globales no actúan con un modal abierto

M (música), F4, F5 y el resto de `teclas_globales` funcionaban con una pregunta o con Opciones
abiertas: escribir "/AMIGOS" en el diálogo de amistad prendía la música. `main.rs` y
`hud.rs::teclas_globales` no las procesan si hay un modal (`alguna_modal()`) o un mensaje en
pantalla.

## C-165 — Correo: la carta no se borra si el servidor la rechaza

"Enviar" borraba el formulario aunque el servidor contestara "Ese objeto no se puede mandar por
correo" o faltara oro. Ahora el borrador queda; se borra sólo cuando llega "El mensaje fue enviado
correctamente." dentro de los 3 s del envío (`foro::carta_enviada`, llamado desde
`al_mensaje_servidor`). Mientras espera, "Enviar" queda deshabilitado para no mandar dos veces. Test
`la_carta_se_borra_solo_si_salio`.

## C-166 — Recorrida de oficios, banco, clan, facción, misiones, torneo, correo y comercio

Probado en pantalla con el cliente nuevo y datos combinados, sin errores del cliente además de
C-160 a C-165: pesca con caña y red (cursor de trabajo, F8, aviso de distancia de la red), tala,
minería y fundición, asignar skills libres, herrería (3 dagas, "Fabricando 2 de 3") y carpintería
(5 flechas), barca (subir y bajar en la costa), montura, banco (objetos y oro), correo, fundar y
administrar un clan, /ENLISTAR (respuestas del servidor), misiones de Aleroy y Markman, mapa del
mundo (mapas, criaturas y drops), amigos, comercio entre usuarios y torneo de dos jugadores.

## C-170 — Mapa del mundo: lista simple de criaturas y ficha de cada una

Pedido del dueño: "que sea una lista, más simple; una vez que clickeás el NPC, que aparezca una
imagen de cómo es, una tabla con lo que otorga y sus daños y defensas y una tabla como si fuera el
inventario con las cosas que dropea y en una esquina el porcentaje de drop".
- El panel del mapa lista las criaturas en una línea cada una (nombre, en rojizo si es hostil, y
  "×N" a la derecha); ya no se despliegan los drops dentro de la lista.
- Clic en una criatura abre su ficha en el mismo panel (`mapa_mundo.rs`, `ficha_npc`): el nombre y
  cuántas hay en el mapa; su dibujo con los gráficos del juego, cuerpo y cabeza mirando al sur
  como `Char_Render` (`pantallas.rs`, `dibujar_criatura_en`: se achica si no entra, se agranda
  hasta ×3 si es chica); una tabla con vida, experiencia, oro, golpe mín-máx, defensa, poder de
  ataque y evasión (si los tiene) y si es hostil (`tabla_npc`); y los drops en casilleros como los
  del inventario (`grilla.rs`): ícono, cantidad arriba a la izquierda con la letra y el contorno
  del inventario, el porcentaje en la esquina de abajo a la derecha y el nombre al pasar el mouse.
  Sin drops dice "No suelta objetos." *Volver*, o Escape (`cerrar_ficha_mapa`, también desde
  `cerrar_ventana`), vuelve a la lista; otro Escape cierra el mapa.
- Datos: `ao-publicar datos-cliente` agrega a cada NPC `cuerpo` y `cabeza` (`Body`/`Head` de
  `NPCs.dat`) y `poder_ataque`/`poder_evasion` (`PoderAtaque`/`PoderEvasion`) en
  `Init/coverao-datos.json`. Un archivo viejo sin esas claves se sigue leyendo (quedan en 0: la
  ficha dice "Sin imagen" y no muestra esas dos filas). Tests: `datos_del_servidor` (Lobo: cuerpo
  10, cabeza 0, golpe 12-18, DEF 8, 80/50) y `leer_ejemplo`.

## C-171 — Herrería, carpintería, alquimia y sastrería con dos grillas tipo inventario

Pedido del dueño: "dos espacios similares al inventario, de un lado lo que se va a construir y
cuántos ítems de cada uno cuesta. Si la cantidad aparece en blanco es porque los tengo disponibles
en el inventario de mano y si está en rojo es porque no."
- Las cuatro ventanas (clásica, clásica exacta y nueva) usan `taller.rs::ventana_taller`: a la
  izquierda la grilla de lo que se puede construir (5×6 casilleros con el ícono de
  `coverao-datos.json` o del inventario, ruedita y barra para bajar, el elegido con el marco del
  gráfico 2 como en el inventario, la ayuda del objeto al pasar el mouse); a la derecha el elegido
  (ícono, nombre y qué hace) y sus materiales en casilleros con la cantidad en **blanco** si alcanza
  con el inventario y en **rojo** si no (al pasar el mouse: cuántos hacen falta, cuántos hay y
  cuántos faltan). La herrería conserva las pestañas Armas/Armaduras (la elegida queda marcada).
- La cantidad (*Cant.*), *Construir*/*Detener*, *Salir*/*Cerrar* y "Fabricando X de N" siguen como
  antes y mandan lo mismo (`CraftBlacksmith`/`CraftCarpenter`, C-001). Los materiales se muestran
  para la cantidad escrita ("Cuesta (para 12)"). Doble clic en un casillero fabrica uno (antes sólo
  en la interfaz nueva).
- Los materiales salen de lo que manda el servidor: lingotes de hierro/plata/oro (386-388) de
  `BlacksmithWeapons`/`BlacksmithArmors`, leña (58) de `CarpenterObjects` y los de la receta de
  `RecetasOficio` (`Construible`). Se cuentan con `taller::disponibles` (casilleros del mismo objeto
  se suman) y `taller::alcanza(materiales, veces, disponible)`.
- **Pendiente** (pedido del dueño "a futuro"): contar también la bóveda. `alcanza` ya recibe el
  conteo de afuera; falta que `App::materiales_disponibles` sume el banco, y el cliente sólo conoce
  la bóveda mientras está abierta (habría que pedírsela al servidor al abrir el taller). Test
  `blanco_si_alcanza_rojo_si_no` (incluye un conteo con bóveda sumada).
- Probado en pantalla (800×600, 1024×768 y pantalla completa 1920×1080; clásica mejorada, clásica
  exacta y nueva) con un GM: 2 dagas (55 lingotes después de 65), 1 flecha, alquimia (receta de
  poción violeta con las raíces en rojo).

## D-270 — Guardias "de nivel 50": letales para menores de 40, pelea para un 40 equipado

Pedido del dueño: los guardias de facción tienen que ser de nivel 50; por debajo de nivel 40
tienen que matar con un golpe y un hechizo, y a partir de 40 con equipo de tienda tiene que haber
pelea.

- `CiudadesFaccion.dat` `[DEFENSA]`: claves nuevas `NivelDesafio=40` y `DanoMinimo=55`. Contra un
  intruso de nivel menor a `NivelDesafio`, cada golpe o hechizo de daño del guardia que acierta le
  saca al menos `DanoMinimo` % de su vida máxima (`guardias.rs::rematar_debil`). Con 55 %, un golpe
  y un hechizo (o dos golpes) lo matan. `NivelDesafio=0` lo apaga. También `MaxGuardias=2` e
  `IntervaloHechizo=10000`.
- `NPCs.dat`: guardias 6/49/13/138 con 5000 de vida, golpe 40-55, DEF 40, PoderAtaque 1500 y
  evasión 1200; magos/sacerdotes/druidas 81-87/110/111 con 4000 de vida, golpe 30-45, DEF 30,
  PoderAtaque 1300. Todos tiran el hechizo nuevo 125 y el Inmovilizar (24).
- `Hechizos.dat`: hechizo 125 "Castigo de la Guardia" (60-75 de daño, un objetivo), sólo para
  NPC (no hay pergamino).
- Medido en `tests/guardias.rs` (sin pociones): guerrero 39 con placas, escudo y almete muere en
  3,6-4,9 s contra un guardia; mago 30 en ~3 s. Guerrero 40 con el mismo equipo: ~35 s contra uno,
  ~12,6 s contra dos. Mago 40 con túnica arcana y gorro: ~8 s contra uno, 3,4-5 s contra dos.

## D-260 — Hechizos de ayuda sólo al propio bando (`[compat] ayuda_por_bando`, REFERENCIA-IMPERIUM #6)

Lo que quedaba del #6: `PuedeAyudar` de V0.9 (`modHechizos.bas:1944`) e InmortalAO
(`SistemaCombate.bas:1370`). Con `alineacion` y la opción, fuera de una zona de pelea (trigger 6
≠ permite) el ciudadano o Armada sólo ayuda a ciudadanos o Armada, y el republicano o Milicia sólo
a republicanos o Milicia; renegados y Caos ayudan a cualquiera. Vale para todos los hechizos que
pasan por "ayudar a un criminal" (curar, remover parálisis/estupidez, resucitar, subir atributos,
desencantar) y para los de área de ayuda (D-145), que saltean en silencio a los de otro bando.
Mensaje: "No podés ayudar a alguien de otro bando." `alineacion.rs::puede_ayudar`.
Tests: `faltantes_imperium.rs` `no_se_ayuda_a_otro_bando`, `el_renegado_ayuda_a_cualquiera`,
`ayuda_por_bando_apagado`.

## D-261 — Defensa temporal de los hechizos 82 y 83 (`[compat] hechizo_defensa`, AUDITORIA-3 fila 15)

`SubeTipo`/`MinDef`/`MaxDef` de `Hechizos.dat` se leen (`ao-data/src/spells.rs`). Como el "aura"
de InmortalAO (`eMinDef`/`dMinDef`, `SistemaCombate.bas:1108`): un valor positivo es ayuda (83
"Cobijo seguro de Leomundo", +40, 1200 ciclos como las pociones) y uno negativo es ataque (82
"Intimidar al espíritu", -20, 700 ciclos); se resta del daño físico recibido de NPC y usuarios
(mínimo 1). Avisa "Tu defensa aumentó/bajó en N." Con la opción, la Fuerza que quita un hechizo
se recorta a 0 en vez del error 6 del VB6 (R-039): el 82 quita 25 a 35 y si no nunca llegaba a
aplicarse. Tests: `cobijo_de_leomundo_da_defensa_temporal`, `intimidar_baja_la_defensa_del_enemigo`,
`hechizo_defensa_apagado`.

## D-262 — Nombres del hechizo 6 y de los pergaminos 1121 y 1282 (AUDITORIA-3 fila 15)

Datos: hechizo 6 "Saeta ígnea" (V0.9; era "Hame Hame Jhaa") y su pergamino 197 "Saeta Ígnea";
pergamino 1121 "Intimidar al Espíritu (Bardos)" (decía "el"); pergamino 1282 "Remover
Invisibilidad (Mago)" (decía "Adivinación", el hechizo 99 se llama así). El cliente nuevo toma los
nombres del parche (`coverao-datos.json`), que arma el pipeline. Test: `nombres_de_hechizos_y_pergaminos_de_v09`.

## D-263 — Hechizos sin pergamino (REFERENCIA-IMPERIUM #50)

Decisión: no se crean pergaminos. 97 "Bomba mágica" es un duplicado del 8 (que enseña el
pergamino 205; el `Desc` del 8 prometía el daño del 97 y ahora dice lo que hace, 5 puntos, igual
que en V0.9); 100 "Llamarada" y 101 "Tempestad" son de NPC (Hechicero de Fuego 512 y de Agua 610;
`Desc=Hechizo de NPC.`); 121-124 no los usa nadie (quedaron de eventos) y 102-120 no existen. Se
deja `NumeroHechizos` (hay hechizos después del hueco). Comentarios `' D-263` en `Hechizos.dat`.
Test: `hechizos_sin_pergamino_estan_justificados` (ningún NPC colocado tira un hechizo vacío).

## D-264 — Montura: arma escondida y equipo al bajar (`[compat] montar_navegar_v09`, #42)

Como `DoEquita` de V0.9 (`Trabajo.bas:2344-2400`): al montar no se ve el arma y al bajar vuelven
escudo, arma y casco. La velocidad de V0.9 no es del servidor: el cliente V0.9 multiplica el
desplazamiento por 1,2 montado (`velocidadMontando`, `TileEngine.bas:505`) y el servidor no valida
la velocidad de caminata (ni el de V0.9 ni éste), así que lo que falta de #42 es sólo del cliente.
Test: `montado_no_se_ve_el_arma_y_vuelve_al_bajar`.

## D-265 — Objetos de alto nivel como botín de jefes (REFERENCIA-IMPERIUM #27)

`datos-editados/Dat/NPCs.dat`: 32 entradas nuevas `ObjN=objeto-1-prob` (1 a 3 %) en jefes que
están en los mapas: Pendiente del Sacrificio 1081 (Rey Dragón 590, Dragón Legendario 511, Gran
Dragón Negro 542), Anillo de Regeneración 670, Pendiente del Experto 1149 y Báculo de Hechicero
1147 (Garveloth 614), Brazalete del Ogro 707 (Yeti 585, Ogro Guerrero 574), anillos del Guerrero,
Bardo, Ladrón, Combatiente, Carisma, Defensa Mágica, Ocultismo, Quinta Esencia, de las Sombras,
pendientes del Arquero y del Asesino, Botas de Celeridad, Vara Mágica, Sortija de la Verdad, los
cuatro orbes y las espadas Argentum, de Hielo, de Tierra y de Oro (cada uno en un jefe de su
tema; lista en `faltantes_imperium.rs::BOTIN`). Quedan sin repartir, para que el dueño decida:
armas y armaduras de facción de V0.9 (978, 979, 564, 655, 1249, 1250), los arpones, coronas,
cascos y escudos especiales, ropa de eventos, Amuleto del Silencio, Anillo Espectral, sacos de oro
y llaves de casas. Test: `los_objetos_de_alto_nivel_caen_de_jefes_colocados`.

## D-266 — NPC sin colocar: entrenador y jefes (REFERENCIA-IMPERIUM #51)

Mapas (copias en `datos-editados/Maps/`): Entrenador 60 en Banderbill (59, 76-52), así `/ENTRENAR`
vuelve a servir; Dragón Rojo 520 en 810 (junto al 527); Asolador de la Muerte 618 y Vampiro
Transformado 620 en 831 y Asolador 619 en 832 (con los demonios de 40.000 de vida). No se colocan,
a propósito: invocaciones (elementales, fuegos fatuos, ents, tigre, oso, lobo invernal), animales
de granja y aldeanos, Dark PleXus 602 y Alma de Morgolock 90 (no atacables / no hostiles),
Guardias Imperiales 73/100 (los de D-120 ya cubren las ciudades), enlistadores de piratas y
corsarios (no hay esa facción), jefes de quest 160-162 y "Propiedades" (#41). Test:
`entrenador_y_jefes_sin_colocar_ya_estan_en_el_mundo`.

## D-267 — Buscados del Cazarecompensas (`[compat] buscados`, REFERENCIA-IMPERIUM #40)

`ao-game/src/buscados.rs`. Sólo existe el cliente oficial de ImperiumAO como referencia
(`frmHunter`, `frmBuscadoInfo`, `frmagregarusuariobuscado`): reglas propias. Frente al
Cazarecompensas (`NpcType = 10`, NPC 117): `/BUSCADOS` lista las 10 cabezas con más recompensa y
`/OFRECER nick cantidad` suma oro de encima a la cabeza de un personaje que exista (mínimo 1.000,
nivel 15, no la propia; anuncio a todos y aviso al buscado). Quien lo mata fuera de una arena,
duelo o zona de pelea cobra todo en su bóveda (anuncio a todos); no se cobra entre personajes de
la misma IP. Se guarda en `Buscados.dat` de la carpeta de guardado; log `Buscados.log`. Llegan
por `PaqueteExtraCliente::Comando` (cliente nuevo). `Desc` del NPC 117 explica los comandos.
Tests: `recompensa_por_una_cabeza`, `la_recompensa_no_se_cobra_desde_la_misma_conexion_ni_lejos_del_npc`,
`buscados_apagado`.

## D-268 — Armaduras de facción a la venta (`[compat] armaduras_faccion_venta`, pedido del dueño)

"Armaduras faccionarias que comprás después de matar cierta cantidad de personajes, apenas mejores
que las de tienda y que no se caen al morir."
- `obj.dat` (1500-1593): defensa apenas mayor que la mejor de tienda para la clase (Placas Roja
  37-42, Armadura de Asesino 30-35, túnicas 30-35): pesadas (guerrero, gladiador, paladín,
  cazador, mercenario, y las vestimentas de miliciano de 1ª, que reciben todas las clases) 1ª 40-44
  / 2ª 43-47, asesino 36-40 / 39-43, túnicas (clérigo, mago, bardo, druida, nigromante, hechicero
  miliciano) 32-37 / 35-40. Precio (`Valor`, antes 0): pesadas 15.000 / 25.000, asesino 10.000 /
  18.000, túnicas 20.000 / 30.000. Clave nueva `Jerarquia=1|2`. `NoSeCae=1` en todas (faltaba en
  1512, 1513, 1577 y 1578, que se caían al morir: `ItemSeCae` ya respeta la marca).
- `NPCs.dat`: intendentes 621/622 (Sagrada Orden 1ª/2ª, Nix 34), 623/624 (Caos, Orac 180) y 625
  (Milicia, Illiandor 194); son dos por ejército porque un NPC vende hasta 25 objetos.
- Servidor (`armaduras_faccion.rs`, `comercio.rs`): comprar una ropa de facción exige ser del
  ejército ("Sólo los miembros de … Enlistate frente al noble con /ENLISTAR.") y, para la 2ª, el
  rango en el que el noble la regala (6 Armada y Caos, 4 Milicia), diciendo cuántos enemigos faltan
  (con las mismas sumas y tablas de `/RECOMPENSA`) o que pida la recompensa. Ninguna ropa de facción
  se vende a un NPC (el VB6 dejaba vender las de la Milicia: con precio serían oro gratis).
- Se mantiene el regalo del VB6 (1ª al enlistarse, 2ª al llegar al rango); la tienda es para
  reponerlas o comprar la de otra raza. Las armas de facción (978, 979, 564, 655, 1249, 1250) no se
  tocaron. `server-rs/deploy/EDITAR.md` dice cómo cambiar precios y defensas.
Tests: `armaduras_de_faccion_apenas_mejores_que_las_de_tienda`,
`comprar_armadura_de_faccion_pide_ejercito_y_rango`, `armaduras_faccion_venta_apagado`.

## C-172 — Imagen del mapa en Dungeons y Otros lugares

El mapa del mundo solo mostraba imagen para los mapas de la grilla de superficie. Ahora, al elegir un mapa de las pestañas Dungeons u Otros lugares, el panel derecho muestra su plano (100×100 baldosas, colores del minimapa, filtro nearest) con un marcador amarillo si estás en ese mapa. Las texturas se generan una vez por mapa y quedan en caché (`Vista::planos`).

## C-173 — Plano combinado de cada dungeon

Los pisos de un dungeon (mapas fuera de la grilla con el mismo nombre base, p. ej. Catacumbas 40–45) se dibujan juntos en una sola imagen. La posición de cada piso sale de sus salidas: una salida en el borde norte/sur/oeste/este pone el destino arriba/abajo/izquierda/derecha; una escalera o portal del medio, a la derecha; si la casilla está ocupada se corre a la derecha (`mapa_mundo::ubicar`, con test). El piso elegido va con borde amarillo y, si estás ahí, tu posición marcada; clic en otro piso lo selecciona. La superficie y el inframundo ya eran un plano único (grilla de `mapsworlddata.ini`).

## C-180 — Sonido de la pesca

El servidor manda `PlayWave 14` (`SND_PESCAR`, igual que el VB6 de este repositorio; V0.9 no
tocaba ningún sonido al pescar) en cada intento. El `Recursos/WAV/14.wav` de CoverAO no es el
chapoteo del Argentum sino un estruendo grave de 5,1 s que va creciendo (PCM 16 bits estéreo
44 kHz, 904 KB) y se apila en cada intento: "nada que ver". El cliente trae incorporado el
chapoteo clásico (`assets/sonidos/pescar.wav`, el 14.wav del AO original, 1,1 s, 8 bits mono
22 kHz) y lo usa en lugar del archivo para el 14 (`sonido.rs::incorporado`); no se toca
`Cliente/`. El servidor manda el número correcto. Test: `sonido_de_pesca_incorporado`.

## C-181 — Montado se camina un 20 % más rápido

Como `velocidadMontando = 1.2` de V0.9 (`TileEngine.bas:505`, aplicado en
`HandleMontateToggle`): montado, la cámara y el propio personaje se desplazan 1,2 veces más
rápido y la animación de caminar va al mismo paso, así que el siguiente `Walk` sale antes (una
baldosa cada ~185 ms en vez de ~222 ms; en pantalla: 12 baldosas contra 10 en 2,2 s). Montado =
no navegando y (`EquitateToggle` recibido y vivo, o el cuerpo es de montura): el cuerpo cubre el
caso de entrar montado o de perder un aviso. Cuerpos de montura = `NumRopaje` de los
`ObjType=44` de `obj.dat` (416, 415, 412, 381-384, 413, 291, 292, 317, los de `isMontura`).
Los demás personajes con cuerpo de montura también se animan a 1,2 (si no, cada paso llega
antes de terminar el anterior y saltan). Tope `VELOCIDAD_MAXIMA = 1.3` por si alguna montura
llega a ir más rápido (hoy el servidor no dice la velocidad de cada montura). El servidor no
valida la velocidad de caminata (D-264); si se agrega un control, tiene que aceptar hasta 1,3×
montado. Tests: `montado_camina_mas_rapido`, `cuerpos_de_montura_y_barco`.

## C-182 — Selección de personaje: barco sin cabeza

Un personaje que salió navegando aparecía en la cuenta como barco con la cabeza encima.
`dibujar_pj_ui` ya no dibuja cabeza ni casco sobre un cuerpo de barco (como `DrawPJ` de V0.9,
que corta en los cuerpos 84-87): Barca, Galera, Galeón, Fragata fantasmal (84-87, `NumRopaje` de
los `ObjType=31`), fragatas real y del caos (190, 189) y las versiones ciudadana/criminal
(396-400) (`mundo::es_cuerpo_barco`). Lo que se guarda al salir navegando lo arregla el servidor.

## C-183 — Árboles que caminan en Illiandor (dato, no cliente)

No es una animación del mapa: es el NPC 136 "Árbol" (`Body=26`, el árbol amarillo grande,
`Movement=2` = camina al azar, atacable, 1500 de vida, sin hechizo que lo invoque) puesto en
Illiandor 194 (18,49) y Puerto de Illiandor 179 (87,52), y también en Lindos 62 (53,28),
Suramei 185 (46,21), 808 (23,84) y 815 (86,21). Confirmado en pantalla (se corre una baldosa con
su nombre). El cliente anima los gráficos del mapa igual que el VB6 (sólo los de varios cuadros).
Queda para los datos: `Movement=1` en el NPC 136 o sacarlo de esos mapas.

Pantalla completa sin bordes en Linux: Alt+Enter pone `_NET_WM_STATE_FULLSCREEN` en la ventana y
lo saca al volver (comprobado con `xprop` en Xvfb); en X11 eso ya es una ventana sin bordes del
tamaño del monitor que pasa por el compositor, así que compartir pantalla anda. Sin cambios.

## D-280 — Golpe y hechizo no se saltean el intervalo del otro (`[compat] combo_estricto`)

Reporte: "si hiteo cancelo el cooldown de un nuevo spell y cuando tiro el spell cancelo el del
hit; si hago rápido los 2 puedo hitear y tirar spell sin cd". Causa: `UsuarioAtaca` pasa con
`IntervaloPermiteMagiaGolpe` **o** `IntervaloPermiteAtacar`, y `HandleWorkLeftClick` (magia) con
`IntervaloPermiteGolpeMagia` **o** `IntervaloPermiteLanzarSpell` (igual en el VB6 y en V0.9). El
combo sólo mira el tiempo desde la otra acción y pisa el intervalo propio; con el `Server.ini` de
CoverAO (`IntervaloMagiaGolpe=0`, `IntervaloGolpeMagia=0`) se encadenaban golpe y hechizo en cada
paquete. V0.9 usa los mismos `IntervaloPermite*` con 400 ms (todavía deja golpe+hechizo cada 800 ms
contra 1000 de intervalo). Con la opción (`nuevotimer.rs::intervalo_permite_golpe_combo` /
`intervalo_permite_hechizo_combo`): pegar exige `IntervaloUserPuedeAtacar` desde el último golpe
**y** `IntervaloMagiaGolpe` desde el último hechizo; lanzar exige `IntervaloLanzaHechizo` desde el
último hechizo **y** `IntervaloGolpeMagia` desde el último golpe. Si el `Server.ini` trae 0 se usan
los 400 ms de V0.9 (`INTERVALO_COMBO_V09`). Todo en el servidor: el cliente no puede saltearlo.
Recomendado en datos: `IntervaloMagiaGolpe=400` e `IntervaloGolpeMagia=400` en `Server.ini`.
Tests (`tests/reportes_jugadores.rs`): `golpe_y_hechizo_no_se_saltean_el_intervalo`,
`el_combo_respeta_la_espera_entre_golpe_y_hechizo`, `sin_combo_estricto_se_encadenan_sin_espera`.

## D-281 — Guardias de facción matables (`[compat] guardias_matables`)

Reporte: "No pude matar guardias". Tres causas: (1) los guardias de CoverAO son `NpcType=2`
(`GuardiaReal`, también los de la Milicia) y `PuedeAtacarNPC` pide sacarse el seguro y vuelve
criminal a cualquiera, aunque sea de la facción enemiga a la que el guardia ya está atacando: con
el seguro puesto (todo el que entra como ciudadano o republicano) no se le podía pegar; (2) el
guardia muerto reaparecía en el acto (`ReSpawnNpc`); (3) datos de D-270: `PoderEvasion=1200`
deja a cualquier jugador en el 10 % de acierto (`ProbExito` tope inferior) y con DEF 40 y 5000 de
vida un guerrero 45 le saca ~10 por golpe: imposible. Servidor: con `ciudades_faccion`, el guardia
de una ciudad de facción enemiga del atacante (`faccion_guardia` ≠ `bando`) se ataca sin seguro ni
volverse criminal; contra los guardias propios sigue el VB6. Un guardia de facción muerto por un
jugador avisa al mapa ("¡X mató a un guardia de Banderbill!") y vuelve a su puesto a los 5 minutos
(`invasiones.rs::GUARDIA_REAPARECE_SEG`). Pendiente de datos (lo decide quien edita los datos):
`PoderEvasion=260` (el de V0.9) en los NPC 6/13/49/138 y 200 en 81-87/110/111.
Tests: `el_guardia_enemigo_se_ataca_con_seguro_y_tarda_en_volver`,
`al_guardia_propio_se_lo_ataca_como_en_el_vb6`, `sin_guardias_matables_hace_falta_el_seguro_y_vuelve_al_instante`.

## D-282 — Invasiones de ciudades (`[compat] invasiones`)

Ni el VB6 ni CoverAO V0.9 (ni las otras referencias) tienen invasiones; es un evento nuevo pedido
por los jugadores. `invasiones.rs`: cada 180 min (±25 %), con al menos un usuario conectado, se
elige un mapa de una ciudad de facción (no neutral), se avisa a todos ("¡Una horda de orcos marcha
hacia X! Llegará en 60 segundos.") y al minuto aparecen 3 Orcos (522), 3 Orcos (523), 2 Jefes
Orcos (524) y un Lord Orco (555) cerca del centro del mapa, sin respawn. Los guardias defensores
sin intrusos atacan a los orcos que ven dentro de su correa; los jugadores ganan la experiencia de
siempre. Si la horda muere se anuncia la victoria y el mejor defensor; a los 15 minutos lo que queda
se retira. `World::iniciar_invasion(map)` la arranca a mano. Tests: `invasion_con_aviso_horda_y_victoria`,
`la_horda_se_retira_si_nadie_la_mata`, `los_guardias_pelean_contra_la_horda`,
`sin_invasiones_no_hay_invasion_automatica`.

## D-283 — Navegación consistente (`[compat] barco_consistente`)

(a) Un warp (pasaje del pirata, teleport, `/TELEP`) a tierra dejaba al usuario navegando en el
muelle. `WarpUserChar` ahora llama a `navegacion_al_llegar` antes de crear el personaje: en tierra
termina la navegación (cuerpo, cabeza y armas de a pie, `NavigateToggle`); en el agua con un barco
que sepa usar, navega. (c) `SaveUser` guardaba `Body` = cuerpo del barco y `Head` = cabeza
original: el panel de personajes mostraba el barco con cabeza. Navegando se guarda el aspecto de a
pie (cuerpo, arma, escudo y casco). Al entrar: en el agua con barco se navega como siempre; en
tierra (o con un charfile viejo con `Body=84`/`Navegando=1`) entra a pie y sin `NavigateToggle`.
Tests: `llegar_a_tierra_navegando_termina_la_navegacion`, `sin_barco_consistente_queda_navegando_en_tierra`,
`desconectarse_navegando_guarda_el_cuerpo_real`.

## D-284 — Subir y bajar del barco caminando (`[compat] navegacion_automatica`)

`HandleWalk`: de tierra a una baldosa de agua libre con un barco en el inventario que pase los
chequeos de `UseInvItem`/`DoNavega` (nivel, newbie, Navegación/ModNave ≥ MinSkill, no
transformado) sube al barco (`DoNavega`) y da el paso; navegando hacia tierra libre baja. Sin
barco usable, el paso se rechaza como antes ("No tenés suficientes conocimientos para usar tu
barco." si tiene uno). El cliente tiene que dejar de bloquear ese paso (ver informe). Tests:
`caminar_al_agua_sube_a_la_barca_y_a_tierra_baja`, `sin_barca_o_sin_skill_no_entra_al_agua`,
`sin_navegacion_automatica_la_costa_bloquea`.

## D-285 — Control de velocidad; montado más rápido (`[compat] control_velocidad`)

El servidor no controlaba la velocidad de caminata (ni el VB6 ni V0.9). Crédito en ms por usuario
(`navegacion.rs::paso_permitido`): se recarga con el tiempo hasta 6 pasos y cada paso gasta 200 ms
(el cliente camina a ~222 ms por baldosa) o 153 ms montado o muerto (un 30 % más rápido; el cliente
V0.9 camina ×1,2 montado). El paso rechazado responde `PosUpdate`. Los GMs no se controlan. Tests:
`montado_se_camina_mas_rapido_y_el_speedhack_se_frena`, `sin_control_de_velocidad_no_se_frena`.

## D-286 — Bajar de la montura bajo techo y en dungeons (`[compat] desmontar_automatico`)

Como `MoveUserChar` de V0.9: montado, al llegar caminando a una baldosa con `Trigger >= 20` (las
casas de CoverAO usan 20-39; 1, 2 y 4 no aparecen en los mapas) o a un mapa `Zona=DUNGEON` (también
por warp) se baja de la montura (`Trabajo::desmontar`, la rama de bajar de `DoEquita` sin chequeos
de clase ni skill) con aviso. Tests: `montado_bajo_techo_o_en_dungeon_se_baja`,
`sin_desmontar_automatico_sigue_montado`.

`/CI 1342` (Montura): el servidor la crea bien con los datos actuales (test
`ci_crea_la_montura_1342_como_cualquier_objeto`); si no se ve, es del cliente (GrhIndex 30094).

## D-287 — `Movement=11/12` de los guardias de facción

`TipoAI` (AI_NPC.bas:32) llega hasta 10: los `Movement=11` (Caos 13, 110, 111) y `12` (Milicia
138 y sus variantes 177-184) caen en el `Case Else` del `Select Case Movement` del VB6, así que el
guardia queda quieto y sólo pega a quien tenga al lado (`GuardiasAI`). El port hace lo mismo
(`_ => {}` en `npc_ai_inner`, y la IA corre porque no son `ESTATICO`). En una ciudad por
facción no importa el Movement: `guardia_defensor` (D-120) toma a todo NpcType 2/8 y los hace
defender, pelear contra la horda (D-282) y ser matables (D-281). No hace falta cambiar código ni
datos. Test: `los_guardias_de_la_milicia_defienden_y_se_los_mata` (NPC 138 y 177-184 en Suramei,
mapa 184; el NPC180 no existe en NPCs.dat). El test `cliente_falso_crea_camina_y_habla` espera
500 ms entre el golpe y el hechizo por el combo de D-280.

## D-288 — Evasión de los guardias y flechas a la venta (datos)

`PoderEvasion=1200` dejaba en 10 % la chance de pegarle a un guardia, así que en la práctica no se los podía matar. Ahora: NPC 6, 13, 49 y 138 con 260 (el valor de V0.9 para NPC6) y los guardias de clase 81–87, 110, 111 y 177–184 con 200. Las flechas (obj 480) pasan a valer 40 (precio de CoverAO Expansiones) y las vende el carpintero (NPC44), que ya vendía los arcos.

## D-289 — Hordas de orcos apagadas

Las "invasiones" que pidió el usuario son jugadores que entran a atacar una ciudad enemiga con algún objetivo, sin aviso ni evento programado. Eso ya lo cubren los guardias defensores (D-240/D-270) y que se los pueda matar (D-281/D-288). El evento de hordas de D-282 queda en el código pero apagado por defecto (`invasiones = false`); el reaparecer de los guardias a los 5 minutos sigue activo.

## D-290 — Guardias de clase en vez de guardias genéricos (pedido del dueño del juego)

"Los guardias de facciones no tienen que existir, tienen que existir NPC de clases adecuadas y
vestidos adecuados para pelear." Ya no hay "Guardia de la Sagrada Orden/del Caos/de la Milicia":
cada facción tiene las 8 clases (Guerrero, Paladín, Cazador, Asesino, Mago, Clérigo, Druida,
Bardo). Números: Sagrada Orden 6, 49, 185, 186, 86/87, 81/82, 83/84/85, 187; Caos 13, 188, 189,
190, 111, 110, 191, 192; Milicia 138, 182, 181, 183, 177, 178, 184 (antes Gladiador), 179. Los
87 puestos de los guardias genéricos (6, 49, 13, 138) se repartieron rotando entre las clases de
pelea de su facción, en el mismo lugar; los magos, clérigos y druidas que ya estaban siguen ahí.

- Servidor: `NPCs.dat` acepta `Arma`, `Escudo` y `Casco` (índices de `armas.dat`, `escudos.dat` y
  `Cascos.ind`, como el `Anim` de un arma/escudo/casco de `obj.dat`): el NPC aparece con ese
  equipo a la vista (`CharacterCreate`/`CharacterChange`). Sin la clave, nada (como el VB6).
- Aspecto: cuerpo de la armadura de 2ª jerarquía de su clase y facción (Imperial 156/163/164,
  Caos 232/165/155, Milicia 447/420/217) y cabeza de la raza que mejor rinde en esa clase (orco
  el guerrero, drow el asesino, elfo cazador/druida/bardo, humano paladín/mago/clérigo).
- Pelea (dentro de D-270, letal por debajo de 40): guerrero 6000 de vida, golpe 50-65, sólo
  Inmovilizar; paladín 5500, 40-55, Misil mágico (92); cazador 4500, 25-40 de cerca y Flecha de
  la Guardia (126, 45-60) a distancia; asesino 4500, 50-65 y envenena (`Veneno=1`); mago 3500,
  20-30 y Descarga de la Guardia (127, 65-80); clérigo 4500, 30-45, Castigo (125); druida 4000,
  30-45, Ira de la Naturaleza (128, 60-75); bardo 4000, 30-45, Misil mágico. Todos con Inmovilizar.
  Castigo de la Guardia baja de 60-75 a 55-70.
- Medido (`tests/guardias.rs`, las 8 clases): guerrero 39 y mago 30 mueren en 3,0-3,6 s; un
  guerrero 40 con equipo de tienda aguanta 27-54 s contra uno y 12-26 s contra dos; un mago 40,
  6-13 s contra uno y 3,0-5 s contra dos (el umbral pasa de "> 3 s" a "≥ 3 s": con dos guardias
  que abren con un hechizo a la vez muere en el segundo turno de golpes).
Tests: `los_guardias_de_faccion_tiran_hechizos_moderados` (tabla de clases),
`por_debajo_del_nivel_40_un_golpe_y_un_hechizo` y `un_nivel_40_con_equipo_de_tienda_da_pelea`
con las 8 clases.

## D-291 — Hechizos que el dato pedía y el servidor no aplicaba

Prueba nueva `ao-server/tests/hechizos_por_clase.rs`, con la configuración de producción y los datos
como se despliegan:
- cada hechizo que puede aprender cada una de las 18 clases (por los pergaminos de `obj.dat` y sus
  `CP`), sobre un jugador aliado o enemigo, sobre una criatura y sobre el terreno (~1250 casos);
- cada hechizo que tiene alguna criatura en `NPCs.dat`, tirado sobre un jugador y sobre otra criatura.

Arreglos (todos venían del VB6 original):
- `Envenena=2` (Envenenar, 4) y `Envenena=5` (Veneno crítico, 64) no envenenaban: el código sólo
  aceptaba 1. Ahora el valor es la fuerza del veneno (1 a 5) y multiplica el daño de cada tic.
- Los hechizos de daño con un estado (Tormenta ácida 57 con `Envenena`, Rayo solar 77 con `Ceguera`)
  sólo dañaban: ahora también envenenan o ciegan, sobre jugadores y (el veneno) sobre criaturas.
- El veneno en criaturas no hacía nada. Ahora cada ~3 s saca `1..5 × fuerza` más 0,5 % de la vida
  máxima por punto de fuerza, dura ~30 s y no mata (deja 1 de vida: no hay a quién darle la
  experiencia). Constantes `VENENO_NPC_CADA` y `VENENO_NPC_TICS` en `ai_npc.rs`.
- Remover parálisis sobre una mascota o un guardia de la propia facción sacaba la parálisis pero no
  la inmovilización.
- Las criaturas que tiran Paralizar, Inmovilizar o Tornado a otra criatura (guardias contra bichos,
  mascotas) perdían el turno: `NpcLanzaSpellSobreNpc` sólo aplicaba daño. Ahora paralizan o
  inmovilizan, respetando `AfectaParalisis`.
- "Terror" del Rey Dragón (66) no hacía nada: los hechizos de criaturas no miraban `SubeFU`,
  `SubeAG` ni `SubeSta`. Ahora baja fuerza y agilidad (vuelven solas, como los de jugadores) y energía.
- Ely (NPC 88) cura y el mensaje decía "te ha quitado N puntos de vida"; ahora dice "te ha curado".

Quedan sin efecto, para decidir: Resucitar familiar o mascota (79, `ResucitaFamiliar`), Prevención
del mal (90, sin efecto y 9999 de maná) y Arma mágica (91, `Creatipo`), cuyos pergaminos no vende
nadie; Señal a tu mascota (61) y Detectar invisibilidad (62) en las criaturas.

## C-184 — Cliente al paso del servidor: costa, montura y control de velocidad (D-283..D-286)

- Costa (D-284): `posicion_legal` deja mandar el paso de tierra al agua o del agua a la tierra
  cuando se navega o hay un barco en el inventario (`ObjType=31`, `OT_BARCOS`: Barca, Galera,
  Galeón; en `obj.dat` el 10 es Foro). Decide el servidor: sube o baja del barco solo
  (`NavigateToggle` + cuerpo) o contesta `PosUpdate`. Sin barco y a pie, el agua sigue cerrada.
- Montura (D-286): el cliente ya no frena pasos montado (antes no dejaba entrar a triggers 1, 2,
  4 ni ≥ 20 como `LegalPos` de V0.9); el servidor no los rechaza y baja de la montura bajo techo
  o en un dungeon con `EquitateToggle` y el cuerpo de a pie, y el 1,2× se corta en ese cuadro
  (la velocidad sale de `montando` y del cuerpo, C-181). Mensaje al montar actualizado.
- Velocidad (D-285: 200 ms por paso, 153 montado o muerto, ráfaga de 6): el cliente camina a
  ~222 ms a pie y ~185 montado, siempre por debajo. `PosUpdate` planta personaje y cámara donde
  dice el servidor (como antes) y, si ya está ahí, no corta la animación; queda anotado en
  `coverao.log`.
- En pantalla (c170): con barco, del muelle de Puerto de Illiandor (179) al agua navega y de vuelta
  a tierra desembarca; montado en Illiandor, al entrar bajo techo se baja y deja de ir rápido;
  Bruno (no GM) caminó 14 baldosas ida y vuelta sin ninguna corrección. La montura 1342 se ve en
  el piso (Grh 30094 dibuja bien: el objeto queda en la fila de arriba del personaje).
Test: `posicion_legal_costa_y_triggers` (reemplaza `montado_no_entra_bajo_techo`).

## D-290 — Montura y barca: detalles de uso

- (Cambiado en D-660: ahora se baja recién adentro.) La montura se baja una baldosa antes de la puerta: también cuando la baldosa siguiente, hacia donde mira el jugador, es techada (Trigger ≥ 20), no recién en el umbral.
- Caminar contra la costa con un barco que no se sabe usar daba "No tenés suficientes conocimientos para usar tu barco." en cada paso. Ahora sale como mucho cada 5 s y dice cuántos puntos de Navegación hacen falta (MinSkill × ModNavegacion: la Barca pide 40, o sea 92 para las clases que no son Mercenario ni Pescador) y cuántos tiene. La regla es la del VB6 (`DoNavega`).

## D-291 — Vendedores de hechizos ordenados (datos, pedido del jugador)

Una pasada anterior había puesto los ocho magos (46, 47, 51, 61, 104, 154, 156, 157) en casi todas
las ciudades, muchos dentro del templo y con nombres como "MagoArghalPaladines" en Nix. Ahora se
reusan los mismos ocho números con nombre, `Desc` y lista nuevos (precios de `obj.dat`, ordenados
de menor a mayor):

| NPC | Nombre | Pergaminos |
|---|---|---|
| 51 | Hechizos Generales | 24: ataque para cualquier clase (Proyectil mágico … Lamento de la Banshee, Juicio final, Incinerar, Envenenar, Veneno crítico, Lluvia de mosquitos, Maldición, Ceguera, Estupidez, Torpeza, Debilidad, Desatar la ira) |
| 46 | Hechizos de Soporte | 22: curar heridas leves/graves, curar veneno, remover parálisis, resucitar, paralizar, inmovilizar, invisibilidad, detectar invisibilidad, celeridad, fuerza, Grito de Igôr, Furia de Uhkrul, materializar comida/bebida, llamados, elementales, implorar ayuda, portal planar |
| 47 | Hechizos de Mago | 1282 |
| 156 | Hechizos de Paladín | 1102-1105 |
| 154 | Hechizos de Clérigo | 566, 757, 1113-1118, 1171 |
| 104 | Hechizos de Druida | 20 (metamorfosis, desencantar, 1108-1112, tornado) |
| 157 | Hechizos de Bardo | 1119-1124 |
| 61 | Hechizos de Nigromante | 1172, 1173 |

Todo pergamino que se vendía se sigue vendiendo; sale de la venta el 677, duplicado del 1110
(los dos enseñan el hechizo 76 "Semillas de fuego" al mismo precio). Siguen sin venderse 1106,
1107 y 1168 (D-145). No hay pergaminos exclusivos de Asesino.

Ubicación: en cada ciudad una casa chica con los dos generales (51 y 46); los de clase sólo en
las cuatro ciudades grandes, juntos en una casa grande.
- Nix 34: 51 (38,60), 46 (40,60). Salen del templo 47, 51, 61, 104, 154, 156, 157 y el 46 de la puerta norte (30,13).
- Ullathorpe 1: 51 (24,48), 46 (26,48). Salen 46, 47, 51, 61, 157 (casa del alquimista) y 104, 154, 156 (templo).
- Banderbill 59: escuela de los originales (157 82,80; 154 89,80; 61 82,84; 156 89,84; 104 84,87; 47 87,87); 51 (89,61) original y 46 movido de (52,69) a (91,59) en la misma casa. Queda el 46 original del Distrito Real (mapa 60, 71,43).
- Suramei 184: sin cambios (escuela original; 51 22,39 y 46 25,39).
- Rinkel 20: sin cambios (escuela original con los ocho; no hay casa libre para separar los generales).
- Orac 180: escuela en la casa vacía del norte: 47 (26,21), 154 (28,21), 61 (34,21), 156 (36,21), 104 (26,23), 157 (37,23); generales 51 (71,35), 46 (73,35). Salen los ocho del almacén y del templo.
- Illiandor 194: 51 (64,17), 46 (66,17). Salen seis de la casa (55-63,27-32) y 156, 104 de la del alquimista.
- Lindos 62: 51 (41,74), 46 (41,76) en la casa vacía. Salen 46, 47, 51, 61, 157 (62) y 104, 154, 156 (templo de la Abadía, 63).
- Arghâl 151: 51 (15,16), 46 (17,16). Salen seis del templo y los dos de la puerta del palacio (45,73 y 50,73).
- Nueva Esperanza 112: 51 (52,75), 46 (52,73) en la casa del alquimista. Salen 47, 61, 104, 157 de esa casa y 154, 156 del templo.
- Tiama 218: 51 (44,54), 46 (46,54). Salen los ocho del templo.
Los 46 de las avanzadas y valles (769, 770, 778, 815) quedan como vendedores de soporte.
Baldosas libres bajo el mismo techo, a 3 o más de la puerta, sin NPC al lado. Tests sin cambios.

## D-301 — Pergaminos de mago y versiones para bajos (datos, PLAN-COMBATE 1.1)

**Pergaminos.** `CPn` de `obj.dat` son las clases que **no** pueden usar el objeto
(VB6 `ClasePuedeUsarItem`, InvUsuario.bas:58; con `clases_prohibidas_v09` el servidor también lo
mira al aprender el hechizo, D-143). Las clases con maná son Clérigo, Mago, Asesino, Bardo, Druida,
Paladín y Nigromante. Referencias: `ClasesProhibidas` de V0.9 (obj.dat) y la wiki de Expansiones
(`wiki_magia.jpg`: tablas "Hechizos de Mago", "de Nigromante", "Ofensivos" y "Defensivos").

| Pergamino | V0.9 | Expansiones | Ahora |
|---|---|---|---|
| 1151 Lamento de la Banshee, 759 Incinerar, 758/871 Materializar | sólo Mago ("(Magos)") | Hechizos de Mago | `CP1..17` = todas menos Mago; nombre "(Magos)"; vende el 47 |
| 570 Lluvia de Mosquitos, 539 Implorar Ayuda, 665 Portal Planar, 532 Apocalipsis, 647 Juicio Final | Mago y Nigromante | Mago (y Nigromante, salvo 539 y 647) | `CP1..16` = todas menos Mago y Nigromante (el 647 tenía `CP1=Paladin`, `CP2=9`); nombre "(Magos y Nigromantes)"; venden el 47 y el 61 |
| 568 Implosión | prohíbe Asesino, Paladín y las clases sin maná | Mago y Nigromante | `CP1..13` como V0.9 (la aprenden Clérigo, Mago, Bardo, Druida, Nigromante); venden el 47 y el 61 |

Las listas de clases usan los nombres de `LISTA_CLASES` (GLADIADOR, MERCENARIO), así valen con y sin
`clases_prohibidas_v09`. Vendedores (de menor a mayor precio):
- 51 Hechizos Generales (18): 199, 197, 202, 204, 1169, 205, 397, 471, 361, 542, 567, 541, 1170, 531, 760, 1152, 1178, 761.
- 46 Hechizos de Soporte (18): 200, 201, 207, 396, 470, 203, 395, 319, 318, 394, 206, 363, 530, 364, 537, 538, 536, 1153.
- 47 Hechizos de Mago (11): 570, 758, 871, 539, 1282, 532, 759, 568, 647, 1151, 665.
- 61 Hechizos de Nigromante (8): 1173, 1172, 570, 539, 532, 568, 647, 665.
Los de clase (154, 156, 104, 157) no cambian. Todo lo que se vendía se sigue vendiendo.
Restricciones de V0.9 que **no** se pasaron (Expansiones los lista como generales): Resucitar sólo
Clérigo/Nigromante; Envenenar, Ceguera, Detectar Invisibilidad, Llamados y Elementales sin Asesino
ni Paladín; Desatar la Ira y Maldición (no están en la wiki) sin Asesino ni Paladín.

**Versiones para bajos.** El cliente ya trae, sin usar, los cuerpos cortos de seis ropas de
Expansiones (cuerpos 426-431 y 479, mismos gráficos en `forkx`; los íconos son los de su
`locale_obj_es.ind`). Se crean con el mismo número que en Expansiones, copiando todo del alto
(stats, nivel, `CPn`, materiales) más `RazaEnana=1`:

| Nuevo | Alto | Cuerpo | Ícono | Dónde |
|---|---|---|---|---|
| 518 Túnica Dorada (Bajos) | 519 | 428 | 31927 | `ObjSastre.dat` |
| 356 Armadura de Pieles (Bajos) | 872 | 431 | 13910 | `ArmadurasHerrero.dat` |
| 1017 Armadura de Nigromante (Bajos) | 903 | 427 | 31900 | `ArmadurasHerrero.dat` |
| 1101 Armadura de Placas Dorada (RM +10) (Bajos) | 1093 | 426 | 31873 | `ArmadurasHerrero.dat` |
| 369 Armadura de Asesino (Bajos) | 237 | 430 | 31954 | sin vender: los 11 herreros de armaduras tienen los 25 lugares llenos |
| 1022 Cota de Mallas (Bajos) | 359 | 479 | 5755 | sin vender (ídem) |

Siguen sin versión para bajos (no hay cuerpo corto que corresponda): Túnica de Mago (196), de
Aprendiz, Ceremonial, de Monje, Infernal, de las Penumbras, de Nigromante (1089), de Clérigo (1231),
de Absorción Mágica RM +5, Coraza Clerical, Ropaje Reforzado, Cotas de Bandas Ocre, Armadura de
Placas Azul/Roja, Escarlata, Completa Murex, Cuero Endurecido (y RM +10), Cota de Mallas +1,
Indumentaria de Minero, Vestimenta de Ostentación, Pantalones Arábicos, trajes de noble/Duque/
Conde/Marqués/Estival/Arlequín/Tabernero/Burguesa, Vestimentas de Noble, vestidos de mujer y las
Vestimentas Tribales. Test: `oficios_v09` cuenta 22 recetas de sastrería (antes 21).

## D-310 — Auditoría de fórmulas de combate contra el VB6 (PLAN-COMBATE 1.2)

Se revisaron línea por línea contra `Servidor/Codigo` las fórmulas de pelea: poder de ataque y
evasión (armas, proyectiles, sin arma, escudo; SistemaCombate.bas:42-130), chance de golpe
usuario→NPC, NPC→usuario y entre usuarios con el rechazo del escudo (:126-206, :814-876),
`CalcularDaño` (:209-299, con `ModifClase As Single`), daño contra NPC y experiencia
(`UserDañoNpc`, `CalcularDarExp`, :302-336, :1352-1378), defensa por parte del cuerpo
(`NpcDaño` :365-422, `UserDañoUser` :915-996 con el `Refuerzo` restado dos veces), mata dragones,
puesto de entrenamiento, apuñalar (Trabajo.bas:1169-1218), parálisis por artes marciales, veneno
(arma <60, NPC <30, `EfectoVeneno` 1-5), daño y curación mágicos contra NPC y usuarios (nivel,
báculo, laúd/flauta, defensa mágica de casco y anillo, `DañoMagico` del arma de la víctima,
modHechizos.bas:1116-1562), hechizos de NPC (:36-148), duraciones de parálisis, ceguera y
estupidez, `PuedeLanzar` y cobro de maná/energía (incluida la flauta del druida), subida de nivel
(`CheckUserLevel`), experiencia por matar a un usuario (`ActStats`) y el gasto de flechas
(Protocol.bas:2393-2497). Todo coincide con el VB6 salvo un efecto lateral de D-261:

- **Arreglado**: con `[compat] hechizo_defensa` activa, `UserDañoUser` hacía `max(daño − def, 1)`
  aunque la víctima no tuviera ninguna defensa de hechizo, así que el golpe que en el VB6 queda en
  0 (absorción igual al golpe, o `ModClase` 0 del Mercenario) pasaba a sacar 1. Ahora el piso de 1
  sólo se aplica con una defensa activa (`def_hechizo ≠ 0`). Ej.: golpe 39 contra 39 absorbidos:
  antes 1, ahora 0 como el VB6; con defensa +10 y golpe 37: 27 (sin cambios).

Tests con números calculados a mano siguiendo el VB6, cada uno con su `archivo:línea`:
`crates/ao-server/tests/formulas_combate.rs` (22 tests).

Quedan anotadas para 2.1/2.2 (no son errores de la migración, el VB6 hace lo mismo):

- `UsuarioImpacto` (:861) divide `0/0` cuando la víctima tiene escudo y Defensa con escudos y
  Tácticas en 0: en el VB6 es error 6 y el golpe fallado se corta; el port devuelve el mismo
  error (lo tienen los personajes nuevos con escudo).
- Mercenario y Sastre no tienen entradas en `Balance.dat` (ni en `datos-editados`): todos sus
  modificadores valen 0 ⇒ evasión y poder de ataque 0 y **daño físico 0**. Nigromante no tiene
  `MODDAÑOWRESTLING` (0 sin arma).
- Con `instrumentos_v09` (D-142, activa en producción) cualquier clase con el "Laúd" 469 en el
  inventario hace ×1,04 de daño mágico (en el VB6, el laúd mágico 696 equipado como anillo).
- `CalcularDaño` usa `Single`: Paladín 0,925 y Guerrero 1,1 redondean distinto que con Double
  (18,5 → 19, 16,5 → 17); se respeta.

## D-320 — Matriz de enfrentamientos 1 vs 1 (PLAN-COMBATE 1.3)

Simulador de duelos sobre el servidor real: `crates/ao-server/tests/matriz_combate.rs`. Crea los
personajes por paquetes (`LoginNewChar`), los sube de nivel con `check_user_level`, los equipa
con lo mejor que vende algún NPC y acepta el `EquipItem` real, aprende los pergaminos de daño con
`UseItem` y pelea con `Walk`/`ChangeHeading`/`Attack`, `CastSpell` + `WorkLeftClick` y flechas,
con reloj simulado y los intervalos de `Server.ini`. 12 clases de combate × niveles 1, 15, 30,
40 y 50 × con y sin pociones, más razas (niv 40) y trabajadores (niv 30): 822 celdas × 20 duelos
con semillas repetibles, 545 s en release. El humo (`humo_duelos_por_paquetes`) corre en
`cargo test`; la matriz con
`cargo test --release -p ao-server --test matriz_combate -- --ignored --nocapture matriz_completa`.
Informe en `docs-migracion/MATRIZ-COMBATE.md` (datos crudos en `MATRIZ-COMBATE-datos.md`).

No apareció ningún error de la migración en la pelea: sin daño negativo, sin hechizos que
fallen en silencio, sin 0 % de acierto, una flecha por disparo y la vida perdida coincide con el
daño informado. Sólo test y documentación; no se tocó código del juego.

Para 2.1/2.2 (dato original o VB6, detalle y `archivo:línea` en el informe):
- Mercenario y Sastre sin `Balance.dat` (D-310): 0–4 % de victorias, 49 HP a nivel 30.
- *Proyectil mágico* 30-10 con 0 de maná: one-shots en nivel 1 y spam gratis; Apocalipsis 85-80.
- *Túnica de Nigromante* (def. 30–35) sin nivel ni clase, en venta: la usan todos desde nivel 1.
- Mago la clase de maná más débil desde nivel 15 (27–38 %; 0/20 contra Guerrero, Paladín y
  Cazador desde niv 30, evasión 0,2); Ladrón 12 %; Paladín, Cazador y Guerrero 70–91 %.
- Pociones: la roja cada 450 ms (o 125 ms en el servidor) supera el DPS de Ladrón, Mago y
  Mercenario ⇒ empates de 300 s en sus espejos; el Mago se queda sin energía (StaRequerido 70).
- VB6 copiado fiel: desarmar a cualquiera hasta el 40 % de los golpes (Trabajo.bas:1492-1541),
  golpes de 0 (SistemaCombate.bas:963-964), el maná máximo que queda en el slot del personaje
  anterior (TCP.bas:386-401, 1308-1356), el hechizo número 36 que echa al jugador
  (modHechizos.bas:208-212), `MODEVASION` Carpintero = 10.

## D-330 — Mecánicas de combate contra el VB6 (PLAN-COMBATE 1.4, `[compat] combate_sincronizado`)

Auditoría de golpe, flechas, hechizos, estados, muerte y movimiento durante la pelea contra
`SistemaCombate.bas`, `modHechizos.bas`, `Protocol.bas` (`HandleAttack`, `HandleWalk`,
`HandleWorkLeftClick`, `HandleChangeHeading`) y el cliente VB6 (`MoveTo`, `ParalizeOK`,
`clsEngineDX8`). Tests nuevos en `tests/combate_mecanicas.rs` (por `World::data`, paquetes reales)
y uno por TCP en `tests/fake_client.rs`.

Arreglos:
- Paso rechazado por parálisis sin respuesta (VB6): si el `Walk` salió antes de que llegara el
  `ParalizeOK`, el cliente ya había movido al personaje y quedaba una baldosa corrido de lo que
  veía el resto (los golpes y los clics salían de otra baldosa). Con la opción se contesta
  `PosUpdate`. Test `paralizar_avisa_una_vez_y_se_va_con_el_tiempo`.
- Caminar descansando: el VB6 movía al personaje en el servidor y los dos clientes (VB6 y nuevo) no
  lo mueven descansando: quedaban a una baldosa. Con la opción, como meditando, el paso sólo deja de
  descansar (`RestOK`). Tests `caminar_descansando_solo_deja_de_descansar`,
  `sin_combate_sincronizado_se_camina_descansando_y_paralizado_no_hay_posupdate`.
- `Inmovilizado = 1` que quedaba después de la poción violeta o de morir (el VB6 sólo baja
  `Paralizado`): paralizado de nuevo con Paralizar podía girar como inmovilizado. Con la opción
  se baja también. Test `morir_inmovilizado_saca_la_inmovilizacion`.
- `sanar_estados` (D-145, Sanar de V0.9) mandaba `ParalizeOK` con esa inmovilización vieja
  aunque no estuviera paralizado; el cliente alterna su estado con cada `ParalizeOK` y quedaba
  "paralizado" sin poder caminar. Ahora sólo si `Paralizado = 1` (error del port, sin opción).
  Test `sanar_no_manda_paralize_si_no_estaba_paralizado`.
- Guardias defensores (D-240) inmovilizados giraban y pegaban al que tuvieran al lado; los NPC del
  VB6 inmovilizados sólo pegan hacia donde miran (`AI_NPC.bas:71`). Inmovilizar a un guardia vuelve
  a servir para pegarle de costado. Test `guardia_inmovilizado_solo_pega_hacia_donde_mira`.
- Cliente nuevo: ver C-185 (golpes y hechizos que el servidor descartaba en silencio).

Iguales al VB6, con test: el golpe va sólo a la baldosa hacia donde mira, nunca en diagonal ni a
dos (`el_golpe_solo_va_hacia_donde_mira`, `no_se_pega_en_diagonal_ni_a_dos_baldosas`); muertos no
pegan ni reciben; en mapa `Pk=1` "zona segura"; la muerte (mensaje, `ContarMuerte`, experiencia)
una sola vez (`la_muerte_se_cuenta_una_sola_vez`); golpear saca de ocultarse y al golpeado de
meditar; hechizo con clic fuera de `RANGO_VISION` no gasta maná, a un muerto tampoco; parálisis:
un solo `ParalizeOK` al empezar (re-paralizar no manda otro) y uno al terminar
`IntervaloParalizado`; remover parálisis (se puede lanzar paralizado); caminar contra una baldosa
ocupada contesta `PosUpdate`; flechas: sin munición "No tenés municiones." (y desequipa el arco), el
arco no golpea cuerpo a cuerpo, una flecha por tiro aunque falle o vaya a una baldosa vacía, al
lado se puede tirar, el intervalo de flechas, al terminarse queda sin munición equipada (a un
espíritu no gasta); veneno mata una vez; invisible se le pega si se sabe dónde está y al morir deja
de serlo; el que se fue del mapa no recibe golpes ni hechizos.

Velocidad (D-285) contra el cliente VB6: `engineBaseSpeed = 0.018` y 8 px por cuadro ⇒ 32 px en
222 ms a pie; montado `+0.004` ⇒ 182 ms. El paso termina al llegar a 32 px y el siguiente sale en
el cuadro siguiente, así que nunca baja de eso. 200/153 ms con ráfaga de 6 lo cubren con jitter de
red de 60 ms: `el_control_de_velocidad_no_frena_al_cliente_vb6` (120 pasos a pie y montado).

Igual al VB6 pero raro para los jugadores (sólo informe, sin cambios):
- `PuedeAtacar` no mira el seguro (ZaMa 2009: "los usuarios pueden atacarse entre sí"): `/SEG` no
  impide pegarle a un ciudadano; con `alineacion` lo frena el "mismo bando".
- No hay protección de newbies en PvP (sólo no tiran el inventario al morir).
- Party y clan no impiden atacarse.
- Atacar o lanzar estando invisible no lo hace visible (sólo ocultarse se pierde al golpear);
  lanzar hechizos no saca de ocultarse.
- Paralizado o inmovilizado se puede pegar y lanzar; paralizado sólo puede girar hacia baldosas
  bloqueadas.
- Cualquier anillo con defensa mágica 0 (los "guantes") paraliza al 25 % de los golpes
  (`DoHandInmo`), a cualquier clase.
- La flecha a un usuario sólo mira la distancia vertical de la pantalla (`RANGO_VISION_Y`) y
  `MAXDISTANCIAARCO = 18`; contra NPC hace falta estar lejos en los dos ejes (R-040).
- Los hechizos de NPC no sacan de meditar; los golpes de NPC sí, según el daño.
- `Sanar` (curación por tiempo) puede sumar vida en el mismo tick en que el veneno mató.

## C-185 — Cliente nuevo: intervalos de golpe, hechizo y flecha del servidor (D-330)

El cliente tenía los intervalos del cliente viejo (golpe y flecha 600 ms, hechizo 800 ms, 200 ms de
golpe a hechizo y 300 de hechizo a golpe) y el servidor pide `IntervaloUserPuedeAtacar=1500`,
`IntervaloLanzaHechizo=1400`, `IntervaloFlechasCazadores=1400` y 400 ms de combo (D-280): el
segundo golpe o el hechizo que salía antes de tiempo el servidor lo descartaba sin aviso ("tiré el
hechizo y no salió") y el cursor del hechizo ya se había ido. Ahora `hud.rs` usa esos valores más
60 ms de margen para la red, y la flecha también espera al golpe y al hechizo (y al revés), como
pide el servidor. Test por TCP: `cadencia_del_cliente_nuevo_no_pierde_golpes_ni_hechizos`
(`tests/fake_client.rs`). El cliente VB6 sigue con sus 600/800 ms (no se toca `Cliente/`).

## D-340 — Errores del VB6 que cortan la pelea (PLAN-COMBATE 2.1, `[compat] errores_combate`)

Tres errores que la auditoría (D-310) y la matriz (D-320) encontraron en el VB6 y el port copiaba.
Con la opción (activa en producción):
- **Escudo sin skills** (`UsuarioImpacto`, SistemaCombate.bas:861): golpe fallado contra alguien
  con escudo y Defensa con escudos + Tácticas en 0 ⇒ `100 * 0 / 0`, error 6, y el golpe se corta
  (sin `*Falla*`, sin sonido, sin subir skills). Lo tenía todo personaje nuevo con escudo. V0.9
  tiene el mismo error (SistemaCombate.bas:1138); `NpcImpacto` del VB6 sí lo evita
  (`If SkillDefensa + SkillTacticas > 0`, :193). Se hace lo mismo: sin skills no se tira el
  rechazo. Test `escudo_sin_skills_no_corta_el_golpe` (300 golpes: con la opción ningún error,
  sin ella alguno).
- **Stats del slot anterior** (TCP.bas:386-401, 1308-1356): `ResetBasicUserInfo` no limpia vida,
  maná, energía, golpe, skills ni criminales matados, y `ConnectNewUser` sólo pone el maná de
  Mago, Clérigo, Druida, Bardo, Asesino, Nigromante (50 o Int×3), Guerrero y Cazador (0): un
  Paladín, Gladiador, Ladrón, Mercenario o trabajador nuevo nacía con el maná máximo del último
  que usó ese slot. Ahora `reset_user_slot` deja `UserStats` en cero. Test
  `personaje_nuevo_no_hereda_stats_del_slot` (Mago se va, Paladín nuevo en el mismo slot: maná 0;
  sin la opción hereda el del Mago).
- **Hechizo 36** (`AgregarHechizo`, modHechizos.bas:208-212): con los 35 lugares llenos el For sale
  con `j = 36` y `UserHechizos(36)` es error 9, que echaba al jugador. Ahora avisa "No tenés
  espacio para más hechizos." y no gasta el pergamino. Test `hechizo_36_avisa_y_no_echa`.

## D-341 — Usar objetos rápido no echa al cliente nuevo (`[compat] usar_sin_expulsar`, C-186)

`IntervaloPermiteUsar` (modNuevoTimer.bas:162-183) echa al 20.º uso adelantado seguido
("posible modificación de intervalos"). Con el auto-usar de pociones del cliente nuevo (macros
con la tecla mantenida) y lag que junta paquetes, un jugador legítimo podía llegar a 20. Con la
opción, si la conexión es del cliente nuevo (`cliente_nuevo`) el uso adelantado sólo se ignora;
el cliente VB6 sigue con la expulsión (lo usan los que modifican intervalos). Test
`usos_adelantados_no_echan_al_cliente_nuevo` (25 usos en el mismo instante: el nuevo no se va y
gasta una sola poción; el VB6 sí se va).

**C-186 (cliente nuevo)**: el auto-usar ya mandaba uno cada 150 ms (`AUTO_USAR_INTERVALO`, más que
los 125 ms de `IntervaloUserPuedeUsar`) y esperaba 600 ms sin respuesta, pero no miraba los usos a
mano (doble clic 125 ms, tecla U y atajos 450 ms) ni los corría: mezclados podían salir dos usos a
menos de 125 ms. Ahora el auto-usar respeta `iv.usar` y lo corre 150 ms (`clasica.rs`).

## D-342 — Laúd y flauta: el bonus sólo equipados (`instrumentos_v09`, corrige D-142)

Con D-142 bastaba tener el "Laúd" 469 (o la "Flauta" 540) en el inventario para el ×1,04 de daño
mágico, y cualquier clase lo hacía. En el VB6 el laúd mágico (696) y la flauta mágica (208) son
anillos y el bonus pide tenerlos **equipados** en el lugar del anillo
(modHechizos.bas:1160, :1515; `AnilloEqpObjIndex = LAUDMAGICO Or FLAUTAMAGICA`); en el `obj.dat`
de CoverAO esos números son puertas. V0.9 no tiene bonus de instrumentos (el instrumento sólo
suena). Ahora, con `instrumentos_v09`, el 469 y el 540 se equipan en el lugar del anillo
(`EquipItem`; sacan el anillo puesto y al revés) y `tiene_laud_magico`/`tiene_flauta_magica` miran
el anillo equipado: el ×1,04 y la flauta del druida (invocar a 70 % del maná, mimetismo a 50 %)
cuestan el anillo de defensa mágica, como en el VB6. El instrumento equipado no cuenta como
"guantes" (golpe que paraliza, robo). La resurrección de bardos y druidas sigue sin pedir
instrumento. Tests `el_laud_da_el_bonus_solo_equipado`, `sin_instrumentos_v09_el_laud_no_se_equipa`
(`tests/errores_combate.rs`) y `el_laud_de_v09_equipado_da_el_bonus` (`tests/auditoria3.rs`).

## D-343 — Datos de combate con errores (PLAN-COMBATE 2.1, `datos-editados/`)

- **`Balance.dat`**: Mercenario y Sastre no tenían ninguna entrada (todos sus modificadores en 0:
  daño físico, ataque, evasión, escudo y vida por nivel 0; 0–4 % de victorias en la matriz) y
  Nigromante no tenía `MODDAÑOWRESTLING`. Se completan con los valores de V0.9 donde la escala
  de V0.9 es la misma que la nuestra (ataque con armas y proyectiles, daño con armas, proyectiles
  y sin armas, escudo): Mercenario 0,8 / 0,75 / 0,85 / 0,9 / 0,5 / 0,8; Sastre 0,6 / 0,7 / 0,8 /
  0,7 / 0,4 / 0,7; Nigromante sin armas 0,4. Evasión y vida tienen otra escala en V0.9 (Guerrero
  1 y 10 allá, 0,6 y 10 acá), así que se usa la clase análoga: Mercenario evasión 0,6 (V0.9 le da
  lo mismo que al Gladiador) y vida 9,5 (como el Paladín, igual en las dos); Sastre como los otros
  trabajadores, evasión 1 y vida 6,5. `MODEVASION` Carpintero `10` → `1` (los demás trabajadores
  tienen 1; en V0.9 todos 0,8). Test `balance_completo_para_todas_las_clases`,
  `el_mercenario_hace_dano`.
- **`Hechizos.dat`**: mínimos mayores que los máximos: Proyectil Mágico `MinHP=30 MaxHP=10` → 10/30,
  Apocalipsis 85/80 → 80/85 (no hay otros pares al revés). No se tocó el maná: Proyectil Mágico
  sigue con `ManaRequerido=0` (en V0.9 cuesta 12 y hace 10–15), queda para 2.2. Test
  `hechizos_sin_minimos_mayores_que_maximos`.
- **`obj.dat`**: Túnica de Nigromante (1089) con los requisitos de V0.9 (`MinELV=22`,
  `ClasesProhibidas=3,4,5,8,9,10,11,12,13,14,15,17` ⇒ sólo Clérigo, Mago, Bardo, Druida, Sastre y
  Nigromante; como `CP1..CP12` con nombres). Se deja la defensa 30–35 (V0.9: 26–30) y no se pasan
  las `RazasProhibidas=2,5` de V0.9 (Elfo y Enano: no hay versión para bajos). Sin ella la
  matriz pasaba a vestir a todos con la de Clérigo, y así con cada túnica: las 15 túnicas de clase
  de magia que se venden tenían el mismo error y llevan ahora el `MinELV` de V0.9 y las mismas
  clases: Druida 357 y 1210 (20), Clérigo 1231 (22), Infernal 45 (18), de Mago 196 (6), de
  Aprendiz 238 (4), Ceremonial 239 (10), de Monje 381 (8), Celestial 491 y 1363 (18), Arcana
  (Bajos) 524 (22), Reforzada (Bajos/Bajas) 525 y 526 (15), de las Penumbras 528 (15), del
  Aventurero (Bajos) 1226 (15). Los trajes y vestidos (Traje Estival 467 def. 20–30, Trajes de
  Novio, Vestidos de Novia...) siguen sin requisitos, como en V0.9: los de golpe los visten en
  nivel 1 (para 2.2). Traje de Novio
  (477) y su versión para bajos (236) tenían `MINDEF=25 MAXDEF=15` → 15/25. Test
  `tunica_de_nigromante_con_requisitos_de_v09`.
- **`NPCs.dat`**: los 9 vendedores de armaduras (38, 123, 56, 124, 19, 70, 26, 23, 149) tenían los
  25 lugares llenos y no vendían 369 Armadura de Asesino (Bajos) ni 1022 Cota de Mallas (Bajos)
  (D-301). Se sacan los escudos casi repetidos: Escudo de Hierro +1 (996, def. 8) y +2 (1000,
  def. 9), que quedan entre el Escudo de Hierro (7) y el Imperial (12) que venden todos; el
  vendedor general de armaduras (38) se queda con el +2 y saca el Escudo de Tortuga (404, def. 2,
  lo sigue vendiendo otro NPC). El +1 deja de venderse. Las dos para bajos van al lado de su
  versión alta. Test `herreros_venden_las_armaduras_para_bajos`.

## D-350 — Familiar por clase, como en Expansiones (`[compat] familiares`, PLAN-COMBATE 2.3)

Ni el VB6 ni V0.9 tienen familiares (V0.9 sólo declara `uFamiliar = 6` y `ResucitaFamiliar`, que
muestra la animación). Fuentes: `Documentos/Notas de version.txt` de CoverAO Expansiones
("[ FAMILIARES ]"), su wiki (`Recursos/Wiki/wiki_domarmascotas.jpg`), sus textos
(`Init/locale_smg_es.ind`, `locale_spl_es.ind`, `fonttypes.ind`), el panel
`Recursos/frmFamiliar.jpg` y nuestros datos: el hechizo 59 "Llamado al familiar" (`Tipo=6`,
"Llama o retira tu familiar", 0 de maná) y las plantillas `'FAMILIAR` de `NPCs.dat` (126-133, 145).
`ao-game/src/familiares.rs` (nuevo):

- **Quién y cuál**: la wiki dice que magos, cazadores y druidas tienen mascota "desde el
  nacimiento" (las demás clases, en Expansiones, domando con 65 de skill: no se porta). Mago:
  Elemental de fuego (128, el que nombra el changelog), de tierra (129), de agua (127), Ely (132)
  y Fuego fatuo (126); Druida: Oso pardo (131), Lobo (133), Ent (145), Tigre (130); Cazador:
  Lobo, Tigre, Oso pardo, Ent. Empieza con el primero; `/FAMILIAR TIPO n` cambia de criatura sólo
  en nivel 1 sin experiencia (Expansiones lo elige al crear el personaje, nuestro cliente viejo no
  tiene esa pantalla). `/FAMILIAR NOMBRE x` le pone nombre una sola vez (letras y espacios, hasta
  20, distinto del personaje, como pide `locale_gui_es.ind`).
- **Llamarlo**: al entrar, si no tiene "Llamado al familiar" se le pone en el primer lugar libre
  ("¡No tienes espacio para el hechizo de invocación!" si no hay). Lanzarlo (o `FAMILIAR INVOCAR`
  del panel) empieza un casteo de 3 s con el FX y el sonido del hechizo; moverse, recibir daño o
  morir lo corta. Si ya está, el hechizo lo retira (no en los 5 s siguientes a que le peguen: "No
  puedes desinvocar a tu familiar en este momento."). No se lo llama en zona segura (como
  `HechizoInvocacion`), navegando ni incapacitado. `Señal a tu mascota` (61, también `Tipo=6`)
  hace lo mismo. No usa `MascotasIndex`: no cuenta para `MAXMASCOTAS`, no se guarda en
  `[MASCOTAS]` ni lo mueve `WarpMascotas`; su NPC tiene `MaestroUser` y la IA de mascotas del VB6
  lo hace seguir al dueño, pelear (`AiNpcAtacaNpc`) y defender (`SeguirAgresor`).
- **Pelea**: cada segundo, si está libre, sale contra el NPC que ataca al dueño y si no contra
  el último que el dueño atacó (hasta 10 baldosas); click derecho (doble clic) sobre una criatura
  hostil lo manda contra ella; si atacan al dueño en PvP lo defiende como las mascotas
  (`AllMascotasAtacanUser`, con las reglas de bando y seguro del VB6). El elemental de fuego tira
  "Tormenta de fuego" cada 6 s pegado a su objetivo: golpe del familiar a cada criatura de las 9
  baldosas alrededor del objetivo, con el FX del hechizo Tormenta de fuego.
- **Niveles**: gana de experiencia el daño que hace (golpes y tormenta); para pasar del nivel n
  hacen falta 20·n²; tope 50. Vida: de la de la plantilla a 550 en el 50 (changelog: "hasta 550
  de HP al nivel 50"), golpe +1/+1,5 por nivel, ataque +3, evasión +2, defensa +1 cada 5. Al
  subir se cura entero.
- **Muerte y Veterinaria**: si lo matan queda incapacitado ("Llévalo lo antes posible a la
  Veterinaria") y no se lo puede llamar. Doble clic en la Veterinaria (NPC 121) lo revive o lo
  cura entero aunque no esté presente ("¡Tu familiar ha sido resucitado!/curado!"); después cura
  a las mascotas comunes como antes (D-102). El hechizo 79 "Resucitar familiar o mascota"
  (`ResucitaFamiliar=1`) revive al familiar del usuario apuntado (o el propio) con media vida, y
  su pergamino 1168 vuelve a venderse en "Hechizos de Druida" (NPC104, D-145 lo había sacado).
- **Al moverse**: si el dueño entra a zona segura o se sube al barco se retira solo y vuelve al
  salir; si el dueño se teletransporta o cambia de mapa (más de 14 baldosas) aparece a su lado;
  si el dueño muere se retira; al salir del juego se retira solo y queda retirado (hay que
  llamarlo otra vez).
- **Charfile**: sección nueva `[FAMILIAR]` (`Tipo`, `Nombre`, `NombreElegido`, `Nivel`, `Exp`,
  `MinHP`, `Muerto`), escrita después de `SaveUser` como `[QUESTS]`; el resto del charfile no
  cambia.
- **Canal MASCOTA**: los avisos van por consola como `MASCOTA> ...` con el color
  `FONTTYPE_FAMILIAR` de Expansiones (132,219,130, negrita) en el formato `texto~r~g~b~1~0`, que
  el cliente viejo también colorea.
- **Protocolo**: `PaqueteExtra::Familiar` (ID 244, saludo versión 5: `VERSION_CLIENTE_NUEVO` pasa
  de 4 a 5): estado, nombre, criatura, cuerpo y cabeza, nivel, experiencia, vida, golpe y
  habilidad; se manda al entrar, cuando cambia algo (se compara con lo último mandado) y con
  `/FAMILIAR` (abre el panel). El panel contesta con `Comando` "FAMILIAR INVOCAR"/"RETIRAR". El
  cliente viejo no recibe el paquete y usa el hechizo.

Ganchos de una línea: `lanzar_hechizo` (hechizos.rs), `NpcDañoNpc` y `AllMascotasAtacanUser`
(combate.rs), `MuereNpc` (muerte.rs), `Accion` y la Veterinaria (acciones.rs), `/FAMILIAR`
(sociales.rs), entrar/guardar/salir (tcp.rs) y los timers (timers.rs: `familiares_juego` en el
GameTimer, `familiares_segundo` en `PasarSegundo`). Tests `tests/familiares.rs`:
`magos_druidas_y_cazadores_reciben_familiar_y_hechizo`, `la_invocacion_tarda_3_segundos_y_se_corta`,
`sigue_al_duenio_y_ataca_lo_que_ataca`, `la_tormenta_del_elemental_de_fuego`,
`sube_de_nivel_hasta_550_de_vida`, `se_guarda_en_el_charfile_y_se_retira_al_salir`,
`la_veterinaria_lo_cura_y_lo_revive`, `el_panel_del_cliente_nuevo`; unitarios en
`familiares.rs` y `familiar_ida_y_vuelta` (ao-protocol).

**C-190 (cliente nuevo)**: ventana "Familiar" (`ao-client/src/familiar.rs`) como
`frmFamiliar.jpg` de Expansiones, con los controles de la interfaz clásica: retrato de la
criatura (`dibujar_criatura_en`) y nombre; nivel, golpe, barras de experiencia y salud, estado;
botones Invocar y Retirar (habilitados según el estado) y "Habilidades especiales". Se abre con
`/FAMILIAR`, desde el menú de la pluma del chat ("Familiar") o cuando el servidor lo pide. Test
`estado_del_panel`.

## D-351 — Familiar: elegir entre los elementales y la Ely, habilidades por nivel (`[compat] familiares`)

Corrección del dueño del juego (jugó CoverAO años): "las mascotas las tienen varias clases, y
pueden elegir entre los 3 elementales y la Ely, cada uno tiene hechizos o defiende distinto. Según
el nivel tienen ciertas diferencias. Por ejemplo la Ely a nivel bajo ayudaba a lanzar hechizos al
objetivo, después podía lanzar hechizos y curar al dueño, después podía paralizar también a los
objetivos... y así a medida que subía de nivel mejoraba".

Fuentes: Expansiones `Init/locale_gui_es.ind` (pantalla de elegir familiar, renglones 94 y
267-288): "Elemental De Fuego — Hecho de puro fuego, lanzará tormentas sobre tus contrincantes.",
"Elemental De Agua — Con su cuerpo acuoso paralizará a tus enemigos.", "Elemental De Tierra — Sus
fuertes brazos inmovilizarán cualquier criatura viviente.", "Ely — Te protegerá constantemente con
sus conjuros defensivos.", "Fuego Fatuo — Débil pero con gran poder mágico, siempre estará a tu
lado." (y las de Tigre, Lobo, Oso Pardo, Ent); "Sea muy cuidadoso al seleccionar el tipo y el
nombre, ya que éste no podrá ser cambiado."; la wiki (`wiki_domarmascotas.jpg`: magos, cazadores y
druidas "desde el nacimiento"); `locale_smg_es.ind` ("Si no eres Mago, Cazador o Druida..."); la
plantilla `[NPC129]` del elemental de tierra (`LanzaSpells=1`, `Sp1=24` Inmovilizar,
`IntervaloCasteo=5000`) y la de agua (`IntervaloCasteo=8000`). Ni Expansiones ni la web (no hay
foros ni wikis indexados de CoverAO) dan los niveles: los escalones 1/15/30/40 siguen al dueño.

- **Clases**: mago (fuego, agua, tierra, Ely, Fuego fatuo); clérigo, bardo y nigromante (los tres
  elementales y la Ely: "varias clases", no están en la wiki); druida (oso pardo, lobo, ent, tigre
  y además los tres elementales y la Ely); cazador (lobo, tigre, oso pardo, ent). Paladín, asesino
  y las demás, sin familiar. Arrancan con el primero de su lista sin haber elegido.
- **Elegir**: `/FAMILIAR TIPO n` (o el nombre: `TIPO ely`), una sola vez ("no podrá ser cambiado"),
  con el familiar retirado (no invocado ni acudiendo). Conserva nivel, experiencia y nombre (si no
  le puso nombre, toma el de la criatura); la vida se escala a la nueva. `TIPO` sin número lista
  las criaturas con la descripción; `/FAMILIAR INFO n` muestra las habilidades por nivel (para el
  cliente viejo). Charfile: `TipoElegido` nuevo en `[FAMILIAR]` (los personajes de D-350 quedan
  con 0 y pueden elegir).
- **Habilidades** (la tabla de abajo es la primera versión; D-352 la cambió por una mejora cada
  3 niveles) (`habilidades(tipo)`, por clave: la de mayor nivel reemplaza a la anterior;
  hechizos de `Hechizos.dat` por número: su daño o curación, FX, partícula y sonido):

  | Criatura | Nivel 1 | Nivel 15 | Nivel 30 | Nivel 40 |
  |---|---|---|---|---|
  | Ely | Proyectil mágico (2) al objetivo, cada 4 s | + Curar heridas graves (5) al dueño bajo 60 % de vida, cada 6 s | + Paralizar (9) al objetivo, cada 20 s | Curar heridas críticas (67) bajo 75 %; + Remover parálisis (10) y Curar veneno (1) al dueño |
  | Elemental de fuego | Tormenta de fuego (FX 15): golpe en las 9 baldosas del objetivo, cada 6 s (Expansiones) | + Saeta ígnea (6) a distancia, cada 5 s | tormenta cada 4 s | tormenta en 25 baldosas (radio 2) |
  | Elemental de agua | Paralizar (9) al objetivo, cada 20 s | + Proyectil eléctrico (7), cada 8 s | + Remover parálisis (10) al dueño | Tornado (65) cada 10 s; ataque Corriente eléctrica (23) |
  | Elemental de tierra | Inmovilizar (24, su `Sp1`), cada 20 s | + Provocar: la criatura que ataca al dueño pasa a atacarlo a él, cada 10 s | + Piel de piedra (+5 defensa); Inmovilizar cada 10 s | Muro de piedra: provoca a todas las que atacan al dueño (8 baldosas), cada 8 s |
  | Fuego fatuo | Proyectil mágico (2) | Misil mágico (92) | Descarga eléctrica (93) | — |
  | Bestias | cuerpo a cuerpo (sin cambios) | | | |

  Cada segundo (`familiares_segundo`) usa como mucho un hechizo, por prioridad: ayudar al dueño
  (parálisis, veneno, curar), paralizar/inmovilizar, el de daño; la tormenta y provocar no gastan
  ese turno. El objetivo es la criatura con la que pelea (la que ataca o atacó el dueño, o la
  señalada con click derecho) a 8 baldosas o menos; no en mapas con `MagiaSinEfecto`. Paralizar
  respeta `AfectaParalisis` y no repite sobre una criatura ya paralizada o inmovilizada. **Sólo
  criaturas**: los hechizos del familiar no van contra jugadores (en PvP defiende como las
  mascotas del VB6, con las reglas de bando y seguro de `SeguirAgresor`; el elemental de tierra,
  por su `LanzaSpells` de plantilla, puede inmovilizar ahí como cualquier mascota). Curar al
  dueño: "MASCOTA> Ely te curó N puntos de vida."; al subir de nivel, "¡X aprendió Y!".
- **Protocolo**: `PaqueteExtra::FamiliarTipos` (ID 246, saludo versión 6: `VERSION_CLIENTE_NUEVO`
  pasa de 5 a 6): puede elegir, plantilla actual y por criatura número, nombre, cuerpo, cabeza,
  descripción y habilidades (nivel, nombre, descripción). Se manda antes del panel, al entrar,
  cuando cambia y con `/FAMILIAR`. `Familiar` (v5) no cambia: su texto de habilidad ahora lista las
  que usa y "Próxima, en el nivel N: ...", así un cliente de versión 5 también lo ve.

Tests (`tests/familiares.rs`): `elegir_la_criatura_una_sola_vez_y_se_guarda`,
`las_habilidades_se_aprenden_al_subir_de_nivel` (también: cada hechizo de `Hechizos.dat` hace lo
que dice la habilidad), `la_ely_ataca_y_cura_al_duenio_desde_el_15`,
`la_ely_paraliza_al_objetivo_desde_el_30` (y no a una inmune),
`el_elemental_de_agua_paraliza_y_el_de_tierra_inmoviliza`, `el_elemental_de_tierra_provoca_desde_el_15`,
`el_panel_muestra_las_criaturas_para_elegir` y la lista de clases en
`magos_druidas_y_cazadores_reciben_familiar_y_hechizo`; unitario `habilidades_por_nivel`
(`familiares.rs`) y `familiar_tipos_ida_y_vuelta` (ao-protocol).

**C-191 (cliente nuevo)**: el panel del familiar (C-190) lista en "Habilidades especiales" las de
la criatura por nivel: las aprendidas en negro con "+", la próxima resaltada con su nivel y
"(próxima)" y las demás en gris. Mientras no eligió, el botón "Elegir criatura..." (con el
familiar retirado) muestra la grilla con los retratos y nombres de las criaturas de su clase; al
marcar una se ven la descripción de Expansiones y sus habilidades por nivel; "Elegir" manda
`FAMILIAR TIPO n`, "Volver" vuelve al panel. Controles de la interfaz clásica (exacta y mejorada).
Test `habilidades_y_elegir`.

## D-360 — Auditoría de todos los hechizos y plan de hechizos por clase (PLAN-COMBATE 2.2, `datos-editados/`)

El Proyectil Mágico seguía costando 0 de maná (D-343 sólo dio vuelta su mínimo y máximo). Se
revisaron los 128 lugares de `Hechizos.dat` (109 con sección) contra CoverAO V0.9 y Expansiones
(`Init/locale_spl_es.ind` del cliente trae maná, energía y skill del servidor en producción):
detalle, regla y tabla completa en
[`docs-migracion/AUDITORIA-HECHIZOS.md`](docs-migracion/AUDITORIA-HECHIZOS.md); plan por clase y
nivel en [`docs-migracion/PLAN-HECHIZOS.md`](docs-migracion/PLAN-HECHIZOS.md).

- **Errores**: Proyectil mágico 0 de maná y 10–30 (más que Saeta y Proyectil eléctrico) → 6 de
  maná, skill 3, 2–7; Detectar invisibilidad (62) y Remover invisibilidad (99) sin `MinSkill` → 95;
  Golpe certero y Poder divino copiados uno del otro → valores de V0.9; Pregonar la palabra de Dios
  curaba 150–200 en área → 40–55; Honor del Paladín curaba 100–140 → 40–60; Semillas de fuego
  100–130 (el de más daño del juego con skill 85) → 70–90; Ráfaga ígnea 55–55 → 55–65; Arma mágica
  sin efecto y a 500 → 9999 (deshabilitado, como V0.9); Desencantar sin sonido; HechizoNPCC sin
  `Target`; 11 descripciones con números de otra versión (Lamento de las almas decía
  "deshabilitado").
- **Donde V0.9 y Expansiones coinciden** y el nuestro no: Resucitar 420 → 800, Desencantar
  1250 → 900, Sanar energía 150 → 270, Detectar invisibilidad 1800/300, Descarga flamígera
  1150 → 950, Pregonar 1000/350/70, Golpe certero 880/300, Poder divino 460/80, Círculo curativo
  350, Rayo solar 1350 → 700, Lamento de las almas 950/180/100, Asistencia divina 880, Fuente de
  vida 560. Revisados y sin cambio (con la razón en el documento): Resurrección, Curar heridas
  críticas, Aura sagrada, Lamento de la Banshee, Intimidar al espíritu, Corriente eléctrica,
  Apocalipsis, Implosión, Juicio final, Incinerar.
- **Plan**: escalera de caza en Hechizos Generales con `MinELV` en el pergamino — Proyectil
  mágico (1, 6 de maná), Saeta ígnea (5, 13), Proyectil eléctrico (9, 21), Misil mágico (12, 33),
  Descarga eléctrica (20, 45, skill 65 → 50), Ráfaga ígnea (30, 60, skill 75, **sólo criaturas**,
  `Target=2`) —: cada escalón pega más y rinde más por maná, alcanza para 8+ lanzamientos con el
  maná del nivel y la energía se recupera entre lanzamientos. Contra usuarios el daño por
  lanzamiento nunca pasa el de Corriente eléctrica: no sube el 1 vs 1 del Mago (matriz: 24/21/16 %
  en niveles 30/40/50, antes 23/21/20).
- **Tests** `tests/auditoria_hechizos.rs`: ninguno útil cuesta 0 (salvo NPC y familiar, lista con
  razones), mínimos ≤ máximos, pergaminos a hechizos existentes y con skill/maná/target, escalera
  creciente, plan de caza con 8+ lanzamientos por clase y tramo. `hechizos_sin_minimos_mayores_que_maximos`
  (errores_combate.rs) espera 2–7.
- Ojo familiares (D-351): el familiar que tira Proyectil mágico (2) hace 2–7.

## D-361 — Una poción cada 500 ms (`IntervaloPociones` en `Server.ini`)

Clave nueva `IntervaloPociones=500` en `[INTERVALOS]` de `datos-editados/Server.ini` (también
se puede pisar con `[intervals]` de `server.toml`; sin la clave o en 0 queda como el VB6: sólo
`IntervaloUserPuedeUsar` = 125 ms). Vale para todas las pociones (`ObjType=11`: roja, azul,
amarilla, verde, violeta, anti-estupidez...), con un único reloj (`timer_pocion`): una roja y una
azul juntas también esperan 500 ms. Comida, pergaminos y herramientas siguen con 125 ms. La
adelantada se ignora sin aviso y **no cuenta** para los 20 usos adelantados que expulsan
(`IntervaloPermiteUsar`): el cliente VB6 con doble clic cada 125 ms (`INT_USEITEMDCK`) no es
expulsado (sus usos pasan el intervalo de usar y sólo los frena el de pociones). El `Server.ini`
de intervalos se lee siempre del de datos (`paths.data`), no de la copia de
`/var/lib/coverao/Server.ini` (esa sólo pesa para la lista de GMs); si el `server.toml` del VPS
tiene `[intervals] IntervaloPociones`, manda ése.

Cliente nuevo: `App::enviar` no manda un `UseItem` de una poción antes de 500 ms de la anterior
(`INTERVALO_POCION`; cubre doble clic, U, atajos, macros y auto-usar) y el auto-usar espera ese
tiempo antes de marcar el uso como enviado. Tests `tests/pociones.rs`: dos pociones a menos de
500 ms (la segunda, y otra de otro color, se ignoran; a los 500 ms anda), el cliente VB6 a 125 ms
durante 10 s no es expulsado y toma 20, sin la clave es como el VB6. Matriz: los duelos con
pociones terminan (mediana de TTK 9,9/45/9,3/9,1/8,9 s contra 0,6/64/27/16/15; quedan empates casi sólo
en Ladrón contra Ladrón y Mago contra Mago), ver MATRIZ-COMBATE.md "Después de 2.2".

**C-192 (cliente nuevo)**: las auras de armas, escudos y cuerpos (`PonerAura`: `plusGrh`, p. ej. el
espiral rojo del "Báculo de Hechicero (DM +20)", `Anim=24` → grh 20133) se dibujaban con la mezcla
normal y su fondo, que no es negro puro (degradé casi negro alrededor del brillo, así que el
color key `&HFF000000` de `clsTexManager` no lo vuelve transparente), tapaba el piso con un círculo
negro. El VB6 las dibuja con `Grh_Render(..., alpha_blend:=True)` → `Device_Box_Textured_Render`
con `D3DBLEND_ONE`/`D3DBLEND_ONE` (aditiva: el negro no suma nada). Nuevo
`Recursos::dibujar_grh_aditivo` (usa el material aditivo que ya tenían las partículas) y lo usan
las auras y los FX de los personajes (que ya eran aditivos, ahora por el mismo camino). Revisado el
resto: en `clsEngineDX8` sólo auras (`plusGrh`), FX de personaje (`Draw_Grh` de `.fX`) y
partículas con `AlphaBlend` usan la aditiva; las partículas ya la respetaban y los sprites
normales (cuerpos, cabezas, armas, mapa) siguen con color key de negro puro + mezcla normal.
Test `recursos::tests_mezcla` (el fondo casi negro tapa con la mezcla normal y no con la aditiva).

## D-352 — Familiar: una mejora cada 3 niveles (`[compat] familiares`)

Pedido del dueño del juego: "Hacelo más progresivo lo de las mascotas, que cada menos niveles haya
mejoras. Ponele cada 3 niveles mejora el hechizo o cosas así". Las habilidades de D-351 pasan a ser
una lista de mejoras por criatura (`mejoras(tipo)`, `Paso`): en el 1 y en cada múltiplo de 3 hasta
el 48, más el 50, cada criatura recibe algo concreto: una habilidad nueva (`Aprende`, los hitos
siguen cerca de los niveles de D-351: 15, 30 y 39), el hechizo siguiente de su familia (`Hechizo`,
la potencia vuelve a 100 %), usarla más seguido (`Cada`), más daño o curación (`Potencia`, % del
hechizo), curar antes (`Umbral`), más área o alcance (`Radio`), parálisis más larga (`Duracion`, %
de `IntervaloParalizado`; arranca en 60 %), defensa (`Defensa`) o golpe (`Golpe`, las bestias).
`habilidades_activas(tipo, nivel)` aplica las mejoras hasta el nivel; los textos del panel y de
los avisos salen de `texto_mejora` ("¡Ely mejoró: Proyectil mágico: 115% de potencia! Daño 115%
del hechizo (antes 100%)."; "¡Ely aprendió: Curar heridas graves! ...").

| Nivel | Ely | Elemental de fuego | Elemental de agua | Elemental de tierra | Fuego fatuo | Bestias |
|---|---|---|---|---|---|---|
| 1 | Proyectil mágico (2) cada 4 s | Tormenta de fuego (golpe del familiar en 9 baldosas) cada 6 s | Paralizar (9) cada 20 s, 60 % | Inmovilizar (24) cada 20 s, 60 % | Proyectil mágico (2) cada 4 s | — |
| 3 | ataque 115 % | tormenta 110 % | parálisis 70 % | defensa +1 | 115 % | golpe +4 % |
| 6 | ataque cada 3,5 s | tormenta cada 5,5 s | paralizar cada 18 s | inmovilizar 70 % | cada 3,75 s | defensa +1 |
| 9 | ataque 130 % | tormenta 120 % | parálisis 80 % | inmovilizar cada 18 s | 130 % | golpe +8 % |
| 12 | → Misil mágico (92) | tormenta cada 5 s | paralizar cada 16 s | defensa +2 | → Misil mágico (92) | defensa +2 |
| 15 | **Curar heridas graves (5)** bajo 50 %, cada 6 s | **Saeta ígnea (6)** cada 5 s | **Proyectil eléctrico (7)** cada 8 s | **Provocar** (el último que te atacó) cada 10 s | 110 % | golpe +12 % |
| 18 | cura bajo 60 % | saeta 115 % | ataque 115 % | provocar cada 9 s | cada 3,5 s | defensa +3 |
| 21 | cura cada 5 s | saeta cada 4,5 s | ataque cada 7 s | defensa +3 | 120 % | golpe +16 % |
| 24 | ataque cada 3 s | tormenta 130 % | parálisis 90 % | inmovilizar 80 % | → Descarga eléctrica (93) | defensa +4 |
| 27 | cura 120 % | → Incinerar (56) | ataque cada 6 s | provocar cada 8 s | 110 % | golpe +20 % |
| 30 | **Paralizar (9)** cada 20 s, 60 % | tormenta cada 4 s | **Remover parálisis (10)** al dueño cada 8 s | defensa +5 e inmovilizar cada 14 s | cada 3,25 s | defensa +5 |
| 33 | parálisis 80 % | ataque 115 % | remover cada 6 s | inmovilizar 90 % | 120 % | golpe +24 % |
| 36 | paralizar cada 16 s | ataque cada 4 s | → Descarga eléctrica (93) | provocar cada 7 s | cada 3 s | defensa +6 |
| 39 | → Curar heridas críticas (67) y **Remover parálisis (10)** | **tormenta en 25 baldosas** | → **Tornado (65)** cada 14 s | **Muro de piedra**: provoca a todas a 4 baldosas | 130 % | golpe +28 % |
| 42 | **Curar veneno (1)**; cura bajo 70 % | tormenta 140 % | parálisis 100 % | defensa +6 | cada 2,9 s | defensa +7 |
| 45 | parálisis 100 %; ataque 115 % | ataque 130 % | ataque 115 % | provoca a 6 baldosas; inmovilizar 100 % | 140 % | golpe +32 % |
| 48 | cura bajo 75 %, cada 4 s | tormenta cada 3,5 s | ataque cada 5 s | provoca a 8 baldosas; defensa +7 | cada 2,8 s | defensa +8 |
| 50 | paralizar cada 12 s; ataque 130 % | ataque cada 3,5 s | paralizar cada 12 s, 110 % | inmovilizar cada 12 s; provocar cada 6 s | 150 % | golpe +36 % |

Balance: tope 150 % de potencia, 110 % de parálisis, nada más seguido que cada 2,5 s, defensa
extra ≤ 8 y golpe ≤ 40 %; con los hechizos actuales de `Hechizos.dat` el que más daño hace a nivel
50 (Fuego fatuo: Descarga eléctrica 150 % cada 2,8 s) queda en ~24 por segundo, menos que un
mago de nivel alto, y sólo contra criaturas (como en D-351). Las bestias, que pelean cuerpo a
cuerpo, alternan golpe y defensa (antes no mejoraban).

Panel: `FamiliarTipos` manda las mejoras (nivel, título, descripción; tope 40 por criatura); el
texto de `Familiar` (cliente de versión 5) dice "Ahora: ..." con los valores actuales y "Próxima
mejora, en el nivel N: ...". `/FAMILIAR INFO n` lista las mejoras nivel por nivel.

Tests: `mejora_cada_3_niveles_y_nunca_empeora` (tabla: cada criatura mejora en cada múltiplo de
3 hasta el 48 y en el 50, cada mejora cambia algo y nada empeora: cooldown, potencia del mismo
hechizo, umbral, área, duración, defensa, golpe; topes) y `habilidades_por_nivel` (unitarios);
`el_danio_de_los_familiares_sube_parejo` (con `Hechizos.dat`: el daño y la curación por segundo
nunca bajan y el daño a nivel 50 queda bajo 25 por segundo) y los de D-351 adaptados en
`tests/familiares.rs`.

**C-193 (cliente nuevo)**: la ventana del familiar pasa a 420×480. "Habilidades especiales" dice
"Nivel N: X de Y mejoras" y, si no entran todas, muestra las 3 últimas aprendidas, la próxima
(resaltada, "(próxima)") y las siguientes, con "... N anteriores" y "... y N más (/FAMILIAR
INFO)"; en la grilla de elegir, un renglón por mejora. Test `habilidades_y_elegir` (ventana de la
lista).

**C-194 (cliente nuevo)**: auditoría de todas las ventanas contra el arte del juego. La tabla
completa (42 ventanas, form del VB6, imagen, estado y captura) está en
[`docs-migracion/AUDITORIA-VENTANAS.md`](docs-migracion/AUDITORIA-VENTANAS.md). No queda ninguna
como panel genérico. Cambios:

- **Avisos** (`MsgBox`): pasan a `frmMensaje`. Es `info.jpg` (261×179) con el texto blanco
  centrado y *Aceptar* con `infoaceptarover` / `infoaceptardown`.
  - La letra baja de 12 a 10 si hace falta.
  - Si el texto no entra ni así, va en el panel de antes.
  - Rige en la clásica y en las pantallas de antes de entrar.
- **Conectando…**: también `info.jpg`, con el *Cancelar* de `preg.jpg` encima del botón.
- **Confirmaciones Sí/No** (`v_confirmar`): en la clásica, `preg.jpg` con *Aceptar* / *Cancelar*
  (`pregaceptar*` / `pregcancelar*`). La imagen estaba en `Interfaces/` y no la usaba nadie.
- **Crear cuenta**: usa el pergamino de `frmCrearCuenta.frx`, guardado limpio en
  `assets/clasica/crearcuenta.jpg` (incrustado).
  - Se le sacó el "1.3.2" del encabezado y las etiquetas viejas (decían "Contraseá").
  - Lleva los seis campos sobre el pergamino y los avisos debajo.
  - *Crear Cuenta* es el botón dibujado en la imagen, con brillo al pasar. *Volver* va donde el
    viejo tenía *Salir*.
  - Antes era una ventana medieval sobre `conectar.jpg`.
- **Crear personaje**: la caja "Mascota o familiar" muestra:
  - `mascotanodisp.jpg` para las clases sin familiar;
  - para las otras, los retratos de `ListaFamiliares` rotando (`familiares_de_clase`, igual a
    `familiares::tipos_de_clase` del servidor), con "Se elige en el juego con /FAMILIAR".
- **Bóveda y comercio** (mejorada): las listas pasan de blanco puro a pergamino claro sobre la
  madera.
  - Letra marrón, elegido en marrón oscuro y "Nada" apagado.
  - La tira del oro de la bóveda es la madera de `boveda.jpg`, con bisel, letra oscura y el campo
    de pergamino.
  - El exacto no cambia.
- **Más ajustes**:
  - "¿Querés salir?" es una ventana con título y X.
  - El menú de la pluma tiene el estilo medieval en la mejorada.
  - Las solapas del panel GM reparten el ancho según el texto (`repartir_solapas`): "Mensajes" se
    cortaba y "Admin" se salía de la ventana.
  - "Cant." de herrería y carpintería pasa a 10,5 px dorado en la mejorada.
- **`/PROBARVENTANA`** (sólo con `COVERAO_PRUEBAS`):
  - suma COMERCIONPC, CANTIDAD, OPCIONES, SALIR, AMIGOS, FAMILIAR, MAPA, MAPALOCAL, MACRO,
    MENSAJES, CONSEJO, SOLICITUD, MENSAJE, CARTEL, MENUCHAT, QUESTS y OFICIO;
  - el Enter del comando ya no le llega a la ventana que abre.
- Nuevo `Ui::imagen_parte` (dibuja una parte de una textura).
- Tests: `letra_del_dialogo`, `solapas_repartidas_en_el_marco` y `retratos_de_familiares`.

**C-195 (cliente nuevo y servidor)**: lo que pidió el dueño al ver C-194.

- **Panel oscuro** (`ao-client/src/oscuro.rs`, nuevo): un solo estilo para los diálogos y las
  pantallas de antes de entrar, en lugar del pergamino amarillo de `info.jpg` y el claro de
  `frmCrearCuenta`.
  - Fondo de tablas de madera oscura (`assets/clasica/panel-madera.jpg`, 512×258, hecha con
    `assets/clasica/logo/madera.py`; incrustada como `panel-madera`), viñeta, marco dorado doble con
    rombos en las esquinas, título dorado con filete, letra clara cálida.
  - Botones oscuros con borde dorado (`Ui::oscuro` hace que `boton_ex` los dibuje así).
  - `App::ventana_oscura`/`fin_oscuro`, `dialogo_oscuro` (texto envuelto + botones, devuelve el
    elegido), `aviso_oscuro` (error/ok/info) y `etiqueta_oscura`.
  - Lo usan: los avisos (`MsgBox`, en todos los modos), *Conectando…*, las confirmaciones Sí/No
    (`v_confirmar`), *¿Querés salir?*, *Crear cuenta*, *Recuperar la contraseña* y *Borrar
    personaje*. Se sacaron `dialogo_arte`, el pergamino `crearcuenta.jpg` y el test
    `letra_del_dialogo`; queda `medidas_del_dialogo`.
- **Bóveda y comercio** (mejorada): las listas pasan a fondo casi negro con letra clara cálida,
  "Nada" apagado, el elegido en una franja dorada con letra oscura y el que está bajo el mouse
  resaltado. La tira del oro vuelve a letra marrón sobre la madera. El exacto no cambia (blanco y
  negro del VB6).
- **Crear personaje**:
  - La línea de facción ("Sagrada Orden · Ciudadano") va arriba de la caja de la vista previa, con
    un filete; la ciudad de origen queda sola en su caja.
  - **El familiar se elige acá, con nombre**, para las clases que tienen (`CRIATURAS`, igual a
    `familiares::tipos_de_clase`; test `criaturas_iguales_al_servidor`): flechas en el combo
    "Clase" de la caja (o clic en el retrato) recorren "En el juego" y las criaturas; se ve el
    retrato, la descripción de Expansiones y "n/N"; el campo "Nombre" pide el nombre (mismas reglas
    que el del personaje, hasta 20 letras, distinto del personaje). La vista previa dice "con
    Chispa (elemental de fuego)". Sin elegir, se elige después con `/FAMILIAR` como antes. Test
    `selector_de_familiar`.
  - El arte decía "Nombr" (cortado por el campo): `creapj.jpg` editada lo escribe entero.
- **Protocolo**: paquete extra del cliente nuevo `FamiliarInicial { tipo, nombre }` (ID 249,
  `ao-protocol/src/extra.rs`), que el cliente manda antes de `LoginNewChar`. `VERSION_CLIENTE_NUEVO`
  pasa a 7 (`VERSION_FAMILIAR_INICIAL`). El servidor lo acepta antes de entrar sólo con versión ≥ 7
  (otro cliente que lo mande se corta, como cualquier paquete desconocido); el VB6 no cambia y
  sigue con `/FAMILIAR TIPO` en el juego. Ya conectado, se ignora.
- **Servidor** (`familiares::familiar_al_crear`, desde `connect_new_user` después de guardar): si
  los familiares están activos y la criatura es de la clase, escribe `[FAMILIAR]` con `Tipo`,
  `TipoElegido=1` y el nombre (`NombreElegido=1`) si es válido y distinto del personaje; si no, el
  nombre base de la criatura (se puede cambiar una vez en el juego, como siempre). Tests en
  `ao-server/tests/familiares.rs`: `el_familiar_elegido_al_crear_se_guarda_con_su_nombre`,
  `familiar_inicial_de_un_cliente_viejo_corta`, `el_motd_lleva_el_nombre_del_juego`.
- **Nombre del juego: "LegionAO"**, en un solo lugar de cada lado:
  - cliente: `app::NOMBRE_JUEGO` (título de la ventana, "Cargando…", servidor por defecto,
    bienvenida y ayuda de la pantalla de entrada, crear cuenta, `<LegionAO Staff>`, ayuda de la
    web, encabezado de `coverao.toml`, MOTD de `/PROBARVENTANA`);
  - servidor: `[INIT] NombreJuego` de `Server.ini` (`ServerIni::nombre_juego`, por defecto
    `NOMBRE_JUEGO_DEFECTO = "LegionAO"`); el MOTD cambia `{JUEGO}` por él y lo usan los avisos de
    "cliente nuevo de …" (correo, quests, oficios). `datos-editados/Server.ini` lleva
    `NombreJuego=LegionAO` y `datos-editados/Dat/Motd.ini` dice "Bienvenido a {JUEGO}.".
  - Imágenes (`assets/clasica/conectar.jpg`, `cuenta.jpg`, `creapj.jpg`, incrustadas; el cliente
    las usa en lugar de las de `Interfaces/` con `reemplazo_incrustado`): el logo "Cover AO" pasa
    a "Legion AO" y se borra "WWW.COVER-AO.COM.AR" de `conectar.jpg`; el encabezado "Cover AO
    1.3.2" de `creapj.jpg` pasa a "Legion AO". Las hace `assets/clasica/logo/rehacer_logo.py`
    (inpaint con OpenCV + Almendra SC, OFL, con su licencia al lado). PixelLab no se usó.
  - No se cambió: nombres internos (crates, `coverao`, `COVERAO_PRUEBAS`, archivos), la web por
    defecto `cover-ao.com.ar` de la config, el log del servidor, los títulos de los editores,
    los nombres de la lista de invocación de GM de `Servidor/Dat/Invokar.dat` ("Medusa CoverAO"...,
    no está en `datos-editados/`), y las imágenes del
    cliente VB6 (`Interfaces/`: `Presentacion.jpg`, `cargando.jpg`, `launcher.jpg` y las mismas
    `conectar`/`cuenta`/`creapj`), que el cliente viejo sigue mostrando.
- Capturas antes/después: ver `docs-migracion/AUDITORIA-VENTANAS.md`.

## D-370 — Equipamiento por clase y nivel (PLAN-COMBATE 2.5, `datos-editados/`)

Pedido del dueño: "la ropa tiene que ser más adecuada", con progresión nivel a nivel. Plan
completo, con tablas por clase × nivel (cada 5 niveles y nivel a nivel), inventario y candidatos
para sets PvE y premios: [`docs-migracion/PLAN-EQUIPAMIENTO.md`](docs-migracion/PLAN-EQUIPAMIENTO.md).
Sólo datos: `obj.dat` en UTF-16 con BOM y CRLF, `NPCs.dat` en cp1252. El código no cambia.

- **Trajes y vestidos** sin requisitos pasan a ser cosméticos, con defensa tope 6 y sin nivel.
  - Afecta a Traje Estival (20–30), Traje de Novio (15–25), Duque, Conde, Marqués, Estivalis, los
    vestidos de Novia, Princesa, Duquesa, Yamilet y otros, Indumentaria de Minero, Campesino, y
    Parlamento y Doncella de Banderbill (50).
  - Antes eran lo mejor de nivel 1 para las clases de golpe.
  - El Vestido de Bruja (y su versión Drow) pasa a ser una túnica de mujer: nivel 15, sólo clases
    de túnica.
  - Objetos sin fuente que tenían defensa y no pedían nivel ahora piden nivel 25–35: Casco
    Imperial/Caótico, de Cruzado/Infernal, los Yelmos y los Gorros de Hechicero RM +5.
- **Fabricado**:
  - Nivel 30: Placas +1, Pieles (también Ladrón), Absorción Mágica RM +15 (defensa 34–37).
  - Nivel 40: Absorción Mágica RM +5 (38–42).
  - Nivel 45:
    - Placas Dorada RM +10 (46–50), para Clérigo y pesadas.
    - Armadura de Nigromante (44–48).
    - Cuero Endurecido RM +10 (42–46), sólo Asesino, Ladrón y Bardo.
  - Nivel 50: Armadura Legendaria y Túnica Dorada (42–46, sólo clases de túnica).
  - Los dragones quedan entre los niveles 40 y 46. Cascos, gorros y escudos fabricados quedan
    entre los niveles 28 y 50.
  - El Sastre ya no puede usar las Cotas de Bandas Ocre.
  - Materiales y skill de sastrería escalonados.
- **Tienda**:
  - Placas Completa pasa de nivel 25 a 20.
  - Armadura de Cazador: también Guerrero, Gladiador y Ladrón.
  - Cota de Mallas +1: también Ladrón.
  - Casco de Campeón y Gorro de Aprendiz: nivel 6. Túnica de Aprendiz: nivel 1.
  - Túnica Reforzada (Bajos/Bajas): 10–16, nivel 8.
  - Precios en escalera (Placas Completa: 1.200 → 40.000).
- **Armas**:
  - Arcos con nivel (el Élfico pedía 1).
  - Daga Ígnea: nivel 30. Daga Infernal: 14–19, nivel 45. Harbinger: nivel 45.
  - El Gladiador puede usar las hachas de Plata y Saramiana.
- Las listas de clases reescritas usan los nombres de `LISTA_CLASES`.
- **Vendedores**:
  - Los 12 sastres venden una túnica por tramo para altos y para bajos, y cuatro gorros. Para
    hacer lugar salen colores repetidos de ropa común.
  - Los herreros de armaduras 38, 56 y 149 suman la Cota de Mallas +1 y la Armadura de Cazador
    (Bajos).
  - Salen el Escudo de Hierro +2, el Escudo Imperial +1 y, en Banderbill y Tiama, la Armadura de
    Cuero (Mujer).
  - Todas las listas siguen con 25 lugares o menos.
- **Matriz** (`tests/matriz_combate.rs`):
  - El catálogo suma lo que se fabrica: armas y ropa. Con `MATRIZ_SOLO_TIENDA=1` usa sólo lo de
    tienda.
  - A igual defensa elige lo más barato.
  - El resultado está en `MATRIZ-COMBATE.md` ("Después de 2.5").
- **Tests** en `tests/equipamiento.rs`:
  - `ninguna_ropa_sin_nivel_supera_el_tope_del_nivel_1`
  - `cada_clase_compra_ropa_en_cada_tramo_y_ciudad`
  - `desde_nivel_30_lo_fabricado_supera_a_la_tienda_y_a_50_es_lo_maximo`
  - `las_versiones_para_bajos_igualan_a_las_altas`
  - `listar_comerciantes` (ignorado)
- `auditoria3::mercenarios_y_gladiadores_respetan_las_clases_prohibidas` ahora usa el Báculo del
  Deseo, que sigue con `DRAKKAR`, en lugar de la Túnica de Absorción Mágica RM +5.

## D-371 — Tienda hasta 40 y equipo "Sacro" por tramos (`datos-editados/`)

Reglas del dueño para la curva de D-370:

- La tienda se usa de 1 a 40, y lo mejor de la tienda se desbloquea a 40.
- Desde 30–40 ya se usa lo "Sacro" (lo que arman las profesiones).
- El sacro barato es apenas mejor que la tienda.
- Lo mejor de lo mejor llega a 50.

Tramos, en [`PLAN-EQUIPAMIENTO.md`](docs-migracion/PLAN-EQUIPAMIENTO.md) ("Tramos"):

| tramo | nivel | defensa media de cuerpo (pesadas / túnicas / livianas) |
|---|---|---|
| Tienda máxima | 40 | Placas Roja 39,5 / Túnica de Druida 33,5 / Armadura de Asesino 37 |
| Sacro I | 30–36 | 42 / 35,5 / 40 (+6–8 %) |
| Sacro II | 38–42 | hasta 52 / 40 |
| Sacro III | 44–46 | hasta 55 / 46 (Nigromante) / 44 |
| Sacro IV | 50 | Armadura Legendaria 57, Túnica Dorada 44, Casco Vikingo |

- Ningún objeto se llama "Sacro": es el nombre del tramo. Renombrar los fabricados queda a
  decisión del dueño.
- Lo que no tiene gráfico (por ejemplo la liviana de 25, 40 y 50, la túnica de 45, el gorro de 50
  y varios cuerpos para bajos) está en el apéndice C, "Diseños faltantes".
- Facciones: la 1.ª jerarquía queda apenas arriba de la tienda máxima, a la par del Sacro I. La
  2.ª queda entre el Sacro I y el Sacro II.

Cambios, uno por uno en el plan ("Sólo D-371"):

- **Placas**: Azul nivel 33, Roja nivel 40.
- **Armadura de Asesino** (alta y bajos): nivel 40, defensa 35–39, también Ladrón, precio 55.000.
- **Túnica de Druida** (alta y bajos): nivel 40, defensa 31–36, precio 30.000. Es la túnica de
  tienda máxima de todas las clases de túnica (placeholder C6).
- **Otras túnicas**:
  - Penumbras: nivel 18.
  - Infernal/Celestial: nivel 22.
  - Clérigo/Nigromante/Arcana (Bajos): nivel 30.
- **Coraza Clerical**: nivel 30, ya no para Nigromante.
- **Cota de Mallas +1**: nivel 15.
- **Cascos de tienda**: Almete 12, Celada 18, Celada Bárbara 26, Yelmo 40.
- **Gorros de tienda**: Gorro de Hechicería 28 y 40.
- **Escudos de tienda**: Imperial 15, Plata +2 40.
- **Fabricados**:
  - Murex 38, Dragón Azul 44, Dragón Blanco 46.
  - Casco Pretoriano: defensa 28–32. Casco Dorado: nivel 36. Casco Nórdico: nivel 40.
  - Gorro Ancestral: defensa 19–22. Gorro Ígneo: nivel 40.
  - Escudos: León 30, León +1 34, Mediano 38, Dual 42, Torre +1 50.
- **Armas**:
  - Tienda: Espada de Plata 35, Sica 40, Hacha de Piedra +1 30.
  - Fabricada: Hacha de Plata 30.

`errores_combate::tunica_de_nigromante_con_requisitos_de_v09` pasa a comprobar los niveles nuevos de las
túnicas: Nigromante 30, Druida 40, Aprendiz 1, Reforzada 8, Penumbras 18, Infernal y Celestial 22.

Nuevo test: `equipamiento::lo_mejor_de_la_tienda_llega_a_40_y_el_sacro_barato_apenas_lo_supera`.
Comprueba, para las 12 clases de combate:

- la tienda mejora a 40 y no después;
- el Sacro de 30 supera a esa tienda, como mucho por un 20 %. El Druida, con la Armadura de
  Pieles, es el caso más alto: +19 %.

## D-380 — La runa deja en el medio de la ciudad de hogar (`[compat] runa_centro_ciudad`)

Pedido del dueño del juego ("la runa de hogar, dependiendo cuál sea el hogar, debería enviar a la
mitad del mapa"). El VB6 lleva siempre a Nix 34 (40, 87), abajo de todo del mapa; desde D-074 se
iba al punto de `Ciudades.Dat` del hogar, que en casi todas las ciudades está en una punta o
adentro de un templo. Con `[compat] runa_centro_ciudad` (sí en `server.toml`; `GameOptions` por
defecto `false`) la runa **vivo** (`usar_runa`) lleva a `World::centro_de_ciudad` (ao-game
`ciudades.rs`):

- objetivo: `CentroX`/`CentroY` de la sección de la ciudad en `Ciudades.Dat` (claves nuevas y
  opcionales, `ao_data::ciudades::Ciudad::centro`; el VB6 no las lee) o, sin ellas, (50, 50);
- se recorren caminando las casillas unidas al punto de la ciudad (no bloqueadas, sin agua, sin
  salida, sin `Trigger` 3; las puertas cerradas se cruzan) y se elige la libre (sin usuario ni
  NPC) al aire libre (ni `Trigger` 1 o ≥ 20, techo de CoverAO, ni 5/6) más cercana al objetivo.
  Nunca cae del otro lado de una muralla, en una isla ni en una casa cerrada; si la del medio
  está ocupada, la siguiente más cercana (dos que llegan juntos quedan uno al lado del otro);
- sin ninguna, el punto de la ciudad.

Muerto sigue llevando al sacerdote (D-071); el newbie que sale del dungeon, el personaje nuevo y
`/HOGAR` no cambian. Centros de hoy en PLAN-MUNDO.md §6 (todos a ≤ 9 casillas de 50, 50).
Tests `ciudades.rs`: `runa_lleva_al_medio_de_la_ciudad` (las 13 ciudades: en su mapa, cerca del
medio, legal, sin techo ni salida; dos jugadores no se apilan; muerto al sacerdote),
`centro_de_ciudades_dat` (`CentroX/Y` mandan); `runa_lleva_al_hogar_elegido` corre con la opción
apagada (el punto de Ciudades.Dat, como antes).

## D-381 — Inventario y plan del mundo; primeros arreglos de mapas (`datos-editados/Maps`)

Pedido del dueño del juego: mapas ordenados y con sentido (dungeons de progreso cerca de cada
ciudad, los peligrosos entre las neutrales, ciudades unidas por dungeons). Sin gráficos nuevos.

- `server-rs/tools/inventario_mundo.py [--md]`: todos los mapas (Servidor/ + datos-editados/) con
  tipo, facción, posición en la grilla del mapa del mundo, criaturas con nivel estimado, servicios,
  salidas, alcance caminando / navegando / con pasaje desde las ciudades de hogar (por zonas
  caminables de cada mapa, puertas abiertas) y diagnóstico (salidas rotas, NPCs mal puestos,
  mapas sin acceso, salidas de un solo sentido, copias). Escribe
  `docs-migracion/MUNDO-INVENTARIO.{md,json,csv}` y `MUNDO-SALIDAS.csv`.
- `docs-migracion/PLAN-MUNDO.md`: regiones, papel de cada ciudad, escalera de dungeons por ciudad
  (1–10 … 40–50) con mapas existentes, los peligrosos entre neutrales (Fârzhé entre Rinkel y
  Nueva Esperanza, Dungeon Zero, Caverna del Dragón, red de las Ruinas del Destino), conexiones y
  tareas M-xx mapa por mapa con criterio de "hecho".
- Arreglos (mismo tamaño de `.csm`, sin tocar gráficos; 3, 10, 17 y 242 copiados de
  `Servidor/Maps`):
  - NPCs: Vendedor de Caballos de Nueva Esperanza 112 (31,51) estaba en el agua → (29,51);
    Escorpiones del Desierto Rinkel 17 (90,13) y (92,51) en el agua → (89,13) y (89,51);
    Serpiente del Sendero del Sur 3 (9,37) en la pared → (10,37); Gallo Salvaje de Costas de
    Dorck 242 (39,88) en el agua → (39,89).
  - Esquinas que llevaban al agua de la esquina de enfrente del vecino (no te movían): Suramei 184
    (9,7) → 183 (91,8) (antes (9,93)); Bosques Sagrados 10 (9,7) → 234 (91,8) y (9,94) → 234
    (91,93) (antes (9,93) y (9,8)).
- Test `ao-server/tests/mundo.rs` sobre los datos desplegados: toda salida pisable deja en una
  casilla legal (como `DoTileEvents` + `ClosestLegalPos`), todo dungeon se alcanza desde una
  ciudad de hogar (salidas, barco y pasajes), desde Nix se llega a todas las ciudades de hogar, y
  los arreglos de arriba. Los problemas que ya traían los mapas están en listas `PENDIENTES_*`
  con su tarea del plan; el test falla si uno ya se arregló y sigue en la lista.

## D-390 — Inconsistencias de la guía por clase; armaduras de facción por tipo (`datos-editados/`, `[compat] corregir_facciones`)

La guía [`docs-migracion/PROGRESION-CLASES.md`](docs-migracion/PROGRESION-CLASES.md) (generada de
los datos) listaba 15 diferencias entre los planes y los datos. Se corrigieron en los datos de
`datos-editados/` (`obj.dat` UTF-16 con BOM y CRLF, `NPCs.dat` y `Hechizos.dat` cp1252), en los
planes y, para la facción, en `ao-game/src/facciones.rs`. Detalle por objeto y vendedor en
"Cambios de datos (D-390)" de [`PLAN-EQUIPAMIENTO.md`](docs-migracion/PLAN-EQUIPAMIENTO.md).

- **Claves y secciones repetidas.** `clsIniReader` (y su port en `vb6compat/src/ini.rs`) ordena y
  busca con búsqueda binaria: con una clave o sección repetida se queda con una cualquiera.
  - `obj.dat`: había dos `[OBJ1110]` (Manual de Liderazgo y "Semillas de Fuego (Druidas)"); el
    servidor tomaba el manual y el vendedor de hechizos de Druida (NPC 104) lo vendía a
    $10.000.000. Se borró la copia y el NPC 104 vende el pergamino real de Semillas (677). También
    `[OBJ1195]` repetida, `NoSeCae` doble en 30/475/476, Casco Legendario (1276) con `SkHerreria`
    90 y lingotes 450/275/120 (los del plan), Sica (398) `MinELV` 40.
  - `NPCs.dat`: `Domable`, `Attackable` y `ReSpawn` dobles en 89, 90, 126, 146, 564 y 566.
  - `Hechizos.dat`: Intimidar (82) con el bloque repetido (queda `MinSkill` 35, `StaRequerido` 25).
  - `server-rs/tools/revisar_datos.py` da **error** si una sección o una clave dentro de una
    sección aparece dos veces en cualquier `datos-editados/Dat/*.dat` (los originales de
    `Servidor/` tienen 10 / 8 / 2).
- **Hechizos**: Implosión (568) también en los vendedores de Druida, Clérigo y Bardo (antes sólo
  Mago y Nigromante). Lluvia de mosquitos 2600 → 2100 y Portal planar 2300 → 2100 de maná (nadie
  llegaba; ahora el Mago desde 43 y el Nigromante a 49). Desatar la ira, Maldición y Detectar
  invisibilidad sin Paladín ni Asesino (piden 1440–1800; esas clases llegan a 882–883). Prevención
  del mal y Arma mágica siguen deshabilitados (V0.9) y sin vender. PLAN-HECHIZOS con los niveles de
  compra reales.
- **Equipo**: Casco Nórdico 37–42 y Murex 47–50 (el Sacro II igualaba al I); Casco Vikingo y
  Escudo de Torre +1 (Sacro IV) también para Clérigo, Paladín, Cazador y Asesino; nudillos en
  escalera (Hierro 1–5 sin nivel, Plata 3–7 a 13, Oro 5–9 a 25); Flecha Explosiva `MinELV` 22;
  "Gorro de Hechicería (Aprendiz / Adepto / Maestro)".
- **Vendedores**: Sica, Báculo Arcano, Báculo de Aquâlin, Celada Bárbara, Escudo de Plata +2,
  Túnica Infernal y Celestial (+ Bajos) en Orac, Suramei, Banderbill y Rinkel (y el 38 General),
  sin pasar de 25 lugares: salen Horquilla, Sable, Martillo de Guerra, Hacha de Piedra, Daga
  Arrojadiza, Coraza Clerical, Armadura de Cuero (Mujer) y ropa común repetida de esos vendedores.
- **Armaduras de facción** (regla del dueño: mejores que la tienda, peores que el Sacro III, a la
  altura del Sacro II). Las 94 de 1500–1593 y 6 nuevas de la Milicia (1597–1602, con gráficos
  existentes):
  - 1.ª jerarquía nivel 35, pesadas 45–49, livianas 39–43, túnicas 35–40; 2.ª nivel 40, 48–52 /
    41–45 / 38–42. Antes 40–44 / 36–40 / 32–37 sin nivel, y las Vestimentas de Miliciano (40–44)
    para todas las clases desde nivel 25 superaban a toda túnica hasta el Sacro IV.
  - Clases por tipo de ropa (`CP`): pesada (Gue, Pal, Gla, Caz, Mer, Cle, Her), liviana (Ase, Lad,
    Pes, Leñ, Min, Car), túnica (Mag, Cle, Bar, Dru, Nig, Sas).
  - Código (con `corregir_facciones`): las clases que el VB6 no lista reciben la ropa de su tipo
    (`facciones::tipo_ropa`): el Ladrón la liviana del Asesino, no la pesada del Mercenario. La
    Milicia da la de su tipo al entrar y en el rango 4 (`ropa_milicia_por_tipo`); antes daba las
    Vestimentas a todos y en el rango 4 la armadura de Guerrero o la Túnica de Hechicero de 2.ª,
    que para quien tenía la otra era una baja. Sin la opción, igual que el VB6.
  - Gráficos por color de facción (Armada azul, Caos rojo, Milicia naranja): cuerpos 156 → 169,
    163 → 407, 232 → 322, 81 → 23 y los de demonio/hombre lobo de la Milicia (447, 448, 450) →
    420, 421, 216; Casco Imperial `Anim` 5. Los guardias de cada facción en `NPCs.dat` (6, 13,
    49, 81–87, 110, 111, 138, 177–179, 181–192) visten el mismo juego (cuerpo, casco, escudo).
    Lo que falta dibujar está en el apéndice C de PLAN-EQUIPAMIENTO (C12–C15).
- **Matriz** (`tests/matriz_combate.rs`): los nudillos entran al catálogo y cada clase pelea con
  ellos si la fórmula del servidor le da más daño que su arma (`MATRIZ_SIN_NUDILLOS=1` para
  apagarlo). Gladiador 30–47 % → 54–69 % y Bardo 43–52 % → 60–74 %; el del Bardo queda como
  decisión de balance del dueño. MATRIZ-COMBATE: "Después de 2.6" y "Lectura rápida" al día.
- **Tests**: `faltantes_imperium::armaduras_de_faccion_apenas_mejores_que_las_de_tienda` (reescrito
  con la regla nueva: nivel, clases por tipo y defensa por tipo de las 100 armaduras),
  `ao-game` `facciones::tests::ropa_de_faccion_por_tipo`, `alineacion` (el Ladrón recibe 1550 y no
  1562), `punta_a_punta::portal_planar_lleva_a_intermundia` (2100 de maná),
  `oficios_v09::sastreria_con_el_costurero` (la Túnica Dorada pide las pieles del Sacro IV
  de D-371: 1500 / 800 / 600) y el chequeo de claves repetidas de `revisar_datos.py`.

## D-400 — PLAN-MUNDO Fase 1: salidas que dejaban contra la pared o en ningún lado (`datos-editados/Maps`)

Sólo salidas y nombres de mapas (sin gráficos: el parche del cliente sigue mandando los mapas
editados porque las capas son las del cliente). Herramienta nueva `server-rs/tools/csmio.py`
(lee/escribe `.csm` enteros; ida y vuelta igual en los 300 mapas de `Servidor/Maps`).

- M-05/M-07/M-08: las salidas cuya llegada estaba bloqueada (Valle del Sur 778 → Avanzada Imperial,
  Tundra Tiama 225 → 226, entradas a Rinkel, Nueva Esperanza, Terrenos de Banderbill, Arroyo de
  Nix, Krôwh, Costas de Nix) apuntan a la casilla libre más cercana **del lado de la vuelta**
  (misma zona caminable que las salidas de regreso, prefiriendo el mismo borde): ya no te pasan al
  otro lado de la muralla.
- M-09/M-15: esquinas sueltas de tierra y de mar llevan adonde lleva la casilla de borde vecina;
  Desierto Rinkel 17 (83,14) vuelve a Lindos.
- M-10: Isla Shilian 457 (50–51,53) → Rinkel 20.
- M-12: el 355 (isla sin agua dibujada) se llama "Isla Olvidada"; sin salidas desde los mares
  vecinos (no se podía llegar navegando) y con portal desde/hacia las Islas Perdidas 126.
- M-13: el mar del inframundo 834–837 ya no apunta a dungeons sin agua (no hay forma legal de
  entrar ni salir navegando); queda sin uso.
- M-14: Laberinto en el Océano 206 (laberinto navegando): entrada desde el mar 288 (53,85); las
  salidas, que estaban en casillas decoradas que un barco no pisa, pasan al agua de al lado.

Tests: `mundo::arreglos_d400_salidas` (además, ninguna salida pisable fuera de los mapas de GM te
corre más de 2 casillas); `PENDIENTES_SIN_LLEGADA` vacío y `PENDIENTES_MAPAS_SIN_LLEGADA` = [248].

## D-401 — PLAN-MUNDO Fase 2: escaleras de dungeons por ciudad (`datos-editados/Maps`)

Se movieron criaturas existentes entre mapas (ningún tipo de NPC nuevo ni cambiado en `NPCs.dat`)
y se poblaron dungeons vacíos con tipos que ya existían, en casillas pisables lejos de las salidas.
Entradas nuevas: Bosques de Illiandor 268 ↔ Instalaciones Secretas 249, Puerto de Orac 181 ↔
Mazmorra 752, mausoleo del Cementerio 768 → Panteón 825. Detalle por tarea en PLAN-MUNDO.md §7
(M-20 a M-41). Descartadas con motivo: Sótano 253 (zona segura), Segundo Piso 204 (dentro de
Orac), Fuertes Arandae (mercado y zona de pelea). Pendiente: M-42 (inframundo 50–55, decisión del
dueño). Test: `mundo::arreglos_d401_escaleras`.

## D-402 — PLAN-MUNDO Fases 3 y 4: vueltas desde las Ruinas del Destino; nombres y limpieza

- M-54: Ruinas del Destino 839 → Banderbill, Suramei y Rinkel (al lado del portal a la Isla
  Shilian).
- M-60/M-61: 847 "Isla Escondida"; 851 sin las apariciones de NPCs 31–33 (no existen); mapas sin
  uso anotados en PLAN-MUNDO.md.
- Pendientes que necesitan objetos nuevos en `obj.dat`: carteles en las entradas (M-50) y pirata
  de Orac (M-52).

## D-410 — Armadura de facción desde el nivel 40 (`datos-editados/Dat/obj.dat`, `[compat] corregir_facciones`)

Regla del dueño: *la armadura de facción se suele sacar después del nivel 40, después de matar a
cierta cantidad de personajes*. Y después: *las jerarquías van de acuerdo a cuántos mataron de
otras facciones; todavía no lo planifiqué, lo dejamos para después*. Así que sólo cambia el nivel;
las muertes para enlistarse y las tablas de rango (`matadosArmada`/`matadosCaos`/`matadosMilicia`)
quedan como estaban (pendiente en PLAN-EQUIPAMIENTO, "Armaduras de facción").

- **Datos**: `MinELV` de las 100 armaduras de facción (1500–1593 y 1597–1602; Armada, Caos y
  Milicia): 1.ª jerarquía 35 → **40**, 2.ª 40 → **43** (debajo del Sacro III, 44). Defensa sin
  cambios (≈ Sacro II, D-390).
- **Código** (con `corregir_facciones`, `ao-game/src/facciones.rs`): no se entrega una armadura
  que todavía no se puede vestir. Al enlistarse (Armada y Milicia siguen en nivel 25, Caos en 40)
  la ropa de 1.ª se da sólo si llega al nivel; si no, el noble avisa que la pida con `/RECOMPENSA`
  al nivel 40. `/RECOMPENSA` (también en el rango máximo) entrega la que falta: la de 2.ª con el
  rango de siempre (6; Milicia 4) y nivel 43, si no la de 1.ª con nivel 40, y avisa el nivel que
  falta. No la repite si ya tiene una de ese ejército y jerarquía en el inventario o el banco (el
  VB6 regalaba la de 2.ª en cada rango desde el 6). El intendente (`armaduras_faccion.rs`) pide
  además el nivel ("Esta armadura es para el nivel N o más"), después del chequeo de rango. Sin la
  opción, igual que el VB6.
- **Tests**: `alineacion::armadura_de_faccion_desde_el_nivel_40` (nuevo: enlista a 25 sin
  armadura, 39 no, 40 sí y una sola vez, rango 6 a 40 pendiente, 43 la da sin subir de rango y no
  se repite en el 7), `alineacion::enlistarse_con_los_requisitos_de_v09` (la Milicia a 25 no recibe
  la 1589 y la recibe con /RECOMPENSA a 40; el Ladrón de la Armada entra a 40),
  `faltantes_imperium::armaduras_de_faccion_apenas_mejores_que_las_de_tienda` (40 / 43) y
  `comprar_armadura_de_faccion_pide_ejercito_y_rango` (el intendente no vende a 39 ni la 2.ª a 40).
- Docs: PLAN-EQUIPAMIENTO (tramos, tabla de facción, apéndice C12–C15, pendiente de rangos),
  PROGRESION-CLASES (regenerada: hitos y línea de facción de cada clase).

## D-411 — Los nudillos paralizan; el Bardo más (`[compat] nudillos_paralizan`, `Balance.dat`)

Regla del dueño: *el Bardo con nudillos suele tener probabilidades de paralizar, al igual que
todos, sólo que el Bardo tiene más probabilidades que el resto*.

- **Fuente**: V0.9 `GolpeParalizaUsuario` / `GolpeParalizaNPC` (V09/SistemaCombate.bas:2204-2320,
  llamados al impactar, :930 y :1225): sin arma (lucha libre, con o sin nudillos)
  `Probabilidad = Wrestling × 0,2 + ELV × 0,66` contra `RandomNumber(1, 500)`, Gladiador y Bardo
  contra `RandomNumber(1, 300)`. El VB6 de CoverAO no lo tiene (sólo los guantes de `DoHandInmo`,
  25 %, y contra NPCs `Artes / 4` % con cualquier arma).
- **Port** (`ao-game/src/combate.rs`, `nudillos_paralizan_usuario` / `nudillos_paralizan_npc`):
  sólo pegando con nudillos (`NudiEqpObjIndex` y sin arma) y sólo el Bardo con el 300 (la regla
  nombra sólo al Bardo; V0.9 también el Gladiador). Con 100 de Artes: nivel 40 9,3 % / 15,5 %,
  nivel 50 10,6 % / 17,7 %. Jugadores: `IntervaloParalizado / 2` tics (10 s, como los guantes),
  `ParalizeOK` y mensajes a los dos; el anillo antiparálisis (700) la rechaza. NPCs: los mismos
  10 s en tics de IA (`IntervaloNpcAI`), salvo `AfectaParalisis`; se tira si no salió la parálisis
  de Artes del VB6. Espera: no vuelve a paralizar con nudillos hasta 2 s después de terminada
  (`golpe_paraliza_hasta` en `UserFlags` y `NpcFlags`), para que no se encadene.
- **Balance**: matriz con la parálisis (`MATRIZ_REPS=8`): casi no mueve la tabla (el paralizado
  sigue pegando). Bardo − Clérigo con ×1,7: +19/−2/+15/+4/+6 (promedio +8,4); con 1,4: +3,0; con
  1,2: −4,6. `ModDañoWrestling` del Bardo **1,7 → 1,4** en `datos-editados/Dat/Balance.dat`: el
  Bardo con nudillos queda en 54–73 % sin pociones (antes 60–74 %), a la altura del Clérigo, y
  sigue prefiriendo los nudillos (×1,4 contra ×0,75 con arma). MATRIZ-COMBATE "Después de 2.7".
- **Test**: `formulas_combate::nudillos_paralizan_y_el_bardo_mas` (tasas de 20.000 golpes del
  Guerrero 10,6 % y el Bardo 17,7 % con 100 de Artes a nivel 50, sin opción o sin nudillos nada,
  duración, espera de 2 s, anillo, NPC e inmunes).

## D-412 — Mensaje de la runa y pasajes a Rinkel

- **Runa fuera de zona segura** (`ciudades.rs::mensaje_runa_sin_zona_segura`): con ciudades por
  facción, en vez del texto del VB6 ("debes estar en Zona Segura") dice dónde sí se puede usar:
  las ciudades seguras de su facción y las neutrales (Rinkel, Nueva Esperanza, Tiama...). La regla
  no cambia: vivo, solo en ciudad segura para su bando; muerto, desde cualquier lado. El dueño no
  entendía por qué fallaba (estaba en una ciudad de la República sin ser republicano).
- **Pasajes "X a Rinkel"** (OBJ597, 722, 726, 730, 1008, 1026, 1035, 1044): llevaban al mapa de la
  ciudad (20, 49, 87), que con la reorganización de vendedores (D-3xx) quedó dentro de la casa de
  hechizos. Ahora llevan al Puerto de Rinkel (99, 51, 33), al lado del pirata, como los pasajes al
  resto de los puertos. El original también usaba (20, 49, 87).

## D-414 — El familiar camina detrás del dueño; la runa del staff

- **Familiar** (`ai_npc.rs::seguir_amo`, con `familiares`): no lo seguía y solo aparecía de golpe
  al pasar las 14 baldosas. Tres causas: `FindDirection` no se mueve si la baldosa al este del
  dueño está ocupada (`Rodeado`, rareza del VB6); pedía que el dueño estuviera en su rango de
  visión y visible; y la IA corre cada 380 ms mientras el dueño camina cada 200 ms. Ahora el
  familiar usa `paso_familiar` (eje con más distancia, después el otro, después los
  perpendiculares, sin volver atrás), sigue aunque el dueño esté oculto y da un segundo paso
  por tic si quedó a más de 5 baldosas. Las mascotas comunes siguen como en el VB6.
  Test `familiares::el_familiar_alcanza_al_duenio_caminando`.
- **Runa del staff** (`ciudades.rs::en_zona_segura_runa`): un GM sin facción solo contaba como
  protegido en las ciudades neutrales (en Rinkel funcionaba y en Nix no). Ahora para el staff
  vale cualquier ciudad segura. Test en `ciudades::runa_lleva_al_hogar_elegido`.

## D-415 — Gráficos nuevos: cuerpos recoloreados, casco e íconos (`cliente-editado/`, `ao-recursos::nuevos`)

Pedido del dueño: el equipo nuevo o variante (facciones, Sacro, bajos) no tiene que verse con el
dibujo de otro objeto, y fiel al estilo del juego. Detalle, tablas y números:
[`docs-migracion/GRAFICOS-NUEVOS.md`](docs-migracion/GRAFICOS-NUEVOS.md); para aplicar:
`datos-editados/graficos_nuevos.json`.

- **Método (el dueño vio las dos pruebas)**: cuerpos con recoloreo en código de los cuadros
  originales (4 direcciones, mismos tamaños y desplazamiento de cabeza; brillo normalizado con
  todos los cuadros del cuerpo para que queden coherentes), no con la animación de PixelLab, que
  salía despareja. Íconos: recoloreo del original, y PixelLab (bitforge, recoloreo como imagen
  inicial y el ícono original como estilo) sólo para las tres piezas Sacro de diseño propio. 7
  generaciones de PixelLab (quedan 27 de la prueba). Script: `server-rs/tools/graficos_nuevos/`.
- **27 cuerpos** (483–509): livianas de facción de 1.ª y 2.ª (Armada, Caos, Milicia, altos y bajos;
  apéndice C14), placas de la Milicia de 1.ª y 2.ª (C12/C13), túnica de 2.ª de la Milicia (C13),
  placas de 2.ª de la Armada para bajos (C15), Sacro II y IV livianas y Sacro III túnica con su
  versión para bajos (C2, C3, C4/C9) y Placas Completa +1/+2 (Bajos) (392/393, que usaban el
  cuerpo de la Placas Completa común). **1 casco** (43, Gorro Sacro IV dorado, C5) y **13 íconos**.
- Los gemelos para bajos 356, 369, 518, 1017, 1022 y 1101 ya tenían cuerpo e ícono propios.
- **Formato** (`ao-recursos/src/nuevos.rs`): `graficos-nuevos.txt` acepta animaciones
  (`grh=anim,velocidad,cuadro1,...`); `cuerpos-nuevos.txt` y `cascos-nuevos.txt` agregan registros
  al final de `Init/personajes.ind` y `Init/Cascos.ind` (sin huecos). `ao-publicar
  graficos-nuevos` los aplica con lo demás; el editor de datos los carga en sus buscadores.
  Gráficos 32013–32731: quedan 36 números hasta 32767 para el editor.
- **Pendiente**: aplicar `NumRopaje`/`GrhIndex` en `obj.dat` (24 objetos: 392, 393, 1506, 1507,
  1528, 1529, 1550, 1551, 1571, 1572, 1573, 1579, 1581, 1583, 1588–1593, 1599–1602) y dar de alta
  los objetos Sacro del apéndice C que usan los diseños nuevos. El cliente VB6 no recibe el parche:
  con esos números dibuja el personaje sin cuerpo y el objeto sin ícono (haría falta que el
  servidor le mande el número viejo a quien no es `cliente_nuevo`). Los guardias de facción de
  `NPCs.dat` siguen con sus cuerpos.
- **Tests** (`ao-recursos`): `nuevos::tests::animaciones_y_cuerpos` (lista, `graficos.ind` con
  animación, cuadro inexistente, `personajes.ind` sin huecos) y
  `los_graficos_de_d415_entran_en_el_cliente` (lo de `cliente-editado/` se aplica sobre `Cliente/`
  y cada animación, cuerpo y casco apunta a gráficos que existen).

## D-416 — `/MOD ORO` hasta 90 millones

El VB6 rechaza `/MOD <nick> ORO` con 5 millones o más (Protocol.bas:7941). Hay hechizos que
cuestan 3 millones y el dueño necesita darse más para probar. Con `[compat]
mod_oro_hasta_maxoro` (por defecto sí) acepta de 0 a `MAXORO` (90 millones, Declares.bas:271).
Test `auditoria_paquetes::mod_oro_hasta_maxoro`.

## D-419 — Pociones cada 300 ms

Pedido del dueño ("como está ahora es muy lento"): `IntervaloPociones` de 500 a 300 ms
(`datos-editados/Server.ini`) y el cliente nuevo no manda pociones a menos de 0,3 s
(`app::INTERVALO_POCION`, también el auto-usar de los macros). El cliente VB6 a 125 ms por
doble clic toma una cada 375 ms. Tests de `pociones.rs` actualizados.

## D-420 — Sonido de Curar veneno y efecto de la poción violeta

- `Cliente/Recursos/WAV/87.wav` es una copia exacta del 83 (Ráfaga ígnea), así que "Curar
  veneno" (HECHIZO1, `WAV=87`) sonaba a fuego. CoverAO V0.9 usa `WAV=239`; se cambió en
  `datos-editados/Dat/Hechizos.dat`.
- La poción violeta (con `pocion_violeta_cura_veneno`) ahora muestra el mismo sonido y FX que el
  hechizo "Curar veneno" en lugar del sonido de beber (pedido del dueño). Test en
  `auditoria_items::violeta_cura_veneno_sin_estar_paralizado`.

## D-421 — Ocultarse avisa cada fallo; hombre lobo y Demonio Ryghar

- **Ocultarse (tecla O)**: con poco skill la chance es ~11 % y el "¡No has logrado
  esconderte!" salía una sola vez seguida (`mensaje_unico`), así que la tecla parecía no hacer
  nada. Con `avisos_trabajo` ahora usa `mensaje_trabajo` (se repite cada 3 s).
- **Hombre lobo (NPC616)**: al morir sonaba `SND3=142` (grito de guerra). Ahora los sonidos del
  lobo (`SND1=35`, `SND2=9`) y sin sonido de muerte, como los demás lobos.
- **Demonio Ryghar (NPC596)**: tenía el cuerpo 284 (Lobo Invernal) en los datos originales;
  ahora 365, el del Demonio.

## D-413 — Escalera de tienda 1–40, información de los objetos y armas con golpe 6000+

Pedido del dueño: *"Hay muchos productos con falta de información, de defensa mínima y max,
ataque mínimo y max, qué lvl mínimos necesita y qué level máximo requiere, veo muchas cosas hasta
level 12-16 y saltan directo al 40"*. Detalle completo en `docs-migracion/PLAN-EQUIPAMIENTO.md`
("Escalera de tienda 1–40" y "Cambios de datos (D-413)"); `PROGRESION-CLASES.md` regenerado.

- **Nivel máximo**: no existe. `obj.dat` no tiene ninguna clave de nivel máximo y ni el VB6 ni el
  servidor nuevo la controlan; no se agregó. El cliente nuevo dice "sin nivel máximo".
- **Lo que ve el jugador** (cliente nuevo; el VB6 no cambia): la ayuda de los objetos
  (inventario, tienda, bóveda y taller, `ao-client/src/info_objetos.rs`) muestra siempre el golpe
  mín/máx de armas, flechas y **nudillos** (antes se ocultaba), la defensa de armaduras, cascos,
  escudos y anillos (también "Defensa: 0"), "Nivel: desde N, sin nivel máximo" en todo lo que se
  equipa, "Clases: todas" cuando no hay prohibidas, la raza de la ropa de cuerpo (altas o bajas,
  como `CheckRazaUsaRopa`), el sexo, la facción, la resistencia mágica y el daño mágico
  (`EfectoMagico=14`). `ao-publicar` (`datos_cliente.rs`) agrega a `coverao-datos.json` los campos
  `razas`, `sexo`, `faccion`, `resistencia_magica` y `dano_magico` (se omiten si están vacíos) y
  llama "Casco"/"Escudo" a las armaduras con `SubTipo` 1/2. El editor (`ao-dateditor`) muestra
  en la lista de objetos "tipo · golpe a-b · def a-b · niv N".
- **Escalera de tienda**: para cada arquetipo (pesadas, livianas, túnicas; casco, gorro, escudo;
  armas cuerpo a cuerpo, Gladiador, Clérigo, dagas, báculos, arcos y flechas) hay algo nuevo para
  comprar cada 6 niveles como mucho de 1 a 40, siempre mejor que lo anterior y nunca mejor que el
  Sacro del mismo nivel. Antes: pesadas 20 → 33 → 40, livianas 15 → 40, túnicas 18 → 30 → 40,
  cascos 26 → 40, escudos 15 → 40, dagas 6 → 40, arcos 10 → 40, flechas 1 → 40, báculos 8 → 24 → 40.
  Se usaron objetos existentes (nivel, defensa/golpe, precio, clases) y se crearon 11 con gráficos
  reusados (1603–1613: Cuero Tachonado, Yelmo de Hierro, Yelmo de Acero, Gorro de Hechicería
  (Experto), Daga de Acero, Daga Curva, Báculos de Roble/Rúnico/Cristal DM +2/+3/+5, Arco Largo,
  Arco de Guerra; apéndice C, C16–C26). Los Pantalones Arábicos (y Rojos) quedan para Asesino,
  Ladrón y trabajadores (el Bardo usa túnicas). Espada de Hielo y de Tierra pierden `Congela` y
  `EfectoMagico=11`, que el servidor no implementa. Precios de flechas en escalera ($50–90; la +1
  costaba $3 y la común $40) y Ballesta $2.500.
- **Vendedores** (`NPCs.dat`; todas las listas de ciudad estaban en 25): herreros de armaduras con
  todo el cuerpo y los cascos; herreros de armas con dagas y la escalera cuerpo a cuerpo (las armas
  variadas pasan a la Herrería General 7 de la Arena / avanzadas / Fuerte Arandae); sastres con
  todas las túnicas y gorros (los trajes que no entran, en la Sastrería General 12); Vendedor
  General (80) con escudos, Pantalones, Cuero Tachonado y báculos baratos; Carpintero (44) con
  arcos y flechas; Hechizos de Mago/Nigromante (47/61) con los báculos. Ningún objeto vendido quedó
  sin vendedor salvo el "Hacha" (3, sin `ObjType`).
- **Defensa faltante**: ropa común y de newbie con defensa 0 pasa a 1–2, Nobles 5–6, Sotana
  (Bajos) 3–6, coronas y Gorro de Navidad 1.
- **Golpe absurdo** (pedido del dueño: el báculo DM +20 pegaba 9000): Báculo de Hechicero
  (DM +20) (1147, lo vende el Gran Hechicero Garveloth) tenía `MinHIT/MaxHIT=6000` y la clave mal
  escrita `CuantoAumenta=50`; pasa a los valores de CoverAO V0.9 (17–22, `EfectoMagico=14`,
  `CuantoAumento=20`, `Aura=3`, sonidos, `StaRequerido=30`; sigue sólo para Mago). Se revisó todo
  `obj.dat` (golpe o defensa ≥ 500): Espada de Aire (1192, la suelta el Golem protector del Aire)
  7000 → 20–24 y Espada de Oro (1259, Golem de oro; ninguna clase la usa, como en V0.9)
  15000 → 26–30. No quedan otros.
- **Pendiente**: la ropa de cuerpo de Enano y Gnomo sigue con saltos (pesadas 10 → 25 → 40,
  livianas 10 → 40, túnicas cada 5–10) porque no hay cuerpos cortos de los escalones nuevos ni
  lugar en los vendedores (apéndice C, C7–C11 y C27); la línea de nudillos no se tocó.
- **Tests** (`ao-server/tests/equipamiento.rs`): `la_tienda_mejora_cada_6_niveles_hasta_40`
  (arquetipo × lugar, ventanas de 6 niveles), `la_tienda_nunca_supera_al_sacro_del_mismo_nivel`
  y `todo_lo_del_plan_se_compra_o_se_fabrica` (todo lo que nombra la tabla del plan se vende en
  una ciudad principal o aparece en la lista de fabricación del taller, incluidas las versiones
  para bajos 356, 518, 1017 y 1101 y todo el Sacro). Tests nuevos en `info_objetos.rs`,
  `datos_cliente.rs` y `ao-dateditor/src/store.rs`.

## D-424 — Familiar: todas las criaturas de la clase, cada una con su nivel, y se elige cuál llamar (`[compat] familiares`, C-196)

Pedido del dueño del juego: "Estaría bueno que puedas levear todas las mascotas, y que vos tengas
forma de seleccionar cuál castear" y "que guarde el proceso de cada mascota". Reemplaza la
elección única de D-351 ("no podrá ser cambiado"). Sigue detrás de `[compat] familiares` (es la
misma función: sin la opción no hay familiares).

- **Todas las criaturas**: el personaje tiene todas las de su clase (`tipos_de_clase`), cada una
  con su nivel, experiencia, vida, estado (incapacitada o no) y nombre (`familiares::Progreso`);
  las mejoras se derivan del nivel, así que también son de cada una. Los campos de siempre de
  `Familiar` (`tipo`, `nivel`, `exp`, `min_hp`, `muerto`, `nombre`, `nombre_elegido`) son los de
  la **elegida**; las demás van en `Familiar::otros`. La experiencia va sólo a la que está
  peleando (la única que puede estar en el mundo).
- **Elegir**: `/FAMILIAR ELEGIR n` (número desde 1 en el orden de la clase, o el principio del
  nombre: `ELEGIR ely`); `TIPO` queda como alias; `LISTA` (o `TIPO`/`ELEGIR` sin argumento)
  lista las criaturas con su nombre y nivel y marca la elegida. La elegida es la que llama
  "Llamado al familiar". Si estaba afuera (o acudiendo) se retira primero, salvo en los 5 s
  siguientes a que la golpeen (como `RETIRAR`: "No puedes desinvocar a tu familiar en este
  momento."). Entre dos cambios hay `ESPERA_CAMBIO_MS` = 10 s ("Acabás de cambiar de familiar:
  esperá n segundos.") para no rotar familiares sanos en medio de una pelea; la espera no se
  guarda en el charfile. Elegir la que ya está no cuenta. `NOMBRE` se aplica a la elegida (una
  vez por criatura). `TipoElegido` pasa a significar "ya eligió alguna vez".
- **Veterinaria**: cura y revive a todas (avisa "La Veterinaria también atendió a tus otros
  familiares."). El hechizo de resucitar familiar sigue actuando sobre la elegida.
- **Charfile**: `[FAMILIAR]` sigue igual y guarda la elegida (un servidor anterior lo lee como
  siempre). Sección nueva `[FAMILIARES]` con una clave por criatura, `T<plantilla>=Nivel|Exp|MinHP|Muerto|NombreElegido|Nombre`
  (por ejemplo `T128=21|77|0|1|1|Chispa`); la de `[FAMILIAR]` manda sobre la suya. Un charfile
  de antes (sin `[FAMILIARES]`) pasa su familiar al lugar de esa criatura y las demás empiezan en
  nivel 1 y sanas; entradas rotas se ignoran. Al entrar se normaliza cada una (nivel 1 si no
  tenía, nombre de la criatura si el suyo no vale, vida dentro del máximo de su nivel).
- **Crear personaje** (C-191/C-193, `FamiliarInicial`): pone la criatura elegida al principio y
  su nombre; las demás aparecen al entrar en nivel 1.
- **Protocolo**: `PaqueteExtra::FamiliaresPropios` (ID 252, saludo versión 9:
  `VERSION_CLIENTE_NUEVO` pasa de 8 a 9): la elegida y, por cada criatura, plantilla, nombre,
  cuerpo, cabeza, nivel, experiencia y la del próximo nivel, vida y máxima y estado. Se manda al
  entrar, cuando algo cambia (se compara con lo último mandado) y con `/FAMILIAR`. Los clientes
  nuevos de versión 6..8 siguen recibiendo `FamiliarTipos` y `Familiar`; `FamiliarTipos.puede_elegir`
  ahora es "la clase tiene más de una criatura", así que su botón "Elegir criatura..." (con el
  familiar retirado) también cambia de criatura con `FAMILIAR TIPO n`. El ejecutable VB6 no
  manda `/FAMILIAR` (no lo conoce): sus jugadores llaman a la criatura elegida con el hechizo.

**C-196 (cliente nuevo)**: en el panel del familiar el botón pasa a "Mis familiares..." (con más
de una criatura, también con el familiar afuera); la grilla muestra en cada casilla el retrato, el
nombre que le puso el jugador y una barra de vida con "Nv n · vida/máxima" (o "Incapacitado"),
con borde dorado doble y "Elegido" en la elegida; abajo el nombre, nivel, vida, experiencia y
estado de la marcada, la descripción y sus mejoras **a su propio nivel**, y "Elegir" (deshabilitado
en la elegida) manda `FAMILIAR ELEGIR n`. Con un servidor anterior (sin `FamiliaresPropios`) se
ve y se comporta como antes. Cambios en `familiar.rs` (`TiposFamiliar` guarda también la lista:
`fijar_tipos`/`fijar_propios`) y dos renglones en `juego.rs`.

Tests (`tests/familiares.rs`): `cada_familiar_sube_de_nivel_por_su_cuenta` (subir una no toca a
las otras; cambiar con el familiar afuera lo retira guardando su vida; la elegida aparece con su
nivel y su vida; no se cambia recién golpeada; el nombre es de la elegida),
`cambiar_de_familiar_tiene_espera`, `cada_familiar_se_guarda_al_salir_y_entrar` (guardar → salir
→ entrar → cambiar deja a cada una como estaba, la Veterinaria cura a todas, y un charfile de
antes de D-424 migra), `el_panel_lista_los_familiares_propios` (paquete nuevo, comando del panel,
cliente de versión 8 con el alias `TIPO`, lista por consola); `elegir_la_criatura_y_se_guarda`
reemplaza a `elegir_la_criatura_una_sola_vez_y_se_guarda`. Unitarios
`charfile_con_varias_criaturas` (ao-game), `familiares_propios_ida_y_vuelta` (ao-protocol) y
`habilidades_y_elegir` ampliado (ao-client).

## D-422 — Ninguna criatura aparece encima de un usuario y nadie queda en una pared (`[compat] posiciones_validas`)

Reporte del dueño (staff, Mago Gnomo 50, mapa 833 "Santuario de Éter"): "se me spawneó un bicho
encima, empecé a hacerme click y me movía rápido hasta que quedé fuera del mapa". La captura lo
muestra en 54,23, en el negro de arriba de la sala (la sala va de x 46–55 e y 25–28; todo lo de
y ≤ 24 está bloqueado en `mapa833.csm`).

- **Causa 1, la criatura encima**: `CrearNPC` (MODULO_NPCs.bas:349) pone a las criaturas con
  posición original (`PosOrig=1`, invasiones y el respawn tras un error de la IA) en esa baldosa
  sin mirar si hay alguien parado ahí (`SpawnNpc` y el respawn al azar sí usan
  `ClosestLegalPos`/`LegalPosNPC`). Ahora, si la original no es legal, la legal más cercana; la
  original queda en `orig` para el próximo respawn.
- **Causa 2, "me movía rápido" hasta la pared**: el staff con Shift + click manda
  `WarpChar "YO"` a la baldosa clickeada (como `MainViewPic_Click` del cliente VB6, y en el
  cliente nuevo `click_mundo`). Clickeando el propio personaje se cae en la baldosa de la cabeza,
  una arriba: cada click lo sube una baldosa y `WarpUserChar`/`FindLegalPos` del GM no miran el
  bloqueo, así que atraviesa la pared de la sala y termina en el negro (los mensajes "No puedes
  atacarte a vos mismo." y la info de sí mismo son los clicks sin Shift sobre el mismo lugar). No
  hay ninguna otra ruta del servidor que mueva al usuario sin mirar el bloqueo: `MoveUserChar`
  usa `MoveToLegalPos` y el empuje de `MoveNPCChar` sólo cambia de lugar a un usuario muerto.
- **Arreglo** (`ao-game/src/posiciones.rs`):
  - `WarpUserChar` a una baldosa bloqueada o fuera de los bordes termina en la libre más
    cercana (sin bloqueo, sin otro usuario, sin criatura, sin portal; agua si navega). Cubre
    Shift + click, `/TELEP`, `/IRA`, portales y salidas con destino roto.
  - Al entrar, una posición guardada bloqueada o fuera de los bordes pasa a la libre más
    cercana (antes de `evitar_telefrag`).
  - Cada segundo (`PasarSegundo`), el usuario en una baldosa bloqueada, fuera de los bordes o
    con una criatura encima va a la libre más cercana con un aviso ("Estabas en un lugar
    inválido...").
  - Cliente nuevo (`hud.rs`): Shift + click sobre el propio personaje (su baldosa o la de la
    cabeza) es un click normal, no un warp.
- **Tests** (`ao-server/tests/posiciones_hechizos_npc.rs`): el mapa 833 está bloqueado donde
  quedó el staff; respawn en la posición original con alguien parado (sin la opción, encima,
  como el VB6); seis Shift + click sobre la cabeza desde 51,27 (sin la opción termina en y ≤ 23
  dentro de la pared; con la opción se queda en 51,25); warps a 54,23 y a 1,1; corrección al
  entrar y cada segundo; usuario debajo de una criatura. `gm_a::ira_y_sum_mueven_al_lado` usa
  baldosas bloqueadas del mapa 1 y prueba la cuenta del VB6 sin la opción.

## D-423 — Las criaturas pelean con hechizos de daño y controlan poco (`[compat] hechizos_npc_variados`, `NPCs.dat`)

Reporte del dueño: "todos los bichos casi solo paralizan, tienen que tirar hechizos también,
según su nivel, como pelearían con otro".

- **Causas**:
  - `NpcLanzaUnSpell` (AI_NPC.bas:857) elige al azar entre `Sp1..SpN`. Casi todas las criaturas
    de nivel alto tienen `Paralizar` + un daño (Apocalipsis, Implosión...): la mitad de los turnos
    (1,6 s, `IntervaloNpcPuedeAtacar`) eran parálisis, y si el usuario ya estaba paralizado el
    turno se perdía (no hacía nada y tampoco pegaba). Medusa y Chamán Ártico sólo tenían
    `Paralizar`; Dark Greco gastaba la mitad en Señal a tu mascota y Detectar invisibilidad.
  - `NpcLanzaSpellSobreUser` sólo saca vida a los usuarios comunes y al staff no le muestra
    nada (ni el efecto): probando con un GM se ven sólo las parálisis.
- **Elección** (`ao-game/src/hechizos_npc.rs`): daño es lo normal; control (paralizar,
  inmovilizar, estupidez, bajar atributos) nunca sobre alguien ya paralizado/inmovilizado (o
  estúpido), al menos 3 lanzamientos de daño entre dos controles y, cuando se puede, 1 chance en
  3 (en promedio 1 de cada 6 lanzamientos); nunca curar al enemigo ni tirar hechizos sin efecto.
  Sin nada útil la criatura no gasta el turno (pega si está al lado). Lo mismo contra criaturas
  (guardias contra mascotas). Al staff se le muestra el efecto y "X te lanzó Y (sos staff: no te
  saca vida)".
- **Listas** (`NPCs.dat`, escalera de caza de PLAN-HECHIZOS): Orco brujo 549 (Bomba mágica 5 →
  Saeta ígnea + Proyectil eléctrico), Bruja 550 y Mago protector 551 (Bomba mágica → Misil
  mágico; siguen Paralizar y Tormenta de fuego), Medusa 553 (sólo Paralizar → Descarga eléctrica +
  Paralizar), Chamán Ártico 603 (sólo Paralizar → Misil mágico + Paralizar), Medusa Matriarch 578
  (+ Ráfaga ígnea), Arquero Pirata 567 (HechizoNPCB 90–120 → Flecha de la Guardia 45–60),
  Hechiceros de Fuego 512 y de Agua 610 (Llamarada/Tempestad 100 fijos + Ráfaga ígnea).
- **Daño por segundo** (una acción cada 1,6 s; sin defensa mágica porque ningún objeto de
  `obj.dat` la tiene; la skill Resistencia Mágica saca hasta 25 %). "Vida" = un usuario del mismo
  nivel (MATRIZ-COMBATE-datos: 110–155 a nivel 15, 215–300 a 30, 300–400 a 40, ~380–490 a 50):

  | criatura (vida) | nivel aprox. | hechizos | daño medio/acción | DPS | antes | s para matar sin pociones |
  |---|---|---|---|---|---|---|
  | Orco brujo (1.200) | 10–15 | Saeta, Proy. eléctrico | 14 | 9 | 3 | 10–12 |
  | Mago protector (2.600), Bruja (4.200) | 15–20 | Misil, Tormenta, Paralizar | 26 | 16 | 8 | 7–12 |
  | Chamán Ártico (3.500) | 18–20 | Misil, Paralizar | 25 | 16 | 0 | 9–12 |
  | Medusa (6.000) | 25 | Descarga, Paralizar | 38 | 23 | 0 | 8–11 |
  | Arquero Pirata (9.000) | 25–30 | Flecha de la Guardia | 53 | 33 | 66 | 6–9 |
  | Medusa Matriarch (21.000) | 35 | Tormenta, Ráfaga, Paralizar | 39 | 24 | 10 | 10–15 |
  | Hechiceros Fuego/Agua (28.000) | 35–40 | Llamarada/Tempestad, Ráfaga | 80 | 50 | 63 | 6–8 |
  | Hechicero de Tierra / de Viento (28.000) | 35–40 | Terremoto / Apocalipsis + Paralizar | 63 / 69 | 39 / 43 | 39 / 26 | 7–9 |
  | Profeta, Guardián, Castigador, Asoladores, Vampiro, Garveloth (20.000–150.000) | 40–50 | Apocalipsis, Paralizar | 69 | 43 | 26 | 8–11 |
  | Dracos y dragones (35.000–650.000) | 45–50+ | Hechizo de NPC, Apocalipsis (Gran Dragón Verde: Paralizar, Apocalipsis) | 61 (69) | 38 (43) | 38 (26) | 9–13 |
  | Dark Greco (45.000) | 45 | Implosión, Paralizar | 75 | 47 | 14 | 8–10 |
  | Golem infernal (150.000) | jefe | Apocalipsis | 83 | 52 | 52 | 7–9 |
  | Rey Dragón (350.000/900.000) | jefe | Lamento, Terror, Tornado | 69 | 43 | 13 | 9–11 |

  Con las pociones cada 300 ms (D-419) cualquiera de estos se aguanta; ninguno mata en 2–3 s
  como el Arquero Pirata de antes. "Antes" cuenta la mitad de los turnos perdidos en parálisis.
- **Tests** (`ao-server/tests/posiciones_hechizos_npc.rs`): 600 turnos de la Medusa: ≥ 70 % daño,
  ≤ 25 % control, ≥ 1/12 control, nunca dos controles a menos de 4 lanzamientos (sin la opción,
  ≥ 1/3 parálisis); con el usuario paralizado nunca `ParalizeOK` y siempre daño, y una criatura
  que sólo paraliza no gasta el turno; no cura ni tira hechizos sin efecto; toda criatura hostil
  de `NPCs.dat` con hechizos tiene uno de daño; al staff se le muestra el daño.

## D-417 — `/VELOCIDAD` para el staff (`[compat] velocidad_staff`)

El dueño pidió poder caminar más rápido como staff para probar cosas.

- **Comando** (`ao-game/src/navegacion.rs`, `comando_velocidad`): `/VELOCIDAD x` (la propia) y
  `/VELOCIDAD nick x`; el cliente nuevo manda `/MOD nick VELOCIDAD x` así (no es un `EditChar`
  del VB6). `x` de 0,5 a 4 (acepta `1.5`, `1,5`, `x3`), 1 = normal; sin argumentos dice la
  actual. Sólo staff (`es_gm`: consejero o más) y sólo a staff: a un usuario común le contesta
  "Comando desconocido." y a un GM que quiere acelerar a un usuario común, que no se puede. Va
  por `PaqueteExtraCliente::Comando`, así que el cliente VB6 no lo tiene.
- **Paquete** `PaqueteExtra::VelocidadStaff { centesimas }` (ID 247, versión del saludo 8; D-424
  sube a 9): el multiplicador al cliente nuevo. A un cliente que no lo entiende no se le manda y
  el GM recibe el aviso de que ese cliente no cambia la velocidad.
- **Servidor**: `UserFlags::velocidad_staff` (centésimas, 0 = normal); `ResetUserFlags` la
  vuelve a 0 al salir, así que no se guarda: al volver a entrar se camina a x1 (el cliente
  también vuelve a x1 al recibir `Logged` y al cortarse). El control de velocidad de D-285 ya no
  frena a los GMs (`paso_permitido` sólo controla a `PlayerType::User`), y un usuario común nunca
  puede tener el multiplicador: sus pasos rápidos se siguen rechazando.
- **Cliente** (`mundo.rs`): `Mundo::velocidad_staff` multiplica `velocidad_propia` (cámara y
  animación del propio personaje, también montado); el chequeo de 56 ms entre pasos
  (`hud.rs`) se achica en la misma proporción para que a x4 no limite.
- **Tests**: `reportes_jugadores::velocidad_staff_solo_para_gms` (un usuario no puede ni para sí
  ni para el GM; valores fuera de rango; el GM no acelera a un usuario; el GM sí y le llega el
  paquete; a x2,5 los 60 pasos del GM se aceptan y los del usuario común al mismo ritmo no;
  al salir vuelve a x1), `navegacion::tests_velocidad_staff`, `extra::velocidad_staff` y
  `mundo::velocidad_staff_multiplica` del cliente.

## D-418 — Las ventanas del cliente nuevo ya no traban al abrirse (textos)

"Al abrir los modals a veces se traba y bajan los fps (de 1200 a 300)". Medido con una prueba
nueva (`ao-client/src/bench.rs`: con `COVERAO_BENCH_VENTANAS=1` el cliente entra con un
personaje de mentira, abre cada ventana y mide; corre en Linux con `xvfb-run`), y con callgrind
sobre los cuadros medidos.

- **Lo que no era**: ninguna ventana crea texturas ni reescala imágenes en cada cuadro (contador
  `recursos::TEXTURAS_CREADAS` y `reescalar::REESCALADOS`: 0,000 por cuadro en todas); la
  madera del panel oscuro, el minimapa, el mapa del mundo y las imágenes nítidas ya se hacían
  una vez. Armar las ventanas cuesta 0,02–0,25 ms de CPU por cuadro.
- **El tirón al abrir**: la primera vez que se dibuja una letra a un tamaño nuevo macroquad la
  rasteriza y vuelve a subir *toda* la textura de letras a la placa de video, una vez por cada
  texto que trae letras nuevas: al abrir Opciones eran decenas de subidas en un cuadro (y la
  textura crecía). Ahora (`ui.rs`, `CacheTexto`) la primera vez que se usa una letra a un tamaño
  se rasterizan juntas todas las letras comunes (ASCII y castellano) y hay una sola subida, y
  además se precalientan los tamaños más usados de a uno por cuadro al arrancar
  (`Ui::precalentar_letras`, se rehace si cambia la escala).
- **Texto por cuadro**: medir un texto busca cada letra en dos tablas con SipHash; las listas de
  comercio y bóveda medían cada renglón varias veces por cuadro y `acortar` lo medía una vez por
  letra. Ahora las medidas, los textos acortados y los partidos en líneas se recuerdan (hash de 64
  bits, se vacían a las 4096 entradas). No cambia nada de cómo se ve.
- **Medido** (1280×800, clásica mejorada, instrucciones de callgrind, deterministas):
  - abrir Opciones (sus 10 primeros cuadros): 194 M → 117 M; subidas de la textura de letras
    55 M → 22 M. Abrir el aviso del panel oscuro: 122 M → 88 M.
  - 20 cuadros con la tienda abierta: 262 M → 184 M (las ventanas: 48,8 M → 33,4 M); 20 cuadros
    sin ventanas: 214 M → 151 M (la consola y el HUD también miden textos).
  - tiempo del cuadro más lento al abrir por primera vez (llvmpipe, ruidoso): Opciones 46 → 18
    ms, aviso 52 → 17, Familiar 69 → 13, Panel GM 74 → 30, Amigos 34 → 22.
- **Queda**: la primera vez que se abre una ventana con imagen (tienda, bóveda, estadísticas,
  pantallas de cuenta) se decodifica su `.jpg` y se reescala con Lanczos (~15 ms, una vez por
  tamaño de ventana); el mapa del lugar la primera vez por mapa carga los gráficos de todo el
  mapa (28 texturas, ~200 ms). Se podrían hacer en otro hilo.

## D-425 — Runa desde cualquier ciudad, sin combate en los últimos 10 s

Pedido del dueño: "Desde cualquier ciudad, siempre y cuando no esté peleando o no haya entrado
en combate en los últimos 10 segundos". Con `[compat] runa_cualquier_ciudad` (activo en
`server.toml`):

- Vivo, la runa funciona en cualquier mapa con ciudad de `CiudadesFaccion.dat`, sea de la
  facción que sea (antes, D-412/D-414: sólo las seguras para su bando o las neutrales). Fuera
  de las ciudades sigue sin funcionar vivo; muerto, desde cualquier lugar (al sacerdote).
- `UserFlags::ultimo_combate` guarda el tick del último golpe o hechizo hostil dado o recibido:
  `npc_atacado` (el usuario golpea o hechiza a una criatura), `usuario_atacado_por_usuario`
  (marca a los dos), `npc_ataca_user` y `npc_lanza_spell_sobre_user` (salvo curaciones). Se
  borra al salir del juego.
- Con combate hace menos de 10 s: "No puedes usar la runa en combate. Espera N segundos."
- Prueba: `ciudades::runa_en_cualquier_ciudad_sin_combate_reciente`. La prueba de D-412
  (`runa_lleva_al_hogar_elegido`) corre con la opción apagada.

## D-426 — Invisibilidad arcana de los magos; la común se rompe al lanzar (`[compat] invisibilidad_arcana`)

Pedido del dueño: "La invisibilidad que era solo de magos tenía la ventaja que duraba más y
podías tirar hechizos sin que se deshaga. La de magos debe ser automática, la común normalmente
se tira a uno mismo únicamente pero que se pueda tirar a otros me parece algo raro y copado".
Con `[compat] invisibilidad_arcana` (activo por defecto; en `server.toml` comentada):

- **Hechizo 102 "Invisibilidad arcana"** (lugar libre de `Hechizos.dat`; `Tipo=2`, `Target=1`,
  `MinSkill=90` = nivel 36 del mago, 800 de maná, 100 de energía, mismo sonido y FX que la
  común). Claves nuevas que el VB6 no lee: `InvisibilidadArcana=1` y `AutoLanzar=1` (la de V0.9,
  Declares.bas:765 / FileIO.bas:367, que los datos ya tenían en las metamorfosis).
- **Automática**: como `HandleCastSpell` de V0.9 (Protocol.bas:2185), un hechizo `AutoLanzar`
  se lanza sobre uno mismo apenas se elige. Los dos clientes mandan `CastSpell` + `Work` de
  magia al apretar "Lanzar"; `HandleWork` lo lanza ahí (mapa sin magia e intervalos como el clic
  de magia) en vez de mandar `WorkRequestTarget`, así que el cliente nuevo no queda esperando un
  clic y no hizo falta tocarlo. Si llega igual un clic con un `AutoLanzar` elegido, va sobre uno
  mismo. Vale para todos los `AutoLanzar=1`: las metamorfosis del druida (que ya iban siempre
  sobre uno mismo) también se lanzan sin clic, como en V0.9.
- **Dura el doble**: `IntervaloInvisible × 2` pasos del timer de usuarios (500 → 1000 con el
  `Server.ini` desplegado). `UserFlags::invisible_arcana` marca cuál tiene; la arcana arranca el
  contador de cero (la común sigue sin reiniciarlo, como el VB6).
- **Lanzar hechizos**: la arcana no se rompe; la **común (14) se rompe** al lanzar cualquier
  hechizo que gaste maná o energía y no sea de invisibilidad ("¡Has vuelto a ser visible!" +
  `SetInvisible` al área). Volver a tirarse invisibilidad no la rompe. La común se sigue
  pudiendo tirar a otros.
- **Golpear o disparar** (cuerpo a cuerpo, arco, arrojadizas: `usuario_ataca_npc` /
  `usuario_ataca_usuario` después de `PuedeAtacar`) rompe **cualquiera** de las dos, como el
  `UsuarioAtacaNpc` de V0.9 (SistemaCombate.bas:898). Decisión: la ventaja del mago es lanzar
  hechizos sin que se deshaga, no pegar invisible. `/INVISIBLE` de los GMs no se toca.
- Sin la opción, como el VB6: ni lanzar ni atacar rompen la invisibilidad, la 102 dura lo mismo
  que la común y pide objetivo como cualquier hechizo.
- **Pergamino 1614 "Invisibilidad arcana (Magos)"** (`obj.dat`, `NumOBJs` 1613 → 1614):
  $450.000, gráfico del de Invisibilidad, `CP1..CP17` con todas las clases menos el mago (como
  "Lamento de la Banshee (Magos)": sólo el mago lo aprende con las dos formas de leer las
  clases). Lo vende **Hechizos de Mago** (NPC 47, `Obj19`, `NROITEMS` 18 → 19).
- `ao-dateditor` conoce las dos claves nuevas; `PROGRESION-CLASES.md` (mago 36–37) y
  `AUDITORIA-HECHIZOS.md` actualizados. El cliente nuevo muestra el pergamino en la tienda con
  el nombre del hechizo (`ao-publicar` lo arma de los datos) y la descripción del hechizo llega
  por `SpellInfo` del servidor.
- Prueba: `tests/invisibilidad_arcana.rs` (se lanza sola sin pedir objetivo, dura el doble,
  lanzar no rompe la arcana y sí la común, sin la opción no la rompe, la común se tira a otro,
  golpear la rompe, el pergamino es sólo de magos, se aprende y lo vende Hechizos de Mago).

## C-197 — El familiar pasa de Estadísticas a un botón del Menú

Pedido del dueño: "En el menú de estadísticas sigue estando la sección de familiar y no tiene
info. Me gustaría que esa sección esté como botón en el desplegable de MENU".

- **Estadísticas** (`frmEstadisticas`, clásica): la caja "Familiar o Mascota / No Disponible"
  estaba dibujada en `estisticas.jpg` y nunca mostró nada. Ahora se usa una `estisticas.jpg`
  incrustada (`assets/clasica/`, como las de C-195) sin esa caja: la de Estadísticas se ensancha
  hasta el borde derecho (se borra el marco del medio y se completa el de arriba y el de abajo)
  y sus textos ("Estadísticas", "Caídas en batalla", "Criaturas aniquiladas") quedan centrados;
  el número de criaturas aniquiladas se movió al centro nuevo (x 287,5). La de `Interfaces/` no
  se toca (el cliente viejo la sigue usando).
- **Menú** (la pestaña Menú del panel de la derecha): `menu.jpg` incrustada con los seis botones
  dibujados un poco más juntos (paso de 33 píxeles en vez de 39) y uno nuevo, **Familiar**, entre
  Estadísticas y Clanes, con el mismo recuadro y letra oscura con halo (Almendra SC, la de C-195).
  `clasica_menu` usa `FILAS_MENU` y `BOTONES_MENU` (`clasica.rs`); Familiar abre el panel
  (`abrir_familiar`, que pide `/FAMILIAR` al servidor) y otro clic lo cierra. En la interfaz nueva
  (`hud.rs`) Familiar comparte la fila con Opciones.
- **Panel del familiar** (`familiar.rs`): en vez de un panel vacío muestra un aviso
  (`aviso_sin_familiar`): "Consultando a tu familiar..." mientras no llegó `PaqueteExtra::Familiar`,
  "No hay datos del familiar" si a los 3 s no llegó (servidor sin `[compat] familiares`), y
  "Sin familiar" con la explicación ("Tu clase (Guerrero) no tiene familiar. Lo tienen los magos,
  clérigos, bardos, nigromantes, druidas y cazadores.") si el servidor dice `SIN_FAMILIAR`.
- Las dos imágenes se rehacen con `assets/clasica/logo/menu_familiar.py CARPETA_INTERFACES`
  (Pillow, numpy y OpenCV: los botones viejos se recortan y se pegan en las filas nuevas; los
  textos de la caja del familiar se tapan con paisaje de la misma caja por clonado de Poisson).
- Test: `familiar::aviso_sin_familiar_c197`; `incrustadas_se_decodifican` incluye las dos nuevas.

## D-427 — Acomodar el inventario y la bóveda arrastrando (`MoverObjeto`, `[compat] mover_objetos`)

Pedido del dueño: "no se pueden arrastrar items en el inventario para acomodarlos, deberia
poderse [...] que puedan arrastrarse items del inventario a la boveda cuando lo abris". El VB6 de
CoverAO no tiene `MoverItem`/`DragInventory` (está en AO posteriores); lo sumamos sólo para el
cliente nuevo y sin tocar el protocolo del VB6:

- **Paquete extra del cliente `MoverObjeto { lugar, desde, hasta }`** (`ID_CLI_MOVER_OBJETO =
  248`, tres bytes; `lugar_objeto::INVENTARIO = 0`, `BOVEDA = 1`; slots desde 1). Lo acepta una
  conexión con saludo ≥ `PaqueteExtraCliente::VERSION_MOVER_OBJETO` = 10:
  `VERSION_CLIENTE_NUEVO` pasa de 9 a 10.
- `ao-game/src/mover_objetos.rs`: `intercambiar_inventario` cambia de lugar los dos slots (o
  mueve a uno vacío) y **los índices de lo equipado siguen al objeto** (arma, escudo, casco,
  armadura, nudillos, munición, anillo, barco, montura); `flags.target_obj_inv_slot` también.
  `World::mover_objeto` valida: opción activa, versión del cliente, logueado, slots en rango
  (`MAX_INVENTORY_SLOTS` / `MAX_BANCOINVENTORY_SLOTS`, nada fijo) y distintos. En el inventario
  no se puede mientras se comercia con un NPC o con otro usuario ("No podés acomodar el
  inventario mientras comerciás.", y se reenvían los dos slots para que el cliente vuelva a como
  estaba); **sí con la bóveda abierta**. La bóveda sólo se acomoda con la bóveda abierta
  (`boveda_abierta`: comerciando, sin comercio con usuario y con un banquero de target). Se
  mandan `ChangeInventorySlot`/`ChangeBankSlot` de los dos slots. El orden queda en el charfile
  al guardar como cualquier cambio de inventario.
- `[compat] mover_objetos` (por defecto activo; `GameOptions::mover_objetos` en falso para los
  tests viejos; línea comentada en `deploy/server.toml`). Apagado, el paquete se ignora.
- Depositar y retirar arrastrando usan los `BankDeposit`/`BankExtractItem` de siempre.
- Tests: `mover_objetos::tests::intercambia_con_lo_equipado`;
  `ao-server/tests/mover_objetos.rs` (equipado sigue equipado y el orden sobrevive a salir y
  volver a entrar; no se mueve comerciando ni con la opción apagada ni fuera de rango; acomodar la
  bóveda y el inventario con la bóveda abierta y depositar después); ida y vuelta del paquete en
  `extra.rs`.

## C-198 — Skills cómodos, arrastrar objetos, bóveda en grilla, cantidades rápidas y flechas en las listas

Pedido del dueño: "en estadisticas la asignacion de skills funciona feo, los clicks no estan
exactamente sobre los botones, son espacios muy chicos. La boveda deberia ser como un
inventario grande [...] que en los mercaderes y en todos lados haya accesos rapidos a compra en
cantidad, por ejemplo 10-100-1000". Más: flechas arriba/abajo y Enter en las listas de los
mercaderes, la bóveda y los oficios.

- **Estadísticas (clásica)**: las flechitas de la imagen (13×7) se tapan con un botón "+" de
  20×14 lógicos (escala con la interfaz) a la derecha del número y, con puntos sin guardar en
  ese skill, un "−" igual a la izquierda al pasar por el renglón. El área de clic es justo lo
  dibujado (`botones_skill`, sin pisarse con el renglón vecino ni la otra columna). Shift: de a
  10; mantener apretado repite (0,4 s y después cada 0,05 s); ruedita y clic derecho en el
  renglón también. Test `tests_skills::botones_de_skills_grandes_y_sin_pisarse`.
- **Arrastrar objetos** (`arrastre.rs`, generaliza el arrastre de hechizos a la barra de
  atajos): en el inventario del HUD (clásica y nueva) se arrastra a otro slot para acomodar
  (`MoverObjeto`, D-427; se ve al instante y el servidor confirma); un clic sin mover sigue
  eligiendo/usando como antes. Mientras se comercia no se acomoda (aviso en consola). Las
  casillas destino se marcan en verde; la ventana de arriba tapa a las de abajo
  (`buscar_destino`). Nada depende de 25/36 slots: las grillas salen de `celdas_grilla(área, n,
  lado)` con las constantes de slots.
- **Bóveda como inventario grande (clásica)**: la ventana de la bóveda dibuja **todos** los
  slots de la bóveda en grilla (casillas de 33 px con la cantidad en la esquina) a la izquierda
  y el inventario en grilla a la derecha, con una ayuda abajo. Inventario → bóveda deposita,
  bóveda → inventario retira (si hay más de uno pregunta cuántos con un cuadro chico con
  cantidades rápidas; Shift: todo), dentro de cada grilla acomoda. Siguen los botones
  Retirar/Depositar, el doble clic y el oro. La interfaz nueva mantiene sus listas con flechas,
  Enter y cantidades rápidas.
- **Cantidades rápidas** (`cantidad_rapida.rs`): botones 1 / 10 / 100 / 1000 / Máx que ponen la
  cantidad, acotada a lo posible (`acotar`, `max_compra`: oro, stock, pila de 10.000) en:
  comercio con NPC (una tira "Cantidad rápida:" debajo de la ventana clásica), bóveda, tirar
  objetos y oro (oro hasta 100.000), comercio entre usuarios y herrería/carpintería/oficios
  (1/10/100, hasta 999, sin Máx). Tests `acota_a_lo_posible`, `compra_maxima_con_el_oro`.
- **Flechas y Enter** (`navegar.rs`): con la ventana arriba de todo, sin escribir en el chat
  ni modales, ↑/↓ mueven la elección (con repetición y scroll para que se vea) en comercio,
  bóveda (también ←/→ en las grillas) y oficios; Enter compra / vende / retira / deposita /
  fabrica según la lista elegida, sin abrir el chat. Caminar con flechas queda bloqueado sólo
  mientras una ventana de oficio está arriba.
- Modo demo para mirar ventanas sin servidor (`COVERAO_DEMO=1`, órdenes por archivo en
  `COVERAO_DEMO_ORDENES`: `tienda`, `boveda`, `herrero`, `carpintero`, `comercio`, `est`,
  `skills N`, `cerrar`, `captura RUTA`), reusando el personaje inventado de `bench.rs`.
- Tests: `arrastre::tests::*` (qué hace cada soltada, lo tapado, grillas enteras a la vista,
  intercambiar sigue a la elegida), `navegar::tests::*`.

## D-428 — El skill Comercio sube más seguido (`[compat] comercio_sube_rapido`)

Pedido del dueño: "el comercio no sube al comprar o tiene una cuota muy baja". Sube, pero como
en el VB6: `SubirSkill` una vez por compra o venta (Comercio.bas:194) con 1 en 25–50 según el
nivel, sin importar la cantidad. Con la opción la chance de Comercio es 5 veces mayor (1 en 5–10;
mínimo 7 porque el sorteo pide sacar un 7). El tope por nivel (`level_skill`: 3 en el nivel 1, 100
en el 40) no cambia. Prueba: `auditoria_items::comercio_sube_mas_seguido`.

## C-199 — "Guía de mi clase" dentro del juego (generada de los datos)

Pedido del dueño: ver en el juego la progresión de la clase del personaje (lo mismo que
`docs-migracion/GUIA-PROGRESION.pdf`): para su nivel y los siguientes, qué equipo comprar o
fabricar y qué hechizos comprar, dónde y a qué precio.

- **Datos, no código**: `server-rs/tools/guia_datos.py --json SALIDA` (sólo biblioteca estándar)
  arma `Init/coverao-guia.json` con la misma lógica del PDF (`Servidor/` con `datos-editados/`
  encima): por clase, los niveles 1 a 50 (vida, maná, tope de skills, lo mejor de cada ranura,
  qué cambia, hechizos nuevos con su pergamino e hitos: "Primer equipo Sacro I (fabricado,
  opcional)", "Nuevos hechizos de caza: …", "Podés enlistarte: …", ropa de facción, skills a
  100), los objetos que nombra (ícono, nivel, tramo, golpe/defensa/RM, precio y fuentes: tienda
  con sus ciudades, oficio con skill y materiales, facción, misión) y los hechizos (efecto, maná,
  skill). Determinista (todo ordenado). Si se agregan objetos u hechizos a los datos, la guía
  cambia sola con el próximo parche. `nombre_vendedor` y `version_bajos` pasaron de
  `guia_pdf.py` a `guia_datos.py` (los usan los dos).
- **Tienda primero, Sacro como alternativa** (aclaración del dueño): `progresion()` es ahora lo
  mejor que se **compra** (tienda, facción o misión; lo fabricado sólo si la ranura no tiene nada
  comprable) y la nueva `progresion_fabricada()` da, desde el nivel 30, lo mejor fabricado
  (Sacro) cuando le gana a lo de tienda. El cliente lo muestra como "o fabricado · Sacro I" con
  "Fabricado: Sastrería (skill 90), o comprado a un artesano"; el PDF, como filas "· o
  fabricado". Los objetos nuevos de tienda que se agreguen para 30–40 entran solos.
- **Pipeline**: el paso "Armar actualizaciones del cliente" corre
  `python tools/guia_datos.py --json ../cliente-publicar/Init/coverao-guia.json` (con
  `PYTHONHASHSEED=0`) antes de `ao-publicar armar`, así viaja en el parche firmado; si falla,
  queda un aviso y el cliente sigue con la guía que tenía.
- **Ventana** (`ao-client/src/guia_clase.rs`, panel oscuro, las dos interfaces): clase · nivel ·
  raza (con < / > para mirar otras clases y "Mi clase" para volver), vida/maná/skills del nivel,
  "Lo mejor para el nivel N" por ranura (borde verde si lo tiene equipado), y la lista por nivel
  con los hitos y cada cosa nueva: ícono, nombre, niveles en que conviene ("niv. 30–34"), precio
  y dónde; los hechizos marcan "ya lo sabés", el equipo "equipado" / "lo tenés". Ayuda al pasar
  el mouse con todas las fuentes y materiales. Enano y Gnomo ven la ropa "(Bajos)" (casilla
  "Bajos" para cambiar). ↑/↓, RePág/AvPág y la ruedita mueven la lista (las flechas no caminan
  con la guía arriba), Inicio vuelve al nivel del personaje, Escape cierra. La clase y la raza
  llegan con `MiniStats` (se piden al abrir si todavía no vinieron).
- **Dónde se abre**: pestaña Menú de la clásica, botón nuevo "Guía de clase" (`menu.jpg`
  regenerado con `assets/clasica/logo/menu_familiar.py`: ocho botones a 29 píxeles de paso,
  `FILAS_MENU`), botón "Guía" al lado de "Salir" en la interfaz nueva, y `/GUIA`.
- Modo demo: orden `guia CLASE RAZA NIVEL` (`bench.rs`).
- Tests: `guia_clase::tests::guia_generada_de_los_datos` corre el generador (si hay `python3` y
  `Servidor/`) y verifica las 18 clases, los niveles 1 a 50, que todo lo nombrado existe, que
  hasta el 40 lo principal no es Sacro y que la alternativa fabricada es Sacro/fabricado desde el
  30; más `filas_por_nivel_con_altos_o_bajos`, `ciudades_y_razas`,
  `scroll_maximo_deja_ver_las_ultimas`.
- Pendiente: regenerar `docs-migracion/GUIA-PROGRESION.pdf` con `guia_pdf.py` (con imágenes)
  para que el PDF publicado muestre el Sacro como alternativa.

## D-432 — Progresión lenta: un hechizo de caza nuevo cada 3–5 niveles (`Reemplaza=`)

Pedido del dueño: *"siento que le faltan muchos entremedio, la idea es que el juego sea de
progreso lento, que cueste subir de nivel, y eso genera que de level 12 a 40 solo haya 4 spells
de mejoras"*; y *"que las armaduras se tengan que cambiar cada 3-5 niveles, al igual que los
hechizos"*. La curva de experiencia no cambia. Plan completo en
`docs-migracion/PLAN-PROGRESION-LENTA.md`.

- **Escalera de caza** (`Target=2`, sólo criaturas): cada clase de magia pura tiene un hechizo
  propio a los 16, 24, 27, 34 y 38 (Mago 103–107: Dardo de escarcha, Esfera de relámpagos,
  Llamarada arcana, Cometa de hielo, Haz arcano; Nigromante 108–112; Druida 113–117; Clérigo
  118–120, 129, 130; Bardo 131–135), y Paladín (149, 138, 139, 151) y Asesino (150, 140, 141,
  152) a los 16, 25, 35 y 40. Después del 40, dos generales para todos: Estallido elemental
  (136, nivel 43) y Furia de los elementos (137, nivel 47). Con los de antes (5, 9, 12, 20, 30)
  queda un escalón cada 3–5 niveles de 1 a 50, cada uno con más daño y rindiendo igual o más por
  punto de maná. A su nivel alcanzan para 15 lanzamientos o más con el maná lleno (Int 18) en las
  clases de magia y 8 o más en las híbridas; la energía que piden se recupera entre lanzamiento y
  lanzamiento.
- **Pelea** (`Target=3`): uno por clase, más despacio: Lanza de hielo (142), Garra de la muerte
  (143), Zarzas desgarradoras (144), Ira divina (145), Alarido de la sirena (146) al 25, Martillo
  de luz (147, Paladín, 26) y Puñal de las sombras (148, Asesino, 34). Pegan más que Descarga
  eléctrica por lanzamiento pero vacían el maná, así que la matriz de combate no cambia de
  elección.
- Ráfaga ígnea (94): maná 60 → 55, para que el escalón de 30 no rinda menos que el de 27.
- **`Reemplaza=`** (clave nueva de `Hechizos.dat`, lista de índices; `ao-data` `Hechizo::reemplaza`,
  editor `campos.rs`): al aprender un hechizo se reemplaza en su mismo lugar del libro el que
  reemplaza (en cadena, transitivo; los otros de la cadena se borran); si ya se conoce uno que lo
  reemplaza, no se aprende ("Ya conocés un hechizo mejor que reemplaza a éste.") y el pergamino no
  se gasta. `ao-game` `inv.rs`: `reemplazados_por`, `aprender_reemplazando`.
- Pergaminos 1719–1760 (nombre con la clase entre paréntesis, `CP` del resto de las clases,
  `MinELV`, precio de $35.000 a $3.000.000), vendidos por Hechizos de Mago (47), de Nigromante (61),
  de Druida (104), de Clérigo (154), de Bardo (157), de Paladín (156) y Generales (51, también los
  del Asesino). Para hacer lugar (25 por vendedor): los báculos 1251, 400, 1248, 1252, 1609–1611
  salen del 47 (siguen en las armerías) y 589, 1109, 1168 pasan del 104 al 46.
- Gráficos y sonidos reutilizados de hechizos parecidos (sin gráficos nuevos).
- Tests: `auditoria_hechizos.rs` (`escalera_de_caza_cada_5_niveles_hasta_50`,
  `los_escalones_de_caza_nuevos_rinden_y_se_venden`, `los_hechizos_de_pelea_no_cambian_la_matriz`,
  `reemplaza_apunta_a_escalones_peores`) y `mejora_hechizos.rs` (nuevo, 4 tests).

## D-433 — Progresión lenta: equipo nuevo cada 3–5 niveles y Sacro intermedio

Mismo pedido que D-432. Antes la tienda daba algo nuevo cada 5–6 niveles (D-413). Ahora:

- **Tienda (1–40)**: 74 objetos nuevos (1615–1688, con versión para bajos de cada cuerpo): cuerpos
  pesados (Cota de Mallas Reforzada 13, Cota de Escamas 18, Coraza de Hierro 23, Placas Pavonada
  28, Templada 33, de la Guardia 38), livianos (Cuero Reforzado 23, Merodeador 28, Acechador 33,
  Armadura de Sombras 38), túnicas (Novicio 9, Peregrino 23, Seda Lunar 28, Erudito 33, Sabio 38),
  cascos (9, 16, 21, 27, 33, 38), gorros (9, 16, 21, 27, 33, 38), escudos (9, 16, 21, 27, 33, 38),
  mazas/espadas/hachas (12, 17, 23, 28, 33, 38), dagas (9, 16, 21, 27, 33, 38), báculos (9, 16,
  21, 27 DM +1, 33 DM +3, 38 DM +4), arcos (13, 19, 25, 31, 37) y flechas (9, 15, 21). Más las
  versiones para bajos de la Armadura de Cuero Endurecido, la Túnica Ceremonial y la Túnica
  Infernal (1761–1763), que no tenían. Retoques: 569 golpe máx. 20, 403 16–22, 1246 17–22, 1247
  máx. 23, 984 18–22, 905 18–25.
- **Cuatro NPCs nuevos en las 11 ciudades principales** (193 Armero del Gremio: armaduras, cascos
  y gorros; 194 Sastre del Gremio: túnicas y cueros; 195 Herrero de Armas del Gremio: armas y
  escudos; 196 Arquero del Gremio: arcos y flechas), parados al lado de los vendedores de
  referencia (mapas 1, 20, 34, 59, 62, 112, 151, 180, 184, 194, 218).
- **Sacro intermedio (30–50, sólo fabricado)**: 30 objetos (1689–1718): dagas (35, 40), mazas
  (40, 45), báculos (DM +11 al 40, +12 al 45), cuerpos livianos (35, 40), pesados (38, 42),
  túnicas (35, 45), mantos de druida (35, 40), cascos (33, 41, 46), gorro (35), escudos (38, 43,
  47, 48), con sus versiones para bajos. Recetas en `ArmasHerrero.dat`, `ArmadurasHerrero.dat` y
  `ObjSastre.dat` (marca `' D-433: Sacro intermedio`). Ningún NPC los vende.
- Gráficos: todos reutilizados de objetos parecidos (no se generó ninguno; PixelLab no se usó).
- Tests (`equipamiento.rs`): `la_tienda_mejora_cada_5_niveles_hasta_40` (antes cada 6),
  `con_lo_fabricado_mejora_cada_5_niveles_hasta_50`,
  `el_equipo_de_la_progresion_lenta_se_compra_o_se_fabrica`, `el_sacro_no_lo_vende_ningun_npc`,
  `los_bajos_tambien_mejoran_la_ropa_cada_5_niveles_hasta_40`, `imprimir_escaleras` (ignorado);
  `oficios_v09.rs`: la sastrería tiene 31 recetas (antes 22).
- Docs: `PLAN-PROGRESION-LENTA.md` (nuevo), notas en `PLAN-EQUIPAMIENTO.md`, `PLAN-HECHIZOS.md` y
  `AUDITORIA-HECHIZOS.md`, tablas de `PROGRESION-CLASES.md` y `GUIA-PROGRESION.pdf` regenerados.

## D-429 — El familiar ataca lo que ataca el dueño (`[compat] familiar_sigue_objetivo`)

Reporte del dueño: "la mascota no toma bien los objetivos a cuál hacerles daño; cuando tiro
Apocalipsis a veces le pega a 2 NPCs al mismo tiempo". Tres causas:

- **Prioridad al revés**: el familiar libre iba primero contra la criatura que atacaba al dueño y
  recién después contra la que el dueño atacaba. Con la opción va primero contra la que ataca el
  dueño (`npc_atacado`) y se queda con ella hasta que muere o se va (como antes, no cambia de
  objetivo mientras pelea).
- **El área lo desviaba**: Apocalipsis tiene `HechizoDeArea=1`/`AreaEfecto=4` en `Hechizos.dat`
  (también el `Servidor/Dat` de este repo; el VB6 no leía el campo y era de un objetivo; en V0.9
  el 25 no tiene área). Desde D-145 pega a todas las criaturas a 2 baldosas de la elegida: eso es
  "le pega a 2 NPCs". Además, cada criatura tocada pasaba por `NPCAtacado` y la última quedaba
  como `npc_atacado`, así que el familiar iba contra la del costado. Con la opción, al terminar el
  área la atacada es la elegida. **Pendiente de datos** (no se tocó `datos-editados`): para que
  Apocalipsis sea de un objetivo como en el CoverAO original, sacar `HechizoDeArea=1` y
  `AreaEfecto=4` del `[HECHIZO25]` y cambiar su `Desc` ("Causa 80 a 85 puntos de daño."). La
  tormenta del elemental de fuego familiar (área propia, D-351) también puede verse como "dos a la
  vez".
- **Índices reusados**: al morir un NPC sólo se soltaban las mascotas del que lo mató; el
  familiar (y las mascotas de otros) seguían con `target_npc` apuntando al índice, que el respawn
  reusa enseguida: salían a perseguir a la criatura nueva. Con la opción, `QuitarNPC` suelta ese
  objetivo en todos los NPCs (las mascotas vuelven con su amo).

Prueba: `invocaciones_y_golpes.rs` (`el_familiar_ataca_lo_que_ataca_el_duenio`,
`el_familiar_no_persigue_al_que_reaparece_en_el_indice_del_muerto`,
`apocalipsis_y_el_objetivo_del_familiar`; reproducen cada bug con la opción apagada).

## D-430 — Invocaciones con tiempo de casteo, duración y espera tras morir (`[compat] invocaciones_con_tiempos`)

Pedido del dueño: "no tiene cds para castear invocaciones, lo que provoca que pueda castear un
montón juntas; tienen que tener una duración y un tiempo de casteo, subirle al de la mascota a 5
segundos y el de las invocaciones a 3, con máxima duración de 60 segundos, y una vez que muere
tiene que esperar 15 segundos para volver a castear una invocación". `ao-game/src/invocaciones.rs`:

- **Casteo**: el llamado al familiar tarda 5 s (antes 3) y las invocaciones (`Tipo=4`:
  elementales, Implorar ayuda, Sirviente invisible, esqueletos...) 3 s (antes instantáneas).
  Moverse, recibir daño o morir las cortan, como el llamado al familiar. Las palabras mágicas se
  dicen al empezar y el maná se cobra al terminar (si ya no alcanza, no sale).
- **Sin encadenar**: mientras invoca no puede empezar otra ("Ya estás invocando.") y entre el
  comienzo de una y el de la siguiente pasa al menos su tiempo, también si se cortó ("Debes
  esperar N segundos para volver a invocar."). Con el máximo de mascotas (3) ni empieza ("No
  puedes controlar más criaturas.").
- **Duración**: cada criatura invocada dura 60 s por reloj y se desvanece ("Tu X se desvanece.");
  reemplaza el `TiempoExistencia` de `IntervaloInvocacion` (1001 tics de 40 ms ≈ 40 s, que sólo
  corrían con el dueño vivo). Desvanecerse no cuenta como muerte.
- **Muerte**: si matan una invocación o el familiar, el dueño espera 15 s para invocar cualquier
  cosa (criaturas o familiar): "X murió: debes esperar 15 segundos para volver a invocar.".

Prueba: `invocaciones_y_golpes.rs` (`el_llamado_al_familiar_tarda_5_segundos`,
`invocar_tarda_3_segundos_y_no_se_encadena`, `sin_la_opcion_invocar_es_instantaneo`,
`las_invocaciones_duran_60_segundos`, `si_matan_la_invocacion_hay_que_esperar_15_segundos`,
`si_matan_al_familiar_hay_que_esperar_15_segundos`).

## D-431 — Un NPC no pega dos veces seguidas (`[compat] npc_golpe_sin_doble`)

Reporte del dueño: "hay NPCs que vienen a hitear, se buggean y hitean 2 seguidos". Causa:
`npcataca_Timer` (cada `IntervaloNpcPuedeAtacar` = 1600 ms) pone `CanAttack = 1` a todos los NPCs
a la vez y la IA corre cada `IntervaloNpcAI` = 380 ms; un NPC que llega al lado y pega justo antes
del reinicio vuelve a pegar en el tic siguiente de la IA (380 ms después). Con la opción cada NPC
anota cuándo pegó o tiró un hechizo y sólo se habilita cuando pasó su intervalo desde ese
momento (lo habilita la IA o el timer, lo que llegue primero). Los golpes quedan cada 1600 ms
como mínimo; como la IA corre cada 380 ms, en la práctica cada 1900 ms (antes 1520–1900, con
dobles de 380).

Prueba: `invocaciones_y_golpes.rs::un_npc_no_pega_dos_veces_seguidas` (un zombie al lado durante
60 s; con la opción apagada reproduce el golpe doble de 380 ms). `guardias.rs`: como cada guardia
cuenta su intervalo y ya no esperan juntos al reinicio global, dos guardias contra el mago 40
intercalan los golpes y el segundo turno llega a los 2,3–2,7 s (antes 3,0–3,4): el piso de
`un_nivel_40_con_equipo_de_tienda_da_pelea` baja a 2 s. `familiares.rs`, `mascotas.rs` y
`hechizos_por_clase::todos_los_hechizos_de_cada_clase` siguen probando el llamado de 3 s, el
`TiempoInvocacion` por tics y las invocaciones al instante con `invocaciones_con_tiempos = false`.

## D-434 — Set Glacial: los gráficos de la prueba de PixelLab como Sacro de nivel 43

Pedido del dueño al ver la prueba de PixelLab (armadura, espada y efecto de hielo): *"quedó muy
buena, hay que darle nombre, estadísticas y todo"*.

- **Armadura de Escamas Glaciales** (1764, cuerpo 510, ícono 23865) y **(Bajos)** (1765, cuerpo
  511): Asesino y Ladrón, nivel 43, defensa 42–45, $3.000 de venta al NPC. Se cose: sastrería 97
  con 1000 pieles de lobo, 500 de oso pardo y 700 de oso polar (`ObjSastre.dat`, 33 recetas). Va
  entre la Armadura de Cuero de Wyvern (40, 41–44) y la de Cuero Endurecido (RM +10) (45, 42–46 y
  resistencia mágica): la escalera fabricada de Asesino y Ladrón queda 30 35 40 **43** 45.
- **Espada Glacial** (1766, arma 33 en la mano, ícono 23866): Guerrero, Gladiador, Paladín,
  Mercenario, Asesino y Ladrón, nivel 43, golpe 21–26, $3.500. La forja el herrero: herrería 98
  con 450 hierro, 400 plata y 200 oro (`ArmasHerrero.dat`, 35). Entre la Maza Sagrada (40, 20–25)
  y el Martillo del Juicio (45, 22–27): escalón 43 en la escalera fabricada de cuerpo a cuerpo.
  Sin efecto especial (el servidor no implementa armas que congelen).
- Las dos son **Sacro** (sólo fabricadas, ningún NPC las vende): mejoran a lo de tienda y al Sacro
  anterior sin pasar al siguiente, así que no se rompe ninguna escalera. Las tres tienen `Texto=`
  (la ayuda del objeto en el cliente).
- **Cuerpo corto 511** sin PixelLab: recoloreo del cuerpo 254 (el de la Armadura de Cuero
  Endurecido (Bajos), corto del 281 del que salió el 510) con la paleta del 510 y mangas azul
  noche (`server-rs/tools/graficos_nuevos/glacial_bajos.py`): `cliente-editado/Graficos/19147.bmp`,
  gráficos 23867–23892 en el mismo hueco de la prueba, `cuerpos-nuevos.txt`.
- **Estallido Glacial** (FX 55): **Cometa de hielo** (106, caza del Mago, nivel 34) y **Lanza de
  hielo** (142, PvP del Mago, 25) dejan la partícula prestada de Tempestad (91) y usan
  `FXgrh=55` con el sonido de Dardo de escarcha (`WAV=83`). Daño, maná y skill sin cambios.
- **Espada de Tierra** (984): tenía `Anim=33`, que no existía en el cliente (`NumArmas=32`) y
  ahora es la Espada Glacial; pasa a la espada común (`Anim=4`). Quedan sin arreglar dos
  referencias a armas que el cliente no tiene: Espada de Aire (1192, `Anim=36`) y Espada de Oro
  (1259, `Anim=37`); si se agregan armas 36–37 en `armas-nuevas.txt` habría que cambiarlas antes.
- `NumOBJs=1766`. Test nuevo `equipamiento::el_set_glacial_existe_se_fabrica_y_usa_sus_graficos`
  (objetos, cuerpos 510/511, arma 33 sólo en la espada, íconos, que se fabrican y no se venden,
  nivel, descripción, defensa y golpe entre tienda/Sacro anterior y el Sacro siguiente, clases, y
  el FX 55 en los dos hechizos); `oficios_v09`: la sastrería tiene 33 recetas.
- Docs: `PLAN-PROGRESION-LENTA.md` (escaleras y sección "Set Glacial"), `PLAN-EQUIPAMIENTO.md`,
  `GRAFICOS-NUEVOS.md`; `PROGRESION-CLASES.md` (tablas) y `GUIA-PROGRESION.pdf` regenerados. La
  "Guía de mi clase" del juego toma el set sola en el próximo parche del cliente.

## D-435 — Apocalipsis vuelve a ser de un solo objetivo

El dueño reportó que Apocalipsis le pegaba a dos criaturas a la vez. En el VB6 de este repo
`HechizoDeArea`/`AreaEfecto` nunca se leían (un solo objetivo), y en CoverAO V0.9 el hechizo
25 no tiene área; el área apareció al respetar ese campo con D-145. Se borran
`HechizoDeArea=1` y `AreaEfecto=4` de `[HECHIZO25]` en `datos-editados/Dat/Hechizos.dat` y la
`Desc` pasa a "Causa 80 a 85 puntos de daño.". Daño, maná y skill no cambian.

## D-436 — Sonidos propios para hechizos (ElevenLabs)

El dueño aprobó los sonidos generados con ElevenLabs ("Muy buenos"). Se generaron 25 más
(además de las tres muestras: hielo, curar, invocar) y 28 hechizos/grupos tienen sonido propio
en el cliente nuevo. Lista completa, prompts y criterio en `docs-migracion/SONIDOS-NUEVOS.md`.

- **Qué se cambió** (`WAV=` en `datos-editados/Dat/Hechizos.dat`, 43 líneas): los de hielo
  (Dardo de escarcha 103, Cometa de hielo 106 y Lanza de hielo 142 sonaban a fuego, `WAV=83`),
  Dardo de hueso (109, también fuego), Curar veneno (1), Invisibilidad arcana (102), Paralizar
  (9) y Mirada penetrante (81) (sonaban a Envenenar), Detectar y Remover invisibilidad (62, 99;
  el 82 es el de comer manzana), Ceguera, Estupidez, Torpeza, Fuerza y Debilidad (30, 31, 19,
  20, 21; tenían el de Curar heridas leves), las invocaciones (elementales 26–28, Implorar ayuda
  29, Animar a la naturaleza 74, Sirviente invisible 80, Asistencia divina 86, esqueletos 95 y
  zombies 96), Llamado al familiar (59, tenía el de materializar comida), las 13 Metamorfosis
  (38–50, uno compartido), Aura sagrada (70), Inspiración (85, tenía el grito de muerte de
  mujer, 74) y Arma mágica (91). Los sonidos originales que andaban bien quedan.
- **Números**: `PlayWave` lleva el sonido en un byte (servidor y cliente VB6), así que no hay
  números nuevos libres: del 1 al 255 están todos en `Cliente/Recursos/WAV`. Se usan los que son
  **copia exacta** de otro archivo que queda y que nada usa (87, 106, 214 y 242 eran el 83;
  216 el 239; 213 y 248 el 110; etc.). El cliente VB6 sigue con sus archivos (casi siempre el
  mismo sonido que ya tenía). Para liberar 88 y 129 (copias del 75), Bomba mágica (8) y Tornado
  (65) pasan a `WAV=75`, el mismo archivo.
- **Entrega**: `cliente-editado/WAV/<n>.wav` (PCM 16 bits mono 22050 Hz, sin silencio al
  principio, ~-15 dB medio, 1,8 MB en total). Módulo nuevo `ao-recursos::sonidos`:
  `ao-publicar graficos-nuevos` (que ya corre en `servidor.yml`, ahora también si sólo existe
  `cliente-editado/WAV/`) los copia a `Recursos/WAV/` del cliente que se publica, y se niega a
  pisar un sonido que no sea copia de otro que queda, o un número fuera de 1–255.
- La poción violeta suena como Curar veneno (D-420), así que toma el sonido nuevo sola.
- Tests: `sonidos::tests` (copia sin perder originales, idempotente, rechaza números y archivos
  inválidos; los `.wav` de `cliente-editado/` entran en el cliente real; cada `WAV=` de
  `Hechizos.dat` existe en `Cliente/Recursos/WAV` o `cliente-editado/WAV` y ningún sonido nuevo
  lo comparten hechizos de distinto propósito, salvo Metamorfosis y Paralizar/Mirada
  penetrante).
- Pendiente: los hechizos de luz que usan el sonido de fuego (119, 130, 139, 145, 151) y los
  demás de daño con sonido prestado de su elemento; no quedan números (ver el documento).
- **Montura sin sonido al andar** (pedido del dueño): `pasos()` del cliente nuevo cortaba sin
  sonido los pasos propios montado, por leer mal `DoPasosFx` (TileEngine.bas:488: sin navegar
  siempre suenan 23/24; la rama `ElseIf UserMontando` vacía es inalcanzable). Ahora montado
  (el propio con /MONTAR o un personaje con cuerpo de montura) suenan dos cascos alternados,
  `cliente-editado/WAV/374.wav` y `375.wav` (ElevenLabs, volumen de los pasos); si el cliente
  no los tiene, los pasos de siempre. Como los elige el cliente, pueden pasar de 255:
  `sonidos::planear` acepta 1–32767 y los de más de 255 tienen que ser números libres. Test
  `sonido::tests::pasos_de_la_montura`.

## D-437 — Set Glacial completo: placas, túnica, yelmo, gorro, escudo, báculo y arco

Pedido del dueño después de ver la prueba de PixelLab: *"con 1 solo no deberíamos hacer nada,
deberían ser varios"* (ya pagó el plan Tier 1). Se suman siete piezas al set de D-434, todas
**Sacro III de nivel 43, sólo fabricadas** (ningún NPC las vende), con descripción (`Texto=`):

| ID | objeto | clases | stats | receta |
|---|---|---|---|---|
| 1767 / 1768 | Armadura de Placas Glaciales (y Bajos) | Guerrero, Paladín, Gladiador, Mercenario, Cazador | def. 51–55 | herrería 94: 400 hierro + 390 plata + 420 oro |
| 1769 / 1770 | Túnica Glacial (y Bajos) | Mago, Nigromante, Bardo (la visten también Druida y Clérigo) | def. 41–45 | sastrería 97: 1300 p. lobo + 650 p. oso pardo + 520 p. oso polar |
| 1771 | Yelmo Glacial | Guerrero, Paladín, Gladiador, Mercenario, Cazador, Clérigo | def. 40–44 | herrería 93: 470 hierro + 300 plata + 150 oro |
| 1772 | Gorro Glacial | Mago, Druida, Bardo | def. 22–25 | sastrería 95: 350 p. lobo + 175 p. oso pardo + 60 p. oso polar |
| 1773 | Escudo Glacial | Guerrero, Paladín, Gladiador, Mercenario, Cazador, Clérigo | def. 21 | herrería 92: 450 hierro + 175 plata + 20 oro |
| 1774 | Báculo Glacial (DM +11) | Mago, Druida, Nigromante | +11 daño mágico, golpe 11–17 | herrería 75: 620 hierro + 640 plata + 90 oro |
| 1775 | Arco Glacial | Cazador | golpe 18–30 | carpintería 98: 4500 madera |

- Cada pieza mejora lo de tienda y el Sacro anterior de cada clase que la usa y queda debajo del
  Sacro siguiente (Cotas de Bandas Ocre 42 → **43** → Escarlata 44; Absorción Mágica 40 → **43** →
  Archimago 45; Casco Legendario 42 → **43** → Bifurcado 45; Gorro Ígneo 40 → **43** → Arcano 45;
  Escudo Dual 42 → **43** → Torre 44 / Bendecido 47; Báculo Rúnico DM +11 40 → **43** → Archimago
  DM +12 45; Arco de Guerra 40 → **43** → Caza Demonios 45). Las clases (`CP`) copian las de la
  pieza vecina de la misma escalera. No hay túnica para el Clérigo (sus placas Consagradas +1 y
  Dorada no dejan lugar a un 43) ni le mejora al Druida (su Manto Ancestral ya da 42–44): su
  parte del set son el gorro y el báculo.
- `NumOBJs=1775`. Recetas: `ArmadurasHerrero.dat` 68, `ArmasHerrero.dat` 36, `ObjSastre.dat` 36,
  `ObjCarpintero.dat` 23.
- **Gráficos** (`server-rs/tools/graficos_nuevos/set_glacial.py`, salidas de PixelLab en
  `pixellab/glacial/` con su `costos_pixellab.log`): cuerpos 512–515 (placas y túnica altas:
  bitforge sobre el recoloreo del cuerpo 45 / 130, recortado a la silueta original y con el tono
  corregido; bajos: recoloreo del 54 / 428), cascos 44–45, escudo 33, armas en la mano 34–35
  (recoloreos), íconos 24083–24089 (bitforge 32×32). Gráficos 23893–24090 en el hueco del
  cliente, archivos 19148–19164. 22 generaciones (quedan 1978 del mes). Detalle en
  GRAFICOS-NUEVOS.md, sección "Set Glacial completo".
- **Escudos nuevos**: `cliente-editado/escudos-nuevos.txt` (`[ESCn]` al final de
  `Init/escudos.dat`); `ao-recursos::nuevos` aplica las listas `.dat` de armas y escudos con la
  misma función (`LISTAS_DAT`) y el editor de datos las muestra en su buscador de `Anim`.
- **Gorro de Hechicería** (Adepto 1240, Experto 1606, Avanzado 1655): su ícono era el gráfico
  1231, un cuadrado azul oscuro; ahora el 24090 (el del Aprendiz pasado al azul del casco que se
  ve puesto). Revisados todos los íconos de `obj.dat`: no hay otro de equipo roto.
- Tests: `equipamiento::el_set_glacial_completo_existe_se_fabrica_y_usa_sus_graficos` (cada pieza
  existe con su cuerpo/casco/escudo/arma e ícono en las listas, nadie más usa esos números, se
  fabrica en su taller con receta visible, no se vende, nivel 43, descripción, gemelos para bajos
  iguales, y para cada clase: mejor que la tienda y el Sacro anterior y peor que el Sacro
  siguiente; el ícono del Gorro de Hechicería); `oficios_v09`: la sastrería tiene 36 recetas.
- Docs: `PLAN-PROGRESION-LENTA.md` (escaleras y "El resto del set"), `PLAN-EQUIPAMIENTO.md`,
  `GRAFICOS-NUEVOS.md`; `PROGRESION-CLASES.md` (tablas; de paso toma Apocalipsis sin área de
  D-435) y `GUIA-PROGRESION.pdf` regenerados.

## D-437 — Salir con Escape; sin espera en una zona segura para uno mismo (`[compat] salir_directo_zona_segura`)

Pedido del dueño: "Que se pueda salir con escape, cuando salís en una zona segura para uno
mismo salís directo, sino tiene un delay de 10 segundos". En el VB6 (`Cerrar_Usuario`,
Modulo_UsUaRiOs.bas:1508) la espera de `IntervaloCerrarConexion` (10 s) se aplica en todo mapa
`Pk`, y casi todos los mapas lo son, así que se esperaba también dentro de la propia ciudad.
Con la opción (encendida por defecto), `intervalo_salir` da 0 si el usuario está en una zona
segura *para él*: mapa no Pk, casilla de zona segura, ciudad segura para su facción o neutral
(`protegido_en_ciudad`), o staff en una ciudad segura (`en_zona_segura_salir`, ciudades.rs).
Una ciudad enemiga no cuenta (a diferencia de la runa, D-425). En el cliente nuevo, Escape sin
ninguna ventana abierta ni hechizo elegido abre la misma pregunta que el botón de salir
("Volver a la cuenta" / "Cerrar el juego" / "Seguir jugando"); el cliente viejo no cambia.
Prueba: `ciudades::salir_directo_en_zona_segura_propia`.

## D-438 — Pirata del puerto: "Comprar pasaje" o "Viajar ya" (`[compat] pasaje_viaje_directo`)

Pedido del dueño (P-12): "En el mercader del puerto debería haber 2 opciones, comprar pasaje o
ir directo". Hasta ahora el pirata (`NpcType = 7`, D-104) sólo vendía el pasaje: había que
comprarlo, cerrar la ventana y usarlo al lado del pirata, y con el inventario lleno no se podía.

- **Cliente nuevo**: en la ventana de comercio, al elegir un pasaje del vendedor aparece
  "Viajar ya" junto a "Comprar" (en la clásica ocupa el lugar de "Vender", que con un objeto
  del vendedor elegido no hace nada, con el mismo tablón de madera de la ventana; en la
  mejorada es un botón más entre "Comprar" y "Vender"). "Comprar" sigue igual (el pasaje va al
  inventario). "Viajar ya" manda el paquete extra nuevo `ViajarDirecto { slot }` (ID 255
  cliente → servidor, desde la versión 11 del saludo, la misma del inventario 6×6 de D-439).
- **Servidor**: `viajar_directo` (ao-game/src/viaje_directo.rs) hace comprar + usar en un solo
  paso, sin que el pasaje toque el inventario: tiene que estar comerciando con un transportador,
  la casilla tiene que ser un pasaje (`OT_PASAJES`), los chequeos de `UseInvItem` (nivel,
  newbie) y los de `Case otPasajes` (vivo, el pirata y que venda ese pase, a 3 baldosas o menos,
  mapa de destino válido, skill), que ahora están en una sola función
  (`pasaje_permite_viajar`) que comparte con usar el pasaje del inventario; el viaje también
  (`viajar_con_pasaje`: warp, "Has viajado por varios días, te sientes exhausto!", hambre y sed
  a 0). Cobra lo mismo que la compra (`Valor / Descuento` del skill Comercio, `precio_compra`),
  le saca uno al stock del pirata, deja el log de compra, sube Comercio como una compra y cierra
  la ventana (`CommerceEnd`) antes de viajar. Sin oro: "No tienes suficiente dinero.".
- El cliente VB6 no cambia (compra y usa); un ID 255 de una conexión sin el saludo del cliente
  nuevo es desconocido y se corta, como siempre. Con `pasaje_viaje_directo = false` el paquete
  se ignora.
- Pruebas: `ao-server/tests/viaje_directo.rs` (viaja cobrando el precio con descuento y sin
  tocar el inventario, sin oro, lejos, con un vendedor que no es el pirata o sin la ventana
  abierta, con el inventario lleno, comprar y usar como antes, opción apagada y cliente viejo)
  y la ida y vuelta del paquete en `ao-protocol` (`extras_del_cliente`).

## D-441 — Un solo comerciante de cada oficio por ciudad; tiendas de hasta 50 objetos (`[compat] tiendas_de_50`)

El dueño: "duplicaste todos los mercaderes de Rinkel y no sé si de todas las ciudades" (y antes:
uno solo de cada tipo por ciudad; "dejá 1 solo de cada uno", también los repetidos del original).
Causa: D-433 puso al lado del herrero de armas, del de armaduras, del sastre y del carpintero de
las 11 ciudades a cuatro vendedores nuevos (NPC 193 "Armero del Gremio", 194 "Sastre del
Gremio", 195 "Herrero de Armas del Gremio", 196 "Arquero del Gremio"), porque los de cada
ciudad ya tenían 25 objetos, el tope del inventario de un NPC.

- **Tiendas de 50** (`[compat] tiendas_de_50`, prendida en `Compat::default()`, apagada en
  `GameOptions::default()`): un NPC con más de 25 objetos en NPCs.dat tiene 50 casillas
  (`MAX_NPC_INVENTORY_SLOTS`, ao-data); los demás siguen con 25 y se portan igual que siempre.
  `NpcInvent` tiene lugar para 50 y `capacidad` dice cuántas usa: es la que se manda al abrir el
  comercio (`EnviarNpcInv`), el tope de la compra, donde cae lo que le venden (`SlotEnNPCInv`),
  `QuitarNpcInvItem`, `EncontrarCant`, `CargarInvent` (al reponer) y el guardado del mundo. Lo
  que tira al morir recorre todas las casillas (las vacías no tiran el dado).
- **El `.exe` viejo ya soporta 50**: `Cliente/Codigo/Modules/Declares.bas:164`
  `MAX_NPC_INVENTORY_SLOTS = 50` y `NPCInventory(1 To MAX_NPC_INVENTORY_SLOTS)`; la lista de
  `frmComerciar` es un `ListBox` que se vacía al cerrar (`HandleCommerceEnd`) y `CommerceBuy`
  manda la casilla en un byte. Al cliente viejo se le mandan las 50 de una tienda grande y las
  25 de las demás, como al nuevo (`MAX_NPC = 50`).
- Con la opción apagada, una tienda de más de 25 no carga (error 9 en `OpenNPC`, como el VB6):
  los datos de `datos-editados/` necesitan `tiendas_de_50`.
- **Datos (NPCs.dat)**: lo del Gremio pasó al comerciante de su oficio en cada ciudad, sin sacar
  nada de lo que ya vendían, ordenado por tipo (nudillos, dagas, armas, arrojadizas, báculos,
  arcos, flechas, escudos, armaduras, cascos, gorros, herramientas, el resto) y dentro por nivel
  y precio:
  - herreros de armas 16, 20, 122, 55, 37, 25, 125, 18, 22, 71, 148 (+24 del 195: armas,
    dagas, báculos y escudos) ⇒ 49;
  - herreros de armaduras 38, 19, 123, 56, 26, 124, 23, 70, 149 (+24 del 193: armaduras,
    cascos y gorros) ⇒ 49;
  - sastres 54, 17, 39, 21, 29, 99, 28, 30, 167, 102, 27 (+21 del 194) ⇒ 46 (44 en Rinkel y
    Orac);
  - carpintero 44, el mismo en todas (+16 del 196: arcos, flechas y los broqueles de madera)
    ⇒ 40.
  Los NPC 193–196 quedan definidos con un comentario "sin uso".
- **Mapas** (`datos-editados/Maps`, con `tools/csmio.py`): se sacaron los 193–196 de las 11
  ciudades (44 lugares) y los repetidos del original: Rinkel (20) un Banquero (79,35), un
  Markman (29,51) y un Namatuflê (50,26); Nix (34) un Banquero (29,42); Banderbill (59) un
  Sacerdote (18,12); Lindos (62) un Subastador (21,68; queda el de adentro, 69,81) y un Pescador
  (58 en 72,63; los dos vendían lo mismo). Quedan repetidos a propósito guardias, gallos y los
  "Guardia del vaticano" de Tiama (no comercian).
- **Cliente nuevo** (estilo clásico): la ventana de comercio muestra la tienda y el inventario
  en casillas como la bóveda (ícono, cantidad, en rojo lo que la clase no puede usar, marco en
  la elegida; precio y datos al pasar el mouse y al elegir); doble clic compra o vende, las
  flechas mueven por la grilla y Enter compra/vende. La tienda chica muestra 25 casillas y la
  grande 50. La ventana del estilo nuevo sigue con listas.
- **Editor de datos**: `NROITEMS` hasta 50 en un comerciante (más de 25 en otro NPC es error);
  "Agregar objeto a un NPC" deja llegar a 50 a un comerciante.
- Pruebas: `ao-server/tests/tiendas_por_ciudad.rs` (un solo comerciante de cada oficio en cada
  ciudad, sin los del Gremio en ningún mapa, lo del Gremio se compra en cada ciudad en su
  oficio, capacidad 25/50, la tienda grande manda 50 casillas a los dos clientes, se compra la
  casilla 49 y lo vendido cae pasando la 25, la chica manda 25, y sin la opción no carga).

## D-439 — Inventario 6×6 y ranuras de equipo fuera del inventario (`[compat] inventario_6x6`, `ranuras_equipo`)

Pedidos del dueño P-01, P-02 y P-03: *"Me gustaría que el inventario sea más grande de 6x6,
también que tenga aparte de eso, secciones de cosas básicas que no ocupen inventario, por
ejemplo equipación, barca, montura y runa…"* y *"Cuando clickeo 1000, se ve 000"*.

- **Modelo**: `Invent.Object` pasa a tener 43 casillas físicas: 1..25 las del VB6
  (`MAX_INVENTORY_SLOTS`, Declares.bas:497), 26..36 las del 6×6 (`MAX_INVENTORY_SLOTS_NUEVO`) y
  37..43 las ranuras (`ranura_equipo`: arma 37, armadura 38, casco 39, escudo 40, barca 41,
  montura 42, runa 43). Lo equipado vive en su ranura con `Equipped = 1` y los `*EqpSlot`
  apuntan ahí: combate, defensa, navegación, montura y runa leen lo mismo que siempre, sin
  cambios. Cada conexión tiene `max_slots` (25 o 36) y `con_equipo`; `valido(slot)` y
  `slot()/slot_mut()` validan contra lo que ve esa conexión (fuera de eso, error 9 como el VB6).
- **Quién ve qué**: el cliente nuevo desde la versión 11 del saludo (`VERSION_CLIENTE_NUEVO`
  sube a 11) con las opciones prendidas ve 36 casillas y las ranuras; recibe el extra nuevo
  `DisposicionInventario` (ID 253: casillas, ranuras sí/no, flag del oro). El `.exe` viejo, un
  cliente nuevo anterior o las opciones apagadas: 25 casillas sin ranuras, y el servidor nunca
  le manda una casilla mayor a 25.
- **FLAGORO**: con 36 casillas el oro de `Drop` y `UserCommerceOffer` es la 44
  (`FLAGORO_NUEVO`); con 25 sigue siendo la 26 del VB6. En el comercio entre usuarios, la
  casilla 26 real del cliente nuevo se guarda como `SLOT_26_NUEVO` para no confundirla con el oro.
- **Equipar**: arma (y nudillos), armadura, casco y escudo se equipan como siempre y después
  pasan a su ranura; lo que había ahí se desequipa y queda en la casilla de donde salió lo
  nuevo (nunca hace falta lugar). Barca, montura y runa pasan a su ranura al usarlas o
  equiparlas (no con la barca o la montura en uso). Desequipar desde la ranura (doble clic,
  clic derecho o arrastrar al inventario) necesita una casilla libre: si no hay, *"No tenés
  lugar en el inventario para sacarlo."* Lo que no va en una ranura se rechaza (*"Eso no va en
  la ranura de …"*). El doble clic del cliente manda `EquipItem` y `UseItem` de la misma
  casilla: durante 1 s el `UseItem` de la casilla de donde salió lo equipado usa la ranura (así
  la herramienta recién equipada trabaja como antes). La tecla de usar con una ranura elegida
  la usa.
- **Accesorios**: anillos, instrumentos y municiones siguen en el inventario como en el VB6
  (no tienen ranura).
- **Guardado** (el VB6 lo sigue leyendo): las casillas 26..36 van como `Obj26=`…`Obj36=` en
  `[Inventory]` (sólo las ocupadas; `CantidadItems` cuenta todo); las ranuras en una sección
  nueva `[Equipo]` (`Arma=obj-cant-equipado`, …, `Runa=`), que el VB6 ignora. Un `*EqpSlot`
  mayor a 25 se escribe 0 en `[Inventory]` (el VB6 daría error 9) y el real en `[Equipo]`.
  Un charfile viejo carga igual y, al entrar con las ranuras, lo equipado y la barca, montura o
  runa pasan solos a su ranura.
- **Entrar con el `.exe` viejo** con cosas en la 26..36 o en las ranuras: lo que está en uso
  (equipado, barca o montura en uso) se mueve a las 25 (si están llenas, se intercambia con un
  objeto sin equipar de las últimas casillas, que queda guardado); lo demás pasa a casillas
  libres mientras haya. **Nada se pierde**: lo que no entra queda guardado sin verse ni poder
  tocarse, y reaparece al entrar con el cliente nuevo. Al morir, lo guardado en casillas que la
  conexión no ve se cae con las mismas reglas que lo visible (no queda a salvo por usar el
  `.exe` viejo).
- **Revisado** cada recorrido de casillas: muerte (también las ranuras), newbies y facción,
  robar, comercio con NPC y entre usuarios, bóveda, correo, subastas, oficios, arrojadizas,
  quests, navegación, mover objetos, comandos de GM y la validación de las casillas que manda
  el cliente.
- **Cliente nuevo**: grilla 6×6 (celdas cuadradas) en la interfaz clásica y en la nueva, y
  una fila de 7 ranuras con marco de madera y dorado debajo, con ayuda, arrastrar y soltar,
  doble clic y clic derecho. Los atajos usan la numeración del servidor (1..43).
- **P-03**: el campo de cantidad de la cantidad rápida (bóveda, comercio, comercio entre
  usuarios, tirar) es más ancho y, si el número igual no entra, achica la letra hasta que entre
  (`ui::tam_que_entra`): "1000" se ve entero.
- Opciones: `[compat] inventario_6x6` y `ranuras_equipo` (prendidas por defecto; apagadas,
  el inventario del VB6).
- Pruebas: `ao-server/tests/inventario_equipo.rs` (36 casillas con el cliente nuevo y 25 con
  el viejo, equipar/cambiar/desequipar cada ranura, inventario lleno, muerte, guardado y
  recarga, charfile del formato viejo al nuevo, `.exe` viejo con equipo en ranuras y objetos en
  la 26..36), `ao-game/src/equipo.rs`, `extra.rs` (ida y vuelta de `DisposicionInventario`),
  y en el cliente `equipo.rs`, `arrastre.rs` y `cantidad_rapida.rs`.

## D-440 — Nombres e íconos únicos, sin huecos de equipo y armas cazadoras (`[compat] armas_contra_familias`)

Pedido del dueño (P-44, P-45, P-46): *"vi que creaste báculos y todo, pero veo que varios tienen
el mismo nombre que otro o mismo ícono. Revisá eso y hacelos únicos. También veo que el guerrero
después de nivel 42/43 no tiene arma, no tiene que pasar con ninguno eso, revisá todos los
casos. También hay espadas o báculos que son específicos para derrotar dragones o bosses, por
ejemplo la espada matadragones, arco cazademonios y varios más así, pensalos y replanteá eso."*

- **Nombres únicos (P-44)**: ningún objeto que se compra, se fabrica, se cae o se gana en una
  misión repite el nombre de otro (salvo "X" / "X (Bajos)"). Renombrados: Gorro de Aprendiz de
  Mago (1238 → Gorro del Escriba, 1237 → Gorro del Astrólogo), Báculo Rúnico (DM +11) → Báculo de
  Runas Mayores (DM +11), Baculo Del Deseo → Báculo del Deseo (DM +10), Báculo de Hechicero
  (DM +20) (1147, de Garveloth) → Báculo de Garveloth (DM +20), Túnica de Absorción Mágica
  (RM +5) → Túnica del Velo Arcano (RM +5), Armadura de Cuero Endurecido (RM +10) → Armadura de
  Cuero de Basilisco (RM +10), Hacha de Plata +1 → Hacha de Plata Ligera, Espada Mata Dragones →
  Espada Matadragones, Arco Caza Demonios → Arco Cazademonios, las vestimentas de color
  (Hombre: Verdes/Beige/Rojas; Mujer: Arena/Celestes/Rosas; Tribales: Grises/Rituales/Pardas;
  Bajo: Verdes/Pardas), Cama Simple (de frente) y Silla Enfrentada. Recetas, PLAN-EQUIPAMIENTO,
  PLAN-PROGRESION-LENTA y `ao-publicar` con los nombres nuevos.
- **Íconos únicos (P-44)**: 125 objetos que compartían ícono de inventario con otro distinto
  reciben un recoloreo propio (`tools/graficos_nuevos/iconos_unicos.py`, sin PixelLab;
  `Graficos/19500–19502.bmp`, gráficos 24500–24642, ver GRAFICOS-NUEVOS.md). Lo que se ve
  puesto (`Anim`/`NumRopaje`) no cambia.
- **Sin huecos (P-45)**: cada clase, de 1 a 50, en cuerpo (alto y bajos), cabeza, escudo y arma
  mejora cada 5 niveles o menos. El Guerrero "sin arma después del 42/43" era la guía, que
  ponía la Mata Dragones (385–430 contra dragones, 1 contra el resto) como la mejor arma; ahora
  es cazadora y no cuenta. Nuevos: 1907 Túnica del Velo Arcano (RM +5) (Bajos) (sastrería), 1908
  Armadura de Cuero de Basilisco (RM +10) (Bajos) (herrería), escudos livianos de madera
  1909–1916 (Arquero del Gremio) y 1917–1918 (Sacro, carpintería) para Bardo, Druida, Ladrón y
  las trabajadoras; el Ladrón usa los gorros; las trabajadoras pueden usar más armaduras (ver
  PLAN-PROGRESION-LENTA.md). Las trabajadoras no tienen escalera de cabeza ni de arma (el VB6
  se las prohíbe; queda como está, a decidir por el dueño).
- **Armas cazadoras (P-46)**: `Familia=Dragon|Demonio|NoMuerto|Gigante` en NPCs.dat (42
  criaturas) y `MataFamilia=`/`MultiplicadorFamilia=` (en %) en obj.dat. Con
  `[compat] armas_contra_familias` (prendida por defecto): golpe × mult / 100 contra su familia
  (`combate.rs::dano_contra_familia`, después de la fórmula y antes de la defensa como hoy) y,
  en un báculo, el daño de los hechizos contra NPC (`hechizos.rs`, después del laúd y antes de
  la defensa mágica). Apagada, la Espada Matadragones (402) es la del VB6 (`CalcularDaño`:
  todo su golpe a NpcType=6, 1 al resto). Espada Matadragones 17–22 ×3 contra dragones, Arco
  Cazademonios 17–27 ×2,5 contra demonios, nuevos 1900 Báculo Exorcista (DM +7, hechizos ×1,5
  contra no muertos), 1901 Hacha Rompegigantes (16–22, ×2,5 contra gigantes y gólems) y 1902
  Daga Exorcista (10–15, ×2,5 contra no muertos); contra lo demás pegan menos que un arma de su
  nivel. Se consiguen con trofeos que caen de la familia (1903 Escama de Dragón, 1904 Cuerno de
  Demonio, 1905 Hueso Maldito, 1906 Fragmento de Titán) en las misiones 16–20 de Aleroy;
  Matadragones y Cazademonios también se fabrican. La ayuda (`Texto=`) dice contra qué y
  cuánto. Editor de datos: campos Familia, MataFamilia y MultiplicadorFamilia.
- Pruebas: `formulas_combate.rs` (`arma_cazadora_contra_su_familia`,
  `la_mata_dragones_con_la_opcion`, `baculo_cazador_contra_su_familia`, con los números de la
  fórmula) y `equipamiento.rs` (`ninguna_clase_se_queda_sin_equipo_hasta_el_nivel_maximo`,
  `nombres_e_iconos_unicos`, `las_armas_cazadoras_se_consiguen_y_no_son_un_escalon`).
- Regenerados PROGRESION-CLASES.md (tablas y notas 6 y 8) y GUIA-PROGRESION.pdf (la guía ya no
  cuenta las armas cazadoras como escalón: `guia_datos.py`).

## D-442 — Sets temáticos fabricados: Silvestre, Volcánico, Celestial y Abisal (y gorro en cada set)

Pedido del dueño: *"no fabriques solo el set glacial, hacé varios, me gustó mucho la idea y el
nombre"* y *"puede que haya faltado gorro?"*. Cuatro sets más, repartidos por la escalera
fabricada para que cada pieza sea un escalón real: **Silvestre** (31), **Volcánico** (38; arco 36),
**Celestial** (41; placas 40, yelmo 42) y **Abisal** (46). Todo se fabrica (herrería, sastrería o
carpintería), no lo vende ningún NPC y los cuerpos tienen versión (Bajos) gemela.

- Datos: obj.dat 1776–1821 (46 objetos; `NumOBJs` sigue en 1918 por la auditoría de objetos),
  recetas en ArmadurasHerrero.dat, ArmasHerrero.dat, ObjSastre.dat y ObjCarpintero.dat. Stats,
  clases y recetas en PLAN-PROGRESION-LENTA.md («Sets temáticos»). Piezas que no entran por la
  escalera: espada y daga entre 32 y 39, daga antes del 40, túnica y escudo después del 44.
- Gorro en cada set (Silvestre, Volcánico, Celestial, Abisal) además del yelmo; el **Gorro
  Glacial** (1772) ya existía pero lo podían usar Gladiador y Mercenario: queda sólo para las
  clases de gorro (Mago, Clérigo, Druida, Bardo y Nigromante).
- Arco: escalón fabricado cada 5 niveles (31, 36, 41, 43, 46). Espada del Guerrero después del
  43: la Abisal (46).
- Espada de Aire (1192) `Anim` 36 → 22 y Espada de Oro (1259) 37 → 5 (apuntaban a armas que no
  existían; la 36 es ahora la Espada Silvestre).
- Gráficos (`cliente-editado/`): cuerpos 516–537, cascos 46–53, escudos 34–36, armas 36–48,
  archivos 19165–19287, gráficos en los huecos 20380–20899, 24091–24499 y 27794–28099. Los arma
  `server-rs/tools/graficos_nuevos/sets_tematicos.py` con las salidas de PixelLab guardadas en
  `pixellab/<set>/` (47 generaciones: 12 cuerpos y 35 íconos). Ver GRAFICOS-NUEVOS.md.
- Pruebas: `equipamiento::los_sets_tematicos_existen_se_fabrican_y_mejoran_la_escalera` (cada
  pieza: nombre único, ícono propio, gráfico puesto registrado y de nadie más, receta, no se vende,
  nivel, texto, gemela para bajos y, por clase, mejor que la tienda y lo fabricado hasta su nivel
  sin llegar a la próxima mejora); `imprimir_cotas_de_los_sets` (ignorado) da los márgenes por
  clase y nivel para diseñar otro set. El test del Glacial ya no fija el ícono de los gorros de
  Hechicería Avanzado y Experto (la auditoría de íconos les dio uno propio). `oficios_v09`: 55
  recetas de sastrería.
- Regenerados PROGRESION-CLASES.md y GUIA-PROGRESION.pdf.

## C-204 — Panel de GM al escribir `/MOD` solo (P-17)

Pedido del dueño: *"Hacé que cuando coloco /MOD se abra un HUD para hacer todos, con
desplegables, así no tengo que andar acordándome comandos. Si ponés para ir a mapas que muestre
qué mapa es, o si colocás para agarrar un ítem que puedas buscarlo por texto o por id y que
aparezca la preview de cuál es para seleccionarlo."*

- `/MOD` sin nada pide el panel de GM al servidor (`GMPanel`); si contesta (sólo a GMs), se abre
  la ventana nueva (`ao-client/src/gm_mod.rs`) en vez del panel clásico. `/MOD nick X Y` escrito
  entero sigue igual. No hay permisos nuevos: la ventana arma y manda los comandos de texto de
  siempre, y muestra el comando antes de mandarlo.
- Solapas:
  - **Editar** (`/MOD`): desplegable de jugador (los conectados, pedidos con la lista de
    nombres, y "(yo)"), desplegable de qué cambiar con todo lo que entiende el servidor (oro,
    experiencia, nivel, skills con desplegable de skills, skills libres, clase, raza, sexo,
    cuerpo, cabeza, ciudadanos y criminales matados, velocidad) y el valor con su rango o su
    lista.
  - **Teletransportar** (`/TELEP`): buscador de mapas por número o nombre (de
    `coverao-datos.json`), x/y y una vista previa del mapa con el punto elegido; también
    "crear portal" (`/CT`).
  - **Criaturas** (`/ACC` y `/RACC`): buscador por nombre o número con la criatura dibujada.
  - **Objetos** (`/CI`): buscador por texto o número con ícono, nombre, tipo y nivel, y cantidad.
  - **Comandos rápidos**: sobre el jugador elegido (ir, traer, ir cerca, dónde, info, stats,
    inventario, bóveda, skills, revivir, silenciar, echar, ejecutar y facción: `/CONDEN`,
    `/PERDON`, `/RAJAR`, `/NOREAL`, `/NOCAOS`) y propios o del mundo (invisible, ignorado, nave,
    nombre, `/SHOW SOS`, conectados, trabajando, ocultando, matar/respawn de criaturas, limpiar,
    lluvia, noche, grabar…). Los que pueden hacer daño piden confirmación.
- El servidor no tiene `/MOD` para hogar ni facción (y `PART`, `NOB`, `ASE` no hacen nada), así
  que la facción va por los comandos rápidos y lo demás no se ofrece.
- Pruebas: `gm_mod::tests` (búsqueda y orden de resultados, armado de cada comando, nombres con
  espacios y tildes). Demo: `COVERAO_DEMO_ORDENES` con `gmmod SOLAPA [texto]`.

## D-445 — Casa de subastas con muchos lotes (`[compat] casa_subastas`, P-16)

Pedido del dueño: *"Falta un HUD para la subasta, tené en cuenta todos los features que
tendría."* La subasta de D-179 es una sola a la vez para todo el servidor; con la opción (y con
`subastas` y `correo`), el Subastador es una casa de subastas. Diseño completo en
`docs-migracion/SUBASTA.md`.

- `ao-game/src/casa_subastas.rs`: publicar al lado del Subastador (nivel 10, hasta 10 por
  jugador y 300 en total) con cantidad, precio inicial, "comprar ya" opcional y duración de 6,
  12, 24 o 48 h (comisión de 1, 2, 3 o 5 % del inicial, mínimo 10, no se devuelve); ofertar con
  el oro encima (queda retenido, mínimo +5 % sobre la mejor; si te superan vuelve por correo; a
  menos de 2 min la estira a 2 min; si llega al "comprar ya", compra); comprar ya; cancelar sin
  ofertas; vencimiento por hora real (objeto al ganador y oro menos 5 % al vendedor, o el objeto
  de vuelta, siempre por correo). No se oferta en lo propio ni se publican objetos equipados, de
  newbie, de facción o que no se caen. Avisos por consola y cartas del "Subastador".
- Se guarda en `<save>/Subastas/casa.txt` (lotes, historial de las últimas 500 y el próximo
  número) en cada cambio; sobrevive a un reinicio.
- Protocolo: `PaqueteExtra::CasaSubastas` (id 230, versión 11; no sube `VERSION_CLIENTE_NUEVO`)
  con las reglas, los lotes (con el estado para el que lo recibe) y su historial. El cliente
  manda `CASA ABRIR|LISTA|CERRAR|PUBLICAR|OFERTAR|COMPRAR|CANCELAR` como comando de texto
  (`PaqueteExtraCliente::Comando`), porque no quedan ids de cliente. Con la opción, `/SUBASTA`
  abre la ventana y `/SUBASTAR` y `/OFERTAR` van a la casa. Clic en el Subastador (≤ 3
  baldosas) la abre; el cliente viejo recibe un aviso por consola.
- `[compat] casa_subastas` (default `true` en `server.toml`, `false` en `GameOptions`).
- Pruebas: `ao-protocol` `casa_subastas_ida_y_vuelta`; `ao-game` `casa_subastas::tests`;
  `ao-server/tests/casa_subastas.rs` (publicar → ofertar → superar → vencer → guardar y cargar,
  comprar ya devuelve la oferta anterior, vencer sin ofertas, cancelar, casos inválidos, el
  Subastador abre la ventana y sin la opción no).

## C-205 — Ventana de la casa de subastas (P-16)

`ao-client/src/subasta.rs`, con el estilo madera oscura y dorado. Se abre con el paquete de
D-445 (clic en el Subastador o `/SUBASTA`) y se actualiza sola.

- **Explorar**: categorías, búsqueda por nombre o vendedor (sin tildes), nivel máximo, "mi
  clase", "comprar ya" y 6 órdenes; filas con ícono, cantidad, vendedor, ofertas, precio, "ya" y
  tiempo (rojo si falta poco); detalle con efecto, nivel, clases que no lo usan, oferta mínima
  con la regla, "Mínima", "Ofertar" y "Comprar ya por …".
- **Publicar**: inventario en grilla 6×6 (lo equipado marcado y bloqueado), cantidad con
  "Todo", inicial, comprar ya, duración con su porcentaje y el cálculo de comisión y de lo que
  recibís.
- **Mis subastas** / **Mis ofertas**: lo tuyo en venta (con "Cancelar subasta" si no tiene
  ofertas), donde ofertaste (ganando o superado) y el historial de las terminadas.
- Pruebas: `subasta::tests` (filtros y órdenes, tiempos y comisiones, comandos). Demo:
  `subasta SOLAPA` en `COVERAO_DEMO_ORDENES`.

## C-206 — Más FPS en el cliente nuevo y nombres tapados por las casas (P-18, P-19)

"Noto bajo rendimiento de FPS y se me hace raro porque hasta lo pasamos a Rust" y "los nombres
cuando estás detrás de una estructura deberían ocultarse".

**Medición** (prueba nueva, `ao-client/src/perfil.rs`: con `COVERAO_BENCH_MUNDO=mapa` el cliente
entra con un personaje de mentira al mapa, llena la vista con 60 personajes con nombre y clan que
caminan y hablan, y mide cada parte del cuadro; `COVERAO_BENCH_POS=x,y`, `COVERAO_BENCH_PJS=n`,
`COVERAO_BENCH_CAPTURA=ruta.png`; en Linux con `xvfb-run`). Las partes quedan medidas siempre
(un `Instant::now()` por parte y por cuadro).

- **Lo que pesaba**: cada `Graficos/<n>.bmp` era una textura aparte y macroquad corta la tanda de
  dibujo cada vez que cambia la textura: casi en cada baldosa y en cada parte de cada personaje
  (cuerpo, cabeza, arma, escudo, casco). Con la ciudad llena eran 340–590 llamadas de dibujo por
  cuadro, y cada una cambia de lienzo, sube sus vértices y arma el estado de la placa de video.
  Además los nombres (en negrita) y los clanes (letra normal) usan dos fuentes, así que cada
  personaje cortaba dos tandas más.
- **Atlas** (`recursos.rs`): los gráficos de hasta 1024×1024 se juntan, a medida que se usan, en
  hojas de 4096×4096 (como mucho 6; los más grandes y los que no entran siguen con textura propia),
  con un borde de 1 píxel que repite la orilla (igual que antes al estirar los íconos). El mundo
  entero sale en pocas llamadas. `COVERAO_SIN_ATLAS` vuelve a lo de antes (para comparar, o si
  alguna placa diera problemas).
- **Textos en tres tandas** (`mundo.rs`): primero todos los nombres, después los clanes y al final
  los diálogos (como `Dialogos.Render` del viejo, después de todos los personajes). Un nombre y
  un clan no se pisan, así que se ve igual.
- **Resultados** (60 personajes, interfaz clásica):
  - llamadas de dibujo por cuadro: Rinkel (mapa 20) 590 → 36, Ullathorpe (mapa 1) 378 → 35,
    Nix (mapa 34) 339 → 30;
  - CPU del hilo del juego (callgrind, 40 cuadros de Rinkel, instrucciones): 1.815 M → 593 M
    (−67 %);
  - tiempo de CPU por cuadro en la máquina de prueba (llvmpipe, con mucha carga, ruidoso):
    Rinkel 18,3–20,5 ms → 7,0–7,6 ms. En una placa de video de verdad lo que más se nota es la
    cantidad de llamadas.
  - Las capturas de antes y después son idénticas píxel por píxel (mismo cuadro, misma semilla).
- **Queda**: ahora lo que más CPU usa son los textos con contorno (cada nombre se dibuja 5 veces
  y macroquad busca cada letra en dos tablas con SipHash): ~70 % de lo que queda con 60 nombres
  en pantalla. Se podrían guardar ya dibujados en un lienzo. El VSync (`vsync = true` de fábrica)
  y `fps_maximo` no cambiaron: con VSync los FPS quedan al refresco del monitor.

**Nombres tapados** (`mundo.rs`, `recursos.rs`). En el viejo (`clsEngineDX8.Char_Render`) el
nombre se dibuja junto con el personaje, así que le pasan por encima la capa 3 de las filas de
más abajo (paredes, frentes de casas, árboles) y los techos (capa 4); los diálogos van después de
la capa 3 y antes de los techos. Acá los textos se dibujan aparte, nítidos, encima de todo; antes
sólo se apagaban si el personaje estaba en una baldosa con trigger de techo, así que se veían los
nombres de los que estaban detrás de una casa (la casa los tapa pero el texto quedaba arriba) y
los de baldosas con techo sin trigger (113 en Rinkel). Ahora:

- se mira si los gráficos dibujados después del personaje tapan el texto con **píxeles no
  transparentes** (cada gráfico guarda una máscara de 1 bit por píxel), en 3 puntos (izquierda,
  centro y derecha); tapado si lo están 2 o más;
- tapado por la capa 3 de más abajo o a la derecha (pared, casa, árbol): el nombre y el clan no se
  ven;
- tapado por un techo: se apagan junto con el techo (al entrar a una casa los techos se vuelven
  transparentes y los nombres de adentro aparecen de a poco, como antes);
- los diálogos sólo los tapan los techos (como en el viejo);
- el propio nombre y lo que uno dice se ven siempre (como la silueta propia de C-142: uno no se
  pierde detrás de una casa o un árbol). En el viejo también se tapaba; es a propósito.
- Pruebas: `mundo::tests_nombres_tapados` (la regla), `recursos::tests_atlas` (el reparto del
  atlas no pisa nada, el borde y la máscara).

## D-446 — Los hechizos comprados aparecen en el libro; los de hechizos venden sólo pergaminos (P-70, P-71)

El dueño (tras 4e5452e): *"Compré los nuevos spells, algunos los consumí y no me aparecen en la
lista de hechizos"* y *"en los mercaderes de hechizos aparece equipación de magos, no debería,
solo hechizos"*.

**P-70 — causa.** Los datos están bien: los 132 pergaminos que venden los NPC apuntan a un
hechizo que existe (con nombre), una clase los puede aprender, y con el libro vacío cada uno se
compra, se usa, se gasta y llega en `ChangeSpellSlot` (cliente nuevo y viejo; el índice viaja en
un `Integer`, el nombre lo manda el servidor). El problema era `Reemplaza=` (D-432): al aprender
un escalón de caza ocupaba **siempre** el lugar del escalón viejo que se sabía y **borraba** los
demás de la cadena, que es transitiva y pasa por Ráfaga ígnea (94) y Estallido elemental (136).
Ejemplo: un mago que ya sabía Ráfaga ígnea usa Cometa de hielo (pisa a Ráfaga), Haz arcano (pisa
a Cometa), Estallido (pisa a Haz) y Furia de los elementos (pisa a Estallido): gastó cuatro
pergaminos y en el libro hay uno solo, y Ráfaga desapareció. Eso es "los consumí y no aparecen".

- **Arreglo** (`ao-game` `inv.rs`, `agregar_hechizo`): un pergamino que se gasta siempre deja su
  hechizo en el libro, en el primer lugar libre como el VB6, y no borra ninguno. De `Reemplaza=`
  quedan dos cosas: si ya se sabe uno que lo reemplaza no se aprende ni se gasta ("Ya conocés un
  hechizo mejor...", `ya_sabe_uno_mejor`), y con los 35 lugares llenos el escalón nuevo ocupa el
  lugar del primer escalón viejo de su escalera que se sepa (sólo ése) en vez de decir que no hay
  espacio, con el aviso "Tu libro de hechizos está lleno: aprendiste X en el lugar de Y."
  (`aprender_en_lugar_de_uno_viejo`). Sin escalón viejo, "No tenés espacio" y el pergamino queda.
- Nota: las clases de magia pueden comprar más hechizos que los 35 lugares (el mago ~56); el
  libro se llena antes de terminar de comprar todo y los últimos dicen que no hay espacio (no se
  gastan). No hay forma de olvidar un hechizo; si molesta, es un pedido aparte (subir el libro
  sólo para el cliente nuevo o un "olvidar hechizo").
- `PLAN-PROGRESION-LENTA.md` (punto 6) y la ayuda del campo `Reemplaza` del editor de datos
  dicen la regla nueva.

**P-71 — causa.** "Hechizos de Nigromante" (NPC 61) vendía 7 báculos (1251 Óseo, 400 Arcano, 1248
de Aquâlin, 1252 de Larzüll, 1609 de Roble DM+2, 1610 Rúnico DM+3, 1611 de Cristal DM+5). D-432
los había sacado del de Mago diciendo que "siguen en las armerías", pero sólo estaban en el 61
(y 1251/400 en el Vendedor General); el resto de los mercaderes de hechizos (46, 47, 51, 104,
154, 156, 157) ya vendían sólo pergaminos.

- **Datos** (`datos-editados/Dat/NPCs.dat`): el 61 queda con sus 14 pergaminos; los 7 báculos
  pasan al **Carpintero** (NPC 44, el mismo en las 11 ciudades), después de la jabalina y antes
  de los arcos (40 → 47 objetos, tienda de 50). No fueron al herrero de armas porque está en 49
  de 50 (y ya vende sus 6 báculos de madera 1675–1680); el carpintero es el de la madera y los
  arcos.
- Las escaleras de equipo (`equipamiento.rs`) siguen pasando.

**Pruebas** — `ao-server/tests/hechizos_en_venta.rs` (nuevo):
- `cada_pergamino_en_venta_se_aprende_y_aparece_en_el_libro`: cada pergamino que vende algún NPC
  de algún mapa apunta a un hechizo con nombre; un personaje de una clase que lo puede aprender lo
  compra, lo usa (`UseItem`), se gasta y el hechizo está en el libro y llega en `ChangeSpellSlot`
  con su número y nombre.
- `comprar_todos_los_de_una_clase_no_pierde_ninguno`: con cada una de las 18 clases (cliente
  viejo) se compran y usan todos sus pergaminos en el orden de las tiendas; un pergamino gastado
  deja su hechizo en el libro y no se pierde ninguno sabido (sólo con el libro lleno puede ocupar
  el lugar de un escalón viejo, uno solo); uno sin gastar no cambia el libro y avisa. Con el
  código de D-432 falla ("Estallido Elemental borró los hechizos [94]"...).
- `los_mercaderes_de_hechizos_solo_venden_pergaminos` (todas las secciones de NPCs.dat con
  "hechizo"/"magia" en el nombre que comercian, y los que están en los mapas).
- `los_baculos_que_vendia_el_de_hechizos_se_compran_en_cada_ciudad`.
- `mejora_hechizos.rs`: `subir_de_escalon_ocupa_el_mismo_lugar_del_libro` y
  `el_escalon_nuevo_libera_los_lugares_repetidos` pasan a `subir_de_escalon_no_borra_el_anterior`
  y `con_el_libro_lleno_el_escalon_nuevo_ocupa_el_lugar_de_uno_viejo`.

**P-43 — Hechizos de Paladín 90 y 91** (el dueño decidió venderlos, X-07). Estaban
deshabilitados (9999 de maná, "Hechizo deshabilitado temporalmente"): el 90 sin efecto y el 91
con `CreaTipo`, que el servidor no implementa. Se habilitan con claves que el servidor ya lee
(`datos-editados/Dat/Hechizos.dat`; no se tocaron las líneas `WAV=`):
- 90 **Prevención del mal** (nivel 20): `Tipo=1`, `Target=1`, agilidad +10 y defensa +15
  temporal (`SubeTipo=3`, D-261, como el Cobijo del Bardo pero menor); 120 de maná, 60 de
  energía, skill 50.
- 91 **Arma mágica** (nivel 35): `Tipo=1`, `Target=1`, fuerza +15 (más daño con el arma); 180 de
  maná, 80 de energía, skill 70.
- Pergaminos 1106 y 1107 (ya existían, `CP=PALADIN`): `MinELV` 20 y 35 y precio 300.000 y
  1.000.000 (entre Golpe de luz 35.000 al 16, Luz justiciera 450.000 al 25 y Juicio del cruzado
  1.000.000 al 35); a la venta en "Hechizos de Paladín" (NPC 156, 9 → 11 objetos).
- Pruebas: `hechizos_en_venta.rs` `los_hechizos_de_paladin_90_y_91_se_venden` (vendedor, nivel,
  sólo Paladín, maná y efecto) y los dos entran en
  `cada_pergamino_en_venta_se_aprende_y_aparece_en_el_libro`; `hechizos_por_clase.rs` ya no los
  saltea (`SIN_EFECTO` queda con el 79) y prueba que cobran y hacen efecto.

## C-207 — Rojo sólo lo que de verdad no se puede usar (P-72)

El dueño: *"Todos los ítems, tanto en magia como equipación me aparecen en rojo, como si no
fueran para mi clase/raza."*

**Causa.** La grilla de la tienda del estilo clásico (D-441) pinta en rojo lo que tiene
`puede_usar = false`, pero `ChangeNPCInventorySlot` no trae ese dato (el VB6 no lo pintaba) y el
cliente armaba la casilla con `..Default::default()`: `puede_usar` quedaba en `false` y la tienda
entera (pergaminos, armas, ropa) salía roja. La bóveda, al revés, nunca pintaba nada.

- **Arreglo** (`ao-client`): `datos_juego::puede_usar(objeto, clase, raza, género)` decide como
  el servidor con `Init/coverao-datos.json`: clase entre las prohibidas (`clases_prohibidas`, como
  `clases_prohibidas_v09`), ropa de cuerpo de altos/bajos (`razas`, como `CheckRazaUsaRopa`:
  Humano, Elfo, Drow y Orco altos; Gnomo y Enano bajos) y ropa de un solo sexo. Facción y nivel no
  pintan (el nivel está en la descripción y se puede comprar antes). Sin el archivo, o antes de
  saber la clase, nada en rojo.
- La clase, raza y género llegan con `MiniStats`: el cliente la pide al entrar
  (`RequestEstadisticas` en `Logged`) y al llegar vuelve a calcular la tienda, la bóveda, el
  inventario y las ranuras de equipo (`recalcular_usables`).
- Tienda (`ChangeNPCInventorySlot`) y bóveda (`ChangeBankSlot`) usan `puede_usar`; el inventario
  usa lo del servidor (`ChangeInventorySlot`: clase, sexo, facción) y además la raza de la ropa
  (el servidor no la mira en ese paquete pero no la deja equipar). La grilla de la bóveda ya no
  fuerza blanco.
- Prueba: `datos_juego::tests::puede_usar_con_objetos_reales` arma los datos del cliente con
  `ao-publicar` sobre `Servidor/` + `datos-editados/` (nueva dependencia de pruebas de
  `ao-client`) y mira pergaminos de Mago (1719) y Nigromante (1724), uno general (199), las
  Placas Completas de altos (195) y de bajos (243), la Cota de Mallas (Mujer) (499), la Espada
  Larga (2) y el Báculo de Cristal (1611) con Mago, Guerrero y Nigromante, Humano y Enano, hombre
  y mujer, y que sin clase ni raza nada sale en rojo.

## D-452 — No se cierra una puerta con alguien parado en ella (`[compat] puerta_no_cierra_ocupada`)

`AccionParaPuerta` (Acciones.bas:296) cierra la puerta sin mirar si hay alguien en sus dos
baldosas (x, y) y (x-1, y): el personaje queda sobre una baldosa bloqueada y, como el
movimiento solo revisa el destino, sale igual. El dueño lo reportó como error. Con la opción
(prendida por defecto) cerrar falla con "No podés cerrar la puerta: hay alguien en el medio."
si hay un usuario o una criatura en cualquiera de las dos baldosas; abrir no cambia. Apagada,
como el VB6. Prueba: `oficios::no_se_cierra_la_puerta_con_alguien_adentro`.

## D-450 — Nivel máximo 60 e inframundo 50–60 (`[compat] nivel_maximo_60`, P-78, P-50, M-42)

Decisión del dueño: *"De 50-60 sería lo ideal, de 50 a 60 no recibís mejoras de stats, sino que
cuando enfrentás a alguien de menor nivel tenés un extra en defensa y daño, muy leve por cada
nivel que le lleves de diferencia."* Opción `[compat] nivel_maximo_60` (prendida por defecto en
`server.toml`; `GameOptions` la deja apagada = VB6, tope 50).

- **Tope**: `World::nivel_maximo()` (60 con la opción; `STAT_MAXELV` sigue en 50 = VB6). Lo usan
  `CheckUserLevel` y `/MOD LEVEL` ("No puedes tener un nivel superior a 60."; con la opción
  `/MOD LEVEL` también pone el ELU del nivel nuevo, el VB6 no lo recalcula). El paquete `Beta`
  sigue llevando a 50. Nivel, experiencia y ELU ya viajaban como Byte/Long y el charfile guarda
  `ELV` como número: no cambia nada del protocolo ni del archivo.
- **Curva 51–60**: sigue el × 1,25 de los niveles 41–49 (`nuevo_elu(elv, elu, nivel_max)`, mismo
  `CLng` del VB6) y en el 60 el ELU pasa a 0 ("¡Nivel máximo!" en el cliente). Experiencia para
  pasar de cada nivel al siguiente: 50 → 51 **158.516.289**; 51 → 52 198.145.361; 52 → 53
  247.681.701; 53 → 54 309.602.126; 54 → 55 387.002.658; 55 → 56 483.753.322; 56 → 57
  604.691.652; 57 → 58 755.864.565; 58 → 59 944.830.706; 59 → 60 **1.181.038.382**. Del 1 al 50
  hacen falta 637.822.558 en total; del 50 al 60, 5.271.126.762 (8,3 veces todo lo anterior).
  Con las criaturas nuevas del inframundo (experiencia × 1,25 por nivel, igual que el ELU) son
  unas 6.300 criaturas de su nivel por nivel, como del 49 al 50. **Para ajustar**: el factor del
  51 en adelante está en `nuevo_elu` (rama `else`).
- **Tope de experiencia**: el `MAXEXP` del VB6 (199.999.999) no deja pasar del 51; con la opción es
  `MAXEXP_60` = 2.000.000.000 (`World::max_exp()`, en todos los lugares que topeaban).
- **Personajes que ya están en 50**: el VB6 los dejó con ELU 0; `reparar_elu` (al entrar y al
  empezar `CheckUserLevel`) les pone el ELU del 50 para que no suban de golpe al 60.
- **Del 51 al 60 no se gana nada**: ni vida, maná, energía, golpe ni skillpoints (sólo el aviso
  "Llegaste al nivel N. Desde el 50 subir no da vida, maná, energía, golpe ni skillpoints…").
  Si se sube del 49 al 51 de una vez se cobran los 5 skillpoints del 50. En el 60 sigue el ciclo
  (skillpoints pendientes y `UpdateUserStats`) en vez del `Exit Sub` del VB6 (R-034).
- **Fórmulas con nivel** (`World::nivel_formulas`: del 51 al 60 cuenta 50):
  - `PoderEvasion` y `PoderAtaque` (armas, proyectiles, arrojadizas, artes marciales:
    `2,5 × (ELV − 12)`): 50.
  - Daño y curación de hechizos (`dano_mas_nivel`: +3 × ELV % curar y dañar NPCs, +2 × ELV % dañar
    usuarios): 50.
  - Vida que pierde el que resucita (`MinHP × (1 − ELV × 0,015)`, nivel del resucitado): 50.
  - Probabilidad de paralizar con nudillos (`0,66 × ELV`, D-411): 50.
  - Poción azul tipo 4 (`ELV \ 2 + 40 / ELV`): 50.
  - Vida mínima por nivel (D-067) y Constitución mínima (D-076) al entrar: 50 (si no, le
    "devolverían" vida por los niveles 51–60).
  - Tope de skills (`level_skill`) y probabilidad de subirlas: ya usaban `min(ELV, 50)`: 100.
  - **Quedan con el nivel real** (no son stats): requisitos de nivel (`MinELV` de objetos,
    facciones, clanes, quests, torneos, subastas, correo, etc.: siempre "nivel N o más"), los 10
    niveles de diferencia de `ContarMuerte`, la experiencia por matar a un usuario (`ELV × 2`), el
    reparto de experiencia de la party (`ELV ^ exponente`, para que las sumas de la party sigan
    cerrando) y la pena de muerte en party, y la partícula de nivel (ya tenía casos 57/59/60).
  - No hay fórmula de experiencia de NPCs por diferencia de nivel (`CalcularDarExp` es por daño).
- **Ventaja PvP** (sólo entre usuarios; criaturas y mascotas no): el de más nivel pega
  `ventaja_nivel_pct` % más y recibe ese % menos **por nivel de diferencia contando sólo los
  niveles por encima del 50**, con tope `ventaja_nivel_tope` %. Por defecto **1 % por nivel, tope
  10 %**: 55 contra 50 → +5 % / −5 %; 60 contra 45 → 10 %; 52 contra 51 → 1 %; 50 contra 30 → 0.
  Se aplica al final de la fórmula de siempre (después de armadura, barco, montura y defensa de
  hechizo en golpes y flechas, `UserDañoUser`; después de la defensa mágica y la resistencia en
  hechizos, `HechizoPropUsuario`), redondeando y sin bajar de 1 un daño positivo. Se ajusta en
  `server.toml`: `ventaja_nivel_pct` y `ventaja_nivel_tope` en `[compat]` (`0` la apaga).
- **Inframundo 50–60** (PLAN-MUNDO M-42, ver el detalle allí): cada criatura hostil de 746 y
  761–833 cambió de número en su misma casilla (70 mapas en `datos-editados/Maps`) por una de la
  escalera de un tipo por nivel, mezclando en cada mapa su nivel con el de arriba y el de abajo.
  Campos por pasos hasta la ciudad (Avanzadas, Ruinas Caóticas): 1 → 50, 2 → 51, 3 → 53, 4 → 55,
  5 → 56, 6 → 57; Umbral Negro 54; Panteón 56 → 58 → Panteón Inferior 59 con un Rey Dragón; Castillo Maldito 57 → 58 → 59 → Salón
  Principal 60 con el Draco; Atrio Arcano 55 → 56 → 57 → 58 → Santuario de Éter 60 con Garveloth.
  `NPCs.dat` (sólo vida, golpe, defensa, ataque, evasión, experiencia y oro de los tipos del
  inframundo, que no aparecen en ningún otro mapa): vida y golpe escalados juntos hasta el nivel
  que estima `inventario_mundo.py` (VidaMáx × GolpeMáx; × 2,1 cada 5 niveles), ataque/evasión/
  defensa +3 % por nivel subido, **experiencia `25.000 × 1,25^(nivel − 50)`** (los Hechiceros del
  50 ya daban 25.000, los Dark del 55 80.000 y los Golems del 60 250.000) y **oro `40.000 ×
  1,05^(nivel − 50)`**; los jefes × 3.

  | nivel | NPC | vida | golpe | exp | oro |
  |---|---|---|---|---|---|
  | 50 | 610/611/612 Hechiceros | 28.000 | 200–300 | 25.000 | 40.000 (era 65.000) |
  | 51 | 596 Demonio Ryghar | 40.000 | 150–250 | 31.000 (era 80.000) | 42.000 |
  | 52 | 619 Asolador de la Muerte | 40.500 | 275–280 | 39.000 | 44.100 |
  | 53 | 559 Dark XoGo | 38.500 | 45–340 | 49.000 | 46.300 |
  | 54 | 613 Profeta Arcano | 55.000 | 185–275 | 61.000 | 48.600 |
  | 55 | 558 Dark MaRcHaO | 45.000 | 50–400 | 76.500 | 51.100 |
  | 56 | 615 Guardian | 64.000 | 215–320 | 95.500 | 53.600 |
  | 57 | 591 Dark Greco | 51.500 | 55–460 | 119.000 | 56.300 |
  | 57 | 618 Asolador de la Muerte (uno, Senda Ilusoria 831) | 48.500 | 325–485 | 119.000 | 56.300 |
  | 58 | 620 Vampiro Trasformado | 60.500 | 335–455 | 149.000 | 59.100 (era 999.999) |
  | 59 | 601 Golem protector del Aire | 72.000 | 360–440 | 186.500 | 62.100 |
  | 60 | 600 Golem protector del Fuego | 75.000 | 410–495 | 233.000 | 65.200 |
  | 60 | 617 Castigador | 70.500 | 525 | 233.000 | 65.200 |
  | 61 | 614 Garveloth (jefe, 833) | 150.000 | 250–300 | 873.000 | 205.200 |
  | 63 | 547 Draco (jefe, 828) | 120.000 | 400–480 (era 1000–5000) | 1.364.000 | 226.300 |
  | 87 | 597 Rey Dragón (jefe de grupo, 826; sin cambios) | 350.000 | 3000–6100 | 1.000.000 | 150.000 |

  Salieron de los campos los 10 Rey Dragón (87): queda uno solo, de jefe de grupo, en el fondo del
  Panteón (826; es el único lugar del mundo donde está, y tira el objeto 1095 de D-265). Salieron
  del inframundo los Hombres lobo, Arañas Gigantes, Águilas, Quarks, Serpientes y los bichos de
  superficie de Atrio/Senda/Salón/Antesala; los Dragones Rojos 520 y 527 (35–38, D-266) pasaron a
  la Mazmorra de Orac 752 (30–40) en lugar de 3 Ogros; el 512 sigue en la Isla Olvidada.
  `faltantes_imperium::entrenador_y_jefes_sin_colocar_ya_estan_en_el_mundo` ahora espera 520 en
  752 y 619 en 764.
- **Cliente nuevo**: el nivel es un Byte y la barra de experiencia ya usaba `Long` y "¡Nivel
  máximo!" con ELU 0; la guía de clase muestra el nivel real en el título (sus tablas llegan al 50,
  del 51 al 60 no hay equipo ni hechizos nuevos).
- **Tests**: `formulas_combate::nivel_60_curva_de_experiencia`,
  `nivel_60_subir_del_50_no_da_nada` (sin opción el 50 no sube; con opción del 50 al 60 sin
  cambiar vida/maná/energía/golpe/skillpoints, skills topean en 100, evasión de 60 = la de 50,
  del 49 al 51 de una vez da 5 skillpoints), `nivel_60_ventaja_pvp` (ejemplos 55/50, 60/45,
  50/50, al revés, configurable, sin opción = VB6, contra una criatura no cambia, hechizo de un
  mago 55 contra un 50), `mundo::inframundo_50_a_60_por_zona`.

## D-448 — Sin sonidos repetidos: sonido de 16 bits para el cliente nuevo (`[compat] sonidos_ext`, P-76)

Decisión del dueño (X-03): *"Sí, exceptuando casos puntuales no quiero sonidos repetidos."*

- **Paquete nuevo** `PaqueteExtra::SonidoExt { wave: u16, x, y }` (servidor → cliente, ID 248,
  sonido integer y x, y bytes, como `PlayWave`). Saludo del cliente nuevo **12**
  (`VERSION_CLIENTE_NUEVO`, `VERSION_SONIDO_EXT`). El cliente lo toca igual que `PlayWave`
  (`juego.rs`, `sonar_en`).
- **Servidor**: `World::play_wave(route, idx, wave: i32, x, y)` (`ao-game/src/sonidos.rs`)
  reemplaza los `PlayWave` que salen de los datos (`WAV=` de los hechizos, también de
  familiares, portal y NPCs que lanzan; `SND1..3` de los NPCs al atacar, recibir daño y morir;
  `SND1` de objetos) y los de las pociones. Para un número de más de 255 manda `SonidoExt` a
  los clientes nuevos con saludo ≥ 12 y `PlayWave` con el sonido de respaldo
  (`sonidos::RESPALDO`: el original que reemplaza) al resto, en la misma ruta (`send.rs`:
  `Datos::PorVersion` elige los bytes por conexión). El VB6 oye exactamente lo de antes.
  `[compat] sonidos_ext` (prendido por defecto; `GameOptions` lo trae apagado): apagado,
  todos reciben el respaldo.
- **Auditoría** (`server-rs/tools/sonidos/auditar.py`, por contenido del archivo: hechizos,
  NPCs, objetos y sonidos del código). Se repetían, entre otros: 16 hechizos con el 26, 9 con
  el 27 (y la muerte de los demonios, 98 = 27), 8 con el 16, 8 con el fuego 83/89 (los de luz),
  7 con el 8 (y la vaca herida), 6 con el 65, 5 con el 56, 4 con el 94; Pregonar la palabra
  de Dios y Destello divino con el grito de muerte de mujer (72 = 74), Honor del Paladín y
  Prevención del mal con la daga +20 (69 = 243), Inmovilizar con el trueno de `/LLUVIA` (105),
  dos hechizos de NPC con el impacto (10), el Bandido atacaba con el sonido de beber, cinco
  criaturas distintas morían con el sonido de los hechiceros (142), el Cíclope con Furia de
  Uhkrul, el Hombre lobo con los lobos, el Bardo con Llamado musical, y todas las pociones
  con el 46. Detalle en `docs-migracion/SONIDOS-NUEVOS.md`.
- **Casos puntuales que siguen compartiendo** (decisión de esta entrada): el mismo hechizo
  en otro rango o variante (13 Metamorfosis; Paralizar/Mirada penetrante; Materializar
  comida/bebida; las dos Bomba mágica, el 97 pasa de 138 a 75 como el 8; Furia de Uhkrul y
  "Campeón de eventos", su copia); familias de criaturas (dragones con su "Terror Rey Dragón",
  lobos, zombies, arañas gigantes, serpientes, gallos, murciélagos, ogros, hechiceros, los dos
  Asoladores, los dos demonios); la misma acción del código en varios lugares y la poción
  violeta = Curar veneno (D-420).
- **89 sonidos nuevos** con ElevenLabs (72 hechizos, 6 pociones: amarilla, verde, roja, azul,
  parálisis y anti-estupidez, y 11 de criaturas), `cliente-editado/WAV/400.wav`..`488.wav`
  (PCM 16 bits mono 22050 Hz, ~-15 dB medio, 4,8 MB); los copia `ao-publicar graficos-nuevos`
  como los de D-436. 2544 créditos (20 por segundo pedido); quedan 6504. Prompts, segundos y
  créditos de cada uno en `server-rs/tools/sonidos/registro_d448.jsonl` (generador
  `generar.py`, plan `plan_d448.json`).
- **Datos** (sólo `WAV=` de `Hechizos.dat`, 73 líneas, y `SND1..3` de `NPCs.dat`, 14 líneas;
  `tools/sonidos/aplicar_datos.py`, idempotente): cada hechizo y criatura apunta a su número
  nuevo; el Lobo 545 pasa a `SND2=9` como los otros lobos.
- **Tests**: `ao-protocol` `sonido_ext_ida_y_vuelta`; `ao-game` `sonidos::tests` (tabla de
  respaldo ordenada y válida); `ao-server/tests/sonidos_unicos.rs`: el cliente nuevo recibe
  `SonidoExt` y el VB6 y el cliente nuevo 11 un `PlayWave` con el respaldo, sin la opción
  todos el respaldo, cada número nuevo tiene su `.wav` y respaldo, y **ningún archivo de
  sonido lo comparten dos hechizos, dos NPCs o un hechizo/NPC y una acción del código fuera de
  `EXCEPCIONES`**. `ao-recursos` `los_hechizos_tienen_sus_sonidos` acepta `WAV=` de más de 255
  que estén en `cliente-editado/WAV`.

## D-451 — Puertos y mercaderes: pirata y cartel de Orac, llegadas de los pasajes y nombres (P-79, P-51)

El dueño: *"Igual que los otros, fijate que hay mercaderes y piratas que en algunos mapas están
apuntando a cualquier lado o tienen nombres erróneos. Revisalo."* Sólo datos (`datos-editados/`)
y una prueba nueva.

**Qué estaba mal**
- **Orac (181)**: no había pirata (M-52) y el cartel del puerto (OBJ1142 "Hacia Orac") no se
  podía leer.
- **Ningún cartel se leía salvo el de la herrería**: los 73 carteles con texto (ciudades,
  templos, bancos, cruces, dungeons…) eran `ObjType=20` (mueble) y el doble clic sólo muestra el
  texto de un `ObjType=8` (`AccionParaCartel`). Pasan a 8 (siguen sin poder levantarse).
- **Pasajes a Banderbill** (OBJ598, 594, 727, 731, 1012, 1030, 1039, 1048): dejaban en
  (61, 67, 66), agua a 12 baldosas del pirata; el warp terminaba en la baldosa libre más cercana.
  Ahora (61, 67, 54), al lado del pirata (68, 54).
- **Pasajes a Arghâl** (OBJ596, 600, 724, 729, 1010, 1028, 1037, 1046): dejaban en (150, 35, 28),
  al principio del muelle, a 11 baldosas del pirata. Ahora (150, 45, 39), al lado del pirata (46, 39).
- **Precios de ida distintos de los de vuelta**: Nix → Arghâl 9500 (vuelta 6500), Rinkel → Arghâl
  6000 (vuelta 6500), Suramei → Illiandor 6000 (vuelta 3000). Quedan 6500, 6500 y 3000.
- El resto de las llegadas (Nix, Rinkel, Nueva Esperanza, Tiama, Illiandor, Lindos, Suramei) ya
  dejaban en tierra al lado del pirata; ningún pirata vendía un pasaje a su propio puerto y todos
  los nombres "Pase: X a Y" coincidían con el destino.
- **Nombres**: los piratas se llamaban "PirataNix", "PirataNuevaEsperanza"… (y el de Suramei sólo
  "Pirata"); los comerciantes de cada ciudad "SastreRinkel", "Herrero Armas Rinkel", "Herrero
  armaduras Illiandor", "Herrero General Orac", "Herrero General Ullathorpe"… y los genéricos
  "HerreriaGeneral", "SastreGeneral", "ArmadurasGeneral". En el Fuerte Arandae (475), que junta
  a los sastres y herreros de todas las ciudades, aparecían 11 "Sastre…" pegados con el nombre de
  otra ciudad. También "Granjero Norte Ullathorpe" (puesto en el Sendero del Norte 7 y en los
  Terrenos de Banderbill 65), "Comidas Newbie Dungeon" y "Tabernero Newbie Dungeon".

**Arreglos**
- `obj.dat`: pasajes "Pase: X a Orac" en los huecos de cada bloque (OBJ1013 Tiama, 1032
  Illiandor, 1041 Lindos, 1050 Suramei, 1054 Rinkel, 1059 Nix, 1064 Banderbill, 1069 Nueva
  Esperanza, 1074 Arghâl), "Pase: Orac a X" (OBJ1919–1927) y un cartel por puerto (OBJ1928–1937,
  `ObjType=8`, gráfico 960): "Puerto de X. El pirata del muelle lleva a … Cómprale un pase y úsalo
  a su lado para zarpar." `NumOBJs=1937`.
- `NPCs.dat`: NPC 140 "Pirata de Orac" (`NpcType=7`, el mismo aspecto que los otros, 9 pasajes);
  cada pirata vende además el pasaje a Orac (`NROITEMS=9`) y se llama "Pirata de <ciudad>".
  Comerciantes: "Sastre de <ciudad>", "Herrero de Armas de <ciudad>", "Herrero de Armaduras de
  <ciudad>" (NPC 16–30, 37, 39, 54–56, 70, 71, 99, 102, 122–125, 148, 149, 167; el de Orac y el
  de Lindos venden armas, como los "Herrero Armas" de las otras); genéricos 7 "Herrero de Armas",
  12 "Sastre", 38 "Herrero de Armaduras", 9 "Granjero", 42 "Comidas", 43 "Tabernero". El nombre
  con la ciudad queda bien también en el Fuerte Arandae (cada puesto vende lo de su ciudad). No
  cambia lo que vende ninguno. "Bienvenido mi Herrería" → "Bienvenido a mi herrería" (NPC 16).
- Mapas: pirata 140 en el Puerto de Orac 181 (36, 44), al final del muelle; cartel al lado de
  cada pirata (copiados de `Servidor/Maps` los que no estaban editados: 99, 111, 150, 217).
- `tools/guia_datos.py`: `nombre_vendedor` saca el " de" que queda al quitar la ciudad.
- `PLAN-MUNDO.md`: M-52 hecha.

**Puertos** (pirata, llegada de los pasajes y cartel):

| puerto | mapa | pirata (NPC) | pirata en | llegada | cartel |
|---|---|---|---|---|---|
| Nix | 34 | 107 | 26,78 | 27,77 | 28,79 |
| Banderbill | 61 | 106 | 68,54 | 67,54 | 69,52 |
| Arghâl | 150 | 108 | 46,39 | 45,39 | 45,41 |
| Rinkel | 99 | 116 | 50,33 | 51,33 | 52,32 |
| Nueva Esperanza | 111 | 109 | 78,65 | 79,65 | 79,63 |
| Tiama | 217 | 139 | 53,12 | 54,12 | 54,10 |
| Illiandor | 179 | 141 | 68,50 | 69,50 | 69,52 |
| Lindos | 64 | 142 | 68,59 | 67,59 | 68,57 |
| Suramei | 183 | 143 | 38,49 | 39,49 | 39,51 |
| Orac | 181 | 140 | 36,44 | 35,44 | 36,42 |

**Precios** (monedas; el de vuelta es igual al de ida; Orac según la distancia en el mapa del
mundo, como los demás):

| desde \ a | Nix | Banderbill | Arghâl | Rinkel | Nueva Esperanza | Tiama | Illiandor | Lindos | Suramei | Orac |
|---|---|---|---|---|---|---|---|---|---|---|
| Nix | — | 1500 | 6500 | 1000 | 4500 | 8000 | 6000 | 4500 | 6000 | 6000 |
| Banderbill | 1500 | — | 1000 | 2000 | 6500 | 10500 | 4000 | 8000 | 7000 | 5000 |
| Arghâl | 6500 | 1000 | — | 6500 | 5000 | 9500 | 3300 | 7000 | 5000 | 4000 |
| Rinkel | 1000 | 2000 | 6500 | — | 3500 | 12000 | 4500 | 3500 | 4000 | 4000 |
| Nueva Esperanza | 4500 | 6500 | 5000 | 3500 | — | 14000 | 5500 | 3000 | 3000 | 4000 |
| Tiama | 8000 | 10500 | 9500 | 12000 | 14000 | — | 15000 | 11000 | 15000 | 12000 |
| Illiandor | 6000 | 4000 | 3300 | 4500 | 5500 | 15000 | — | 4000 | 3000 | 3500 |
| Lindos | 4500 | 8000 | 7000 | 3500 | 3000 | 11000 | 4000 | — | 6000 | 3000 |
| Suramei | 6000 | 7000 | 5000 | 4000 | 3000 | 15000 | 3000 | 6000 | — | 3000 |
| Orac | 6000 | 5000 | 4000 | 4000 | 4000 | 12000 | 3500 | 3000 | 3000 | — |

Queda para decidir: desde las ciudades de la Sagrada Orden y de la República también se puede
comprar el pasaje a Orac (los guardias del Caos atacan al que llega); si no se quiere, se sacan
los `Obj9` de esos piratas.

Prueba: `ao-server/tests/puertos.rs` (cada puerto tiene un pirata "Pirata de X" y un cartel
"Puerto de X." que se lee a 4 baldosas o menos; el de Orac vende 9 pasajes; sólo los piratas
venden pasajes; cada pasaje se llama "Pase: <origen> a <destino>", no va a su propio puerto, cada
pirata lleva a todos los otros puertos, la llegada es una baldosa libre de tierra sin techo,
salida ni objeto a 2 baldosas o menos del pirata de destino, y ida y vuelta cuestan lo mismo).

## D-447 — Diseños propios para lo que era un recoloreo de otro objeto (P-73)

Pedido del dueño: *"Hay nuevos ítems que no tienen nuevo estilo ni nada, son réplicas de otros
en otros colores. Un ejemplo muy bruto es el escudo de tortuga para cazadores, lo multiplicaste y
cambiaste de color N veces nomás."*

- **Inventario**: 160 íconos que eran recoloreos (cambio de tono de otro ícono): los 143 de
  D-440 (`iconos_unicos`: 43 armas, 51 cuerpos, 19 cascos/gorros, 20 escudos —entre ellos los
  10 broqueles 1909–1918 que eran el Escudo de Tortuga en 10 colores—, 6 flechas y los 4 trofeos),
  los 9 de las armaduras de facción de D-415 (Asesino Imperial/Caos/Miliciano, Vestimentas,
  Guerrero y Túnica de Hechicero Miliciano), el del Gorro de Hechicería (Adepto) y 7 de los sets
  que salían casi iguales a su base o entre sí (Placas Glaciales, Yelmo Glacial, Escudo Glacial,
  Túnica Celestial y las espadas Silvestre/Celestial/Abisal). Puesto: los 10 broqueles usaban el
  escudo 6 (tortuga); los escudos de los sets (33–36), las armas en la mano (33–48), los gemelos
  para bajos de los sets (511–537 impares) y los cuerpos de D-415 (483–501, 508, 509) eran
  recoloreos de gráficos del cliente. Tabla completa en GRAFICOS-NUEVOS.md («Rediseño»).
- **Íconos nuevos (160)**: PixelLab bitforge 32×32 **sin imagen inicial**, con la descripción del
  objeto según su nombre y el ícono original como estilo (paleta y trazo del juego); cuando el
  estilo arrastraba la misma composición (dagas, espadas, broqueles, trofeos, gorros) se pidió
  sin estilo. En los cuerpos se borra la cabeza que dibuja PixelLab (`sin_cabeza`). Los GrhIndex
  **no cambian**: sus líneas de `graficos-nuevos.txt` apuntan ahora a `Graficos/19600–19602.bmp`
  (obj.dat no se toca para los íconos).
- **Escudos en la mano**: la cara del escudo es el ícono nuevo achicado dentro de la silueta de un
  escudo del juego que va con el nombre (redondo, ovalado, octogonal, de punta, almendrado); dorso
  y canto con los tonos oscuros del ícono. Broqueles 1909–1918 → **escudos nuevos 40–49**
  (`escudos-nuevos.txt`, `Anim=` en obj.dat; gráficos 28100–28359 en el hueco del cliente);
  escudos de los sets 33–36 con cuadros nuevos (mismos números).
- **Cuerpos** (35: los 14 gemelos para bajos de los sets y los 21 de D-415): bitforge sobre la hoja
  entera (el recoloreo como imagen inicial, fuerza 600; estilo = la versión alta del set o el
  cuerpo original; paleta forzada = el ícono nuevo), recortado a la silueta original con la piel
  del original. Los de facción conservan su color (azul, rojo/negro, naranja) con otro dibujo.
- **Armas en la mano** (16 de los sets): mismo método (fuerza 550, recorte a la silueta + 1 px).
  A 2–3 px de ancho la silueta es la del arma base: cambian el dibujo de la hoja/empuñadura y la
  paleta (la del ícono), no la forma.
- **Sin cambio (siguen siendo recoloreos)**: los 10 cascos/gorros de los sets (44–53). Se
  probaron bitforge sobre la hoja, bitforge 64×64 + rotaciones e init fuerte: a 16×25 PixelLab
  los agrisaba o deformaba y no quedaban alineados a la cabeza. Sus **íconos** sí son propios.
  Tampoco se tocó el compartir cuerpo/arma puesto entre objetos distintos (como en el VB6).
- `ao-recursos::nuevos::agregar_anims_dat`: un hueco en `armas-nuevas.txt`/`escudos-nuevos.txt`
  (37–39 quedan reservados para otro trabajo) se escribe como secciones vacías (`Dir1..4=0`);
  antes era un error.
- Scripts: `tools/graficos_nuevos/rediseno.py` (arma todo sin API, idempotente; lo llaman al
  final `set_glacial.py`, `sets_tematicos.py` y `gen.py` para que volver a correrlos no deshaga
  el rediseño), `rediseno_pl.py` (pedidos a PixelLab), `rediseno_prompts.py` (qué dibujar),
  `pl_api.py` (cliente; espera los 429). Salidas en `pixellab/rediseno/` (`iconos/`, `puestos/`,
  `init/`, `elegidos.json` = semilla elegida) y `rediseno.json`.
- PixelLab: **375 generaciones** (todas en `pixellab/rediseno/costos_pixellab.log`, con pedido,
  semilla y saldo; incluye ~25 de pruebas); quedan 1556 del mes.
- Pruebas: `equipamiento::ningun_icono_nuevo_es_recoloreo_de_otro` (ningún ícono de
  `cliente-editado/` de un objeto que se consigue tiene la misma silueta —IoU del alfa— y el mismo
  dibujo en brillo —correlación de luminancia ≥ 0,85— que otro ícono de un objeto que se
  consigue; antes del rediseño daba 279 pares), `equipamiento::los_broqueles_tienen_escudo_propio_en_la_mano`
  y el test de `agregar_anims_dat` con hueco.

## D-449 — Herramientas de administración: panel de estado, botón "Publicar" y editor de personajes (P-77)

Decisión del dueño (X-06, 18/12): "Para el backup es muy temprano, el resto me gustan todos".
Tres herramientas; ninguna cambia el juego.

**1. Panel de estado** (`ao-server/src/estado.rs`, `estado.html`). `/estado` (página que se
actualiza sola cada 5 s) y `/estado.json` en el HTTP que ya atendía el puerto del juego para las
actualizaciones del cliente (`http.rs`): no se abre ningún puerto. Muestra versión (la del paquete
y el commit si se compiló en GitHub Actions: `option_env!("GITHUB_SHA")`), encendido desde,
último despliegue (última línea de `deploys.log` en `[log] dir`), CPU (desde el pedido anterior y
promedio) y memoria RSS del proceso (`/proc/self`), jugadores conectados (nombre, nivel, clase,
mapa, posición, GM), cuenta por mapa, NPCs vivos, tiempos del loop (vueltas/s, ticks de juego/s,
ms promedio y máximo de la ventana y desde que arrancó, % ocupado), tráfico (lecturas y bytes de
entrada, envíos y bytes de salida por segundo, conexiones) y los últimos 60 WARN/ERROR del log
(una capa de `tracing` que sólo se activa con esos niveles).
- Costo: el loop de juego (`net.rs`, ahora con un `enum Paso` para medir cada vuelta) acumula
  contadores locales sin locks y una vez por segundo (en el tick de `Auditoria`) arma la
  instantánea y la publica reemplazando un `Arc` bajo un `Mutex` (un lock por segundo del juego
  y uno por pedido del panel). CPU, memoria y el log de despliegues se leen al atender el pedido,
  fuera del juego. Sin panel no se mide nada.
- Seguridad: `[admin] token` en `server.toml` (vacío o de menos de 12 caracteres = apagado, 404).
  Se acepta `?token=` o `Authorization: Bearer`; comparación en tiempo constante; un token
  equivocado da 401 tras 300 ms; el token no se loguea (la ruta logueada no lleva la query y
  `Debug` de la configuración lo tapa); respuestas con `no-store`, `no-referrer`, CSP y
  `X-Frame-Options`. El token va **sólo** en `/etc/coverao/server.toml` del VPS (el del repo trae
  la sección comentada y un test verifica que no tenga token). Sin carpeta de actualizaciones,
  con panel prendido igual se atiende HTTP (todo 404 salvo el panel: `Config::http_servidor`).
- Pruebas: `ao-server/tests/panel_estado.rs` (401 sin token, con uno equivocado, con un prefijo
  del bueno y con uno más largo; 200 con `?token=` y con Bearer; JSON con todas las claves y
  ticks medidos; HTML con CSP; los avisos del log llegan al JSON; instantánea de un mundo con 3
  jugadores logueados y uno no: orden, clases, cuenta por mapa) y tests unitarios de
  `estado.rs` (comparación del token, medidor, avisos acotados) y `config.rs` (`admin_token`).

**2. Botón "Publicar" del editor de datos** (`ao-dateditor/src/publicar.rs`, pestaña Publicar).
Revisa y después hace `git add -A -- datos-editados cliente-editado`, `git commit` y `git push
<remoto> HEAD:refs/heads/<rama>` con el git local (nunca `--force`; `GIT_TERMINAL_PROMPT=0` para
no colgarse pidiendo contraseña en la consola). Muestra la lista de archivos con líneas +/− y,
después de publicar, el enlace al commit y a GitHub Actions de la rama (armado desde la URL del
remoto, https o ssh). Se niega sin tocar nada si: hay archivos modificados o preparados fuera de
esas carpetas (los nuevos sin seguimiento fuera sólo se avisan y no viajan), la rama está atrás de
la del remoto tras `git fetch` (ofrece "Traer lo nuevo": `git pull --ff-only --autostash`, y
después relee los archivos abiertos), la validación da errores, HEAD está suelto o no hay nada
que publicar. Un commit de datos que quedó sin subir (push fallido) se puede publicar después;
uno que toca otros archivos, no. Avisa si la rama no es una de las que despliega el pipeline.
- Validación (`herramientas::validar_publicacion`): en cada archivo de datos cambiado, los errores
  del editor (registro por registro, `Balance.dat` entero y la prueba de carga con los lectores
  del servidor) que **agrega** la edición respecto del original de `Servidor/` (como el
  pipeline, lo viejo no frena); sin los números de gráficos, que dependen de lo que haya en
  `Cliente/` de esa PC y el pipeline no revisa. Además corre `tools/revisar_datos.py` (el mismo
  freno del pipeline, incluye mapas) si encuentra `python3`, `python` o `py -3`; sin Python
  avisa y sigue. Para que la revisión de obj.dat sea rápida se recorre el archivo una sola vez
  (buscar cada sección por nombre lo recorría entero por registro).
- El editor de mapas es otro programa (no comparte el servidor web): sus mapas se guardan en
  `datos-editados/Maps/` y se publican desde esta misma pestaña.
- Pruebas: `ao-dateditor/tests/herramientas.rs` con un remoto pelado y clones temporales: nada
  para publicar, cambio fuera de las carpetas (modificado y preparado), validación con errores,
  mensaje vacío, copia atrasada (otro clon sube algo; "Traer lo nuevo" conserva el cambio de
  datos), publicación correcta (el remoto queda con el commit y sólo los archivos de datos; el
  archivo suelto de afuera no viaja), HEAD suelto, commit pendiente de datos sí y de código no.

**3. Editor de personajes** (`ao-dateditor/src/personajes.rs`, pestaña Personajes). Abre los
`.chr` de una carpeta de copias (`--charfiles`, por defecto `personajes/` en la raíz del repo,
agregada a `.gitignore`; también se cambia desde la página) y edita nivel, experiencia, ELU, oro y
banco, skills libres, clase, raza, género, hogar (lista de `Ciudades.Dat`), muerto, posición,
atributos, vida/energía/maná/golpe/sed/hambre, facción (los seis flags y el rango), inventario
1..36, bóveda 1..40, hechizos H1..H35, mascotas y `[FAMILIAR]` (Tipo, Nombre, Nivel, Exp, MinHP,
Muerto; `[FAMILIARES]` se muestra sin editar), con buscadores de objetos (con ícono), hechizos y
criaturas. Escribe con `CharFile::save_to` de `ao-data` (el `SaveUser` que usa el servidor) sobre
el archivo existente, así quedan todas las secciones que no maneja (`[Guild]`, `Logged`,
`[CONTACTO]`...) y el formato lo leen el VB6 (Obj1..Obj25) y el servidor Rust (Obj26..Obj36 y
`[Equipo]`, D-439); `LastIP1..5` se restauran tal cual (el editor no es un login).
- Se niega si el archivo dice `Logged=1` (personaje en juego), si cambió en el disco desde que se
  abrió (hash), si se cambia o vacía el objeto de una casilla equipada (la cantidad sí) o se toca
  una ranura de equipo 37..43, y con objetos o hechizos inexistentes, cantidades fuera de 1..10000,
  oro de más de 90 millones (`MAXORO`), skills fuera de 0..100, posición fuera de 1..100, nivel 0,
  mínimos mayores que máximos o valores del familiar no numéricos. `CantidadItems` (inventario y
  bóveda) se corrige por la diferencia de casillas ocupadas y `NroMascotas` se recuenta. Antes de
  escribir deja `NOMBRE.chr.bak` con lo anterior y después verifica que `CharFile::load` lo lea
  (si no, restaura).
- Sin comando de GM nuevo: en el VPS se edita con el personaje afuera (el servidor sólo lee el
  `.chr` al entrar) o con el servidor apagado; pasos en `deploy/EDITAR.md`.
- Pruebas: `ao-dateditor/tests/herramientas.rs`: ida y vuelta de `ETER.chr` (cambios de todo
  tipo, se vuelve a cargar con `ao-data` y se compara campo por campo, lo no tocado queda igual,
  `LastIP1` intacto, `.bak` igual al original, guardar otra vez sin cambios es idempotente) y
  rechazos (equipado, ranura de equipo, ocho valores inválidos, conectado, versión vieja, nombres
  con rutas) sin escribir nada.

Documentación: `deploy/EDITAR.md` ("Herramientas de administración"); `deploy/server.toml` y
`server.toml.example` con la sección `[admin]`.

## C-209 — Los macros de objeto siguen con otra casilla del mismo objeto

Los macros guardaban solo la casilla del inventario: al terminarse las pociones de esa casilla
el macro (y el auto-usar de F10/F11) dejaba de andar aunque hubiera otra pila del mismo objeto,
y había que volver a asignarlo. Ahora el macro recuerda también el objeto (`obj` en
`coverao.toml`; los macros viejos lo aprenden la primera vez que se usan) y, si su casilla se
vació o cambió, usa la primera otra casilla con ese objeto, igual que los atajos
(`atajos::buscar_objeto`). Aplica a usar, auto-usar y equipar (`clasica.rs::casilla_macro`).

## D-453 — Tope de atributos de los hechizos como el de las pociones; Prevención del mal con defensa y resistencia (P-83, P-84)

El dueño: *"La agilidad llega hasta el 32 nomás tomando pociones"*. Con `tope_pociones_atributo`
(D-084) las pociones de agilidad y fuerza topean en el doble del valor original
(`UserAtributosBackUP`) y nunca pasan de 35; los hechizos (Celeridad, Fuerza, los de Paladín)
sólo topeaban en 35 y podían pasar a las pociones. Decidió: **mismo tope que las pociones**, y para
Prevención del mal (cuyo +10 de agilidad casi no sumaba con ese tope) **defensa y resistencia**.

- **`[compat] tope_hechizos_atributo`** (prendida en `Compat::default()` y en
  `deploy/server.toml`, apagada en `GameOptions::default()`): un hechizo que sube agilidad o
  fuerza (`SubeAG=1`/`SubeFU=1`, `hechizos.rs`) topea en `min(2 × original, 35)`; sin backup no
  se topea, como las pociones. Apagada: sólo 35, como el VB6. Los hechizos de NPC sólo bajan
  atributos (D-291): no cambian.
- **Resistencia mágica temporal**: clave nueva `ResistenciaMagica=` de `Hechizos.dat`
  (`ao-data` `Hechizo::resistencia_magica`; el VB6 no la lee). Con `[compat] resistencia_magica`
  el hechizo la da al usuario por 1200 ciclos (como la defensa de D-261; `flags.rm_hechizo`,
  `rm_hechizo_cont`, se limpia al salir) y `reducir_dano_magico` la resta del daño de los
  hechizos junto con la de los objetos "(RM +N)", antes del porcentaje de la skill.
- **Prevención del mal (90)**: sin `SubeAG`; defensa +15 (`SubeTipo=3`) y `ResistenciaMagica=10`;
  `Desc` "Aumenta la defensa y la resistencia mágica por un tiempo.". No se tocó su `wav=`.
- Pruebas (`hechizos_en_venta.rs`): `hechizos_de_atributo_topean_como_las_pociones` (base 16:
  diez pociones de agilidad y diez Celeridad quedan en 32; sin la opción el hechizo llega a 35),
  `prevencion_del_mal_da_defensa_y_resistencia_magica` (defensa 15 y resistencia 10, la
  agilidad no cambia, 100 de daño mágico entra como 90 y todo se va con el efecto) y
  `los_hechizos_de_paladin_90_y_91_se_venden` actualizada.

## C-208 — La tienda chica mostraba objetos de la tienda grande anterior (P-85)

El dueño: *"Viste que hay en el vendedor de caballos túnicas y gorros, así con casi todos los
mercaderes"*. El servidor manda las casillas de la tienda (la 1 primero) antes de
`CommerceInit`; una tienda de 25 no pisa las casillas 26–50, y el cliente nuevo seguía mostrando
las de la tienda de 50 abierta antes (túnicas y gorros del sastre en el vendedor de caballos).
Con la casilla 1 y el comercio cerrado se vacía la lista (`juego.rs`, `poner_casilla_tienda`);
con el comercio abierto (compra o venta) sólo cambia esa casilla. El cliente viejo no tenía el
problema (vacía la lista al cerrar). Prueba:
`juego::tests_tienda::la_tienda_chica_no_muestra_lo_de_la_grande_anterior`.

## D-454 — Cuenta regresiva de parálisis sobre las criaturas (`[compat] timers_paralisis`, P-89)

El servidor manda `PaqueteExtra::EstadoNpc` (ID 239, saludo 13) con los milisegundos de
parálisis o inmovilización que le quedan a una criatura (`(contador + 1) × IntervaloNpcAI`),
cuando empieza, se renueva o se termina, y a quien la ve aparecer. El cliente nuevo cuenta hacia
atrás y lo dibuja arriba de la criatura ("3.2s"; celeste = paralizada, amarillo = inmovilizada).
El VB6 no recibe nada. Pendiente: una casilla en Opciones para apagarlo.

## D-455 — Los carteles se ven en el mapa; íconos de arcos, flechas y otros que no se entendían (P-95, P-96)

- **Carteles invisibles**: el VB6 no manda los objetos fijos (`EsObjetoFijo`: foros, carteles,
  árboles, yacimientos) porque el cliente los trae en su mapa. Los carteles de CoverAO eran casi
  todos `ObjType=20` (mueble, se mandan); D-451 los pasó a 8 para poder leerlos y quedaron
  invisibles aunque bloqueaban. Ahora `areas.rs` manda también los `OT_CARTELES`. Además
  OBJ609 ("Hacia Arghâl") tenía `GrhIndex=0` también en el original: pasa a 960 como los otros
  carteles de camino.
- **Íconos rehechos con PixelLab** (estilo tomado del ícono original del mismo tipo, no de una
  espada): Arco Reforzado, Arco Largo, Arco de Guerra, Arco de Batalla, Arco Largo de Fresno
  Negro, Ballesta Pesada, Flecha Afilada, Flecha de Acero, Flecha de Punta Dentada, Báculo
  Exorcista y Daga Arrojadiza +1 (`rediseno_prompts.py`, `elegidos.json`; 42 generaciones).
  Los arcos ya usaban en la mano la animación de arco (Anim 7 o la del set), no la de espada.

## D-456 — Ícono propio de la Daga Arrojadiza común (P-97)

OBJ671 y OBJ576 (newbies) usaban el ícono original 927 (tres cuchillas en abanico), que no se
entendía. Pasan al GrhIndex nuevo 32732 (`Graficos/19670.bmp`), hecho con PixelLab
(`tools/graficos_nuevos/daga_arrojadiza.py`): un cuchillo de hoja ancha sin guarda.

## D-457 — Pociones, hechizos y golpes más rápidos, con tiempos por clase (P-92, P-93)

Pedido del dueño: pociones cada 0,25 s, hechizos y golpes "apenas más rápidos" y tiempos que
varíen "muy poco" según la clase (el mago, ~1,025).

- `datos-editados/Server.ini`: pociones 300 → 250 ms, hechizos 1400 → 1300, golpes 1500 → 1400 y
  flechas a 1300.
- `datos-editados/Dat/Balance.dat`: secciones nuevas `[MODVELGOLPE]`, `[MODVELHECHIZO]` y
  `[MODVELFLECHAS]`; el tiempo de cada clase es la base dividida por su valor. Mago: golpe 0,975
  (1436 ms) y hechizo 1,025 (1268 ms). Sin esas claves (los datos originales) queda como el VB6:
  por eso no hace falta una opción `[compat]`.
- El cliente nuevo recibe sus tiempos en `PaqueteExtra::Intervalos` (ID 238, saludo 14) al entrar
  y al cambiarle la clase con `/MOD`; antes los tenía fijos en el código.
- Pociones: el servidor acepta del cliente nuevo una poción hasta 60 ms antes de tiempo (la demora
  de la red variaba y se comía tomas), descontándolo de la siguiente: el ritmo no pasa de 1 cada
  250 ms. Un intento adelantado que se ignora tampoco gasta el intervalo general de usar objetos
  (125 ms): atrasaba a la que venía a tiempo.
- Al lanzar más seguido se recupera menos energía entre lanzamientos: `StaRequerido` baja en los
  hechizos de caza para que cazar siga sin agotar la energía: Bomba mágica 20 → 19, Tormenta de
  fuego 60 → 55, Misil mágico 15 → 14, Descarga eléctrica 25 → 23, Ráfaga ígnea 35 → 33 y Esfera
  de relámpagos 28 → 27.

Pruebas: `pociones.rs`, `reportes_jugadores::cada_clase_tiene_sus_tiempos`, `auditoria_hechizos.rs`.

## D-458 — Escudo ancestral: ya no tapa la espalda (P-94)

La Égida del Árbol Ancestral (escudo 49, `Graficos/19616.bmp`) se había dibujado sobre la silueta
del escudo original 26, que ningún objeto usa y que mirando al norte se dibuja entero sobre la
espalda. `tools/graficos_nuevos/escudo_ancestral.py` rehace los cuadros sobre la silueta del
escudo 23: de espaldas sólo asoma al costado, como los demás. Se miraron los otros escudos: ninguno
más tapa la espalda.

## D-459 — El Vestido de Bruja pasa del nivel 15 al 22

OBJ513 y OBJ514 (sólo mujeres) tienen defensa 20/30 como en el original, lo de una túnica de nivel
20 a 23, pero D-413 les había puesto nivel 15: una maga no mejoraba la túnica entre el 15 y el 25.
Se detectó recorriendo la escalera de cuerpo de cada clase; las demás, altas y bajas, no tienen
huecos de más de 5 niveles que no estén exentos en `equipamiento.rs`.

## D-460 — Olvidar un hechizo

El libro tiene 35 lugares (`MAXUSERHECHIZOS`) y una clase mágica puede comprar más de 80
pergaminos; el VB6 no tiene forma de sacar uno, así que un libro lleno era definitivo (salvo los
que reemplazan a otro, D-446). En el cliente nuevo, clic derecho sobre el hechizo en Conjuros (o
`/OLVIDAR` con uno elegido) pregunta y manda `OLVIDARHECHIZO lugar hechizo`. El servidor comprueba
que ese hechizo esté en ese lugar y no deja olvidar los que ningún pergamino enseña ("Llamado al
familiar"). Prueba: `mejora_hechizos::olvidar_un_hechizo_hace_lugar`.

## C-211 — Consola: pestaña "Todo", mensajes agrupados y elegir cuáles ver (P-90, P-91, P-89, P-96)

- Pestañas Todo / Chat / Combate / Global; "Todo" es la de fábrica y se recuerda la última elegida.
- Un mensaje igual a otro de las últimas 4 líneas (12 s) no agrega renglón: suma un contador
  ("(x3)").
- Opciones → Consola: qué tipos de mensaje se ven (`mensajes.rs` los clasifica por su texto). De
  fábrica se ocultan los golpes del otro que no llegan, las palabras mágicas (ya salen sobre el personaje) y los
  avisos internos del servidor.
- Opciones → Jugabilidad: casilla para apagar la cuenta de parálisis sobre las criaturas (D-454).
- Ventana del cartel: la tabla entera con el texto centrado, sin el dibujo del objeto encima.

## D-461 — Los pozos funcionan (`[compat] pozos`)

Los pozos (`ObjType=40`, mapas 16, 109, 158, 186, 410, 847 y 848) no hacían nada: el VB6 de este
repo no tiene el tipo. Como `AccionParaPozos` de CoverAO V0.9, clic derecho a 3 baldosas o menos:
el Pozo Mágico llena el maná y el Pozo de Agua, la sed. Agregado: los avisos cuando no hace falta o
la clase no usa maná, y que muerto no se puede. Prueba:
`trabajo_herramientas::los_pozos_llenan_el_mana_y_la_sed`. Cierra la fila 14 de AUDITORIA-3 en lo
que afecta al juego (los libros y esposas no hacen nada tampoco en V0.9).

También (`avisos_trabajo`, D-110): construir sin el serrucho equipado o sin skill suficiente ahora
avisa; el VB6 no decía nada (`trabajo_herramientas::construir_sin_serrucho_o_sin_skill_avisa`).

## C-212 — Sin tirón la primera vez que se abre la tienda, la bóveda o las estadísticas

Quedaba de D-418: la primera vez se decodificaba el `.jpg` de la ventana y se reescalaba con Lanczos
(~15 ms). `App::precargar_imagenes` (`clasica.rs`) las deja listas de a una en las pantallas de
entrada (las 7 en ~1,5 s) y las rehace si cambia el tamaño de la ventana. Comprobado con el cliente
de demostración: al abrir la tienda y la bóveda ya no se genera ninguna imagen.

## C-213 — Los gráficos del mapa se cargan de a poco en otro hilo

Cada `Graficos/<n>.bmp` se leía y decodificaba la primera vez que se veía, en el hilo del juego:
microcortes al caminar por zonas nuevas y ~200 ms al abrir el mapa del lugar. Ahora, al entrar a un
mapa, un hilo aparte los decodifica (`recursos.rs`, `Adelantos`), primero los más cercanos al
personaje, y el juego sólo los sube a la placa de video, uno por cuadro como mucho
(`Mundo::adelantar_graficos`). En el mapa de la demostración los 27 que faltaban quedan listos 0,65 s
después de entrar y después no se carga ninguno. Las texturas se liberan al cambiar de mapa con más
de 1000 gráficos cargados (antes 1500), porque ahora se llega antes. Responde también a P-75
(precargar): sólo el mapa en el que se está, no todos.

## D-462 — Un cartel con el nivel recomendado en cada entrada a un dungeon (M-50, P-101)

De 40 entradas (dungeons, portales a la Isla Shilian, a las Ruinas del Destino y al Newbie Dungeon)
sólo 5 tenían cartel, y ninguno decía para qué nivel era.

- `obj.dat`: OBJ1938–1961, `ObjType=8` con el gráfico 960 de los carteles de camino. Los niveles salen
  de `MUNDO-INVENTARIO.md`. A los originales de Marabel, Gaugin, Mina de Oro, Cristal, Veriil y Zero
  se les agregó sólo "Nivel recomendado: …" al final. El de Dungeon Zero (OBJ860) existía pero no
  estaba puesto en ningún mapa: va en la Tundra Zero 201 (50, 54).
- Mapas: 29 en `datos-editados/Maps` (sólo cambia la lista de objetos). Uno por cada boca, al costado
  del paso, sin bloquear la casilla y elegido con el mapa dibujado para que no lo tape un árbol.
- El cartel original del Newbie Dungeon (OBJ225) no se repite en las ciudades: es enorme y dice "zona
  segura controlada por el imperio" (hay portales en ciudades de la República y neutrales).
- `tools/carteles_entradas.py` (se puede volver a correr). Prueba:
  `mundo::las_entradas_a_dungeons_tienen_cartel_con_nivel`.

## D-463 — Las ciudades de una facción no atienden a sus enemigos, y los piratas no los llevan (P-102, P-103)

Decisión del dueño (24/12/2026): "eso tiene que pasar entre todas las facciones, si estas en nix y sos
caos, no podes usar los mercaderes de ahi ni curas ni veterinario, pero si sos imperial solo podes
viajar a ciudades imperiales o neutrales". No existe en el VB6.

- `[compat] comerciantes_faccion`: los comerciantes (doble clic y `/COMERCIAR`) y la veterinaria de una
  ciudad de facción dicen "No atiendo a los enemigos de <ciudad>." Usa la tabla de los guardias
  (`enemigo_de_ciudad`, D-088), como ya hacían los sacerdotes. Las ciudades neutrales atienden a todos.
- `[compat] pasajes_faccion`: no se vende, ni se usa si ya se tenía, un pasaje a una ciudad enemiga
  (comprar, "Viajar ya" y usar el pasaje: `pasaje_a_ciudad_enemiga`). A Orac sólo viaja el Caos; a
  Rinkel, Nueva Esperanza y Tiama, cualquiera. Los renegados cuentan como del Caos (`bando`, D-075).
- El pirata atiende a todos aunque la ciudad sea enemiga: si no, quien llegó no podría salir de una isla.
  El banquero tampoco cambia (el dueño nombró mercaderes, sacerdotes y veterinario).
- Pruebas: `ciudades::comerciante_no_atiende_a_enemigos`, `ciudades::piratas_no_llevan_a_ciudades_enemigas`.

## D-464 — Armas de dos manos, sólo con escudos para dos manos (P-99)

Decisión del dueño (24/12/2026): "hay escudos que defienden mucho menos pero son para 2 manos, evaden
golpes normal, pero defienden menos". Es la regla de CoverAO V0.9 (`InvUsuario.bas:1039` y `1240`,
`DosManos`), que el VB6 de este repo no tiene. `[compat] armas_dos_manos`:

- Se lee `DosManos` de `obj.dat` en armas y escudos. Con un arma de dos manos no se puede poner un
  escudo común. Al revés, V0.9 no dejaba equipar el arma; acá el escudo se quita solo y vuelve al
  inventario (sin lugar, queda sin equipar en su ranura). Los personajes guardados con la combinación
  vieja pierden el escudo al entrar, con aviso y sin perder el objeto.
- Los escudos ya estaban en los datos: Escudo de Madera, de Tortuga (y +1), Arcano y los 10 broqueles,
  rodelas y égidas 1909–1918 (niveles 0 a 48; hasta el 39 en tienda). La evasión y el rechazo con
  escudo no dependen del escudo (`PoderEvasionEscudo`), así que evaden igual; la defensa es la mitad o
  dos tercios de la de uno común.
- `obj.dat`: `DosManos=1` en los arcos y ballestas que no lo tenían (989, 1355, 749, 564 y 655), para
  que la regla sea la misma con todos.
- La descripción del objeto lo dice, y la guía de clase recomienda al Cazador escudos para dos manos.
- Pruebas: `inventario_equipo::armas_de_dos_manos_solo_con_escudo_para_dos_manos`,
  `equipamiento::escudos_para_dos_manos_defienden_mucho_menos`.

## D-465 — Rangos de facción con méritos (P-80, P-42)

Decisión del dueño (24/12/2026): "Aplicar lo recomendado" de `docs-migracion/PROPUESTA-FACCIONES.md`.
`[compat] rangos_faccion_v2`; en `false` quedan las tablas de muertes del VB6 (`ModFacciones.bas`).

- Los tres ejércitos tienen los mismos 10 rangos (`rangos_faccion::RANGOS`), cada uno con sus títulos.
  Cada rango pide méritos, nivel y días de servicio: el 10, 330 méritos, nivel 55 y 90 días.
- Un mérito es una muerte de un enemigo desde que se enlistó. No cuenta la misma víctima dos veces en
  6 horas, ni alguien de menos de nivel 20 o 10 niveles menor, ni la misma IP o cuenta, ni en arenas.
  Las muertes de antes de enlistarse sólo sirven para entrar.
- Recompensas, una sola vez cada una: oro en los rangos 2, 5, 8 y 10 (875.000 en total), la armadura de
  1.ª en el 3 (nivel 40), la de 2.ª en el 6 (nivel 43), y casco, escudo y armas en el 4, el 7 y el 8.
  Con el inventario lleno quedan pendientes hasta la próxima visita al noble. Los rangos 9 y 10 llevan
  un aura del color del ejército, y el 10 el nombre con brillo, `/CONSEJO` y `/PROPONER` (un evento
  por mes, queda en `PropuestasEventos.log`).
- El equipo de los rangos 4, 7 y 8 son 24 objetos (8 por ejército: 978, 979, 564, 655, 1249, 1250 y
  1962–1979) con dibujos propios hechos con PixelLab (`tools/graficos_nuevos/faccion*.py`). Quedan entre
  lo mejor de la tienda y el Sacro de su nivel, no se caen al morir y se recompran en los Intendentes
  (622, 624 y 625). `RangoFaccion=` en `obj.dat` dice el rango; con esa clave también se lee `Milicia=` en
  las armas, que el VB6 sólo lee en las armaduras. Los Intendentes venden además pociones rojas y azules.
- Al irse se pierde el rango y el equipo de facción; al volver se recupera la mitad de los méritos. Al
  expulsado no se lo acepta por 15 días, y a la segunda, nunca más.
- Quien ya tenía rango lo conserva, con los méritos y los días mínimos de ese rango.
- El charfile guarda la carrera en claves nuevas de `[FACCIONES]` que el VB6 ignora (`Meritos`,
  `Enlistado`, `RangoMaximo`…).
- R-011: el VB6 guarda `CaosMatados`, `ArmiMatados` y `MiliMatados` pero no los lee al entrar, así que
  se perdían en cada conexión. Con la opción activada se leen.
- `PaqueteExtra::InsigniaFaccion` (237, saludo versión 16) avisa al cliente nuevo del aura y el brillo.
- Pruebas: `alineacion::{meritos_de_faccion, ascensos_y_recompensas_de_faccion,
  rangos_de_faccion_al_reconectar, expulsado_del_ejercito_espera_15_dias}`,
  `faltantes_imperium::{comprar_equipo_de_faccion_por_rango, equipo_de_faccion_por_rango}`.

## D-466 — Capa y botas sueltas en las armaduras de 2.ª jerarquía de la Armada y la Milicia

De costado y de espaldas, los cuerpos 169 (Armada, también los guardias imperiales) y 497 (Milicia)
mostraban pedazos de la capa y las botas del cuadro de al lado: en la hoja original (`Graficos/8226.bmp`)
las filas de costado están corridas unos píxeles respecto de sus recortes. `tools/graficos_nuevos/faccion_cuerpos.py`
rearma los cuadros con cada figura entera. `cuerpos-nuevos.txt` ahora puede reemplazar un cuerpo original
(`169=…`): el servidor y el cliente viejo siguen igual, sólo cambia el dibujo del cliente nuevo.
Test: `ao_recursos::nuevos::animaciones_y_cuerpos`.

## C-214 — Música de fondo (P-100)

Pedido del dueño (24/12/2026): una música distinta por ciudad, más rítmica en los dungeons, "nada
invasivo", "algo muy secundario". Aprobó las 23 pistas ("muy buenos"). El juego original pide un MIDI por
mapa, pero los archivos no vienen en el repo, así que no sonaba nada.

- `cliente-editado/Musica/*.ogg`: hechas con ElevenLabs (`tools/musica/musica.py`, con el pedido de cada
  una), a -26 LUFS, unos 12 dB o más por debajo de los efectos, y con una pausa antes de repetirse.
- `Musica/pistas.txt` (`tools/musica/pistas.py`) dice qué pista le toca a cada número de música y qué
  mapas tienen pista propia. Los mapas no se tocan. `/FORCEMIDI` usa sólo el número.
- La música suena desde un hilo propio con su salida de sonido (`musica.rs`): cargar una pista tardaba
  200 ms y se notaba como un tirón. Cambia con un fundido de 2,5 s y no se corta entre mapas que
  comparten pista.
- El workflow copia `cliente-editado/Musica` al cliente que se publica.

## C-215 — Sonido de navegar corto y suave (P-104)

El `50.wav` original es un oleaje de 7,6 s que se relanzaba en cada paso: aturdía y seguía sonando
después de bajar de la barca. Ahora es un golpe de remo de 0,6 s incorporado en el cliente, cada 1,5 s
como mínimo, a un volumen parecido al de los pasos, y se corta al bajar.

## D-480 — Battlemap 0.2: base en 851 y Coliseo en 118 (`Dat/Battle.dat`)

Primer paso de `docs-migracion/PLAN-BATTLEMAP.md`, aprobado el 24/12/2026 con todas las respuestas
recomendadas. `datos-editados/Dat/Battle.dat` (Windows-1252) lo lee sólo el servidor del battle.

- **Base: 851 Zona de Inicio**, sólo el salón de baldosas rojas (65–80, 60–79). Es un lugar cerrado
  de 16×20 donde se ve a todos sin caminar; 846 Barrios Bajos es un campo abierto de 84×80 con 249
  salidas. Los ocho NPCs van contra las paredes y se aparece en el medio.
- **Coliseo: 118 Mapa de La Gloria**: abierto, simétrico, con estatuas y muros bajos para cubrirse y
  sin agua ni criaturas. Se usa sin el 119 (su otra mitad) para que con poca gente se encuentren.
  16 puntos de aparición, todos caminables y conectados entre sí.
- Capturas para el dueño: `docs-migracion/battlemap/`.

## D-481 — Battlemap 0.3: generador del kit, los hechizos, los precios y las tiendas

`server-rs/tools/battle_datos.py` (usa las reglas de `guia_datos.py`) escribe los bloques generados
de `Battle.dat`; `--revisar` avisa si quedaron viejos y `--md` imprime las tablas.

- **Kit**: lo mejor de tienda hasta el nivel 40. Cambios contra la tabla de 2.2: los bajos llevan la
  Armadura de Placas de la Guardia (1628, el Rojo no tiene versión para ellos), el Gladiador la Gran
  Hacha de Guerra (1668), el Ladrón también gorro (991), y Bardo, Druida y Ladrón la Égida del Bosque
  (1916). El Cazador lleva la Égida y no el Escudo de Plata: el arco es de dos manos y el 1916 es de
  los escudos para dos manos.
- **Hechizos**: el libro tiene 35 lugares y hay clases que pueden aprender 66, así que "todos" no
  entra. Quedan afuera las invocaciones, los portales, materializar, los escalones viejos de la
  escalera de caza y, sólo donde no entran, las metamorfosis, Resucitar y los de daño más flojos.
  El Coliseo no deja resucitar ni invocar (D9, D10).
- **Precios**: 160 piezas fabricadas de nivel 30 a 50, de 300 a 2.800 monedas (la mitad en cabeza y
  escudo). No entran las armas cazadoras (`MataFamilia`) ni lo que ya se vende en tiendas.

## D-482 — Battlemap 1.1: segundo proceso con `[battle] activo = true`

- El battle es el mismo `ao-server` con otra configuración (`deploy/battle.toml`): puerto 7667,
  `save_dir` propio y la sección nueva `[battle]` (`activo`, `mundo`, `max_personajes`,
  `misma_ip_cuenta`, `un_personaje_por_ip`, `cliente_minimo`), apagada por defecto. En el proceso
  del battle `World::battle` es `Some`; en el mundo es `None` y ningún gancho hace nada.
- **Distinto del plan** (8.1): `mundo` es la carpeta de guardado del mundo y reemplaza a
  `cuentas_mundo` y `charfile_mundo`, que siempre iban a ser dos carpetas del mismo lugar. Los NPCs
  del battle están en `Battle.dat` y no en `NPCs.dat` con `SoloBattle=1`: así el mundo ni siquiera
  los carga.
- `ao-data/src/battle.rs` lee `Battle.dat` y prepara lo cargado en memoria: ninguna criatura en
  ningún mapa, base y Coliseo sin salidas, sin zonas seguras adentro del Coliseo, el `Valor` de cada
  objeto es su precio en monedas y los NPCs de la base en su lugar. Los archivos no se tocan.
- `ao_game::battle::apagar_opciones` apaga lo de 3.5 aunque `battle.toml` diga otra cosa
  (facciones, alineación, correo, subastas, misiones, duelos, torneos, familiares, viajes...).
  También van apagadas `comerciantes_faccion` y `pasajes_faccion` (D-463): los NPCs de la base
  atienden a todos.
- No arranca si `save_dir` es la carpeta del mundo o la de los datos, y crea sus carpetas vacías
  para que `seed_save_dir` no copie los personajes de `Servidor/`.
- Despliegue: `coverao-battle.service` (la carpeta del mundo queda en sólo lectura para él),
  `instalar-battle.sh` (el único comando para el VPS, ver `deploy/BATTLE.md`), puerto 7667 en el
  vigilante, el respaldo, la rotación de logs y `coverao-deploy.sh`, que lo reinicia si está
  instalado. Si el battle no arranca avisa, sin volver atrás el mundo.
- Pruebas: `ao-server/tests/battle.rs` (arranque, mundo sin cambios, `battle.toml` igual que
  `server.toml` salvo lo apagado, carpeta propia).

## D-483 — Battlemap 1.2: se entra con la cuenta del mundo

- La contraseña se compara con el `.cnt` **del mundo**, que sólo se lee. El battle tiene su propio
  `Cuentas/` con la lista de personajes de batalla, sin contraseñas: se crea solo la primera vez que
  alguien entra. La contraseña maestra nunca vale y una cuenta sin contraseña no entra.
- En el battle no se crean cuentas, no se recuperan ni se cambia la contraseña: se contesta que se
  hace en el Mundo. Borrar un personaje (D-207) pide la contraseña del mundo.
- El `.exe` de 2015 y un cliente nuevo con versión menor a 15 reciben "El Battle se juega con el
  cliente nuevo, actualizado a la última versión." con su primer paquete y se corta (D3).
- Al que saluda se le manda `ModoBattle` (extra 229) antes que nada.
- Un solo personaje de batalla conectado por cuenta y, con `un_personaje_por_ip`, por IP.
- `battle/permitido.rs` es la lista de lo que se puede hacer (3.5). Es una lista de lo **permitido**:
  una función nueva del mundo no aparece sola en el battle. Lo demás contesta "Eso no está disponible
  en el Battle."; los comandos de GM siguen con sus permisos de siempre.

## D-484 — Battlemap 1.3: el personaje nace en el nivel máximo

- `battle/creacion.rs`: atributos 18 más el modificador de raza (lo que mande el cliente no cuenta),
  vida `15 + 49 × promedio` de su clase y raza (la cuenta de D-076), y maná, energía y golpe sumados
  nivel por nivel con las reglas de `CheckUserLevel`. Dos personajes de la misma clase, raza y género
  son iguales. Los números se vuelven a poner en cada entrada: si cambia el balance, nadie queda atrás.
- Skills de pelear en 100. **Distinto del plan**: también Liderazgo, porque sin ella no se puede
  armar una party (`CARISMA × LIDERAZGO ≥ 100`). Los oficios, Robar y Domar quedan en 0.
- Hechizos y kit de `Battle.dat`. El kit se pone con las mismas reglas que un doble clic, así que
  también verifica que cada objeto le sirva a esa clase, raza, género y nivel.
- Se rechazan las clases de trabajo, el cuarto personaje de la cuenta (`max_personajes`) y los
  nombres que ya usa otra cuenta en el Mundo. Al revés, el Mundo rechaza los del battle con
  `[compat] nombres_battle` (la carpeta de guardado del battle, apagada por defecto). Los nombres con
  permisos de staff en `Server.ini` sólo los puede usar la cuenta que tiene ese personaje en el Mundo.
- Pruebas en `ao-server/tests/battle.rs`: las 144 combinaciones de clase, raza y género con el kit
  entero puesto; los números contra los de subir de nivel de a uno; rechazos y nombres.

## D-485 — Battlemap 1.4: la base

- Se entra siempre en la base, vivo, entero y con el equipo puesto (`battle/base.rs`), aunque se haya
  salido muerto o desde el Coliseo. Un preso sigue donde lo dejó el GM hasta cumplir la pena.
- El boticario completa gratis hasta el tope de `[POCIONES]`; las azules sólo a quien tiene maná y las
  flechas a quien lleva un arma que las usa. **Además del plan**, también se completan solas al entrar y
  cada vez que se vuelve a la base. No se pueden guardar en la bóveda, para que nadie junte más del tope.
- `/BASE` (y la runa de hogar) lleva del Coliseo a la base con 10 segundos sin combate, como D-425.
- Banquero, sacerdote e intendentes son los de siempre. No hay hambre ni sed. Las puertas, pozos,
  foros y buzones no se usan.

## D-486 — Battlemap 1.5: el Coliseo

- Se entra con doble clic en el Guía de batalla o con `/BATALLA` desde la base. **Distinto del plan**:
  es un NPC y no un portal, para que nadie entre sin querer. Vida, maná y energía llenas y sin veneno,
  parálisis, ceguera ni invisibilidad heredados.
- Se aparece en el punto de `[COLISEO]` con el rival más cercano lo más lejos posible. 3 segundos sin
  recibir daño ni hechizos, que se cortan al atacar o lanzar un hechizo.
- Al morir no se cae nada ni hay penalidad de experiencia para la party. 5 segundos de fantasma y se
  aparece en la base con el mismo equipo puesto. Salir del juego en esos segundos no cambia nada, y
  salir en pelea deja al personaje los segundos de siempre en el mapa.
- Los dos mapas no tienen ninguna salida. Una vez por segundo, el que esté vivo en otro mapa (y no sea
  del staff ni esté preso) va a la base.
- Quedan fuera las invocaciones, el hurto del Gladiador con guantes y el comercio entre jugadores,
  además de lo de `battle/permitido.rs` (D-483).
- Pruebas: `la_base_y_sus_npcs`, `se_matan_sin_perder_nada`, `proteccion_al_aparecer`,
  `volver_a_la_base`, `no_se_sale_del_battle`.

## D-487 — Battlemap 1.6: monedas por muerte, asistencias, rachas y registros

- `battle/monedas.rs` tiene las cuentas puras de 4.2 y 4.4 (base, equipo, misma víctima, extras,
  tope diario) y `battle/poder.rs` el poder de equipo. `battle/pagos.rs` junta lo que pasó en la
  pelea: quién le pegó en los últimos 15 segundos, quién curó o le sacó la parálisis al que mató en
  los últimos 10, y paga. Las monedas son `stats.gld`.
- La muerte es del que dio el golpe final. Si murió por el veneno, del último que le pegó.
- Reglas que el plan dejaba abiertas:
  - La 4.ª muerte de la misma víctima en 30 minutos no paga nada, tampoco los extras. Suma a las
    muertes pero no a la racha: si no, con un amigo se junta una racha de 19 y se cobra la de 20.
  - La asistencia tiene el mismo rendimiento por repetir víctima, contado aparte de las muertes.
  - La primera sangre del día la cobra el primero que mata desde las 6 de la mañana, una sola vez en
    todo el servidor (`Battle/Estado.dat`).
  - La venganza se cobra una vez por cada muerte sufrida.
  - Misma cuenta o IP: 0 monedas, no cuenta para ninguno de los dos y queda en `Battle-Sospechas.log`.
  - El staff no paga ni cobra.
- El poder de equipo sale del precio y el nivel mínimo: lo que tiene precio en `[PRECIOS]` vale su
  escalón y el resto es de tienda (0).
- **Desarme apagado**: con 100 en Combate sin armas, que en el battle tienen todos, el VB6 desarma en 2
  de cada 5 golpes, y al desarmado de nivel 20 o más no se le avisa. En el mundo sigue igual.
- Se guarda en `[BATTLE]` del charfile: muertes, recibidas, asistencias, racha, mejor racha y lo
  ganado en el día. Lo de los 30 minutos y los 5 de la venganza está en memoria: no se pierde al
  salir y volver a entrar, sí al reiniciar el proceso.
- Registros en `logs/`: `Battle-Muertes.csv` (separado con `;`), `Battle-Monedas.log` y
  `Battle-Sospechas.log`.
- Pruebas: las cuentas en `monedas.rs` y `poder.rs`; en `ao-server/tests/battle.rs`,
  `monedas_por_matar`, `asistencias`, `misma_ip`, `tope_del_dia`, `muerte_por_veneno` y
  `dos_clientes_se_matan_en_el_coliseo` (dos clientes por la red que entran, crean su personaje, se
  matan uno al otro y cobran).

## D-488 — Battlemap 1.7: tienda de equipo por monedas

- `battle/tienda.rs` reemplaza a `Comercio` en el battle: cada pieza sale justo lo que dice
  `[PRECIOS]` (sin el descuento por la skill Comerciar), de a una, y la tienda no se vacía ni se
  llena con lo que le venden. El intendente recompra al 25 %.
- El kit, las pociones y las flechas no tienen precio, así que no se venden.
- **Además del plan**: no deja comprar lo que el personaje no puede usar (clase, raza, género) porque
  ni el equipo ni las monedas pasan de un personaje a otro, y no deja vender lo que se tiene puesto.
- El precio de venta que muestra el cliente en el inventario es el de recompra.
- `/RELOADOBJ` y `/RELOADNPCS` de un GM vuelven a poner los precios y los NPCs del battle.
- Pruebas: `comprar_y_recomprar` (la pieza de nivel 50 de 2.800 monedas) y
  `lo_que_se_vende_le_sirve_a_alguien` (las 160 piezas).

## D-489 — Battlemap 1.8: mensaje de entrada propio

- `Battle.dat` tiene una sección `[BIENVENIDA]` con lo que se lee al entrar, en el formato de
  `Motd.ini`. El del mundo hablaba de misiones, torneos y correo, que en el battle no existen. Si un GM
  cambia el mensaje desde el juego, vale el suyo (`Dat/Motd.ini` de la carpeta del battle).
- `/AYUDA` sigue mostrando la lista del mundo; lo que no va contesta "Eso no está disponible en el
  Battle."

## C-220 — Entrada: selector Mundo / Battle

- En la caja "Servidor" hay dos botones, **Mundo** y **Battle**, con el estado, la dirección y el
  puerto del elegido. En `coverao.toml`, `[servidor] puerto_battle` (7667) y `battle` (cuál quedó
  elegido); un archivo de antes sigue en el Mundo.
- Crear y recuperar cuentas, y las actualizaciones, van siempre al Mundo aunque esté elegido el Battle.
- En la cuenta del battle, "Personajes de batalla" y **Cambiar de mundo** en el lugar de "Cambiar
  contraseña" (que se hace desde el Mundo): desconecta y vuelve a la entrada con el Mundo elegido.
- Que el servidor sea el battle lo dice él (`PaqueteExtra::ModoBattle`): sin ese aviso no cambia nada
  de lo que sigue.

## C-221 — Creación del personaje de batalla

- Nombre, clase (las 12 de pelea), raza, género y cabeza. Los atributos se muestran fijos en 18 más lo
  de la raza, y en el lugar de las skills está explicado cómo nace. Sin familiar ni ciudad.

## C-222 — Barra de batalla, avisos de muertes y "monedas"

- Arriba al medio de la vista: monedas, racha, a cuántos mataste y cuántas veces te mataron. Arriba a la
  derecha, las últimas 5 muertes durante 6 segundos ("Ana mató a Beto +24"): en amarillo las tuyas y en
  rojo cuando el muerto sos vos.
- "Monedas" en vez de "Oro" en el panel, la bóveda y la ventana de datos. La bolsa no tira monedas y la
  ayuda de los objetos muestra el precio del battle y no el del mundo.
- Al estar muerto dice que se vuelve solo a la base.
- La guía de clase (`/GUIA`) sigue mostrando los precios del mundo.

## C-223 — Comandos `/BATALLA` y `/BASE`

- Se mandan sólo conectado al battle; en el Mundo siguen siendo comandos desconocidos.
- Probado con el cliente de verdad (dos copias en Xvfb contra un mundo y un battle locales): crear la
  cuenta con el Battle elegido, crear los personajes, entrar al Coliseo, matar, cobrar, morir y volver,
  mirar la tienda, salir, cambiar de mundo y entrar al Mundo. Capturas en `docs-migracion/battlemap/`.

## D-490 — Battlemap y los rangos de facción; música de la base y del Coliseo

- Al juntar la rama con D-465: `[compat] rangos_faccion_v2` va apagado en el battle (`battle.toml`, y el
  servidor lo apaga aunque ahí diga otra cosa). Matar en el Coliseo no da méritos, no hay ascensos ni
  insignias. Prueba: `sin_rangos_de_faccion`.
- La versión del saludo queda en 16 y el battle pide 15 (`VERSION_BATTLE`). El cliente publicado con la
  tanda de C-214/D-465 ya saluda con 16 pero todavía no trae el Battlemap: si alguien le cambiara el
  puerto a mano, el battle no lo distingue. No tiene el selector y se actualiza solo, así que alcanza con
  publicar el cliente nuevo antes de activar el servicio.
- Música (C-214): `tools/musica/pistas.py` lee de `Battle.dat` cuáles son la base y el Coliseo y les pone
  `fuerte` y `arena`. En el mundo no se llega caminando a ninguno de los dos mapas.

## D-491 — Battlemap 2.1: estadísticas por personaje

- `ao-game/src/battle/stats.rs`. De cada personaje, por total, temporada, semana y día: muertes,
  muertes recibidas, asistencias, racha más larga, primeras sangres, rachas cortadas, cabezas cobradas,
  daño hecho y recibido, vida curada a otros, parálisis y venenos sacados, monedas ganadas peleando y
  gastadas en la tienda, segundos en los mapas de pelea y conectado, y contra cada clase cuántas veces
  ganó y perdió. K/D y KDA se calculan.
- Se guardan con el personaje: `[BATTLE]` (el total, con las mismas claves de la fase 1),
  `[BATTLE_T<n>]`, `[BATTLE_SEMANA]` y `[BATTLE_DIA]`, estas dos con su número. El día cambia a la
  `HoraReinicio` (las 6) y la semana empieza el lunes a esa hora.
- **Temporada**: `[TEMPORADA] Numero` de `Battle.dat`. Subirlo empieza una nueva; la anterior queda en
  el personaje. El cierre automático con premios es de la fase 4.
- **Personajes de la fase 1**: sólo tenían el total, así que ese total pasa a ser también el de la
  temporada 1. El que ya peleó no cuenta como personaje nuevo (4.4).
- El daño es la vida que de verdad se sacó (sin lo que pasa de 0) y la curación la que de verdad se
  recuperó. No cuenta como curación curar al que uno mismo lastimó último ni a alguien de la misma
  cuenta o conexión, para que no se pueda inflar la tabla de curación entre dos.
- Sacar el veneno cuenta igual que curar para la asistencia.
- Pruebas: 4 de `stats.rs`, `estadisticas_por_periodo`, y curación y gasto en `asistencias` y
  `comprar_y_recomprar`.

## D-492 — Battlemap 2.2: ranking en memoria y `/RANKING`

- `ao-game/src/battle/ranking.rs`. Al arrancar se leen los personajes de las cuentas del battle y desde
  ahí la tabla vive en memoria: cada muerte, curación o cambio de equipo actualiza la ficha del que
  corresponde. No hay archivo de ranking que se pueda desarmar.
- Cinco tablas: más muertes (hoy, semana, temporada, total), mejor K/D (semana, temporada; con un
  mínimo de muertes), racha más larga y más curación (semana, temporada) y más monedas (semana).
  Muertes y K/D se filtran por clase. Empates: menos veces muerto y después el nombre.
- Cuántas filas y el mínimo del K/D, en `[RANKING]` de `Battle.dat` (20 y 50). El plan pedía 50 filas en
  la página y 20 en el juego: la página las arma aparte (D-493).
- El staff no aparece. Un personaje borrado sale en el momento.
- `/RANKING [tabla] [período] [clase]`: contesta `PaqueteExtra::BattleRanking` (226, saludo 17), con la
  fila propia aunque no entre. Se pide con el comando y no con un paquete nuevo, como decía el plan
  (`BattlePedirRanking`): es lo mismo y no hace falta otro número. A un cliente de la fase 1 le van los
  cinco primeros por consola.
- **Cronista** (NPC 9009, tipo de battle 4): doble clic en la base y muestra el ranking.
- `/INFO nombre` en el battle da las estadísticas del personaje, esté conectado o no: total, temporada,
  semana, K/D, KDA, racha, a qué clases mató más y cuáles lo mataron más. Nada de cuenta ni conexión.
- Pruebas: `ranking_en_el_juego`, `ranking_con_un_cliente_de_antes`, `lo_que_se_pide` e ida y vuelta del
  paquete.

## C-224 — Ventana de Ranking y menú del battle

- `ao-client/src/ranking.rs`: solapa por tabla, los períodos que tiene cada una, lista de clases, las 20
  filas (con la propia marcada), la fila propia fija abajo y por qué no entrás si no entraste. Se
  vuelve a pedir sola cada 15 segundos. Se abre con `/RANKING`, con el botón del menú o con el Cronista;
  `/RANKING kd mago` abre directo esa tabla.
- El menú clásico tiene su versión para el battle (`menu-battle.jpg`, hecha con el mismo
  `menu_familiar.py`): Grupo, Estadísticas, Ranking, Guía, Coliseo, Novatos, Base y Opciones. Clanes,
  Quests, Torneos y Familiar no existen ahí. En la interfaz nueva, los mismos atajos en el lugar de
  esos botones.
- Capturas: `docs-migracion/battlemap/cliente-ranking.png`, `cliente-ranking-clases.png` y
  `cliente-menu.png`, con personajes de prueba.

## D-493 — Battlemap 2.3: página pública `/ranking`

- `ao-server/src/ranking_web.rs`. `http://SERVIDOR:7667/ranking` y `/ranking.json`, con las mismas cinco
  tablas del juego, 50 filas y los mismos filtros (`?tabla=kd&periodo=semana&clase=mago`). Sin
  JavaScript: las solapas son enlaces.
- El juego arma una vez por minuto una foto (`ranking::Foto`) que sólo tiene nombre, clase, raza, poder
  de equipo y las cifras de los períodos. La página lee de ahí: no tiene de dónde sacar una cuenta, una
  IP ni las monedas guardadas. Cada tabla se ordena la primera vez que se pide en ese minuto.
- **Topes**: 50 filas por respuesta, 60 pedidos por minuto por IP (después, 429), además de los topes
  de conexiones que ya tenía el HTTP. De lo que viene en el pedido se miran tres claves y cada una elige
  entre valores fijos: nada vuelve en la respuesta. Los nombres se escapan y la política de contenido no
  deja correr nada.
- El HTTP del battle no sirve archivos (los parches los sigue dando el mundo) y sin token `/estado`
  sigue sin existir.
- `[battle] ranking_web = false` la apaga. Un `/etc/coverao/battle.toml` de la fase 1, sin la clave, la
  tiene prendida.
- Pruebas: `pagina_publica_del_ranking` (contenido, nombre con `<script>`, staff, claves del JSON, 404 y
  429) y tres de `ranking_web.rs`. Capturas en Chrome a 1000 y a 390 de ancho:
  `docs-migracion/battlemap/web-ranking.png` y `web-ranking-celular.png`.

## D-494 — Battlemap 2.6: Coliseo de novatos y cabeza con precio

- **Coliseo de novatos**: mapa 290 (el plan proponía 248 o 290; el 248 es un jardín del staff partido en
  sectores por teletransportes). 12 puntos de aparición, todos comunicados caminando. Se entra desde la
  base con el **Guía de Novatos** (NPC 9010), `/BATALLA NOVATOS` o el botón del menú, con 1,50 o menos de
  poder de equipo (`[NOVATOS] PoderMaximo`, en centésimas). El aviso dice cuánto tiene el personaje.
- Adentro no deja ponerse nada que pase del tope (`battle_equipo_de_mas`, un gancho en
  `equipar_inv_item`): si no, se entraba con lo de tienda y se peleaba con un Sacro IV de la mochila.
- Todo lo demás es igual que en el Coliseo: monedas, rachas, protección, 5 segundos de fantasma, vuelta a
  la base y punto de aparición lejos de los rivales. En `Battle-Muertes.csv` el modo es `novatos`.
- `BattleDat` pasa a tener dos `Arena` (mapa, nombre, puntos, tope de poder) en vez de campos sueltos del
  Coliseo: lo que sigue (rankeadas) suma arenas sin tocar nada más.
- **Cabeza con precio**: desde 10 muertes seguidas (`[MONEDAS] CabezaDesde`) se avisa a todos cuánto cobra
  el que lo mate, que es la recompensa por cortar la racha (+2 por muerte, hasta 40). Va con
  `PaqueteExtra::BattleMarca` (225, saludo 17) a los que lo ven y a los que llegan después; 0 saca la
  marca. Los clientes anteriores sólo reciben el aviso por consola. Cuenta en `Cabezas`.
- Pruebas: `coliseo_de_novatos`, `cabeza_con_precio`, `arranca_como_segundo_proceso` (que se llegue
  caminando de un punto a todos los demás), y la ida y vuelta del paquete. Mapa con los puntos:
  `docs-migracion/battlemap/mapa-novatos.png`.

## C-225 — Bolsa de monedas sobre la cabeza con precio

- `mundo.rs`: la bolsa de oro (GRH 866) y cuánto paga, sobre la cabeza del personaje marcado. No se ve en
  invisibles ni muertos. `/BATALLA` escrito a mano ahora pasa lo que sigue (antes se perdía `NOVATOS`).
- El mapa 290 suena con la música de arena.
- Capturas: `docs-migracion/battlemap/cliente-novatos.png` y `cliente-cabeza-con-precio.png`.

## D-495 — Battlemap 2.4: reglas completas contra el farmeo

- `ao-game/src/battle/abuso.rs`. Todas las cifras, en `[ABUSO]` de `Battle.dat`.
- **Víctima pasiva**: matar al que no se movió ni atacó en 60 segundos no paga. Tampoco al que murió sin
  haber peleado ni haberse curado en toda esa vida. "Pelear" es atacar a alguien, aunque le erre, y
  "curarse" incluye tomar pociones estando herido: con el "no pegó nada" literal del plan, matar rápido
  al que se defendió mal tampoco habría pagado. La segunda parte se apaga con `PasivaSinPelea=0`.
- **Intercambio de muertes**: más de 6 en una hora entre los dos, por turnos (al menos un tercio de cada
  lado) y contando sólo las que el muerto le sacó al otro menos del 20 % de la vida. No cobran entre
  ellos por el resto del día, se avisa a los GMs conectados y queda en `Battle-Sospechas.log`.
- **Personaje nuevo**: hasta las 2 horas de juego, matarlo paga la mitad de la base (los extras, enteros).
  Los personajes de la fase 1 que ya habían peleado no son nuevos (D-491).
- **Ausente**: 3 minutos sin hacer nada en un mapa de pelea y vuelve a la base. Lo que el cliente manda
  solo (ping, posición) no cuenta como hacer algo. Desde la 3.ª vez en el día queda anotado.
- Las tres primeras cuentan para las estadísticas; las que no pagan no suman a la racha ni gastan la
  primera sangre. El que cobra ve por qué cobró menos.
- **Memoria entre reinicios**: a quiénes mató en la última hora, el último que lo mató (venganza) y con
  quiénes está marcado se guardan con el personaje, en `[BATTLE_MEMORIA]`, con la hora de verdad.
- `[battle] ip_sin_control = ["200.1.2.3"]` (nueva, vacía si falta): conexiones donde pueden jugar varios
  a la vez y matarse cobrando, como pedía el plan para un ciber conocido. La misma cuenta sigue sin poder.
- Pruebas: `victima_pasiva`, `intercambio_de_muertes` (con reinicio), `personaje_nuevo`, `ausente`,
  `conexion_sin_control`, y las de `abuso.rs` y `monedas.rs`.

## D-496 — Battlemap 2.5: `/BATTLE` de GM, congelar y denunciar

- `ao-game/src/battle/gm.rs`. `INFO`, `ENTRE a b` (las últimas 20 muertes entre los dos) y `DENUNCIAS`:
  cualquier GM. `SACAR`, `CONGELAR` y `DESCONGELAR`: desde Semidiós. `MONEDAS nick ±n motivo` y
  `RESETSTATS nick temporada`: Dios y Administrador. Menos `SACAR`, todos sirven con el personaje
  desconectado. La IP sólo se ve desde Semidiós, como `/LASTIP`. Los espacios del nombre van con `+`.
- **Congelado** (`[BATTLE] Congelado` en el charfile): juega, pero sus muertes no pagan, no suman a la
  racha ni a las estadísticas (salvo el tiempo y las veces que muere) y no aparece en el ranking ni en la
  página web. El plan sólo decía "no gana puntos": también se lo saca de las tablas, porque si no
  quedaría arriba con lo que ya farmeó. Se le avisa en el momento y cada vez que entra.
- **`RESETSTATS`** le resta esa temporada al total; si es la de ahora, borra también la semana, el día y
  la racha. El tiempo de juego queda, para que no vuelva a contar como personaje nuevo.
- **`/DENUNCIAR nick motivo`**: 3 por hora (`[ABUSO] DenunciasPorHora`), con un personaje que exista y un
  motivo. Avisa a los GMs conectados y queda en `Battle-Denuncias.log`. En el battle reemplaza al
  `/DENUNCIAR` del mundo; el paquete es el mismo (`Denounce`).
- Con `PANEL` adelante, la respuesta va en `PaqueteExtra::BattleGm` (224, saludo 17) en vez de la consola.
- `INFO`, `ENTRE` y `DENUNCIAS` miran los últimos 512 KB de cada registro, y si logrotate lo acaba de
  rotar siguen con el de la semana anterior. Lo más viejo está en los `.gz`.
- Lo que hace un GM queda en `Battle-GM.log`, en su propio registro y, si son monedas, en
  `Battle-Monedas.log` con el motivo.
- `BANRANKED`, `EVENTO` y `TEMPORADA CERRAR` van con las fases 3 a 5, que son las que tienen eso.
- Pruebas: `un_gm_congela_a_un_abusador`, `denunciar`, `borrar_una_temporada` y las de `gm.rs`.

## C-226 — Solapa "Battle" en el panel de `/MOD`

- `gm_battle.rs`. Sólo aparece conectado al battle: ver ficha, denuncias, mandar a la base, congelar,
  monedas y borrar estadísticas; lo que cambia algo pregunta antes, en castellano. Un clic en una denuncia
  carga al denunciado y muestra las muertes entre los dos.
- Capturas del cliente real en `docs-migracion/battlemap/`: `cliente-gm-ficha.png`,
  `cliente-gm-denuncias.png`, `cliente-gm-muertes-entre-dos.png`, `cliente-gm-congelar.png` y
  `cliente-gm-aviso-al-jugador.png`.

## D-497 — `/AYUDA` y los datos de `/GUIA` del battle

- `/AYUDA` contesta la sección `[AYUDA]` de `Battle.dat`; `Help.dat` es del mundo y nombra clanes, misiones,
  subastas y duelos que acá no están.
- `Init/coverao-guia.json` suma `batalla`: los textos de cómo se juega y cómo se ganan las monedas (con los
  números de `Battle.dat`, así no quedan viejos), con qué nace cada clase y lo mejor que le venden en cada
  escalón, con precio e intendente. La arma `battle_datos.py` (`guia`) y la escribe el mismo
  `guia_datos.py --json` del pipeline: no hay pasos nuevos en el despliegue.
- Pruebas: `ayuda_del_battle` (que los comandos que nombra se puedan usar) y `guia_generada_de_los_datos`
  (12 clases, y que cada pieza exista y alguien la venda).

## C-227 — "Guía del Battle" y consejos propios

- Conectado al battle, `/GUIA` y el botón *Guía* abren la del battle (`guia_battle.rs`): "Cómo se juega",
  "Monedas" y "Equipo de mi clase", una tabla con los cuatro escalones. En verde lo que se tiene y en dorado
  lo que ya alcanza. Con un `coverao-guia.json` de antes avisa que llega con la próxima actualización.
- El consejo al entrar y `/CONSEJO` tienen una lista propia: los del mundo hablan de newbies, ciudades y
  oficios. De paso, `/CONSEJO` escrito en el chat vuelve a verse (también en el mundo): el Enter que lo
  mandaba lo cerraba.
- Capturas en `docs-migracion/battlemap/`: `cliente-ayuda.png`, `cliente-guia-como-se-juega.png`,
  `cliente-guia-monedas.png` y `cliente-guia-equipo.png`.

## D-500 — Set Astral del nivel 50 y nudillos por escalón (P-106)

Pedido del dueño: *"vi que el mago lvl 50 desbloquea solo 1 item"*. Entre el 46 y el 50 casi no había
nada nuevo. Set **Astral** (nivel 50, objetos 1980–1991, todo se fabrica): Cota y Coraza con +10 de
resistencia mágica (y Bajos), Gorro, Yelmo, Escudo, Rodela, Espada, Báculo (DM +13), Arco y Daga. Los
nudillos del Gladiador y del Bardo saltaban de los de newbie a los últimos: cinco escalones nuevos
(1992–1996: Púas 19, Acero 31, Ónix 38, Mithril 44, Astrales 50). El Arco Abisal (1820) pasó a 20–32
para que el Astral sea una mejora. Dibujos propios de PixelLab (`tools/graficos_nuevos/set_astral.py`).
Lo vigilan las pruebas de `equipamiento.rs`.

## D-501 — El arma con la que nace el personaje está equipada (`nudillos_guardados`, P-107)

- El arma inicial (D-341) se ponía en la mano pero la casilla no quedaba marcada: el inventario la
  mostraba sin equipar y al Cazador le rechazaba los escudos.
- Los nudillos iniciales del Gladiador iban a la ranura del arma: pegaban como un arma y nunca
  paralizaban. Van a la de nudillos.
- El charfile no guarda la ranura de nudillos: al volver a entrar dejaban de funcionar aunque se vieran
  equipados. `nudillos_al_cargar` los recupera de la casilla marcada. Y el siguiente jugador que ocupaba
  el lugar de otro heredaba sus nudillos.

## D-502 — Aviso antes de vender un pergamino que nunca vas a poder lanzar (`avisar_hechizo_sin_mana`)

Hay pergaminos de millones cuyo maná no lo alcanza nunca ese personaje (p. ej. un Mago Enano).
`pergamino_inalcanzable` calcula el maná máximo del nivel tope: la primera compra sólo avisa, la segunda
lo vende (puede ser para otro). Usarlo no lo gasta: explica por qué.

## D-503 — Hechizos y flechas van al que se clickea (`clic_al_blanco`)

`LookatTile` del VB6 elige primero al que está una baldosa más abajo del clic, porque su cabeza la tapa.
Apuntando a los pies de un rival con uno mismo o un fantasma justo debajo, el ataque salía contra uno
mismo ("No puedes atacarte a vos mismo") o contra el muerto. Con la opción, sólo en ataques (hechizos que
hacen daño o estados malos, flechas, arrojadizas) y sólo si el de abajo es uno mismo o un fantasma, se
elige al que está en la baldosa del clic. Curarse, revivir y el clic común quedan como en el VB6. Prueba:
`matriz_combate::el_hechizo_va_al_que_se_clickea`.

## D-504 — Multiplicador de experiencia en `Server.ini`

El `* 200` de `GiveEXP` (MODULO_NPCs.bas:774) estaba fijo. `[INIT] MultiplicadorExperiencia` lo cambia
(sin la clave, 200: nada cambia). Lo usan las criaturas, el muñeco de entrenamiento y los datos del mapa
del mundo que ve el jugador. Queda en 200 hasta que el dueño decida con las horas medidas en
MATRIZ-COMBATE.md.

## D-505 — Anillos, orbes y pendientes: efectos, skills y de quién caen

Los 23 accesorios con `EfectoMagico` (`ObjType=18`) tenían tres problemas:

1. **`QueSkill` con la numeración vieja de Argentum.** El Anillo del Guerrero subía Armas Arrojadizas, la
   Vara Mágica subía Combate con armas, etc. Corregidos los nueve en `obj.dat` según el nombre de cada uno
   (y el `obj.dat` de InmortalAO). El bono está sumado en las skills guardadas mientras el anillo está puesto,
   así que `[Equipo] AnilloBonus` guarda qué se sumó: al entrar con datos distintos se saca el viejo y se
   pone el nuevo (`anillo_al_cargar`). Un personaje de antes, sin esa clave, usa la tabla `SKILL_VIEJA`.
2. **Diez efectos que no hacían nada** (tampoco en V0.9: están en el `Enum` y nadie los lee). Se programaron
   con `[compat] efectos_anillos` siguiendo Imperium Clásico, donde existen; se bajaron los que ahí son absolutos:

   | Efecto | Imperium Clásico | Acá |
   |---|---|---|
   | 4 Acelera vida | intervalo de sanar −40 % (General.bas:1422) | igual |
   | 5 Acelera maná | meditar −30 % de espera (Trabajo.bas:2271) | +40 % por vez (lo mismo por minuto) |
   | 7 Disminuye golpe | no programado | hechizos −10 % (`CuantoAumento`; el nombre decía +30) |
   | 9 Mágicas no atacan | inmune a los hechizos de criaturas (modHechizos.bas:69) | deshace 35 % |
   | 10 Incinera | 1 en 35 golpes incinera (SistemaCombate.bas:2862) | 15 % de golpes con +40 |
   | 11 Paraliza | `GolpeParaliza` (SistemaCombate.bas:2902) | 5 % de golpes, con la espera de D-411 |
   | 13 Camina oculto | no se deja de estar oculto (Trabajo.bas:62) | dura el triple |
   | 17 Nadie detecta | no programado | Detectar invisibilidad no lo revela |
   | 18 Experto | +30 de experiencia de skill por intento | 20 % más de probabilidad de subir |
   | 19 Envenena | 2 en 40 golpes (SistemaCombate.bas:2822) | 10 %, también a criaturas |

3. **Caían sólo de criaturas de nivel 40 a 60**, aunque piden nivel 10 a 30. Ahora también de criaturas de su
   nivel, con InmortalAO de guía (1 a 4 %). La prueba `los_anillos_caen_de_criaturas_de_su_nivel` lo cuida.

Además, con la opción prendida: la skill con el bono cuenta hasta 100 para pelear, apuñalar, robar y ocultarse
(`skill_efectiva`; medido en 3 contra 3 a nivel 50, con todos con su anillo el Cazador pasaba de ganar 69 % a
78–79 %, y con el tope queda en 67 %); el bono no frena la suba de la skill; y las Botas de Celeridad no suben
el tope de las pociones (el doble de la agilidad propia, sin contar el +10).

`tools/guia_datos.py` cuenta lo que tiran las criaturas, y la guía del juego y la del PDF dicen qué anillos se
desbloquean en cada nivel y quién los tira.

## D-506 — Progreso lento y oro a la medida

Pedido del dueño (25/12): subir de nivel muy lento, pero que el oro alcance para usar el equipo y los hechizos
de cada tramo. Con un solo multiplicador no salía: con la curva del VB6 los niveles 1 a 20 son minutos a
cualquier velocidad, y al ir más lento se matan más criaturas por nivel, así que el oro por nivel crece igual.

- **`Dat/Niveles.dat`** (nuevo, sólo en `datos-editados/`): experiencia que pide cada nivel, del 1 al 59. Sin el
  archivo, o si le falta un nivel, vale la curva del VB6 (`nuevo_elu`, Modulo_UsUaRiOs.bas:385). Cada nivel dura
  un poco más que el anterior (de segundos a 2 h 36 de caza en el 49). Un personaje guardado con otra curva pasa
  a ésta conservando el porcentaje que llevaba (`reparar_elu`, al entrar y al ganar experiencia).
- **`[INIT] MultiplicadorOro`** en `Server.ini`: el `* 40` de `GiveGLD` (MODULO_NPCs.bas, `OpenNPC`) estaba fijo.
  Queda en 5. El límite de 100.001 desde el que `NPCTirarOro` da el oro directo baja en la misma proporción: la
  criatura que lo daba directo lo sigue dando directo.
- **`MultiplicadorExperiencia`** queda en 10 (D-504). Es la perilla para acelerar o frenar todo parejo.
- **Muñecos de entrenamiento**: `ExperienciaMuneco=25` (%). Daban 1,58 de experiencia por punto de daño sin
  riesgo, lo mismo que cazar: con el progreso lento era el atajo.
- **Hombre lobo (NPC616)**: `GiveGLD` 65000 → 6500. Daba diez veces el oro de las criaturas de su nivel (ya venía
  así en los datos originales). `revisar_datos.py` avisa si otra criatura queda así.
- **Inframundo**: 14 criaturas pasan a dar 3,3 de experiencia por punto de vida, como la Medusa; daban 0,8 a 2,6
  y a un nivel 50 le convenía seguir cazando Medusas.
- **Misiones**: premios de experiencia y oro acordes a la curva (pagaban menos que las criaturas que pedían).

Horas y cuentas por clase en PLAN-PROGRESION-LENTA.md; `tools/economia.py` las rehace. Pruebas:
`ciudades::{curva_de_experiencia_propia, oro_de_las_criaturas_con_multiplicador, el_muneco_da_menos_experiencia}`
y `ao-data::niveles`.

## D-507 — Los tres escudos que nadie daba los tiran los dragones

Escudo Legendario (652), Escudo del Caballero (654) y Escudo CoverAO (736) existen en los datos originales con
las mismas estadísticas (defensa 20, nivel 45, `Valor=60000000`), pero ningún comerciante, oficio ni criatura los
da. Ahora caen de los dragones más fuertes, que tiraban casi sólo pociones y lingotes, y son tres escalones:

| Escudo | Nivel | Defensa | Lo tiran |
|---|---|---|---|
| Escudo del Caballero | 45 | 21–22 | Gran Dragón Negro 8 %, Gran Dragón Azul 4 % |
| Escudo del Dragón (ex Escudo CoverAO) | 47 | 22 | Rey Dragón (inframundo) 8 %, Draco 4 % |
| Escudo Legendario | 50 | 23 | Rey Dragón 10 %, Dragón Legendario 8 % |

No defienden más que el mejor que se fabrica (Escudo de Torre +1, 23): son otro camino, no un escalón nuevo.
El `Valor` baja a 60.000–90.000: con 60 millones, venderle uno a un comerciante daba 20 millones de oro. El del
Dragón tiene ícono propio (GrhIndex 17703, `tools/graficos_nuevos/escudo_dragon.py`); compartía el del Caballero.
Prueba: `punta_a_punta::los_dragones_tiran_sus_escudos`.

## D-508 — Todos los niveles más lentos

Pedido del dueño (25/12): "del lvl 1 al 20 está muy rápido, la idea es que la gente se enganche y cueste
progresar", "e incluso el resto de los niveles también está muy rápido", con la misma cantidad de experiencia
para todas las clases y razas. Eso último ya era así: `Niveles.dat` es una sola tabla y nada en el servidor
multiplica la experiencia por clase o raza; lo que cambia es cuánto tarda cada una en matar. La curva nueva
(`tools/economia.py`) deja cortos los primeros cinco niveles (50 minutos de caza) y alarga el resto: al 20 se
llega con unas 25 h de caza en vez de 4,5 y al 50 con 150 en vez de 52; del 50 al 60 son otras 60. No va más
lenta porque los escalones de equipo son de 3 a 5 niveles y el dueño no quiere más de 10 días con lo mismo.
`MultiplicadorOro` baja de 5 a 3: al matar el triple de criaturas por nivel, el oro total hasta el 50 queda en
120–145 millones (antes 79–97) y sigue alcanzando para el equipo, los hechizos y las pociones de cada tramo.

## D-509 — Anillo de Invisibilidad, accesorios de nivel 35 a 55, jefes que vuelven y botín de equipo

Pedido del dueño (25/12, P-114 a P-117). Detalle para jugar: `docs-migracion/ACCESORIOS-Y-BOTIN.md`.

- **Efectos nuevos de anillo** (`EfectoMagico` 20 a 25, dentro de `[compat] efectos_anillos`): sostener la
  invisibilidad, vida, maná, defensa, golpe y daño de hechizos. Vida y maná no curan al ponérselos y se corrigen al
  entrar (`anillo_al_cargar` corría antes de leer la vida y su corrección se perdía).
- **Guantes de hurto**: `DoHandInmo` y `DoHurtar` (Trabajo.bas:1441 y 1463) toman por guantes cualquier anillo sin
  defensa mágica, y con eso cualquier clase paralizaba el 25 % de los golpes y robaba. No hay guantes en `obj.dat`.
  Ahora, con un anillo que tiene su propio efecto, sólo le pasa al ladrón, que es de quien era la habilidad.
- **Jefes** (`ReapareceMin`, clave nueva de `NPCs.dat`): los de `Respawn=1` no volvían hasta reiniciar el servidor.
  Vuelven a su lugar (`PosOrig=1`) y se avisa a todos.
- **Señor de la Oscuridad** (626, mapa 746), único que tira el anillo.
- **Botín**: equipo del nivel de cada criatura. El "Golem protector del Fuego" tiraba el cartel de un
  templo (objeto 1193); ahora tira pociones y, rara vez, el set Volcánico.
- **Medusa** (553): 20.000 → 15.000 de experiencia. Daba 3,3 por punto de vida cuando las de su nivel dan 2,3, lo
  mismo que las del inframundo, y a nivel 50 convenía quedarse con ella.

## D-510 — Battle, fase 3: colas, arenas con Elo y batallas por equipos

Pedido del dueño (25/12: "Seguí con la fase 3"). PLAN-BATTLEMAP 3.1 a 3.3. Los números están en `Battle.dat`
(`[COLAS]`, `[ARENAS]`, `[EQUIPOS]`); el código, en `ao-game/src/battle/` (`cola`, `emparejar`, `partidas`,
`criaturas`).

- **Colas**: `/COLA` (o `VER`, `1V1`, `2V2`, `EQUIPOS`, `SALIR`). Se espera en la base o en el Coliseo. Sale de la
  cola el que se queda 10 minutos sin hacer nada. El grupo entra junto.
- **Arenas** (mapa 842, varias salas): al mejor de 3, 3 minutos por ronda, enteros en cada una. La cuenta regresiva
  es una parálisis, para que el cliente no se adelante. Las muertes de arena no pagan ni entran en la tabla de
  muertes: se paga la partida.
- **Elo** por temporada, uno por modo (1500, K 40 las primeras 10 partidas y 24 después). Contra el mismo rival
  cuentan 3 partidas por día, y si la cola emparejó con cualquiera mueve la mitad.
- **Equipos** (mapa 848): de 4 a 8 por lado, a 50 muertes o 10 minutos. Las muertes pagan como en el Coliseo.
  Abandonar o quedarse ausente: 15 minutos sin colas.
- **Invocar y resucitar** sólo en los equipos. Lo que hace la criatura cuenta para su dueño, los compañeros no le
  pueden pegar y desaparece con la partida. Resucitar tarda 1 s en vez de 5 (a los 5 ya se reaparece solo), no mira
  el seguro de resurrección (sólo puede ser un compañero) y no deja con hambre ni sed. Cada clase mágica tiene en el
  libro una invocación y, las que curan, un hechizo de resucitar (`battle_datos.py`, `DE_EQUIPOS`); para hacerles
  lugar salen hechizos de daño flojos. Los familiares y las monturas siguen afuera.
- **GM**: `/BATTLE BANRANKED nick días`. `SACAR` también saca de la partida.
- Registro: `Battle-Partidas.log`. Protocolo: paquetes extra 222 (marcador) y 223 (colas), sólo para clientes de la
  versión 18 en adelante; a los anteriores se les pide actualizar.

Pruebas: `battle::{salas_de_las_partidas, arena_de_uno, abandonar_y_repetir_rival, arena_de_dos,
batalla_por_equipos, ausentes_vetados_y_clientes_viejos, dormido_en_la_cola, criaturas_y_resucitar}` y las de
`ao-game::battle::{emparejar, cola}`.

## C-228 — Cliente: ventana "Partidas", marcador y colores de equipo

- `/COLA`, el botón **Partidas** (en el menú clásico ocupa el lugar de "Novatos", que ahora está adentro de la
  ventana junto con Coliseo) o el Maestro de Arenas abren la ventana con los tres modos.
- En la partida: puntos y tiempo arriba, cuenta regresiva, resultado con la tabla final, y Tab para ver el marcador
  completo. Los compañeros tienen el nombre en verde y los rivales en rojo.
- El ranking suma Elo de 1 contra 1, de 2 contra 2 y batallas ganadas; la guía, la página "Partidas"; el panel de
  `/MOD`, "Días sin arenas".
- Para ver las ventanas sin servidor: órdenes de demostración `cola ESTADO` y `marcador MODO FASE`.

## D-511 — Daño por clase sólo contra criaturas (`[compat] caza_por_clase`, P-120)

"La velocidad de nivel tiene que ser en cantidad de experiencia igual en todas las razas y clases" (25/12). La
experiencia por nivel ya era la misma, pero cazar no costaba lo mismo: de 1 a 50 un Asesino tardaba 105 horas y un
Ladrón 351 (`clases_contra_criaturas`).

- `Balance.dat [MODDAÑOCRIATURAS]`, por clase (vacío = 1): multiplica golpes, flechas y hechizos contra criaturas.
  Se aplica antes de la defensa. No cuenta contra jugadores ni contra las mascotas, invocaciones y familiares de otro.
- Valores: Ladrón 2,4; Mago y Druida 1,7; Nigromante 1,65; Mercenario 1,3; Clérigo 1,2; Bardo 1,1; Guerrero 1;
  Paladín 0,9; Asesino y Gladiador 0,85; Cazador 0,8. Todas quedan entre 133 y 149 horas.
- No se tocó `MODDAÑOARMAS` ni los hechizos porque cambiarían las peleas entre jugadores.

## D-512 — Manuales de caza para las clases sin magia (P-121)

A Guerrero, Ladrón, Gladiador, Cazador y Mercenario les sobraban más de 100 millones de oro hasta el 50.

- Diez libros (`OBJ2012` a `2021`, `ObjType=12`, clave nueva `TecnicaCaza=1..10`), uno cada 5 niveles, de 15.000 a
  9.000.000 de oro (31,1 millones en total). Cada uno pide el anterior y suma 2 % de daño contra criaturas (20 % con
  todos). Se usan una vez y se gastan; el que no sirve no se gasta, y al comprarlo primero se avisa.
- Se guarda en `[Caza] Tecnica` del charfile. El VB6 no lee esa sección.
- `NPC31` Maestro de Caza en los mapas 20, 59, 180 y 184. Íconos 17719 a 17728 (`graficos_nuevos/manuales.py`).

## D-513 — Las mascotas suben al ritmo del dueño (P-122)

Con la curva lenta un familiar llegaba al 50 en unas 15 horas de pelea, cuando su dueño iba por el 15. Ahora pide
cinco veces más experiencia (`100 * nivel²` por nivel) y no pasa del nivel de su dueño: junta un nivel y sube cuando
sube él. Los que ya tenían más nivel lo conservan.

## D-514 — Hechicero de Fuego (P-123)

`NPC512` daba 25.000 de experiencia y 65.000 de oro; los otros tres hechiceros, con la misma vida y golpe, 92.000 y
40.000. Queda igual que ellos.

Pruebas: `punta_a_punta::{los_manuales_de_caza_se_aprenden_en_orden, el_dano_por_clase_es_solo_contra_criaturas,
la_tecnica_de_caza_se_guarda}`, `familiares::no_pasa_del_nivel_del_duenio`.

## D-515 — Battle, fase 4: temporadas que se cierran solas (P-124)

- `Battle.dat [TEMPORADA]`: `Semanas=8`, `MinimoMuertes=50`. Reemplaza a `Numero`: el número y el día en que
  empezó están en `Battle/Estado.dat`. La 1 empieza el día en que arranca este proceso; si no es
  lunes, esos días van de más.
- Termina el lunes a las 6, junto con la semana, o con `/BATTLE TEMPORADA CERRAR n` (el número evita cerrar dos por
  repetir el comando). En orden: foto (`Battle/temporadas/Tn.json`), premios y personajes, y al final el número
  nuevo. Si el proceso se corta en el medio, al arrancar se repite y da lo mismo.
- Premios: los tres primeros en muertes y en el Elo de cada arena, y el mejor de cada clase. No se dan monedas.
- Elo nuevo: a mitad de camino entre el que tenía y el inicial. El total, las monedas y el equipo no cambian.
- `/TEMPORADA`; la página del ranking acepta `?temporada=n`; `RESETSTATS` de una terminada saca también los títulos.

## D-516 — Battle: títulos, colores y cambio de nombre (P-124)

- El título ocupa el lugar del clan en la etiqueta del nombre: en el battle no hay clanes. El color viaja en el
  paquete extra 221 (`BattleAdorno`) y la ventana, en el 220 (`BattleVitrina`); versión 19 del cliente. A los
  anteriores, `/TITULOS` les contesta con texto.
- El color dorado de campeón vale sólo en la temporada siguiente a la ganada; el título queda para siempre.
- `/CAMBIARNOMBRE`: 3.000 monedas, en la base y fuera de las colas. Cambia el charfile, la cuenta, las listas de
  amigos y las fotos de las temporadas. No deja usar un nombre del Mundo de otra cuenta.
- `NPC9012` Heraldo, en la base.

Pruebas: `battle::{termina_la_temporada, el_cierre_se_puede_repetir, titulos_y_colores, cambiar_el_nombre}`.

## C-229 — Cliente: ventana "Títulos y nombre"

- `/TITULOS`, el Heraldo o el botón de la ventana "Partidas". Muestra cómo queda el nombre con lo que está debajo
  del puntero. Las compras y el cambio de nombre preguntan antes.
- El color del battle reemplaza al de siempre, menos en el staff; en una partida mandan los de equipo.
- Panel de `/MOD`, solapa Battle: "Ver temporada". Demostración: orden `titulos`.

## D-517 — Battle: la bandera y la colina (P-124)

- Dos modos de equipos más, que sólo se juegan como evento: `Battle.dat [EVENTOS]` (19 y 22 h, turnándose por día),
  `[BANDERA]` en el mapa 848, que comparte con las batallas por equipos, y `[COLINA]` en el 245. La inscripción es la
  cola de ese modo: se abre 10 minutos antes, y si faltan jugadores se espera 5 y se suspende. Con el evento
  anunciado, la batalla por equipos espera el mapa. Al que está peleando a la hora se lo espera hasta 30 segundos.
- La bandera se agarra, se entrega y se devuelve a **una baldosa** de distancia: si hubiera que pisarla, alcanzaría con
  pararse encima. Se controla en cada paso y cada segundo. Son los objetos 1491 y 1492, que nadie puede levantar, y el
  1494 (mástil) mientras no está. Quien la lleva no puede quedar invisible ni oculto (hechizo, poción y habilidad).
- Las muertes no dan puntos en los eventos. Recuperar la propia entra en el tope diario de monedas.
- El que espera un evento quieto no sale de la cola por inactivo.
- Paquetes extra 219 (`BattleEvento`) y 218 (`BattleObjetivo`), versión 20 del cliente. Las tablas del ranking suman
  "Eventos". Al charfile se agregan `Jugadas/Ganadas/Perdidas` de cada uno, `Capturas`, `Devueltas` y `SegColina`.
- `/BATTLE EVENTO`, para probar con poca gente: `BANDERA 2 0` empieza apenas se anotan dos.

Pruebas: `battle::{eventos_a_su_hora, batalla_por_la_bandera, batalla_por_la_colina, el_evento_tiene_prioridad}`.

## C-230 — Cliente: eventos del battle

- En "Partidas", la franja del evento con cuánto falta y el botón. Debajo del marcador, dónde está cada bandera o de
  quién es la colina; la zona marcada en el piso, las banderas y la zona en el minimapa, y el estandarte sobre el que
  la lleva. Panel de `/MOD`, solapa Battle: lanzar y suspender.
- Demostración: órdenes `cola 0 3`, `marcador 3 1`, `objetivo bandera` y `objetivo colina 0`.

## D-518 — Battle: reporte de balance y ajustes por clase (P-124)

- `ao-server/src/balance.rs`: porcentaje ganado en 1 contra 1, 2 contra 2 y equipos, muertes hechas y recibidas en los
  Coliseos, daño y curación por minuto, y el cruce de cada clase contra cada una. Se ve en `/estado` del battle
  (`/balance.json`, con el mismo token) o con `ao-server balance battle.toml [días] [parejo]`. No hizo falta el script
  de Python que decía el plan: el VPS no lo tiene por qué tener.
- Sale de `Battle-Muertes.csv` y de uno nuevo, `Battle-Partidas.csv`, con una fila por jugador. Las partidas de antes
  están sólo en `Battle-Partidas.log` y no entran.
- No se cuentan las partidas anuladas, las muertes que no pagaron (trampas, ausentes) ni, en los porcentajes de 1
  contra 1, las de dos de la misma clase. `parejo` deja sólo las peleas con hasta 0,5 de diferencia de equipo.
- `Battle.dat [BALANCE]`: daño, defensa y curación por clase, en %, de 50 a 200. Están todos en 100, así que nada cambió.
  Valen sólo en el battle, entre jugadores, para golpes, flechas y hechizos de ataque y de curación; no para venenos ni
  criaturas invocadas. Regla del plan: dos semanas sin tocar y después 5 por semana como mucho, anotado acá.

Pruebas: `balance::tests`, `battle::{balance_por_clase, arena_de_uno}`, `panel_estado::balance_del_battle`.

## D-519 — Battle: torneos con inscripción (P-125)

- `ao-game/src/battle/torneo.rs`, con los números en `Battle.dat [TORNEO]`: todos los días a las 20, o con
  `/BATTLE TORNEO`. Eliminación directa de 1 contra 1; las peleas de una ronda van a la vez en las salas de las arenas
  (`partidas.rs`) y tienen prioridad sobre las colas. Los del Mundo (`torneos.rs`, con oro) siguen apagados acá.
- La llave se sortea y se completa hasta la potencia de dos que sigue: sólo en la primera ronda alguien pasa sin rival.
- 100 monedas por persona; el campeón cobra todo menos el 10 %, que se destruye. No hay Elo, ni premio por partida, ni
  cuentan como arena jugada. Dos de la misma cuenta o conexión no pueden entrar.
- Al que no está listo se lo espera un minuto. Si faltan los dos, no pasa ninguno; si empatan, se sortea.
- **Por cobrar** (`cobros.rs`): lo que alguien gana o se le devuelve sin estar conectado queda en `[BATTLE] PorCobrar`
  de su personaje y lo cobra al entrar. Lo que pagó queda en `Inscripcion`: si el servidor se reinicia con el torneo
  por la mitad, al leer el personaje se convierte en una devolución. El que ya perdió no la recupera.
- Mientras se juega no se puede entrar a una cola ni cambiar de nombre. `/PARTICIPAR` y `/SALIRTORNEO` también andan.
- Paquete extra 217 (`BattleTorneo`), versión 21 del cliente. Datos `TorneosJugados` y `TorneosGanados`, y la tabla
  "Torneos ganados" en el ranking y en la web. Registro: `Battle-Torneos.log`.

Pruebas: `battle::{torneo_entero, torneo_con_faltas, torneo_a_su_hora_y_cobros}`, `torneo::tests` y `cobros::tests`.

## C-231 — Cliente: torneos del battle

- Ventana del torneo (`/TORNEO`, el botón "Torneos" del menú o desde "Partidas"): inscripción con los anotados y la
  llave completa con el resultado de cada pelea. Debajo de la barra, contra quién te toca. Panel de `/MOD`, solapa
  Battle: abrir y suspender.
- Demostración: órdenes `torneo 1 5`, `torneo 2 13`, `torneo 3 32`.

## D-520 — Battle: auras de los mejores (P-125)

- Al terminar la temporada, los tres primeros de cada tabla con premio (muertes, Elo de 1 contra 1 y de 2 contra 2)
  llevan un aura de oro, plata o bronce durante toda la siguiente. El que entra en dos tablas lleva la mejor.
- `battle/semana.rs`: el lunes a la hora de reinicio se cierra la semana y los tres que más mataron, con
  `[AURAS] MinimoSemana` muertes o más, llevan el aura de la semana hasta el otro lunes. Cuentan también los que no
  están conectados. Es lo primero que se hace en ese segundo y `Registro` conserva la semana anterior hasta el
  cierre, porque los números de la semana se borran apenas alguien suma algo en la nueva.
- Si el servidor estuvo apagado el lunes, se cierra al arrancar. La primera vez no hay ninguna que cerrar.
- No se compran. En `/TITULOS` (o con `/AURA oro|plata|bronce|semana|nada`) cada uno elige cuál se ve. Borrarle la
  temporada a alguien (`/BATTLE RESETSTATS`) también le saca el aura que ganó en ella.
- Paquete extra 216 (`BattleInsignia`): aura, bando y clan de un personaje. Los dos últimos van vacíos hasta D-521 y
  D-522; están para no cambiar el formato. Los clientes anteriores a la versión 21 no lo reciben.
- `[BATTLE] AuraTemporada`, `AuraPuesto`, `AuraSemana` y `Aura` del personaje; `[SEMANA] Cerrada` en `Battle/Estado.dat`.
  Registro: `Battle-Semanas.log`.

Pruebas: `battle::auras_de_los_mejores` y `adornos::tests::auras_que_vencen`.

## D-522 — Battle: clanes (P-125)

- `battle/clanes.rs` y `battle/desafios.rs`, con los números en `[CLANES]` de `Battle.dat`. No usan nada de los clanes del
  Mundo (elecciones, alineación, propuestas): un líder, oficiales y miembros. Se guardan todos juntos en
  `Battle/clanes.json`, escrito aparte y renombrado; los puntos sueltos se guardan junto con el personaje que los sumó.
- `/CLAN` hace todo desde la ventana. `/CMSG`, `/ONLINECLAN` y `/SALIRCLAN` son los paquetes de siempre
  (`GuildMessage`, `GuildOnline`, `GuildLeave`); los demás de clanes del Mundo siguen cerrados en el battle.
- Suma lo mismo que para el bando, con los números de `[BANDOS]`, contra cualquiera que no sea del clan. El tope por día es
  del personaje: cambiarse de clan no lo renueva. Los puntos son del clan: el que se va no se los lleva.
- Un desafío es una batalla por equipos con los lados ya armados y su propia meta (`Partida::clanes`, `Partida::meta`). Si
  hay un evento anunciado en ese lugar, espera a que termine. No cuenta para el Elo desde el tercero del día entre los
  mismos dos clanes.
- Al cerrar la temporada, el que más sumó les da el título "Mejor clan T1" a los que aportaron el mínimo, y el Elo queda a
  mitad de camino, como el de las arenas. La foto de la temporada los guarda y se ven en `/ranking`.
- Si el líder no juega por `LiderAusenteDias`, el mando pasa al oficial más antiguo (se mira cada lunes). Un clan sin nadie
  se termina.
- Paquete extra 214 (`BattleClan`) y el nombre en `BattleInsignia`; versión 23 del cliente. Con uno anterior, `/CLAN` pide
  actualizar. Registro: `Battle-Clanes.log`.

Pruebas: `battle::clanes_del_battle`, `battle::puntos_de_los_clanes`, `battle::desafio_de_clanes` y las de `clanes.rs` y
`desafios.rs`.

## D-521 — Battle: guerra de bandos (P-125)

- `battle/bandos.rs`, con los números en `[BANDOS]` de `Battle.dat`. `/BANDO ALBA` u `OCASO` vale por la temporada. No se
  usan las facciones del Mundo, para que nadie quede atado a la de su personaje.
- Lo que aporta cada uno se guarda en su personaje (`BandoAporte`: por temporada, por semana y por día, cada uno con el
  número de su período). El total del bando se calcula sumando a los suyos; no se guarda. Aparte, en `[BANDOS]` de
  `Battle/Estado.dat`, van las semanas ganadas, los puntos de la batalla y cómo terminó la última.
- Suman las muertes que pagan, así que las reglas contra el abuso (`abuso.rs`) valen también acá. Una partida suma si
  cuenta y si del otro lado había alguno del otro bando. Los GMs y los congelados no participan.
- Al bando que le lleva `Ventaja` al otro no se entra. Cuentan los que jugaron o eligieron en los últimos 7 días.
- La batalla de los sábados es un evento con el modo por equipos y los lados ya armados (`Evento::bandos`,
  `Partida::bandos`): entran los primeros anotados de cada uno, la misma cantidad. Mientras está anunciada, la cola de
  equipos es la suya. No suma nada si duró menos que el mínimo que se pide para cobrar.
- Se cierra con la semana (D-520). Primero se paga y después se anota: si el proceso se corta en el medio, al arrancar
  se repite y el que ya cobró no cobra de nuevo (`BandoPagada`).
- Paquete extra 215 (`BattleBandos`) y `BattleEvento::modo` 100 para la batalla; versión 22 del cliente. Registro:
  `Battle-Bandos.log`.

Pruebas: `battle::guerra_de_bandos`, `battle::batalla_de_bandos` y las de `bandos.rs`.

## C-234 — Cliente: clanes del battle

- `clanes.rs`: ventana con dos solapas. En "Mi clan", la gente, los que piden entrar, qué hacer con cada uno y el desafío;
  sin clan, las invitaciones y fundar uno. En "Todos los clanes", la tabla, con pedir entrar o desafiar. Se abre con
  `/CLAN` o desde "Partidas".
- El nombre del clan va abajo del nombre del personaje, después del título si lleva uno, y no se ve si está invisible.
- `/FUNDARCLAN` en el battle funda ahí mismo, sin la lista de alineaciones del Mundo.
- Demostración: orden `clanes [rango] [estado del desafío] [todos]`.

## C-233 — Cliente: guerra de bandos

- `bandos.rs`: ventana con cómo va la semana, los que más aportaron de cada uno, lo propio y los botones para entrar o
  cambiarse. Se abre con `/BANDO` o desde "Partidas", que ahora tiene los accesos en dos filas.
- Emblemas hechos con PixelLab (`tools/graficos_nuevos/bandos.py`): el sol y la luna, GRH 17729 y 17730. Los chicos que
  van al lado del nombre (17731 y 17732) están dibujados a mano en el mismo archivo.
- Demostración: orden `bandos [propio]`.

## C-232 — Cliente: auras del battle

- Se dibujan detrás del personaje con gráficos que el juego ya traía, teñidos: 20146 para las de la temporada y 20133
  para la de la semana. No se ven en un invisible ni en un muerto. En la ventana de Títulos aparecen en la lista de la
  derecha, y la muestra del nombre las enseña al pasar por encima.
- Demostración: orden `auras`.

## D-523 — Pelea y parálisis desde niveles bajos (P-126)

Cambio de diseño pedido por el dueño; en el VB6 no hay límite de nivel, pausa ni poción a la venta. Todo detrás de
`[compat] pelea_niveles_bajos` (`pelea_bajos.rs`); apagado, queda como el original.

- **Quién ataca a quién:** hasta el nivel 24 sólo te ataca quien te lleve 5 niveles o menos (golpe, flecha, hechizo,
  robo, boleadoras). Si atacás primero, o ayudás a alguien que está peleando, perdés la protección contra esa persona por
  5 minutos. Las arenas y el battle no usan esta regla.
- **Paralizar (9) es sólo para criaturas** (`Target=2`) y se puede repetir sin espera, como pidió el dueño. A los usuarios
  se los inmoviliza. Una parálisis que sale de otro lado (nudillos, criaturas) sigue valiendo contra usuarios.
- **Duración:** 2 segundos menos por cada nivel que lleva el que la tira, con un mínimo de 1,5. Al revés no se acorta.
- **Pausa:** al terminar sola, con la poción o con Soltarse, 5 segundos sin que lo vuelvan a paralizar. Remover Parálisis no
  la da, porque se puede tirar cuantas veces haga falta. A las criaturas no se les aplica.
- **Clases sin maná (V0.9, `EfectoParalisisUser`):** se corta si el que la tiró muere o se va, y baja a 1,5 segundos si lo
  pierden de vista.
- **Hechizos nuevos:** Enredar (153, nivel 5, 3 s), Soltarse (154, nivel 5, sobre uno mismo, hasta el nivel 24) y Traba (155,
  nivel 15, 6 s). Campos nuevos de `Hechizos.dat`: `DuracionMs` y `NivelMaximo`.
- **Objetos nuevos:** Boleadoras (2025, nivel 5, 3 s) y Boleadoras Reforzadas (2026, nivel 15, 6 s), tipo 52: se usan en modo
  combate sin equiparlas, una cada 10 segundos, y se gastan aciertes o no. La Poción de Remover Parálisis (893) se vende
  para las clases sin maná, hasta el nivel 24, una cada 20 segundos. Campos nuevos de `obj.dat`: `NivelMaximo`, `EsperaMs`
  e `InmovilizaMs`.
- **Experiencia por matar** a alguien que te podía pelear: unos 5 minutos de caza de tu nivel. La misma víctima paga una vez
  cada 6 horas y hasta 3 veces por víctima en ese lapso entre todos; no paga la misma conexión, ni un desnudo.

Pruebas: `pelea_niveles_bajos.rs` (18) y las unitarias de `pelea_bajos.rs`.

## D-524 — Los jefes se pelean en grupo (P-131, P-132)

Cambio de diseño pedido por el dueño, detrás de `[compat] jefes_para_grupos` (`jefes.rs`); apagado, como el VB6. Tabla de
grupos y tiempos en `docs-migracion/JEFES.md`.

- Un jefe es una criatura con `ReapareceMin`. No se paraliza por ningún camino, ve a los invisibles, no lo frenan la Orbe de
  Inhibición, la Acuática ni la de la Ponzoña, ataca al que más amenaza le hizo y alterna golpes y hechizos. El oro se
  reparte entre los que pelearon y sus parties.
- **En el VB6** cada golpe cuerpo a cuerpo deja quieta a la criatura con probabilidad `Artes / 4` % durante
  `IntervaloParalizado`, sin mirar `AfectaParalisis` (SistemaCombate.bas:717). A las criaturas comunes les sigue pasando.
- **En el VB6** llevar la Orbe de Inhibición encima (sin equiparla) anula todos los hechizos de las criaturas comunes
  (AI_NPC.bas:859), así que el 35 % de D-505 con la orbe puesta no se llega a notar contra ellas. Sin cambios.
- Datos: golpes y puntería de ocho jefes bajados (`MaxHIT` ≤ 430), vida de 511 y 590 a 420.000, y experiencia y oro según
  el grupo que piden.

Pruebas: `tests/jefes.rs` (10) y `jefes_en_grupo` de `matriz_combate.rs`.

## D-525 — Dibujo de las boleadoras (P-133)

Los íconos 19810 y 19811 se rehicieron (`tools/graficos_nuevos/control_bajos.py`): tres bolas que cuelgan de un nudo con
sogas trenzadas, de cuero las comunes y con púas de metal las reforzadas.

## D-526 — Dungeons de nivel 36 a 50 (P-130)

Tabla de dungeons por nivel en `docs-migracion/DUNGEONS.md`. A pie no había nada entre 35 y 50.

- **Seis mapas nuevos, 853 a 858**, que en el original eran copias vacías de "Arena" que el servidor no cargaba
  (`NumMaps=851`). `datos-editados/Dat/Map.dat` sube `NumMaps` a 858. El 852 queda vacío y sin entradas: el cliente original
  tiene otro mapa con ese número y el publicador no le mandaría el nuevo. El `.exe` viejo ve "Arena" en esos mapas.
- Los arma `tools/dungeons_nuevos.py` con las baldosas de los dungeons originales (las paredes y pisos son bloques de 4 por 4
  y el bloque sale de mirar los vecinos). También pone las entradas (72 y 280), puebla el 748 y corrige 144, 145 y 849.
- 16 criaturas nuevas (627 a 642) con experiencia y oro en la proporción de las de su nivel (D-506), y dos jefes con las
  reglas de D-524.
- Carteles 2027 a 2029 (`tools/carteles_entradas.py`).
- Sonidos 495 a 509 (ElevenLabs) para las criaturas nuevas; el zombi, la araña y el ogro usan los de su familia.

Pruebas: `dungeons_de_nivel_36_a_50` y `las_entradas_a_dungeons_tienen_cartel_con_nivel` de `tests/mundo.rs`.

## C-235 — Cliente: los dungeons dibujados en el mapa del mundo (P-134)

`mapa_dungeons.rs`. Las pestañas Dungeons y Otros lugares eran una lista; ahora son una lámina: cada lugar dibujado con sus
pisos unidos, ordenados por nivel, con las escaleras, las salidas, dónde está el jugador y su grupo. El panel del piso elegido
lo muestra en grande y dice por dónde se entra, el nivel y los jefes. En la Superficie y el Inframundo se marcan las bocas de
los dungeons con criaturas.

- El nivel es el de `inventario_mundo.py` (vida × golpe), el mismo de los carteles; antes se estimaba sólo con la vida.
- `coverao-datos.json` suma `jefe` a las criaturas y `entradas` a los mapas (puertas desde otros mapas, sin contar los pasos
  por el borde).
- Los dibujos se arman en el hilo que ya armaba el mapa del mundo y van en una sola textura.
- El Infierno, el Fuerte Orac y la Fortaleza Kerthon son del Caos y sólo tienen guardias: van en Otros lugares y sin nivel.
  También las arenas, que son de eventos y no tienen entrada caminando.

Pruebas: `mapa_dungeons::tests`, `tests_lugares` y `datos_cliente::tests`.

## C-236 — Cliente: Crear personaje y Estadísticas rediseñadas (P-128, P-129)

`personaje.rs`. La distribución es la de siempre; lo que cambia es el dibujo: tablas de madera, marcos dorados y letra legible
(el panel oscuro de los diálogos) en vez de `creapj.jpg` y `estisticas.jpg`. El modo clásico exacto conserva la ventana de
Estadísticas del VB6. La ventana aparte "Asignar skills" del modo moderno se quitó: se reparten en Estadísticas.

- **Habilidades recomendadas** (`recomendadas.rs`) según clase y raza, con un rombo dorado y el motivo al pasar el mouse, en
  las dos ventanas; en la creación también los tres atributos que más rinden. Salen de las fórmulas de `combate.rs` y de los
  modificadores de `Balance.dat` (Gladiador y Bardo: Artes marciales). "Música" no se recomienda: ninguna fórmula la usa.
- Botón **Repartir por mí** en la creación: 10 puntos de habilidades (4, 3, 2 y 1) y 40 de atributos.
- La rueda del mouse mueve los selectores, los atributos y las habilidades; clic derecho resta.

Pruebas: `personaje::tests` y `recomendadas::tests`; probado con el mouse en el cliente.

## D-527 — Lo que tiran los jefes tiene que poder conseguirse (P-135)

El dueño avisó que limitar los jefes podía dejar botín inalcanzable. Revisión de los once jefes con los datos reales:
alcance por facción casilla por casilla (salidas, barca, puertas con llave cerradas) y de dónde sale cada objeto.

- **Ningún mapa de jefe pide nivel, ejército ni grupo**; los grupos de `JEFES.md` son por dificultad, no una traba.
- **Gema Lunar** (406): `PuedeFundarUnClan` la exige (modGuilds.bas:477) y en los datos de CoverAO no la tira ni la vende
  nadie, así que no se podía fundar un clan. En InmortalAO, con la misma numeración de objetos y criaturas, sale de los
  grandes dragones: 511 (20 %), 542 (35 %), 570 (10 %), 582 (20 %) y 590 (100 %). Se copian esas probabilidades y se suma
  597 (35 %) y los demás jefes (10 %), para que no dependa de juntar ocho personas. Al que le falta, `/FUNDARCLAN` le dice
  de dónde sale.
- **Pendiente del Sacrificio y Escudo Legendario** sólo salían de los tres jefes que piden ocho: los tira también, más raro
  (1 % y 5 %), el Rey Dragón del inframundo (597), que pide cinco.
- **Umbral Negro** (746): sus dos entradas estaban en el centro de la Avanzada Imperial y de la Republicana. El Caos no
  tenía cómo llegar sin cruzar una ciudad enemiga, y ahí está el único que tira el Anillo de Invisibilidad.
  `tools/umbral_caos.py` pone un portal en el fuerte de las Ruinas Caóticas (793) y su campamento adentro, con sacerdote.
- Las otras seis gemas de colores y las caóticas no se usan en ninguna regla: siguen sin salir de nadie.

Pruebas: `cada_faccion_llega_a_todos_los_jefes` y `lo_que_tiran_los_jefes_se_consigue` de `tests/mundo.rs`.

## D-528 — Gemas en drop global y fundar un clan más caro (P-137, P-138)

- **Fundar**: `Dat/Clanes.dat` (`ao_data::clanes`). Las cuatro gemas de CoverAO V0.9 (Lunar 406, Naranja 408, Dorada 410 y
  Gris 409; `modGuilds.bas:726-741` de esa versión), 5.000.000 de oro, nivel 25 y 90 de Liderazgo. V0.9, InmortalAO e Imperium
  Clásico pedían nivel 40; no se cambió. El mensaje dice todo lo que falta. Se cobra recién cuando el clan se crea.
- **Drop global**: `Dat/DropGlobal.dat` (`ao_data::drop_global`, `World::npc_drop_global`). La idea es la de Imperium Clásico
  (`GlobalDROPObject`, `Modulo_InventANDobj.bas:114`), que no podía bajar de 1 % por criatura. Acá es una cada
  1.000 en criaturas de nivel 50 y baja con el cuadrado del nivel (25: una cada 4.000; 10: una cada 25.000), porque las débiles
  se matan más rápido: con los tiempos de `clases_contra_criaturas` da entre 16 y 33 horas de caza sin parar por gema en
  cualquier nivel. No cuentan guardias, criaturas de entrenador, mascotas ni el battle. Queda en `logs` quién la sacó.
- **Jefes**: la Lunar que D-527 copió de InmortalAO baja a la quinta parte (590: 20 %; 542 y 597: 7 %; 511 y 582: 4 %; los demás:
  2 %), porque acá reaparecen cada 20 a 90 minutos.
- Sin esos archivos vale lo del VB6. Los dos están en el editor de datos y `revisar_datos.py` mira que los objetos existan.

Pruebas: `drop_global_de_gemas` y `lo_que_tiran_los_jefes_se_consigue` (`tests/mundo.rs`), `fundar_pide_cuatro_gemas_y_oro`
(`tests/clanes.rs`).

## D-529 — La gema global es un golpe de suerte; Pendiente del Sacrificio global (P-140)

Cambia lo de D-528 por pedido del dueño: una gema cada 60 personajes que llegan al 50, y el Pendiente a uno cada 2.000 criaturas.

- `Dat/DropGlobal.dat` pasa a tener un `[DROPn]` por grupo, con su `UnaCada` y sus `Objetos`. La chance ya no depende del nivel de la
  criatura; en su lugar no cuentan las de más de `DiferenciaMaxima` (15) niveles menos que quien las mata, para que no
  convenga matar bichos fáciles. Entre el 50 y el 60 se cuenta como 50.
- Con los tiempos de `clases_contra_criaturas` y `Niveles.dat`, un personaje mata unas 31.000 criaturas de nivel 10 o más hasta el
  50: 60 × 31.000 ≈ 1.900.000.
- El sorteo no usa `Rnd`: su LCG tiene 24 bits de estado, así que una chance de una en millones caería siempre en los mismos
  pocos estados, y con ellos siempre la misma gema.
- **Jefes**: con la gema global casi inexistente, Naranja, Dorada y Gris no tendrían de dónde salir y nadie podría fundar un clan. Se
  reparten las cuatro: una por jefe, 1 % los de tres jugadores, 3 % los de cinco y 5 % los de ocho (el Gran Dragón Verde, 1 %).
- **Pendiente del Sacrificio**: `Valor` de 5.000.000 a 300.000. Los NPC pagan un tercio: con uno cada 2.000 criaturas, el
  valor viejo daba más oro que las criaturas mismas en los niveles bajos.

Pruebas: `drop_global` y `lo_que_tiran_los_jefes_se_consigue` (`tests/mundo.rs`), las de `ao_data::drop_global`.

## D-530 — Clanes del Mundo: roles, oro, bóveda, Maestre y sede (P-139, P-141, P-142, P-143)

El VB6 sólo tiene líder, votación y diplomacia. Diseño y tabla de permisos: `docs-migracion/PLAN-CLANES.md`. Todo detrás de
`[compat] clanes_con_roles` (sí en el Mundo, no en el Battle); apagado, queda el comportamiento del VB6.

- `ao-game/src/clanes_mundo.rs`. Quién es miembro y quién es líder lo siguen diciendo los archivos del VB6 (`guildsinfo.inf`,
  `-members.mem`); lo nuevo va aparte en `guilds/bienes-N.json` (fichas, oro, bóveda, permisos, mejoras) y el registro completo en
  `logs/clanes.log`. Al leer se emparejan: un miembro sin ficha entra como Miembro, sin espera.
- **Sin duplicar**: depositar guarda primero el personaje y después el clan; sacar, al revés. Un corte en el medio puede perder
  ese movimiento, nunca duplicarlo. Si el archivo de un clan no se puede leer, no se mueve nada ni se pisa.
- Los objetos de menos de 1.000 de oro cuentan de a 100 para el tope diario (3 pociones no es un tope razonable).
- Paquetes nuevos `ClanMundo` (213), `ClanBoveda` (212) y `ClanRegistro` (211), desde `VERSION_CLIENTE_NUEVO` 24. Al `.exe`
  viejo no le llegan: sigue con las ventanas de siempre, con los permisos del rol aplicados igual.
- **Maestre de Clanes**: NPC 643, `NpcType` 17, en 13 ciudades; los pone `tools/clanes_datos.py` (se puede volver a correr).
- **Sede**: `mapa859.csm`, sobre el salón del 828. El servidor hace una copia por clan con números internos desde el 860 y al
  cliente le dice siempre 859. El personaje se guarda en el punto por donde entró, así que un corte adentro no lo deja en un mapa
  que ya no existe.
- `Dat/DropGlobal.dat`: el Pendiente del Sacrificio pasa a 1 cada 10.000 (P-141), unos 3 por personaje hasta el 50.

Pruebas: `tests/clanes_mundo.rs`; `tests/clanes.rs` sigue probando el VB6 con la opción apagada. Probado con el cliente y el
servidor reales: fundar, depositar oro, guardar pociones arrastrando, entrar a la sede y reconectar.

## C-237 — Cliente: ventana del clan (P-139, P-142)

`clan_mundo.rs`. Solapas Miembros, Oro, Bóveda, Mejoras, Registro, Permisos y Otros clanes; sin clan, Clanes y Fundar un clan (con lo
que falta marcado). La bóveda usa el arrastre de `arrastre.rs`. Se abre con el Maestre o con `/CLAN`.

## D-531 — Chat de voz por cercanía: servidor (P-127, P-144)

No es del VB6. Diseño: `docs-migracion/PLAN-VOZ.md`, con las respuestas recomendadas. Sección `[voz]` de la configuración, prendida; sólo
lo ve el cliente nuevo (`VERSION_CLIENTE_NUEVO` 25) y, mientras el firewall no deje pasar el UDP, nadie se conecta y no cambia nada.

- **Por UDP**, en el mismo número de puerto del juego: en TCP un paquete perdido frenaría la voz y el movimiento. Formato en
  `ao-protocol/src/voz.rs`: cuadros Opus de 40 ms, 25 por segundo. El servidor no abre el audio, sólo lo reenvía.
- **Separado del juego**: `ao-server/src/voz.rs` corre en su tarea y lee una foto de posiciones que el loop de juego deja en cada
  vuelta. Si la voz se atora, el juego no.
- **Clave por sesión**: al entrar, `PaqueteExtra::Voz` (210) da puerto, alcances y una clave de 64 bits del sistema (no del `Rnd`). Sin
  clave válida no se contesta nada, y no se manda audio a una dirección que no devolvió antes un número que sólo ve quien
  está ahí: no sirve para rebotar tráfico contra otro.
- **Reglas** (`ao-game/src/voz.rs`): oyen todos los que están cerca, enemigos incluidos; en las partidas por equipos del Battle, sólo el
  equipo. Hablar descubre al oculto con la misma función que escribir (`talk_unhide`). Al invisible se lo oye. A los muertos
  sólo los oyen los muertos. A un GM invisible no se lo oye.
- **Límites**: 3, 8 y 12 baldosas (susurrar, hablar, gritar), 6 voces a la vez por oyente (las más cercanas), y un cupo de cuadros por
  clave.
- `/MUTEVOZ nick minutos` (GMs), guardado en `MutesVoz.dat`. `VOZ CALLAR` y `VOZ ESCUCHAR` son de la ventana del cliente: el
  silenciado ni siquiera se manda.
- **Firewall**: abrir el UDP lo decide el dueño con `deploy/instalar-voz.sh`; el vigilante del puerto y los despliegues lo mantienen
  abierto sólo si existe `/etc/coverao/voz-udp`.

Pruebas: `tests/voz.rs` (dos clientes por la red real con micrófonos simulados, y las reglas), `ao_server::voz`, `ao_protocol::voz`.
`examples/voz_bot.rs` es un jugador de mentira que habla, para probar el cliente.

## C-238 — Cliente: chat de voz (P-127, P-144)

Crate nuevo `ao-voz` (micrófono, códec, mezcla y red en un hilo propio) y `ao-client/src/voz.rs` (tecla, ícono, ventanas).

- **Audio**: WASAPI compartido en 48 kHz (`wasapi`), Opus (`unsafe-libopus`, sin C) y quitar ruido con RNNoise (`nnnoiseless`). `cpal` no se
  pudo usar: su `alsa-sys` choca con el de `quad-snd`. El micrófono y los parlantes se abren al usarse y se sueltan a los 15 s.
- **Mantener V** para hablar, con Mayús gritar y con Alt susurrar; no mientras se escribe ni con otra ventana de Windows adelante
  (miniquad no avisa cuando se pierde el foco con una tecla apretada). A los 60 s seguidos se corta sola.
- Parlante sobre la cabeza del que habla (nunca sobre un invisible), quiénes se oyen abajo a la izquierda, solapa *Voz* en Opciones
  con prueba de micrófono, y `/VOZ` para el volumen de cada uno o silenciarlo. Se guarda en `[voz]` de `coverao.toml`.

## D-532 — Experiencia el doble de lenta, medida en horas; en grupo, más fácil pero no más rápido (P-148, P-149)

No es del VB6 (sin `Dat/Niveles.dat` sigue la curva original). Tablas: `docs-migracion/PLAN-PROGRESION-LENTA.md`.

- **Cómo se mide**: `caza_seguida` y `grupos_contra_criaturas` (`tests/matriz_combate.rs`, ignoradas) cazan un rato largo con las reglas
  del servidor, contando pociones, esperas y muertes. Lo de D-511 medía una pelea suelta y no veía que la magia se queda sin maná.
- **Curva**: `economia.py --curva` la calcula de `HORAS` (la misma tabla está en `pelea_bajos.rs`). Del 1 al 50, unas 250 horas de caza
  seguida (eran 136); del 1 al 20, 45 (eran 20). Los personajes que ya existen conservan nivel y porcentaje.
- **Por clase**: con la medición nueva Mago y Nigromante tardaban 324 y 314 horas y el Gladiador 214. `[MODDAÑOCRIATURAS]`: Mago 1,7 → 2,1,
  Nigromante 1,65 → 1,95, Druida 1,7 → 1,88, Gladiador 0,85 → 0,77. Quedan todas entre 230 y 267. Entre jugadores no cambia nada y
  ningún jefe pasa a poder matarse solo (`jefes_en_grupo`).
- **Grupo** (`Grupo2` a `Grupo5` en `Niveles.dat`): 80, 85, 92 y 100 % de la experiencia de la criatura. En el nivel que más le conviene, un
  grupo empata con cazar solo (1,02); en los demás va más lento. Cuentan los que cobran: vivos, en el mapa y cerca. La
  parte de un ausente se pierde, como en `clsParty.cls:130`.
- **Desnivel** (`DesnivelLibre=10`, `DesnivelPorNivel=4`, `DesnivelMinimo=40`): cada uno cobra menos por una criatura más de 10 niveles por
  encima suyo. Es para que un personaje alto no suba de arrastre a uno bajo. Se aplica a cada miembro por separado. Los jefes dan siempre todo.

Pruebas: `el_grupo_y_el_desnivel_achican_la_experiencia` (`tests/party.rs`), `ao_data::niveles`, `pelea_bajos`.

## D-533 — Criaturas, dungeons, jefes y drops nivelados (P-147)

`tools/nivelar_criaturas.py` compara cada criatura con las de su nivel; se puede volver a correr y hoy no encuentra ninguna afuera.

- **Experiencia por vida**: a ±15 % de la de su nivel. **Oro por experiencia**: de 0,25 en los niveles bajos a 0,12 desde el 40, ±28 %. Cambian
  118 valores de 85 criaturas en `NPCs.dat`. El oro que se junta hasta el 50 queda parecido: hay más horas de caza.
- **Flechas** más baratas (480, 551, 552, 553, 1082, 1686, 1687, 1688): en el nivel 10 costaban más que el oro que dejaba cazar. De paso el
  carpintero las vende por menos.
- **Pisos que mezclaban criaturas de 15 a 40 niveles de diferencia** (`dungeons_nuevos.py --retoques`): Caverna del Pirata (117), Zero (209 a
  211), fondo de Cristal (232), Caverna del Dragón (250), Fârzhé (756, 757) y Veriil 5 (145).
- **Jefes**: a cada uno del grupo mínimo le toca 1,2 veces la experiencia y 1,5 veces el oro de cazar ese rato. Daban entre 1,5 y 2,7 veces la experiencia.
  El equipo que sólo tiran ellos baja a la mitad (de 2–10 % a 1–5 % cada pieza). Gemas, Pendiente del Sacrificio, pociones y
  materiales, igual.
- **Gema global**: con esta curva se matan unas 21.600 criaturas del 10 al 50 (eran 31.000). `[DROP1] UnaCada` pasa de 1.900.000 a 1.300.000
  para que siga siendo una cada 60 personajes. El Pendiente sigue en 1 cada 10.000: ahora son unos 2 por personaje.

## D-534 — Voz para el clan y para el grupo, sin importar la distancia (P-145)

- Modos nuevos `CLAN` (3) y `GRUPO` (4) en `ao-protocol/src/voz.rs` y datagrama `Canal`, que lleva el nombre porque el que oye puede no tener
  a esa persona en pantalla. El cliente avisa en el saludo UDP que los entiende: al de la versión anterior no le llegan.
- El servidor decide a quién le llega con la foto que deja el juego (clan, grupo y nombre de cada uno). No los oye el que está
  al lado, no descubren al oculto y tienen prioridad sobre las voces cercanas en el tope de 6.

Pruebas: `los_canales_llegan_a_los_suyos_esten_donde_esten` (`ao_server::voz`), `el_canal_del_clan_suena_y_dice_quien_es` y
`la_foto_lleva_el_clan_y_el_grupo` (`tests/voz.rs`). `voz_bot` ahora habla por canal y escribe en los chats.

## C-239 — Cliente: un solo chat con selector de canal (P-146)

- Selector *Normal, Gritar, Global, Clan, Grupo, Facción* al lado del chat, en las dos interfaces. Con el chat abierto, Tab pasa al
  siguiente y Mayús+Tab al anterior. Queda elegido y se ve con el color del canal. Los signos de siempre (`-`, `\`, `;`, `/`) mandan.
- Siete solapas: *Todo* más una por canal. Lo de clan, grupo y facción también se ve en *Chat*.
- Lo que se dice al clan salía dos veces en la consola (el mensaje y el cartel sobre la cabeza): ahora una.
- El servidor contesta si el mensaje no lo leyó nadie (sin clan, sin grupo o sin ejército), sólo al cliente nuevo: en el VB6 se
  pierde en silencio.

## C-240 — Cliente: teclas de voz para el clan y el grupo (P-145)

**B** al clan y **G** al grupo, mantenidas; se cambian en Opciones → Teclas. A quien ya usaba esas teclas para otra cosa le quedan sin
asignar. Abajo a la izquierda dice por dónde se está hablando, avisa si no hay clan o grupo que oiga, y muestra quién habla
con "(clan)" o "(grupo)". Se apagan en Opciones → Voz.

## D-535 — Jefes que llaman criaturas, y cinco jefes nuevos (P-155, P-156)

Pedido del dueño. `[compat] jefes_que_invocan` (`true` en el despliegue, `false` como el VB6), sólo para jefes (D-524). El VB6 tenía
un caso escrito a mano: al rey pretoriano no se lo podía atacar mientras quedara su ejército (`PuedeAtacarNPC`).

- Reglas en `ao-game/src/invocadores.rs`, por criatura en `NPCs.dat`: `InvocaNpc`, `InvocaCuantos`, `InvocaCada`, `InvocaProtege`,
  `InvocaCura`, `InvocaLibera`, `InvocaFrase`, `LiberaFrase`, `SolaFrase` y `GuardaDistancia`.
- Las llamadas usan `MaestroNpc`, como las de los entrenadores: no dan nada y no sueltan el botín global.
- NPCs 644 a 655 (`tools/jefes_nuevos.py`): Rata Madre, Bruja de Huesos, Tejedora, Centurión Maldito y Heraldo de la Ceniza, con
  cuerpos que el juego traía sin usar. El Conde Varkhul y Garveloth ganan la mecánica. Se corrieron cinco criaturas para dejarles sala.
  A los cinco llegan las tres facciones sin cruzar una ciudad enemiga (la Bruja no fue a las Catacumbas por eso).
- **Corrección:** la parálisis de las Artes Marciales se tiraba después del golpe que mata (SistemaCombate.bas:717) y le caía a la
  criatura que naciera en ese lugar de la lista. A un jefe, que es inmune, lo dejaba quieto unos 3 minutos. Con `jefes_para_grupos` ya no.
- Sonidos propios 510 a 515 (ElevenLabs): la muerte de los cinco nuevos y el llamado (`sonidos::INVOCADOR`).
- `tests/battle.rs` corre con el reloj al mediodía: con la hora real, entre 21:50 y 22 la colina reserva el mapa de las batallas por
  equipos y tres pruebas fallaban. El juego estaba bien.
- El simulador (`matriz_combate`) mata primero a las que protegen o curan y clickea la cabeza si hay alguien en la casilla de abajo,
  como pide `LookatTile`.

Pruebas: `tests/jefes.rs` (nueve nuevas) y `editados_encima` de `ao-publicar`. Números de cada pelea en `docs-migracion/JEFES.md`.

## C-241 — Cliente: la ficha del jefe dice cómo pelea (P-156)

En el mapa del mundo, la ficha de un jefe que llama criaturas explica a quién llama, cuándo y si lo protegen o lo curan. En la pestaña
Dungeons el nombre del jefe se achica antes que cortarse.

## D-536 — Ataques de los jefes que se marcan en el piso (P-153)

Pedido del dueño ("quizás los jefes algun envenenamiento o ceguera zonal"). `[compat] jefes_ataques_zona` (`true` en el despliegue,
`false` como el VB6), sólo para jefes. Reglas en `ao-game/src/zonas.rs`; claves `Zona…` y `FuriaFrase` en `NPCs.dat`.

- El jefe marca unas baldosas, dice una frase y entre 1,7 y 2,2 segundos después cae el ataque sobre los que siguen ahí. Mientras espera no
  camina ni pega: sin esa pausa los jefes para tres se volvían imposibles en el simulador.
- Cuatro ataques: veneno (deja un charco y envenena: 2 % de la vida por segundo durante 8 segundos, lo corta curar veneno), ceguera (3,5
  segundos), fuego (sigue quemando en el piso) y temblor. Cuatro formas: a los pies del que ataca, alrededor del jefe, en franja y a los
  pies de cada uno (hasta cinco).
- El daño es un % de la vida máxima, así pesa igual en un mago que en un guerrero. Al paralizado o inmovilizado le hace la mitad. Al staff, nada.
- Con poca vida (entre 20 y 40 %, según el jefe) se enfurece y ataca el piso cada 2/3 del tiempo.
- Las marcas de un mismo ataque son una sola zona: al que está donde se juntan dos le cae una vez.
- Paquete nuevo 209 `Zona` (cliente 26). El que juega con un cliente anterior recibe el daño y la frase, pero no ve la marca.

Pruebas: siete en `tests/jefes.rs` y `zona_ida_y_vuelta` en `ao-protocol`. En el simulador los personajes esquivan con medio segundo de reacción.

## D-537 — Criaturas comunes que pelean distinto (P-150, P-151, P-152)

`[compat] criaturas_astutas`. Reglas en `ao-game/src/astutas.rs`; claves en `NPCs.dat`, escritas por `tools/criaturas_astutas.py`:

- `GuardaDistancia` (17): las que tiran hechizos o flechas retroceden si se les acercan.
- `Manada` (10: lobos, bandidos y demás): al recibir un golpe avisan a dos de su especie, y entre varias rodean. Las avisadas no avisan a otras.
- `Huye` (4): con poca vida escapan dos segundos y medio, una sola vez.
- `SeSuelta` (16, todas de nivel 30 o más): aguantan paralizadas entre 15 y 30 segundos y se sueltan con las palabras de Remover parálisis. La
  cuenta que se ve sobre la criatura ya muestra ese tiempo.
- `CuraAliados` (4): cada 8 segundos curan a la más herida.
- 21 criaturas ganan hechizos, según su nivel.
- Horas de caza del 1 al 50: 247 (eran 244); por clase, de 235 a 268. Grupos de 2 a 5: 305, 276, 326 y 292 (eran 315, 298, 357 y 386):
  la manada viene sola y se camina menos. Siguen sin ser más rápidos que solo.

Pruebas: cinco en `tests/jefes.rs`.

## C-242 — Cliente: la marca en el piso (P-153)

`peligro.rs`: las baldosas se tiñen del color del ataque y se van llenando; llenas del todo es que cae. Después queda el charco o las
llamas. La ficha de cada criatura en el mapa del mundo cuenta cómo pelea. Sonidos 516 a 519 (ElevenLabs).

## D-538 — El fondo del Dungeon Cristal (P-154)

Del segundo piso (231, nivel 39) se pasaba a yetis de 60 y golems de 66. El tercero (232) tiene ahora dos criaturas propias, Yeti Joven (656,
nivel 47) y Golem de Escarcha (657, nivel 50), 15 en total. Usan los cuerpos del Yeti y del Golem de hielo, que quedan un piso más abajo, en
la Caverna del Dragón. Las arma `tools/cristal_fondo.py`; la experiencia y el oro, `tools/nivelar_criaturas.py`.

## C-243 — Cliente: los nombres no se amontonan (P-160, P-154)

Pedido del dueño ("se superponen en algunas cosas que deberían ocultarse"). En el cliente viejo el nombre se dibujaba junto con cada
personaje y el de la fila de abajo lo tapaba; acá iban todos encima del mundo. Reglas en `nombres.rs`:

- Se apaga el nombre tapado por el cuerpo de un personaje parado más abajo, el que cae sobre un diálogo o un tiempo de parálisis, y el que se
  pisa con otro más importante: propio, bajo el mouse, jugadores, criaturas; entre iguales, el que ya se veía y después el más cercano.
- El propio y el que está bajo el mouse se ven siempre.
- Un vendedor o un jugador quieto baja hasta dos renglones antes de apagarse, así dos comerciantes juntos muestran los dos nombres.
- Aparecen y se apagan en 160 ms. Los tiempos de parálisis y los precios del battle no se apagan.
- Opción nueva "Nombres de criaturas siempre" (marcada): sin marcar, sólo se ven con el mouse encima.

En el mapa de dungeons la salida es blanca (era verde, como los compañeros de grupo) y cada dungeon reserva el ancho del nombre de su jefe.

## D-539 — Las ciudades ordenadas (P-162 a P-166)

Pedido del dueño: nombres cortos para los comerciantes, ciudades más prácticas, locales con decoración de su oficio, los vendedores de magia
vestidos con lo mejor de su clase y un establo por ciudad. Todo lo arma `tools/ciudades_orden.py` (`--aplicar`, `--revisar`), en 19 mapas.

- **Locales**: cada oficio tiene mostrador, muebles propios contra la pared y su cartel. Los clientes compran del otro lado del mostrador (el
  servidor pide hasta 3 pasos). Las casas que quedaron libres se amueblaron como viviendas.
- **Magia por clase** (Orac, Suramei, Banderbill, Rinkel): los siete puestos en una sola casa grande, cada uno con algo suyo detrás (cristal,
  altar, escudos, laúd, plantas, blanco de tiro).
- **Nombres** (71 NPC): "Magia Paladín", "Armas", "Sastre", "Pociones", "Clanes"... Se repiten entre ciudades: el código los busca por número o
  tipo, no por nombre. El que vende manuales de caza se llama "Manuales".
- **Ropa** (7 NPC): el Sacro IV de cada clase, con `Casco`, `Escudo` y `Arma` en `NPCs.dat`.
- **Establos**: uno por ciudad (11), con caballeriza, corral, caballos, heno y bebedero. El de Lindos estaba suelto en la playa de la abadía (63) y
  pasó a la ciudad (62). Las avanzadas 770 y 815 no venden caballos, como antes.
- **Error viejo**: varios comerciantes estaban detrás de una puerta con llave y no se llegaba a pie: la magia de Orac, la magia de soporte de
  Arghâl y el banco y los clanes de Lindos. La herramienta abre las puertas que separan a un comerciante de la calle; las casas particulares
  ("Casa Nº") siguen cerradas. La puerta 856 apunta a dos objetos que ya no son puertas: se usa otra con el mismo dibujo.
- **Repetidos que se sacaron**: banqueros de los mapas 60, 64, 770 y 815, y subastadores de 59 y 60, donde había dos.
- **Lindos** son dos mapas: el carpintero, el minero, el banco y los clanes están del lado del puerto (64).
- **Objetos nuevos**: carteles 2030 a 2036 y fragua 2037 (se funde en ella, como en la 385). Las escaleras 663 y 664 se veían como el cartel de un
  mesón: ahora tienen dibujo de escalera.
- **Mapas al cliente** (`ao-publicar/src/mapas_cliente.rs`): un mapa editado se le mandaba al jugador sólo si el original era idéntico en cliente y servidor
  o si conservaba todos los gráficos del cliente. Rinkel no cumplía ninguna. Ahora también va si se parece más a la versión del cliente que a la
  del servidor, o sea, si se editó encima de ella. Siguen sin ir 41, 457, 785, 794 y 802, hechos con los gráficos del servidor.
- La herramienta arma los mapas desde los del commit `022f649`: **si después se edita una de estas ciudades con el editor de mapas, volver a
  correr `--aplicar` pisa esa edición**. `--revisar` no escribe nada.

Pruebas: `se_llega_a_todos_los_comerciantes` en `tests/tiendas_por_ciudad.rs` (camina cada ciudad con las reglas del servidor; también fragua,
yunque y largo de los nombres).

## C-244 — Cliente: los muebles bajos no tapan los nombres (P-162)

Los nombres detrás de una construcción o un árbol se ocultan (C-206). El mostrador contaba como construcción y apagaba el nombre del vendedor:
ahora sólo tapan los gráficos de 60 píxeles de alto o más (`ALTO_TAPA_NOMBRES` en `mundo.rs`). Los textos que nombraban al "Maestre de Clanes"
dicen "puesto de Clanes".

## D-540 — Trabajo continuo: energía, descanso, un personaje por jugador y aviso de cargas (P-167 a P-170)

`[compat] trabajo_continuo` (encendida; apagada queda como el VB6), `crates/ao-game/src/trabajo_continuo.rs`, números en `Dat/Trabajo.dat`
(`ao-data/src/trabajo.rs`, también en el editor de datos). Reglas completas en `docs-migracion/PROFESIONES.md`.

- **Energía.** El VB6 cobra de 1 a 5 por intento (`Esfuerzo*`) y `RecStamina` devuelve hasta un 5% de la barra cada 11 pasos del timer, también
  trabajando: no se acaba nunca. Ahora `RecStamina` no corre si el último intento fue hace menos de 10 s y no hay combate, y cada intento cuesta la
  parte de la barra que corresponde (20 minutos en el oficio propio, 8 en otro). En cero, el personaje descansa 5 minutos sin sacar nada y
  sigue; el macro del cliente no se corta. La lluvia sigue sacando energía a la intemperie, pero el descanso no se frena por ella.
- **Hambre y sed**: usa la primera comida o bebida que pueda usar del inventario. Se guarda el mineral elegido para fundir, que
  `UseInvItem` pisaba.
- **Uno por jugador**: se mira la cuenta y la IP de los que intentaron trabajar en el último minuto (extraer y fundir; fabricar no). El VB6 tiene
  `AllowMultiLogins`, que no deja ni entrar con dos: no se tocó, porque dos personas de una casa pueden jugar juntas.
- **Aviso**: consola global cada 15 minutos si hay alguna carga de 5.000; `/TRABAJADORES` por `PaqueteExtraCliente::Comando`.
- **Consola**: al minar, `LookatTile` escribía el nombre de la veta a cada golpe; ahora sólo al elegirla. Con la barra en cero por el descanso, usar la
  herramienta no corta con "Estas muy cansado".
- **Zonas seguras**: `DoPescar` y `DoTalar` miraban sólo `MapInfo.Pk` (en CoverAO todas las ciudades son `Pk`) y `DoPescarRed` nada. Ahora también cuentan
  las ciudades de `CiudadesFaccion.dat` y las baldosas de zona segura, para la pesca, la tala y las raíces.

Pruebas: `ao-server/tests/trabajo_continuo.rs`.

## D-541 — Las pieles se cazan y las armas contra jefes cuestan más (P-171, P-172)

`server-rs/tools/pieles.py --aplicar` (parte de los archivos del commit `4391e41`). El General (NPC 80) deja de vender las pieles 414, 415 y 1145; las
prendas piden la doceava parte; sube la probabilidad de que las suelten Lobo, Oso Pardo, Lobo Invernal y Huargo, y baja su `Valor` en la misma
proporción. 36 osos pardos más en los mapas 71, 72, 75, 268 y 278 a 281. Espada Matadragones (402) 525 / 375 / 120 lingotes y Arco Cazademonios (666)
7.500 de leña. La misión "Leña para el invierno" dice que el árbol tiene que ser de afuera de la ciudad.

## C-245 — Cliente: el macro de trabajo (F8) usa la herramienta equipada (P-167)

`macrotrabajo_Timer` usa la casilla elegida del inventario. Desde D-439 la herramienta equipada está en la ranura del arma, así que F8 se apagaba solo (nada
elegido) o usaba lo que hubiera quedado en la casilla. `equipo::casilla_de_trabajo`: lo elegido si se puede usar (un mineral, por ejemplo); si no, la
ranura del arma. Dos consejos nuevos sobre el trabajo.

## D-542 — Fabricar en la ciudad usa también los materiales de la bóveda (P-174)

`[compat] fabricar_con_boveda` (encendida; apagada, `TieneObjetos`/`QuitarObjetos` como el VB6), `crates/ao-game/src/materiales.rs`. Herrería, carpintería,
alquimia y sastrería cuentan el inventario más la bóveda y gastan primero lo de encima.

- **Dónde**: en una ciudad con zona segura (`CiudadesFaccion.dat`) que no sea enemiga del personaje. Afuera no cuenta: un druida haría pociones con lo de la bóveda en
  medio de un dungeon, y se perdería el riesgo de llevar los materiales encima.
- **Paquete** `MaterialesBoveda` (208, versión 27 del saludo): lo que suma la bóveda, al abrir la ventana y cada vez que se gasta de ahí; vacío si no cuenta. A
  un cliente que no lo entiende no se le toca la bóveda.
- **Cliente** (`taller.rs`): la cantidad va en blanco si alcanza con lo de encima, en amarillo si se completa con la bóveda y en rojo si falta.

Pruebas: `ao-server/tests/trabajo_continuo.rs` (las tres últimas).

## D-543 — Más para cazar de nivel 17 a 22 cerca de Ullathorpe y Nix (P-177)

`server-rs/tools/mas_caza.py --aplicar` (parte de los mapas del commit `405dd61`): 5 Lord Zombie más en cada piso del medio de las Catacumbas (41 y 44), que unen
Ullathorpe con Nix; 5 Bandidos y 3 Asesinos más en la Cueva de ladrones (257); 6 Jabalíes Salvajes más en los Bosques de Nix (46). Todas a más de 12 pasos
de las salidas.

## C-246 — Cliente: los botones del inventario de la interfaz nueva tapaban el equipo

En la interfaz nueva (`hud.rs`), *Usar*, *Equipar* y *Tirar* se dibujaban encima de la fila de ranuras de equipo (D-439). Ahora van debajo. La clásica estaba bien.

## D-544 — Cuentas: se cerraron cuatro formas de entrar con el personaje de otro

Parte de la fase 0 de `docs-migracion/PLAN-PREMIUM.md` (P-181).

- **Sin contraseña (R-024, D-020).** El VB6 no comprueba nada en `LoginExistingChar`/`LoginNewChar`:
  alcanza con mandar el nombre de la cuenta. La opción que lo exige (`[compat] login_estricto`) existía
  pero estaba apagada por defecto y no figuraba en `deploy/server.toml`. Ahora, sin la clave, está
  **prendida**. El `Hunter AO.exe` y el cliente nuevo abren la cuenta y entran por la misma conexión
  (`frmPanelAccount.frm`, `frmCrearPersonaje.frm`), así que no les cambia nada. `false` = VB6.
- **Contraseña maestra (D-007, D-022).** `ISNOTHING123456789` se sacó del código. El panel de cuenta
  después de `/SALIR` (General.bas:1215), que la usaba por dentro, ahora se muestra directamente
  (`mostrar_cuenta`). `master_password_enabled` se sigue leyendo para que arranquen los `server.toml`
  que la tienen, pero no hace nada.
- **Contraseña vacía.** Una cuenta cuyo `Password` se lee vacío (archivo roto) se abría mandando la
  contraseña vacía. Ya no se abre. Los nombres con carpetas o caracteres de control se rechazan
  (`ao_data::accounts::valid_name`).
- **Saltos de línea.** El mail, la respuesta o la contraseña con saltos de línea agregaban líneas al
  `.cnt`: con `[PJS] PJ1=<personaje de otro>` la cuenta propia quedaba dueña de ese personaje. Cada
  dato entra en una línea. La misma defensa está en `vb6compat::ini::ProfileFile::set`, o sea en todo
  lo que el servidor guarda como `.ini` (personajes, clanes, cuentas): corta en el primer salto de
  línea, que es hasta donde lo lee `GetVar`.

El paquete `Beta` (nivel 50 al instante, D-007) también pasa a estar apagado si falta la clave.

Pruebas: `ao-server/tests/cuentas_seguras.rs`.

## D-545 — Tope de personajes por cuenta en el servidor

El tope de 10 personajes sólo lo miraba el cliente (y el `.cnt` nace con `PJ1..PJ10`). Ahora
`ConnectNewUser` lo rechaza también en el servidor. `[compat] max_personajes_cuenta` (10 sin la clave;
0 = VB6). Las cuentas que ya tengan más los conservan. El battle sigue con su propio tope.

## D-546 — Las cuentas de ejemplo del repositorio no entran con su contraseña pública

`Servidor/Cuentas/` y `Servidor/Charfile/` son datos originales, van en el paquete del despliegue y
`seed_save_dir` los copia a `save_dir` la primera vez. Sus contraseñas y respuestas secretas están en
el repositorio público, y `Eter` (cuenta `ETER`) es Dios en `Server.ini`: cualquiera podía entrar al
servidor como staff. Con `[compat] cuentas_de_ejemplo = false` (lo que vale sin la clave) una cuenta
que viene en los datos no entra con la contraseña de los datos, ni en el mundo ni en el battle, y no se
puede recuperar con la respuesta secreta. Con otra contraseña es una cuenta como cualquiera. `true` =
VB6. Los archivos de `Servidor/` no se tocan.

## D-547 — Las contraseñas y las respuestas secretas se guardan con hash

El VB6 las guarda como texto en el `.cnt`: el que consigue una copia de `Cuentas/` (un backup, por
ejemplo) entra con cualquiera. Con `[compat] claves_con_hash = true` (lo que vale sin la clave):

- Se guardan con Argon2id (19 MiB, 2 pasadas; `ao_data::claves`), al crear la cuenta, cambiar la
  contraseña y recuperarla. La respuesta secreta sigue sin distinguir mayúsculas.
- Las cuentas viejas se convierten cuando el dueño entra. Las demás, de a una por segundo desde los 10
  minutos de arrancar: si una versión nueva sale mal y el despliegue vuelve a la anterior, que no
  entiende el hash, todavía están como texto. El jugador no nota nada.
- Comprobar un hash tarda unos 16 ms, así que lo hace un hilo aparte (`ao-game/src/claves.rs`). La
  conexión espera el resultado y lo que haya mandado mientras tanto se atiende después. El cambio de
  contraseña, borrar un personaje y recuperar la cuenta, que son raros, se comprueban en el lugar.
- El battle lee la cuenta del mundo y no la escribe.

Diferencias con el VB6: el servidor VB6 no puede leer una cuenta con hash, y al cambiar la contraseña
la actual se compara tal cual (el VB6 no distinguía mayúsculas). `false` deja todo como el VB6; las
que ya tengan hash se siguen reconociendo. Crear una cuenta sin contraseña ya no se puede.

## D-548 — Límite de intentos al entrar y aviso al dueño

En el VB6 se podían probar contraseñas sin parar. Con `[compat] limite_intentos_entrada = true` (lo que
vale sin la clave), después de 5 fallos en una cuenta desde una IP, 10 fallos de una IP con cualquier
cuenta o 30 de una cuenta desde cualquier IP hay que esperar 15 segundos; cada fallo más duplica la
espera, hasta 15 minutos. Se olvida a la hora sin fallos. El límite por cuenta no alcanza a la IP desde
la que el dueño entró la última vez: si no, cualquiera podría dejarlo afuera equivocándose a propósito.
Cambiar la contraseña cuenta igual.

Al dueño, cuando entra con el cliente nuevo, se le avisa si hubo 3 o más fallos desde otra IP. El
contador y la última IP van en la sección `[SEGURIDAD]` del `.cnt`, que el VB6 ignora. Los fallos quedan
en `logs/EntradasFallidas.log`.

## D-549 / C-247 — El cliente nuevo manda las contraseñas cifradas

El VB6 manda la contraseña tal cual por la red. Desde la versión 28 del saludo, el servidor le manda al
cliente nuevo su clave pública y un reto (`PaqueteExtra::ClaveServidor`, 207), y el cliente pone lo que
lleva una contraseña (entrar, crear la cuenta, recuperarla, cambiarla, borrar un personaje) en un sobre
(`PaqueteExtraCliente::Sellado`, 251): X25519, HKDF-SHA256 y ChaCha20-Poly1305 (`ao_protocol::sellado`).
Un sobre copiado no sirve en otra conexión. Adentro del sobre sólo se aceptan esos pedidos.

- La clave del servidor se crea la primera vez en `save_dir/clave-servidor.key`. El battle tiene la suya.
  Si se pierde, los jugadores ven un aviso al entrar: conviene que esté en el backup.
- El cliente recuerda la clave de cada servidor en `servidores-conocidos.txt`. Si cambia pregunta antes
  de mandar nada, y si un servidor que cifraba deja de hacerlo no manda la contraseña.
- El `.exe` viejo sigue entrando como siempre, sin cifrar. El resto del juego no se cifra.
- `[compat] entrada_cifrada = false` la apaga; los clientes que ya conocían la clave no entran.

## D-550 / C-248 — Tienda Legión: créditos, aspectos y comodidades

Fase 1 de `docs-migracion/PLAN-PREMIUM.md`. No existe en el VB6. No se vende nada que pegue, defienda o suba
más rápido. Todavía no hay plata: los créditos los regala el staff.

- **Libro de créditos** (`crates/ao-creditos`, SQLite en `save_dir/creditos.db`): cada movimiento queda
  anotado con quién, cuándo y por qué, y el saldo es la suma. Hay dos bolsillos, comprados y de regalo;
  se gastan primero los de regalo. Cada 6 horas se copia a `Dat/creditos-copia.db`, que ya entra en el backup.
- **Compra segura**: el cliente manda el número de pedido y el precio que vio. El mismo pedido dos veces
  no cobra dos veces, y si el precio cambió no se cobra. Lo que se cobró y no se llegó a entregar (un corte)
  se termina al volver a entrar.
- **Catálogo** en `datos-editados/Dat/Tienda.dat` (`ao-data/src/tienda.rs`); ver `deploy/CREAR-ITEMS.md`, sección 7.
- **Aspectos** (armadura, arma, escudo, casco): son de la cuenta y cada personaje elige cuáles usa. Sólo
  cambian el dibujo que ven los demás; el servidor calcula todo con el objeto equipado. El de arma se ve
  sólo con un arma del mismo tipo, y ninguno se ve muerto, en barca, montado, transformado o con esa ranura
  vacía. El color del nombre sigue diciendo la facción, así que no engañan.
  El `.exe` viejo ve el equipo real. Se puede devolver dentro de las 24 horas si no se usó.
- **Comodidades**: cambio de cabeza, de género y de nombre (uno cada 30 días, el viejo queda reservado 90),
  hasta 5 lugares de personaje, hasta 2 pestañas de bóveda de 40 y conjuntos de atajos.
- **Staff**: `/CREDITOS nombre`, `/DARCREDITOS nombre cantidad motivo` (negativo saca de los de regalo) y
  `/DEVOLVER compra`; también en el panel de `/MOD`. Queda en `logs/` y se avisa al resto del staff al
  pasar `tope_diario_staff` (5000).
- **Vendedor** "Tienda Legión" (NPC 658, `NpcType` 19) al aire libre en las nueve ciudades principales
  (`tools/ciudades_orden.py`, `PUESTO_TIENDA`). Atiende a todas las facciones: no vende nada del juego.
- **Primer conjunto**, el del Cuervo: dibujado desde cero (`tools/graficos_nuevos/cuervo.py`). Costó 77
  generaciones de PixelLab. Ver `docs-migracion/GRAFICOS-NUEVOS.md`.
- Cliente (C-248): ventana de la tienda con probador, "Mis cosas", botón Tienda en el menú de las dos
  interfaces, pestañas en la bóveda, páginas de personajes en la cuenta, y la opción "Aspectos de los
  demás" para no verlos. El saludo pasa a la versión 29.
- `[premium] activo = false` apaga todo sin borrar lo comprado.

## D-551 / C-249 — Colgantes de la Tienda Legión

Pedido del dueño (P-185). No existe en el VB6. Cambia lo dicho en D-550: la tienda vende además cuatro colgantes con una mejora chica.

- Vida 3 % y maná 5 % del daño hecho, 5 % más de oro y 5 % más seguido los objetos. `Efecto` y `Cuanto` en `Dat/Tienda.dat`.
- Uno por vez, de la cuenta, sin ocupar casilla ni caerse. Se pone y se saca en "Mis cosas"; va aparte del anillo.
- Sólo contra criaturas. Vida y maná no cuentan contra jefes ni contra mascotas ajenas, y ninguno en el Battlemap. En un jefe el
  oro extra es sobre la parte de cada uno.
- Lo que no llega a un punto se guarda para el golpe siguiente (`EstadoPremium::resto`): si no, con golpes de menos de 34 el de vida
  no haría nada.
- "5 % más seguido" es sobre la probabilidad de cada objeto (uno de 1 en 100 pasa a 1,05 en 100), no 5 puntos más.
- Íconos propios, GrhIndex 15558 a 15561 (`tools/graficos_nuevos/colgantes.py`, 10 generaciones de PixelLab).

## D-552 / C-250 — Los skills acompañan al nivel

Pedidos P-186 y P-187. Lo que se encontró:

- El tope por nivel (`LevelSkill`, General.bas:221) sólo se respetaba al subir por uso. Repartiendo puntos libres se llegaba a 100 en
  cualquier nivel (`HandleModifySkills`, Protocol.bas:2977, también en el VB6).
- Por uso, los 2 o 3 puntos que agrega cada nivel salían en dos o tres minutos de pelea: 1 en 25 a 1 en 50 por golpe.
- `ModNavegacion` del VB6 pide el doble del `MinSkill` a casi todas las clases: 80 para la Barca (nivel 32) y 110 y 130 para la
  Galera y el Galeón, que no existen porque el máximo es 100.
- Ninguna montura decía desde qué nivel sirve.

Lo que cambia (`ao-game/src/skills_nivel.rs`; cada opción apagada deja lo del VB6):

- `[compat] skills_tope_nivel`: los puntos libres llegan hasta el tope del nivel. Lo que sobra vuelve y el que ya lo pasaba no pierde
  nada. Los oficios (Pesca a Sastrería) quedan sin tope al repartir, para que un trabajador no tenga que cazar hasta el 40. Los 10
  puntos de la creación se siguen repartiendo como en el VB6.
- `[compat] skills_al_ritmo_del_nivel`: armas, artes marciales, proyectiles, arrojadizas, apuñalar, tácticas, magia y meditar consiguen
  los puntos del nivel actual en el primer tercio de lo que dura. Los atrasados suben tan rápido como antes.
- `[compat] navegacion_alcanzable`: los barcos piden 40, 55 y 65 (niveles 16, 22 y 26). Pescadores y mercenarios, un cuarto menos.
- Monturas con `MinELV`: 10 las comunes, 20 las reforzadas y el Unicornio, 28 la de Nigromante. El Huargo Reforzado pasa de 60 a 50 de
  Equitación, como las otras reforzadas: los orcos la conseguían cuatro niveles más tarde.
- La ayuda de barcos, monturas, minerales y pergaminos dice qué skill piden y desde qué nivel se alcanza. Las dos ventanas de
  estadísticas muestran el tope.
- `tools/revisar_datos.py` da error si algo pide una skill que no se puede tener en su nivel.

## D-553 / C-251 — La cara propia

Pedido P-184, fase 2 de `PLAN-PREMIUM.md`. No existe en el VB6.

- Se compra en la Tienda Legión (`Tipo=Foto`) y queda esperando al staff. `tools/foto_personaje.py` hace con la foto las cuatro cabezas
  de 16×16 y un retrato de 96×96, y los guarda en un `.cara` (`ao-protocol/src/cara.rs`: hasta 255 colores por dibujo).
- `/CARA nombre` abre una ventana que muestra el archivo y lo sube en pedazos de 1000 bytes (2000 en hexadecimal). El servidor lee de a
  8192 y su cola es de 10240: con paquetes de más de 2048 la lectura siguiente podía no entrar y se perdía entera. El servidor lo vuelve a leer entero antes de guardarlo: lo que no es una cara no entra.
- El servidor nunca ve la foto. Guarda `Caras/<número>.cara` y, en el charfile, `[CARA] Id` y `Puesta`. El VB6 ignora esa sección.
- `Char` no cambia: al cliente nuevo (versión 30) se le avisa con `CaraDe` y pide cada dibujo una sola vez, hasta 10 por segundo. El
  `.exe` viejo ve la cabeza de siempre. Cada cara nueva lleva un número nuevo, así nadie se queda viendo la anterior.
- No se muestra muerto ni navegando. Con "Aspectos de los demás" apagado se ve la cabeza del juego.
- El casco la taparía: al recibirla queda sin dibujar (`[CARA] SinCasco`, viaja como aspecto de casco) y en la tienda se vuelve a mostrar.
  Sigue equipado y defiende igual.
- El retrato se ve en Estadísticas y seis segundos al hacer clic en alguien.
- Comprar un cambio de cabeza o de género muestra la elegida y guarda la propia: se vuelve a poner desde la tienda.
- `/SACARCARA nombre motivo` borra el dibujo y le avisa el motivo. Borrar el personaje también lo borra.

## D-554 / C-252 — Mandar la foto desde el juego

Pedido P-189, sigue a D-553. No existe en el VB6.

- La ventana "Tu cara con tu foto" (tienda, "Tu cara", o `/FOTO`) abre un JPG, PNG o WebP con el diálogo del sistema o arrastrándolo.
  Corrige el giro del teléfono, deja encuadrar la cara en el óvalo y pide aceptar que es propia y que es mayor de 18.
- Viaja sólo el recorte de 256×256, sin los datos del archivo, en 99 pedazos de hasta 1000 bytes. Cada uno va en un sobre cifrado
  (D-549) con el comando `FOTO SUBIR`. Los clientes de antes de la versión 31 no la ven.
- El servidor no sabe de PixelLab: deja la foto en `save_dir/Fotos/` y otro programa (`server-rs/fotos/servicio.py`) la dibuja, escribe
  el `.cara` o el motivo y borra la foto. Mientras ese programa no da señales (90 segundos), se puede comprar y la cara la hace el staff.
- Una compra trae dos dibujos. Una foto rechazada (sin cara, con más de una, de un chico) o un corte no gastan intento. Hasta 8 fotos por
  día y 15 minutos de espera. Lo que quedó sin dibujar se borra a la hora.
- Se devuelve dentro de las 24 horas sólo si todavía no se mandó ninguna foto.

## D-555 / C-253 — Crear una cuenta con el nombre de otra

Pedido P-190: un jugador creó una cuenta nueva y adentro ya había un personaje.

- Una cuenta nueva siempre nace con `NumPjs=0`: había entrado a una que ya existía. `CrearCuenta` (Cuentas.bas:39) corta la conexión
  sin decir nada si el nombre está ocupado, y el cliente nuevo dejaba ese nombre y esa contraseña escritos en la pantalla de entrada.
  Si la contraseña coincidía, "Conectar" abría la cuenta de otro. Con las de ejemplo de `Servidor/Cuentas/` pasaba seguido (dos usan el
  nombre como contraseña) hasta D-546.
- El servidor contesta "Ya existe una cuenta con ese nombre. Elegí otro." antes de cortar. También avisa si el nombre no sirve o si no
  se pudo guardar.
- Una contraseña nueva lleva 5 caracteres o más y no puede ser igual al nombre de la cuenta. Las cuentas que ya existen no cambian.
- `logs/Cuentas.log` anota quién creó cada cuenta, cuándo y desde qué IP, y quién quiso crear una que ya estaba. Nunca la contraseña.
- En el cliente, el nombre y la contraseña pasan a la pantalla de entrada recién cuando el servidor dice que la creó. Si no, el jugador
  sigue en el formulario con el motivo.
- La respuesta del servidor se atiende al cerrarse la conexión. Antes, si llegaba un cuadro antes que el cierre, una cuenta bien creada
  mostraba "No se pudo crear la cuenta", y recuperar la contraseña, "El servidor no contestó".

## D-556 — Vestido según lo que muestran las ranuras

Pedido P-194: un personaje entraba desnudo con la ropa en las ranuras especiales. Dos causas:

- `ConnectNewUser` (TCP.bas) da el cuerpo por raza y al orco hombre le toca el 248, que es el desnudo. A todos los deja sin el arma en la
  mano, aunque la tengan equipada.
- Al morir se desequipa todo. Lo que no se cae (newbie, facción, arenas) quedaba en su ranura sin equipar: al revivir se veía puesto
  y el personaje estaba desnudo y sin defensa, también después de volver a entrar.

`[compat] vestir_con_equipo` (prendida; sólo con `ranuras_equipo`):

- Al entrar y al revivir, lo que está en las ranuras de arma, armadura, casco y escudo se equipa. Lo que ya no se puede usar pasa al
  inventario.
- El dibujo sale de lo equipado, no del charfile. En barca o montado queda como estaba.
- Los nudillos se ven también al bajar de la barca o de la montura.
- El cuerpo desnudo de la elfa era el 259, que en este cliente es una armadura: pasa a 39, el de CoverAO V0.9.

## C-254 — Botones del mouse

Pedido P-195. En el cliente del repositorio lo que hace cada botón está fijo (`MainViewPic_Click`). CoverAO V0.9 lo dejaba elegir para el
izquierdo y el derecho (`frmCustumKeys`, `AccionMouseUno` y `AccionMouseDos`).

- Opciones, solapa Mouse: botón izquierdo, derecho, clic de la ruedita y ruedita para arriba y para abajo. Cada uno hace una de las
  acciones de la V0.9 (mirar y lanzar, accionar, atacar, usar el objeto elegido) o preparar el hechizo elegido, equipar, agarrar,
  ocultarse, meditar, pasar al hechizo de arriba o de abajo, cualquiera de los 11 macros o de los 10 atajos.
- De fábrica queda como siempre. "Pegar con el derecho" lo cambia de una.
- Un macro con auto-usar se repite mientras se mantiene el botón, si se apretó sobre el mapa.
- Siempre queda un botón que mira y lanza: si se le saca al único que lo hacía, pasa al otro. En la V0.9 también se turnaban.
- La ruedita deja 0,2 segundos entre dos acciones y un segundo entre dos comandos. Cambiar de hechizo no espera.
- Los botones laterales no llegan: miniquad 0.4 no los informa en Windows.
- El aviso de que falta el modo combate salía dos veces en la pestaña Todo: ahora va sólo a Combate, que Todo también muestra.

## D-557 — Un personaje nuevo no hereda nada del que estuvo antes

`ResetUserSlot` limpia lo del VB6. Lo agregado (misiones, mascota, aspectos y cara) se lee del charfile al entrar, pero un personaje nuevo
se guarda antes de eso: quedaba escrito con lo del último que usó ese lugar en el servidor. Nacía con misiones ya cobradas, que no podía
volver a hacer, y con la mascota, los aspectos o la cara de otro. Se limpian al empezar a crearlo. La prueba compara el charfile entero
con el de un servidor recién arrancado.

Los personajes creados antes pueden tener misiones de más en `[QUESTS] Hechas`: no hay forma de distinguirlas de las propias.

## C-255 — Controles del mouse como el cliente abierto de Argentum

Pedido P-200: *"El tema de controles del mouse quedó raro"*. C-254 ponía cinco listas de más de 30 opciones en una solapa aparte. Se
rehace mirando el cliente abierto de Argentum Online (`frmCustomKeys.frm`, "Acción Click 1/2/3", y `ModGameplayUI.bas`, `OnClick`):

- Una sola solapa, "Controles": arriba los tres botones del mouse, abajo las teclas. "Controles por defecto" vuelve los dos.
- Cada botón elige entre pocas acciones: lanzar o inspeccionar, interactuar, atacar, mensaje directo, usar el objeto elegido, nada, o
  uno de tus macros. Sólo se listan los macros que ya están armados, con lo que hacen.
- "Mensaje directo" es la acción `eWhisper` del cliente abierto: abre el chat con el nombre del jugador que clickeaste.
- Girar la ruedita no se configura: sigue siendo para los atajos y las listas.
- Lo que ya estaba guardado se respeta ("mirar" y "accionar" son los nombres viejos de lanzar e interactuar).

## C-256 — "Primeros pasos": la guía de nivel 1 adentro del juego

Pedido P-199. El texto es un solo archivo, `ao-client/assets/guia/primeros-pasos.md`: el cliente lo lleva adentro y la wiki lo
muestra en `wiki/guias/primeros-pasos.html`. Se corrige una vez y cambia en los dos lados.

- Es una solapa de la Guía (menú, "Guía de clase", o `/GUIA`): "Mi clase" y "Primeros pasos". Hasta el nivel 4 se abre en la segunda.
- Un personaje recién creado la ve sola al entrar. Reemplaza al consejo de cómo atacar (C-071), que ahora es el primer tema. El que
  apagó los consejos no la ve abrirse.
- Dice lo de los datos de hoy: con qué se nace, qué comprar y a quién, dónde está cada portal al Newbie Dungeon, qué cazar por nivel,
  las misiones de Aleroy y Markman, y qué pasa al morir. Si eso cambia en los datos, hay que tocar el texto.

## D-558 — Web y wiki generadas con los datos del juego

Pedidos P-191 y P-192. `server-rs/web/` arma todo con Python a partir del cliente ya armado y de los datos: ver `LEEME.md` ahí.

- 1.518 páginas: 868 objetos, 120 criaturas, 137 hechizos, 18 clases, razas, 357 mapas dibujados como en el juego, oficios, siete guías,
  novedades y reglas, con buscador. Un enlace roto hace fallar la corrida.
- El dibujo de cada mapa y personaje sale de los `Grh` del cliente (`graficos.py`), con el mismo orden de capas que el juego.
- La chance de soltar algo sólo se muestra en criaturas comunes (W3 de `PLAN-COMUNIDAD.md`).
- `.github/workflows/web.yml` la publica en GitHub Pages después de cada despliegue y deja el cliente en una dirección fija (Release
  `cliente`). Cambiar sólo la web no reinicia el servidor. Falta que el dueño active Pages una vez;
  hasta entonces sólo se arma y no se publica nada, tampoco la descarga.

## D-559 — La web es un recorrido y la wiki se filtra

Pedidos P-201, P-202 y P-205.

- La portada mueve un personaje por cinco mapas reales del juego a medida que se baja por la página (`web/mundo.py` arma los mapas,
  `web/estatico/mundo.js` los dibuja). Se elige clase, nombre y bando, y se le puede pegar a las criaturas. El camino se calcula
  esquivando los tiles bloqueados: si un mapa cambia y lo corta, la web no se arma.
- Todo el sitio usa la madera, los marcos y los botones de la interfaz clásica.
- Las tablas de objetos, criaturas, hechizos y mapas se filtran por clase, raza, nivel, tipo, lugar, botín y efecto.
- En los hechizos la wiki completa el efecto cuando `efecto_hechizo` dice "utilidad" (suma o resta de atributos, defensa, portales).

## D-560 — Cláusula obligatoria: todo al día

Pedido P-206: cada cambio del juego se hace también en la wiki y en todos los lugares donde se cuenta.

- La regla está en `CLAUDE.md`, en la raíz del repositorio.
- `tools/revisar_al_dia.py` compara lo escrito a mano con el juego: precios, portales al Newbie Dungeon, quién da las primeras misiones,
  oro inicial, comandos y teclas. Con `--rango` exige que un cambio del juego traiga su línea en `web/novedades.md`, salvo que el commit
  diga `[sin novedades]`.
- Corre antes de cada despliegue, contando desde el último que salió bien, y al armar la web. Si algo quedó viejo, no se publica.
- No entiende todo lo que dice una guía: los párrafos sin números, comandos ni nombres enlazados se revisan a mano.

## D-561 — Código por mail al entrar a la cuenta

Pedido P-204: "que sea obligatorio, pero tiene la opción de desactivarse". Ni el VB6 ni V0.9 lo tienen.

- Con la contraseña bien, desde una computadora que la cuenta no conoce hay que escribir un código de seis números que llega por mail
  (`codigos.rs`). Viene prendido para todas las cuentas; cada una lo apaga en Opciones, Cuenta (C-257).
- Sólo se pide si el jugador **confirmó** su mail. Los de las cuentas viejas nunca se comprobaron: uno mal escrito dejaría la cuenta
  cerrada. Hasta que lo confirme, el cliente se lo ofrece en cada entrada, salvo que diga que no lo quiere.
- Los mails los manda un servicio aparte (`server-rs/correo/`, `deploy/instalar-correo.sh`, `deploy/CORREO.md`): el servidor deja un
  archivo en `Correos/` y sigue. Si el servicio no está o la casilla falla, no se le pide el código a nadie.
- La computadora se reconoce por un número al azar que guarda el cliente; en el `.cnt` queda su huella (`[SEGURIDAD] Equipos`), hasta 8,
  por 60 días. Cambiar la contraseña las borra.
- Apagarlo o cambiar el mail pide un código al mail de siempre. Quien tiene la cuenta prestada no puede quedársela.
- Límites: 10 minutos y 5 intentos por código, que no se renuevan al reconectar; 6 mails por hora por cuenta y por dirección, 12 por IP
  y 200 en total. En los registros no van ni el código ni el mail.
- `.exe` viejo: se entra con la contraseña, un espacio y el código, y se lo recuerda por su IP.
- `/SINCODIGO cuenta` (staff) lo saca a quien perdió el mail. `[compat] codigo_por_mail = false` lo apaga para todos.
- Protocolo: `PaqueteExtra::CodigoCuenta` (199), versión 32 del cliente nuevo. En el Battlemap no se pide.

## C-257 — Ventanas del código por mail

- Escribir el código al entrar, confirmar el mail después de entrar y cambiarlo desde Opciones, con la ventana oscura del juego
  (`codigo.rs`). Opciones, Cuenta tiene un recuadro nuevo para prenderlo, apagarlo y cambiar el mail.
- La marca de la computadora queda en `equipos-conocidos.txt`, al lado de `coverao.toml`, o sólo en memoria sin la tilde de recordar.

## D-562 — Tutorial guiado y tareas por nivel

Pedido P-208: una guía "que te obligue a verlo o puedas omitirlo", de a pasos cortos, que marque adónde ir. Ni el VB6 ni V0.9 lo tienen.

- `Dat/Tutorial.dat` (sólo en `datos-editados/`) trae los pasos: textos, premio y qué hay que hacer. Los primeros siete son el tutorial
  (comprar armadura, ponérsela, pedir una misión, entrar al Newbie Dungeon, cazar cinco criaturas, tomar una poción, subir al nivel 2);
  los otros cuatro son tareas que aparecen solas en los niveles 3, 5, 8 y 13.
- El servidor (`tutorial.rs`) sabe en qué paso está cada personaje y busca el camino a pie, cruzando mapas, sin agua y contando como
  abiertas las puertas sin llave. Al cliente le manda sólo el tramo del mapa en el que está.
- La armadura del primer paso es la mejor que ese personaje puede usar sin gastar más de un tercio de su oro. Para cazar no se le marcan
  las criaturas que lo matarían en dos golpes (los lobos del primer piso le sacan 18 a un nivel 1 con 17 de vida).
- Lo que ya hizo por su cuenta se saltea solo. Cada premio se cobra una vez, aunque el tutorial se repita con `/TUTORIAL` (hasta el
  nivel 12). Los premios son chicos: suman menos que un nivel de caza en cada tramo.
- Los personajes que ya existían no lo ven, salvo que escriban `/TUTORIAL`. Se guarda en `[TUTORIAL]` del charfile; el VB6 lo ignora.
- Un mago enano o gnomo no tenía ropa de nivel 1 para comprar: objeto 2038, Túnica de Aprendiz (Bajos), copia de la 238 con el cuerpo de
  bajos, en los once sastres que venden la otra.
- Protocolo: `PaqueteExtra::Tutorial` (198), versión 33 del cliente nuevo. El `.exe` viejo no recibe nada.
- `[compat] tutorial = false` lo apaga. En el Battlemap no está.

## C-258 — El tutorial en pantalla

- Al crear un personaje sale una bienvenida que hay que contestar: "Empezar" o "Ya sé jugar". Reemplaza a la guía de "Primeros pasos"
  que se abría sola (C-256), que sigue en la Guía de clase con un botón para hacer el tutorial.
- Una huella dorada en el piso lleva hasta el lugar (`tutorial.rs`). El cliente busca el camino en cada paso con los mismos bloqueos que
  usa para caminar, y se ve más tenue a través de los árboles y los techos. Hay una flecha sobre el lugar, o en el borde si queda lejos.
- El camino y el lugar se ven también en el minimapa, y el mapa de destino se marca en el mapa del mundo y en el de dungeons.
- El panel del paso se achica, y se corre de lado si tapa el lugar. Los textos dicen las teclas y el clic que tiene configurados cada uno.
- El objeto del paso late en el inventario y en el comercio. "Omitir todo" pide confirmación.

## D-563 — La web no se arma dos veces con el cliente viejo

Con la cláusula de D-560 todo cambio del juego toca `web/novedades.md`, y eso arrancaba a la vez el despliegue y la web. La segunda usaba
el cliente del despliegue anterior y fallaba si las novedades enlazaban algo nuevo (pasó con el objeto 2038). Ahora `web.yml` se fija si
ese mismo commit despliega el servidor y, si es así, deja que la arme esa corrida al final.

## C-259 — LegionAO es el nombre definitivo

Pedido P-209 (27/12).

- El programa pasa de `CoverAO.exe` a `LegionAO.exe` en la descarga nueva, con ícono propio y sus datos en Windows (`build.rs`,
  `assets/clasica/logo/icono.py`). A quien ya lo tenía el parche le reemplaza su `CoverAO.exe`: el actualizador escribe sobre el programa en
  uso, se llame como se llame, y nunca borra archivos (prueba `el_programa_cambia_de_nombre`).
- "Sitio web" abría `cover-ao.com.ar`, que es la página de otro servidor. Se saca también de las configuraciones ya guardadas. La
  dirección propia va en `app::SITIO`; mientras esté vacía, el enlace no aparece en la entrada y "Página web" queda apagado en Opciones.
- No cambian los nombres internos: repositorio, servicio `coverao` del VPS, `coverao.toml`, `coverao.log` y los paquetes. Cambiarlos no se
  ve jugando y podría cortar los despliegues o hacer perder la configuración de cada jugador.

## D-564 — La cuenta en la web

Pedido P-203 (27/12), fase 1 de `docs-migracion/PLAN-WEB.md`. Nada de esto existe en el VB6. Queda apagada hasta que el dueño compre el
dominio y corra `deploy/instalar-web.sh`.

- **Decide el juego.** `ao-game/src/cuenta_web.rs` tiene las sesiones, los intentos y los códigos, con las mismas reglas que para entrar al
  juego (D-547, D-548, D-561). `claves.rs` y `codigos.rs` pasaron de trabajar con la conexión a trabajar con la dirección IP, para
  que sirvan en los dos lados.
- **`ao-web`** (crate nuevo) es lo único que mira a internet: muestra la página, pasa los pedidos y dibuja los personajes con los gráficos
  publicados para los jugadores. Corre con un usuario que no puede leer cuentas, personajes ni créditos. Le habla al juego por
  `save_dir/Web/juego.sock` (`ao-server/src/web.rs`); el socket se abre cuando aparece la carpeta, sin reiniciar.
- **Sesión:** un número al azar de 32 bytes en una cookie que la página no puede leer. El juego guarda sólo su huella, en memoria: vence a
  los 30 minutos sin uso, a las 12 horas y al reiniciar. Hasta cinco por cuenta.
- **Contraseña y mail piden siempre el código**, aunque la cuenta lo tenga apagado porque la prestan. Sin mail confirmado o sin el
  servicio de mails, esos cambios no se pueden hacer desde la web. Cambiar la contraseña, también desde el juego, cierra las sesiones.
- "Cerrar en todos lados" saca al que esté jugando como si se le cortara internet: en zona insegura el personaje queda los segundos de
  siempre, así no sirve para escaparse de una pelea.
- `[SEGURIDAD] Entradas=` del `.cnt` guarda las últimas 15 entradas (juego y web). A la página la dirección sale tapada (`203.0.x.x`).
- Se llega por un túnel de Cloudflare: no se abre ningún puerto y la dirección de cada uno la dice `CF-Connecting-IP`, que sólo se cree si
  la conexión viene de la propia máquina.
- `[compat] cuenta_web = false` lo apaga. En el Battlemap no está.

## D-565 — El mercado entre jugadores, en la web

Pedido P-207 (27 y 28/12), fase 2 de `docs-migracion/PLAN-WEB.md`: vender objetos de la bóveda por plata, con comprobante,
confirmación del vendedor y aprobación del staff. Nada de esto existe en el VB6. Está **en prueba** y se ve cuando la página de la
cuenta (D-564) esté en línea.

- **Dónde se guarda.** Las ventas van en `creditos.db` y no en un archivo aparte, como decía el plan: apartar los 30 créditos y
  crear la venta son una sola transacción. `ao-creditos/src/mercado.rs`; cada paso queda anotado y no se borra.
- **El objeto está en un solo lugar.** Al publicar sale de la bóveda. La base anota primero la intención, después se guarda el personaje
  con la bóveda y una marca juntas (`[MERCADO] Hechas=T12,E12` en el `.chr`: T, lo entregó para la venta 12; E, lo recibió), y
  recién ahí la base da el paso por hecho. Si el servidor se corta en el medio, al volver la marca dice de qué lado quedó
  (`mercado_revisar`, también cada minuto). El VB6 ignora esa sección.
- Antes de sacar algo de una bóveda se guardan los demás conectados. Si no, a quien acaba de recibirlo de otro jugador se le podía
  duplicar con un corte: el que se lo dio todavía lo tenía en su archivo.
- `ProfileFile::save` escribe al lado y cambia un archivo por el otro. Antes, un corte o un disco lleno dejaba el personaje por la mitad;
  sirve para todo lo que el servidor guarda.
- **Reglas:** 30 créditos por publicar, que vuelven si no se vende; 10 publicaciones por cuenta, por 30 días; reserva de 2 horas; el
  vendedor tiene 24 horas para decir si le llegó y si no, es un reclamo; un número de operación sirve una vez; tres reservas sin
  pagar en una semana o tres reclamos perdidos en un año frenan la cuenta. No se vende lo de newbie, lo de facción, el oro ni lo
  que no se cae al morir.
- **Código por mail** una vez por sesión para publicar, reservar, pagar, cobrar y aprobar, aunque la cuenta lo tenga apagado. El alias
  y el titular los ve sólo quien reservó, y el staff. Entre jugadores nunca se muestra el nombre de la cuenta.
- **Aprueban** las cuentas con un personaje Dios o Admin y las que se nombren en `[Mercado] Aprueba1=` de `Server.ini`. Nadie resuelve una
  venta propia. Si el personaje nombrado no existe, ese nombre queda reservado: si no, cualquiera lo creaba y se quedaba con el permiso.
- Los comprobantes van a `save_dir/Mercado/`, achicados por el navegador (hasta 700 KB), y se borran a los 90 días de cerrada la venta.
- La copia del libro para el respaldo se hace al minuto de cada movimiento: con una de hace seis horas y los personajes de ahora,
  faltaría lo que estaba en venta.
- `[mercado]` de `server.toml` cambia los números o lo apaga. Antes de que haya plata de verdad: `espera_dias = 7` y `prueba = false`.

Pruebas: `ao-server/tests/mercado.rs` (con el servidor cortado en cada paso, jugando y sin jugar), `ao-web/tests/pagina.rs` y un
recorrido completo en el navegador con el servidor de verdad.

## D-567 — Nadie queda encerrado en el Coliseo

Pedido P-211 (28/12): el que hablaba con el Guía de Novatos quedaba "en un mapa que no se podía hacer nada".

- **Qué pasaba.** El Coliseo de novatos (mapa 290) es un mapa de pelea entre jugadores, sin criaturas ni comerciantes. Entrando solo no hay
  nada que hacer, y cómo volver (`/BASE`) se decía al final de un renglón de la consola. Moverse y `/BASE` andaban.
- `PaqueteExtra::BattleArena` (ID 197, versión 34 del saludo): cuántos rivales vivos hay en la arena, sin contar al staff; -1 si no está
  en una. Se manda al entrar, al volver y cuando cambia (se mira una vez por segundo).

Prueba: `cuantos_hay_en_la_arena` en `ao-server/tests/battle.rs`.

## C-260 — El panel del Coliseo

Con `BattleArena`, arriba al medio: cuántos rivales hay y "Volver a la base". Si no hay nadie lo dice, y suma "Buscar partida", que abre la
ventana de Partidas. En las arenas y las batallas por equipos no aparece: ahí está el marcador. El nombre del mapa baja para no
quedar debajo.

## D-566 — Vender un personaje entero

Pedido P-207 (28/12: "Seguí con personajes"), punto 3.2 de `docs-migracion/PLAN-WEB.md`. Nada de esto existe en el VB6. Usa los pasos del
mercado (D-565) y sigue en prueba. `ao-game/src/mercado_personajes.rs`.

- **Congelado mientras está en venta.** En su `.chr` dice `[MERCADO] Congelado=` y el número de la venta. Con eso no entra nadie al
  juego, no se borra ni se le cambia el nombre, no le llegan cartas ni pedidos de clan. Si la venta no existe o ya terminó (se volvió
  a un respaldo viejo), se descongela solo al querer entrar.
- **El cambio de dueño son varios archivos** (las dos cuentas y el personaje). Va congelado hasta el final, entra en la cuenta nueva antes de
  salir de la vieja, y cada paso se puede repetir: si el servidor se corta, `mercado_revisar` lo termina al arrancar. Nunca falta en las dos.
- **Va con él:** nivel, habilidades, hechizos, inventario, bóveda, oro y mascota. **No va:** créditos, aspectos ni la cara hecha con una foto.
  **Se borra:** amigos, casamiento, cartas, el mail y las direcciones desde las que entraba el dueño anterior.
- **No se vende** si está jugando, en un clan, preso o baneado, si es del staff, si tiene subastas, cartas con cosas o compras sin terminar,
  si tiene algo en las pestañas compradas de la bóveda (son de la cuenta), o si cambió de dueño hace menos de 30 días.
- La cuenta que compra tiene que tener lugar. Se mira al reservar, contando los que están por llegar, y otra vez al entregar: si no entra,
  queda aprobado y llega cuando haga lugar.
- Quien mira ve todo lo que tiene, sin la cuenta de quien vende, su clan ni dónde está.
- `[mercado]` de `server.toml`: `personajes`, `comision_personaje` (150), `nivel_personaje` (25) y `reventa_dias` (30).

Pruebas: `ao-server/tests/mercado.rs` (con el servidor cortado en cada paso), `ao-creditos`, `ao-web/tests/pagina.rs` y un recorrido
completo en el navegador con el servidor de verdad.

## D-568 — Altos y bajos defienden igual en cada nivel

Pedido P-212 (28/12): "la armadura base de tienda de guerrero lvl 50 tiene 1 mas de defensa la de altos que la de bajos, a que se debe?
Chequea todos".

- **Por qué pasaba.** Nueve prendas de tienda (1271, 484, 182, 135, 302, 489, 1603, 1231 y 497) no tenían versión para bajos porque el cliente
  original no trae su cuerpo corto. El enano se quedaba con la del escalón anterior: a nivel 40, la de Placas de la Guardia (36/41, nivel
  38) contra la Roja de los altos (37/42). La diferencia iba de 1 a 3 puntos según el nivel. En la herrería pasaba con la Cotas de Bandas
  Ocre (485) y, al revés, con la Armadura Bruñida (500), que sólo era para bajos. Las que ya tenían las dos versiones estaban iguales.
- **Qué se hizo.** Objetos 2039–2049, con los mismos números que la otra versión. Los de tienda los vende el mismo comerciante, al lado
  del otro; 2048 y 2049 se fabrican. A nadie se le bajó la defensa.
- **El dibujo** (cuerpos 546–556) es el de la otra versión con 10 filas menos, o repetidas en la Bruñida: es la diferencia de altura
  entre las dos razas. `tools/graficos_nuevos/otra_altura.py`, sin PixelLab. El ícono es el mismo.
- El armero tenía 49 de sus 50 lugares ocupados: los seis gorros de mago (1651–1656) pasaron al mercader general, que vende los báculos.
- La Armadura de Cuero Endurecido (Bajos) no se cae al morir, como la de los altos.
- En el Battlemap los bajos empiezan con la Placas Roja (Bajos).

Prueba: `altos_y_bajos_defienden_igual_en_cada_nivel` (18 clases, niveles 1 a 50, tienda y oficios). `las_versiones_para_bajos_igualan_a_las_altas`
aceptaba un punto de diferencia; ahora pide que sean iguales.

## D-569 — Reclamos, marcas y freno en el mercado

Pedido P-213 (28/12): "Seguir con reclamos". Es el punto 3.3 de `PLAN-WEB.md`.

- **El freno.** `[SEGURIDAD] ClaveDesde` y `MailCambio` en el `.cnt`. Los pone cualquier cambio: desde la web, con `/PASSWD` o con la
  respuesta secreta. No los pone el que vuelve a guardar la contraseña cifrada al entrar, ni confirmar el primer mail. Por `freno_dias`
  (7) no se publica nada, y lo que nadie reservó no se ve ni se reserva: si no, alcanzaba con tener algo publicado de antes. Lo
  reservado sigue, porque del otro lado puede haber una persona que ya pagó, y el staff ve el aviso. Comprar y retirar se puede.
- **El aviso** de contraseña cambiada va ahora en los tres casos, si el mail está confirmado, con un cupo propio: antes, muchos avisos de
  otra cosa lo podían tapar.
- **Los reclamos de ventas terminadas** (`ao-creditos/src/reclamos.rs`, `ao-game/src/mercado_reclamos.rs`): uno por venta y por cuenta,
  hasta 30 días. Es una tabla aparte porque la venta puede seguir con otro comprador. No los resuelve quien participa.
- **Devolver un personaje:** estados `deshaciendo` y `deshecha`. El fallo, la marca y el estado se guardan juntos. Después se lo saca del
  juego, se lo congela, vuelve a la cuenta que lo vendió y se descongela, con los mismos pasos que la venta: si el servidor se corta en
  cualquiera, al volver lo termina. Si no hay lugar, espera congelado. Vuelve como esté en ese momento. Mientras hay un reclamo abierto no se lo
  puede vender ni borrar. Un objeto no se devuelve: puede haberse gastado, vendido o mezclado con otros iguales.
- **Las capturas** se pasan a JPEG en el navegador, como el comprobante. Tres por persona. Las ven quien la mandó y el staff que no participa.
- **Las marcas** sacadas no se borran: se anotan en `faltas_quitadas`, con quién y por qué. Los bloqueos quedan todos en `bloqueos`.
- **El recordatorio** al staff es uno por día y sobrevive a un reinicio (`Mercado/recordado.txt`).
- No cambia nada para el `.exe` viejo ni para los paquetes del juego.

Pruebas: las nuevas en `ao-server/tests/mercado.rs` (la devolución, con el servidor cortado en cada paso), las de `ao-creditos` y
`ao-web`, y un recorrido completo en el navegador con el servidor de verdad.

## D-570 — El ritmo del battle, y el golpe que llega un poco antes

Pedido P-220 (28/12): "Se siente lento el ataque en los pvps". Dos causas.

- **Se perdían golpes.** El cliente mandaba cada golpe justo cuando le tocaba, y la red a veces acerca dos: el segundo llegaba unos
  milisegundos antes de hora y el servidor lo descartaba sin avisar. Ahora, al cliente nuevo se le acepta hasta 120 ms antes (o un cuarto
  del intervalo) en golpe, hechizo, flecha y combo, pero la cuenta sigue desde cuando le tocaba: el ritmo nunca pasa de uno por
  intervalo. El `.exe` viejo sigue exacto. `nuevotimer.rs::a_tiempo`.
- **El battle tiene su ritmo:** `[RITMO]` de `Battle.dat`, golpe 1100 ms, hechizo 1050 y flechas 1050 antes de contar la velocidad de la
  clase (un mago lanza cada 1024, el "1.025" que había pedido el dueño). En V0.9 eran 1000, 1000 y 1100. El mundo no cambia: 1400, 1300 y 1300.

## D-571 — Atributos a elección en el battle

Pedido P-218 (28/12): "No tiene que tener atributos fijos, tienen que crearse como quiera el jugador, tienen que existir
recomendaciones no crearlo como diga". Cambia la decisión D5 de `PLAN-BATTLEMAP.md`.

- Se reparten los 40 puntos de la creación del mundo. Las reglas y los recomendados de cada clase quedaron en un solo lugar para el
  cliente y el servidor: `ao-protocol/src/atributos.rs`.
- `/ATRIBUTOS fuerza agilidad inteligencia carisma constitución` los reparte de nuevo, sólo en la base y vivo. Es gratis, corta el
  efecto de las pociones y calcula de nuevo la vida, el maná y la energía.
- Los personajes que ya existían tenían 18 en todo, 20 puntos más de los que hay: al entrar pasan a los recomendados de su clase, con un aviso.
  Un cliente sin actualizar que crea con 18 en todo también recibe los recomendados.
- **De paso, en el mundo:** un enano con la inteligencia en 6 daba −1 con lo de la raza y no se podía crear (el VB6 cortaba con error 6).
  Ahora queda en 1.

## D-572 — El golpe crítico del Guerrero y el Mercenario

Pedido P-216 (28/12): "los guerreros no tienen ataque especial". Es cierto, y en el CoverAO original tampoco: el Asesino y el Ladrón
apuñalan, el Bardo paraliza con nudillos, y al Guerrero no le tocaba nada. En los clones de ImperiumAO hay un `DoGolpeCritico`, sólo
para el cazarrecompensas (acá, el Mercenario) y con la Espada Vikinga.

- Con cualquier arma de mano que no apuñale, a jugadores y criaturas. La suerte es la de ese código, con la habilidad de armas: 5 de cada
  100 golpes con 10, 8 con 60 y 15 con 100. Hace la mitad más de daño.
- `[compat] golpe_critico`, prendido. Lo escriben el chat de los dos y el número sobre la cabeza.

## C-261 — El ranking cerraba el juego

Pedido P-215. Había diez tablas y nueve nombres cortos. Ahora el nombre sale de un `match`: si falta uno no compila.

## C-262 — Golpes y clics que se perdían

Pedidos P-219 y P-220.

- **Con el autouso en Shift no salían los golpes.** Shift apretado cancelaba el golpe con el mouse, y mandaba el clic del hechizo como
  teletransporte de GM. Si Shift es la tecla de un macro ya no hace otra cosa, y con un hechizo listo el clic es siempre para tirarlo.
- **Apretar antes de hora:** un golpe a menos de 0,45 s de poder pegar se guarda y sale solo. Lo mismo el clic del objetivo, también si el
  servidor todavía no contestó que el hechizo está listo: antes ese clic no hacía nada. Se olvida al abrir una ventana, escribir o morir.

## C-263 — Repartir los atributos en el battle

Las filas de la creación del mundo, en la creación del battle y en Estadísticas ("Cambiar atributos", en el lugar de las
habilidades, que ya están al máximo). Al pasar el mouse dice para qué sirve cada uno. `/ATRIBUTOS` sin nada abre esa ventana.

## C-264 — El aura de la Espada de Hielo

Pedido P-217. En el VB6 la Espada de Hielo y la Argentum llevaban la misma aura azul. Ahora la de Hielo tiene un copo de nieve
(`tools/graficos_nuevos/aura_hielo.py`, GRH 16134).

## D-573 — Fuerza y agilidad hasta 35 para todas las razas

Pedido P-214 (28/12): "Me limita a 34 de agilidad" y, con la pregunta hecha, "si". El tope del doble del atributo propio (D-084,
D-453) era de AO 0.13, no de CoverAO: con 17 de base frenaba en 34, a un orco en 32 de agilidad y a un gnomo en 26 de fuerza. Vuelve
el del original, 35 para todos, con pociones y hechizos.

- `[compat] tope_atributo_doble`, apagada, prende el del doble. Las dos opciones de antes siguen y sólo cuentan con ésta: el `server.toml`
  del servidor las tiene escritas en `true`.
- Medido con la matriz (niveles 30, 40 y 50, 12 peleas por cruce, con el golpe crítico de D-572 también prendido): las clases se mueven
  pocos puntos. A nivel 40 y contra un humano de su misma clase, en 72 peleas por raza, el gnomo pasa de ganar 33 % a 44 % y el orco de
  47 % a 53 %; elfo, elfo oscuro y enano quedan igual (menos de 4 puntos).

## D-574 — La puñalada y el golpe crítico se ven

Pedido P-221 (28/12): "Batalle un rato largo y no me apu;alo ninguna", con un asesino gnomo en el battle. La cuenta está bien y es la del
VB6 (24 de cada 100 golpes acertados con la habilidad en 100, sin importar la raza): lo prueba `el_asesino_gnomo_apunala`, con su equipo de
entrada y peleando por la red. Pero el VB6 la avisa sólo con una línea en el chat, y sobre la cabeza quedaba el número del golpe común.

- Ahora sale el total (golpe y puñalada) en amarillo, a los dos. Lo mismo el golpe crítico. El `.exe` viejo también lo ve.
- En el cliente, los números grandes ("¡146!") ya no se repiten en el chat.

## D-575 — La puñalada, un 70 a 90 % más

Pedido P-222 (28/12): "la apunalada es un hit de un 70%-90% extra aprox". El VB6 suma 1,4 veces el golpe a todos (1,5 el asesino) contra
jugadores. Ahora se sortea entre 0,7 y 0,9 para todas las clases. Contra criaturas sigue igual, el doble. La probabilidad no cambia.
`[compat] apunalada_suave = false` vuelve a la cuenta del original.

## D-576 — La sede del clan, en un predio propio

Pedido P-225: "La sede del clan es un mapa del panteon". Era una copia de la sala del trono del Panteón (828). Ahora sale del "Jardín
Secreto" (248), un mapa de pruebas de CoverAO al que no se llegaba: tiene salón, templo, taberna, plaza y casas.

- `tools/clanes_datos.py --sede` le saca los portales, criaturas y carteles de prueba, arma el jardín, pone puertas de verdad en las
  casas (se entraba por portales) y deja un portón al sur por donde se sale.
- Sigue siendo el mapa 859, zona segura y una copia por clan. Se suman un sacerdote y dos vendedores de comida y bebida.

## D-577 — La runa a Nix, arriba de la puerta

Pedido P-226. `[NIX]` de `Ciudades.Dat` tiene `CentroX=35` y `CentroY=85`: el camino, unos pasos más arriba del arco de entrada. Antes era la
casilla libre más cercana a (50, 50).

## C-265 — Doble clic en la bóveda del clan

Pedido P-224. La ventana del clan se saca de su lugar mientras se dibuja, y el pedido de cantidad miraba si estaba abierta: el doble clic no
hacía nada. Ahora guarda o saca, y con Shift apretado, toda la pila.

## C-266 — Los nombres se superponen

Pedido P-223: "Prefiero que se superpongan los nombres". Se saca lo de C-243 que los corría o escondía cuando se tocaban. Sólo se tapa el que
queda detrás de un cuerpo, un diálogo o el reloj de la parálisis. El propio y el del personaje señalado se dibujan arriba de los demás.

## C-267 — Mercader, bóveda y cantidades con un solo estilo

Pedido P-227: "o cambiamos el modal completo o nada". Esas tres ventanas mezclaban las imágenes del VB6, que agrandadas se ven borrosas, con
botones dibujados a la resolución de la pantalla. Con la interfaz mejorada se dibujan enteras con el marco oscuro, los casilleros y los
botones de las demás (`mercader.rs`). Con la clásica exacta quedan las imágenes del original.

## C-268 — El orden de los casilleros de equipo

Pedido P-235. Se ven gorro o casco, escudo, túnica o armadura y arma, y después barca, montura y runa. Las casillas del servidor (37 a 43)
no cambian: `ranuras_en_fila` sólo las acomoda en otro lugar.

## D-578 — Las criaturas quedan quietas un minuto como máximo

Pedidos P-228 y P-229. No se acumulaba: volver a lanzar renueva el tiempo. Duraba 190 s porque el VB6 usa los mismos 500 tics
(`IntervaloParalizado`) para los usuarios, que los descuentan cada 40 ms (20 s), y para las criaturas, que los descuentan con la IA, cada
380 ms. Por lo mismo Enredar duraba 28 s, Traba 57 s y las boleadoras 28 s, y decían 3, 6 y 3.

- `[compat] paralisis_criaturas_segundos = 60`: el máximo por cualquier camino (hechizos, Artes Marciales, mascotas, boleadoras). Con 0
  queda lo del VB6.
- Cada hechizo puede tener lo suyo con `DuracionNpcMs` en `Hechizos.dat`, y cada boleadora con `InmovilizaNpcMs` en `obj.dat`: Paralizar,
  Inmovilizar, Tornado y Lluvia de Mosquitos 60 s, Traba y las boleadoras reforzadas 40 s, Enredar y las comunes 20 s.
- Paralizar e Inmovilizar no se suman: si la criatura ya está quieta por el otro, avisa y no gasta maná. El mismo hechizo renueva el tiempo.

## D-579 — Los hechizos dicen lo que hacen

Pedido P-230. `ao-data/src/ficha_hechizo.rs` arma la explicación con los datos: daño o cura (al nivel del que mira si se la pide al servidor),
cuánto dura en un jugador y en una criatura, a quién se le lanza, radio, criaturas que llama, maná, energía y skill. La usan el botón Info, la
descripción de los pergaminos y la ayuda del libro de hechizos, así que no se desactualiza si cambian los números. Los `Desc` de
`Hechizos.dat` quedan sin números, sólo con la descripción.

## D-580 — Cuánto esquivan las criaturas

Pedido P-233: "Por ejemplo fallo 5 de 10 golpes". Es cierto, y es dato original: el Saqueador de minas tiene `PoderEvasion=300` y a nivel 50, con
100 de skill y 35 de agilidad, el Guerrero le acierta 50 de cada 100 y el Asesino 37. A niveles bajos era peor: 28 de cada 100 contra un Goblin.
`tools/evasion_criaturas.py` baja a las que esquivan más de lo que corresponde a su nivel hasta que un Asesino o un Clérigo de ese nivel
acierten 60 de cada 100 (el Guerrero, unas 70). Son 52, y las demás no se tocan.

## D-581 — Más vida para los dragones

Pedido P-231. Dragón Rojo de 3.000 y 4.500 a 9.000 y 14.000; Gran Dragón Verde de 50.000 a 90.000; Azul de 140.000 a 200.000; Legendario de
420.000 a 440.000; Rey Dragón de 420.000 a 460.000. La experiencia y el oro suben con lo que se tarda (`nivelar_criaturas.py`). Medido con
`jefes_en_grupo`: más vida que ésa a los dos últimos y el grupo de ocho de nivel 50 con equipo de tienda pierde.

## D-582 — El Asesino les pega más a las criaturas

Pedido P-232. `[MODDAÑOCRIATURAS]` Asesino de 0,85 a 0,90. Con 0,95 subía de nivel en 207 horas contra 240 de la clase del medio; con 0,90 son 235.
El golpe de una daga es la mitad del de una espada: lo compensa la puñalada, que a las criaturas les saca el doble más.

## D-583 — Los colgantes explican qué hacen

Pedido P-238. Las cuatro descripciones de `Tienda.dat` dicen cuándo actúa y dan un ejemplo. El del Buscador: al matar una criatura, 5 % más de
probabilidad de que suelte objetos (`cae_objeto`: lo que caía 20 de cada 100 veces cae 21).

## D-584 — El grupo, sin requisitos

Pedido P-236. En el VB6 el líder necesita `carisma × liderazgo ≥ 100`, el que quiere entrar tiene que pararse al lado y pedirlo, y el líder escribir
su nombre. Con `[compat] grupo_simple` (`grupo.rs`):

- `/GRUPO INVITAR nombre` desde cualquier lado; el otro contesta con un botón y el grupo se arma ahí. Vence al minuto. `/PARTY` sobre cualquiera
  del grupo le pide entrar al líder, que contesta igual.
- La experiencia llega con cada golpe, y no al salir. Lo que no alcanza a un punto se junta para el golpe siguiente.
- Se reparte sólo entre los que están cerca. En el VB6 la parte del que está lejos se pierde: con cuatro amigos en otra ciudad se cobraba un quinto.
- Si el líder sale queda el que sigue. Cuando queda uno, el grupo se termina.
- Paquete `Grupo` (196, versión 35): vida, maná, nivel, lugar y quién espera respuesta. Una vez por segundo y sólo si cambió algo.

Siguen el máximo de cinco, las reglas de facciones y el factor por pelear acompañado (D-532). El .exe viejo usa los comandos de siempre. En `false`, la
party del VB6.

## C-269 — Ayuda en el libro de hechizos

Pedido P-230. Al dejar el mouse sobre un hechizo sale su ficha (D-579), que viaja en `Init/coverao-datos.json`.

## C-270 — El puntero mientras se elige un archivo

Pedido P-239. Windows comparte entre el juego y la ventana de elegir archivo si el puntero se ve o no, y el juego lo tenía escondido para
dibujar el suyo. Mientras esa ventana está abierta vuelve el del sistema.

## C-271 — Letra de la consola y golpes que se perdían

Pedidos P-242 y P-243. El daño que se le hace a otro jugador sí llegaba a "Todo", pero entraban siete renglones y cada golpe sin puñalada sumaba
"¡No has logrado apuñalar a tu enemigo!", que lo corría de la vista. Ese aviso pasa al grupo de los golpes que no llegan, apagado de fábrica, y la
letra es más chica: entran ocho. En Opciones, solapa Consola, se elige chica, mediana (la de antes) o grande.

## C-272 — La ventana del grupo

Pedido P-236. Una sola ventana: los del grupo con sus barras, dónde está cada uno, y un campo para invitar; los jugadores a la vista salen como
botones. La invitación aparece arriba de la vista con "Entrar" y "No". A la izquierda quedan las barras de los compañeros, que se apagan desde la misma
ventana. `/GRUPO` la abre y `/INVITAR nombre` invita.

## D-585 — El Proveedor y las listas de compras

Pedido P-249. NPC 659 (`NpcType=20`) al lado del banquero de cada ciudad; lo ubica `tools/proveedor_datos.py`.

- La lista (objeto y cuántos se quieren tener) es del personaje y va en `[COMPRAS]` de su charfile. Una de 12 objetos para todos; con el producto 25
  de la tienda, tres de 30.
- "Comprar todo" trae lo que falta hasta esa cantidad, contando lo que lleva encima y puesto. Sale del inventario de los comerciantes de esa ciudad: su
  precio, el descuento por Comercio, su stock y la regla de las armaduras de facción. No vende pergaminos, pasajes ni llaves.
- Se paga con el oro que lleva y, si no alcanza, con el del banco. Cada objeto se compra entero o no se compra.
- Lo que se viste queda puesto si esa ranura estaba vacía.
- No atiende a los enemigos de la ciudad, como los demás comerciantes, ni en el Battle.

El producto 25 daba conjuntos de atajos (C-248). Conserva el número y el `Tipo=Atajos`, así lo comprado sigue valiendo. Paquete `Compras` (195,
versión 36) y comandos `COMPRAS LISTA n objeto-cantidad…` y `COMPRAS COMPRAR n`.

## C-273 — La lista de compras

Pedido P-249. A la izquierda lo que se vende en la ciudad, con buscador; un clic lo suma a la lista. A la derecha la lista con cuántos, lo que cuesta
lo que falta y "Comprar todo". "Agregar lo que llevo encima" la arma con el equipo puesto. Salen los conjuntos de atajos de C-248: la columna de
números al lado de la barra, la tecla y su lugar en `coverao.toml`. Quedan los atajos y macros que estaban en uso.

## C-274 — Equipo que se corría al caminar

Pedido P-248. `tools/graficos_nuevos/alinear_cuerpos.py` mide los 235 cuerpos que se visten, cuadro por cuadro y en las cuatro direcciones.

- 46 estaban mal. En las hojas originales el paso entre cuadros no coincide con el ancho de la celda de `graficos.ind`: el cuerpo se deslizaba
  bajo la cabeza (la Túnica de Clérigo del Caos de 2.ª, 6 px; la Armadura de Esmeraldas de bajos, 5) y lo que sobraba se cortaba o aparecía como una
  tirita al costado. Las armaduras nuestras hechas sobre esas hojas lo habían heredado.
- Los cuadros se recortaron otra vez de la hoja, con el torso fijo. Los originales se reemplazan desde `cuerpos-nuevos.txt`, como el 169 (D-466).
- En seis monturas sólo se sacaron puntitos sueltos: el jinete ya estaba en su lugar.
- Los cascos del Cuervo estaban 1 px a la izquierda, y cinco de facción, 1 o 2 px corridos. La Capucha del Cuervo perdió las puntas del cuello,
  que sobre un caballo parecían flotar.
- Armas y escudos: mirados uno por uno en las cuatro direcciones, parados. Ninguno está corrido.

`--revisar` falla si un equipo nuevo queda corrido. Si se vuelve a generar un set o las armaduras de facción, hay que correr `--aplicar` otra vez.

## D-586 — Cada aspecto tapa sólo las piezas de su clase

Pedido P-244. Un aspecto de armadura se veía sobre cualquier ropa, y uno de casco sobre cualquier gorro: un mago parecía un guerrero.

- La clase sale del nombre del objeto (`ao_protocol::tienda::clase`, la misma regla en el servidor y en el cliente). Armas: los siete tipos de
  D-550. Ropa y cascos: metal o tela. Las "Armaduras de Nigromante" cuentan como tela, porque son túnicas. Los escudos, una sola clase.
- `Tienda.dat`: clave `Clase=Metal` o `Clase=Tela`. Sin la clave tapa las dos. La Armadura y el Yelmo del Cuervo son de metal; el Manto y la Capucha,
  de tela.
- Se puede tener puesto uno de cada clase a la vez: al cambiar de la espada al báculo, cada uno sale con el suyo.
- El byte de `Producto` que decía el tipo de arma ahora lleva la clase de cualquier pieza. El formato del paquete no cambia.

"Aspectos de los demás", en Opciones, sigue apagándolos: así se ve el equipo real de todos.

## C-275 — La tienda muestra los aspectos de lo que llevás puesto

Pedido P-244. *Aspectos* abre en "Para mí": con una espada en la mano salen los de espada, y lo mismo con la ropa, el casco y el escudo. Al lado,
"Armas", "Ropa", "Cascos", "Escudos" y "Conjuntos" muestran todos. Al elegir uno dice sobre qué se ve y qué pasa con lo que llevás. En *Mis cosas*, el
que está puesto pero no corresponde al equipo de ahora dice "ahora no se ve".

## C-276 — Ventanas más simples

Pedido P-237: "eran muy simples en el argentum y tenian todo a mano, la letra mas chica y prolijo". Las reglas y ventana por ventana, en
`docs-migracion/VENTANAS.md`.

- Nuevos en `desplegable.rs`: el desplegable (`Ui::desplegable`), la fila de solapas con la misma letra (`App::fila_solapas`) y "¿Cómo funciona?"
  (`App::como_funciona`). La lista abierta se dibuja al final del cuadro; mientras el mouse está encima, lo de abajo no lo recibe, y un clic afuera
  o Escape sólo la cierran.
- Había dos ventanas de Opciones, una por interfaz, con las mismas cosas en otro orden. Queda una.
- "Máx" en los oficios es lo que alcanza con lo del inventario y lo de la bóveda, hasta 999.
- La clásica exacta sigue con las ventanas grises.

## D-587 — Cascos y escudos en los filtros de la subasta

En los datos, los cascos y los escudos son armaduras (`ObjType=3`) con `SubTipo` 1 y 2. La casa de subastas mandaba el `ObjType` solo, así que los
filtros "Cascos" y "Escudos" salían siempre vacíos y todo aparecía en "Armaduras". Ahora manda 17 y 16, los números que el cliente ya filtraba.

## D-588 — La cara con foto, más parecida

Pedido P-241: "habría que mejorarle la calidad a la carga de fotos, es nada acertada". El retrato de 96×96 salía bien. La cabeza de 16×16, no: el
pelo castaño salía siempre del mismo marrón anaranjado, los anteojos parecían un antifaz y el bigote era una boca.

- La forma (pelo, gorro, orejas) la sigue dibujando PixelLab. Lo demás lo corrige `server-rs/fotos/retoque.py`, sin gastar generaciones.
- PixelLab dice ahora, además del nombre, el color medido del pelo, de la barba y del marco. El pelo y la barba pasan a ese color con sus claros y
  oscuros. La piel no: las fotos con poca luz la dejaban gris.
- Cejas, ojos, nariz, boca, bigote, barba y anteojos se dibujan siempre igual, en el lugar de los ojos de la cabeza de la que partió. Los labios
  pintados se conservan.
- Drow y orcos mantienen la cara de su raza: sólo cambia el color del pelo.
- Si la cabeza vuelve incompleta (al sacar el fondo se lleva los gorros blancos) se pide una vez más, y si no, se completa.
- Probado con cinco cuadros de dominio público y las seis razas. Las caras ya entregadas no cambian.

## C-277 — Una cara propia por clase

Pedido P-240: "habría que crear caras nuevas para cada clase y cada raza". Son 156: 13 por raza y género (las 12 clases de pelea y una de los seis
oficios). Las dibuja PixelLab a partir de una cabeza del juego de la misma raza: `tools/graficos_nuevos/caras.py`, `docs-migracion/GRAFICOS-NUEVOS.md`.

- Van en números que `cabezas.ind` tenía vacíos, después de las de cada raza (`CABEZAS_CLASE`), así que las de siempre no cambian. Se suman con
  `cliente-editado/cabezas-nuevas.txt`, igual que los cuerpos y los cascos.
- Al crear el personaje la primera es la de la clase, y al cambiar de clase pasa a la de la nueva. Las demás de la raza siguen con las flechas.
- "Cambio de cabeza", en la tienda, ofrece también la de la clase del personaje. La de otra clase, no.
- El `.exe` viejo con sus archivos sin actualizar no las ve: el personaje aparece sin cabeza hasta que se actualiza.
- La cabeza se ve al doble en la pantalla de creación.

## D-589 — Tres cabezas sin dibujo

La 121 (elfo), la 314 y la 315 (enano) estaban en la lista para elegir, como en el original (`frmCrearPersonaje`), pero no tienen dibujo en
`cabezas.ind`: el personaje quedaba sin cabeza. Ya no se ofrecen. Quien tenga una pasa a la primera de su raza al entrar.

## D-590 — Aspectos de armas y escudos en tres niveles

Pedido P-245: que el detalle del dibujo suba con el precio. `Tienda.dat`, productos 31 a 57: una pieza para cada tipo de arma (espada, hacha, maza,
lanza, daga, báculo y arco) y un escudo, en tres familias.

| Familia | Dibujo | Pieza | Arsenal (las ocho) |
|---|---|---|---|
| del Viajero | Acero liso, madera y tela celeste | 100 | 400 |
| del Capitán | Grabados, filos dorados y un rubí | 200 | 800 |
| del Fénix | Alas de oro y fuego; brilla al caminar | 400 | 1.600 |

- Los dibuja PixelLab desde cero (30 generaciones) y los arma `tools/graficos_nuevos/aspectos.py`, que también escribe los productos.
- El Báculo del Cuervo no se veía mirando al oeste, y de espaldas salía corrido. Ahora las armas largas comparten una función (`cuervo.en_la_mano`).
- Las caras de C-277 usaban siete números de gráfico que el índice no tiene pero que nombraban la Placa Astragal y dos cabezas vacías: les habría
  aparecido una cara. `aoidx.nombrados()` descarta esos números y las caras se volvieron a numerar.

## C-278 — Los aspectos, del más simple al más trabajado

En *Aspectos* de la tienda las piezas salen agrupadas (armas, ropa, cascos, escudos, conjuntos) y, en cada grupo, de la más barata a la más cara.

## D-591 — El efecto de fondo de un arma depende de lo buena que es

Pedido P-253. El cliente elegía el efecto por el dibujo del arma (`poner_aura`): el Báculo de Larzul brillaba más que báculos mejores, y la mayoría
de las armas no tenía nada.

- `Brillo=nivel,figura,RRGGBB` en `obj.dat`, de 1 a 5. Lo escribe `tools/brillo_armas.py`, que ordena cada tipo (de mano, dagas, arcos, báculos y
  nudillos) por rendimiento. Son 77 armas, de nivel 30 para arriba; las matadragones y exorcistas tienen su propia figura. El Báculo de Larzüll,
  de nivel 24, queda sin efecto.
- El servidor manda el del arma que se lleva puesta (`PaqueteExtra::Brillo`, id 194, versión 37), aunque tenga un aspecto encima: así se sabe con
  qué pelea el otro. No se ve muerto, navegando, montado ni transformado.
- El `.exe` viejo y las criaturas siguen con el efecto por dibujo.

## D-592 — El Proveedor de Nix, donde se pueda llegar

Pedido P-252. Estaba detrás de un mostrador, en un lugar al que sólo se entraba por la casa de al lado. Se mudó a (16, 46) del mapa 34. Tanto
`tools/proveedor_datos.py` como `tests/tiendas_por_ciudad.rs` exigen ahora que quede a 12 pasos o menos de donde se habla con el banquero, en las
13 ciudades.

## D-593 — Inmovilizar, paralizar y los jefes

Pedido P-258, regla del dueño.

| | Camina | Pega | Lanza hechizos |
|---|---|---|---|
| Inmovilizada | no | a quien tenga al lado, mire donde mire | sí, a quien vea |
| Paralizada | no | no | no |

- `[compat] inmovilizada_se_defiende`. En el VB6 la inmovilizada sólo veía y pegaba hacia donde miraba (`AI_NPC.bas`): por la espalda no hacía nada.
  Cambia D-330 para los guardias. Tampoco les tira a los invisibles, que en el VB6 sí.
- `[compat] jefes_se_paralizan`. A un jefe Paralizar e Inmovilizar lo frenan 3 segundos, una vez por minuto entre todos
  (`jefes::PARALISIS_JEFE_MS` y `PARALISIS_JEFE_CADA_MS`). Cambia D-524, que los hacía inmunes. Garveloth, inmune en los datos, sigue la misma regla.
  Los golpes, las boleadoras y los familiares siguen sin frenarlos.
- La descripción de los hechizos lo cuenta (`ficha_hechizo.rs`).

## C-279 — El efecto de fondo, por niveles

`brillos.rs`: nivel 1, un reflejo quieto; 2, late; 3, gira y suma un halo; 4, chispas; 5, un anillo. Los dibujos son los de las auras del juego.
La orden `brillos` de la demostración (`bench.rs`) muestra los cinco niveles.

## C-280 — Las 13 caras nuevas, para todos

Pedido P-255. Cada personaje veía una sola cara nueva, la de su clase, mezclada con las de siempre. Ahora la creación, el cambio de cabeza y el
de género ofrecen las 13 de su raza y género, primero la de su clase, y dicen el nombre de cada una.

## C-281 — El borde de lo elegido

Pedido P-251. En el inventario, los mercaderes y la bóveda es de un punto, con un relleno suave, y la cantidad se dibuja encima.

## D-594 — Sin golpe crítico: el daño depende de la parte del cuerpo

Pedido P-264, regla del dueño. Se saca el golpe crítico del Guerrero y el Mercenario (D-572). `[compat] golpe_critico` ya no hace nada y queda para
que arranquen los `server.toml` que lo nombran.

`[compat] dano_por_parte`: en `UserDañoUser` (SistemaCombate.bas:918) la parte que recibe el golpe sólo decidía qué defensa contaba. Ahora también
cambia el daño del arma, antes de restarla:

| Cabeza | Torso | Brazos | Piernas |
|---|---|---|---|
| 130 % | 106 % | 94 % | 88 % |

Cada parte sale igual de seguido, así que el promedio es 100 % y el equilibrio entre clases no se mueve por esto. Sólo entre jugadores; las criaturas
pegan como siempre.

## D-595 — Armas largas: el Guerrero y el Mercenario pegan a dos casillas

Pedido P-260, como lo recuerda el dueño. En los repositorios de referencia no hay ninguna mecánica así en el código. En `obj.dat` la Alabarda la pueden
usar los dos, pero las lanzas eran del Guerrero y del Gladiador (`DRAKKAR`, el Mercenario de V0.9, estaba entre las clases prohibidas).

- `Alcance=2` en `obj.dat` y `[compat] armas_largas`. Si en la casilla de adelante no hay pared, criatura ni jugador vivo, y en la siguiente hay a
  quién pegarle, el golpe va a ese. Es un solo golpe, con las mismas reglas de siempre (seguro, facciones, energía, intervalo).
- La Lanza y la Lanza +1 ahora también las usa el Mercenario. El Gladiador las conserva, y el Paladín y el Herrero la Alabarda: a ellos les siguen
  llegando a una casilla.
- Ocho armas nuevas (2050 a 2057), sólo para los dos, de nivel 16 a 50, para que haya una en cada tramo. De dos manos y con un 10 % menos de golpe que las de mano de su
  nivel. Las cinco de nivel 30 para arriba las forja el herrero. Dibujos de PixelLab (10 generaciones) armados por
  `tools/graficos_nuevos/largas.py`, que también escribe los objetos, las tiendas y las recetas.
- Las tiendas de Armas estaban llenas (50): los escudos 1657 y 1658 pasaron a las de Armaduras.
- `brillo_armas.py` las compara entre ellas (`larga`): una por nivel de efecto, de la Lanza de Caballería a la Astral.

## C-282 — Cómo se usa la herramienta

Pedido P-259. Al equipar el piquete, el hacha de leñador, la caña o la red, la consola dice qué tecla apretar, dónde hacer clic y cómo seguir solo, con
las teclas que tenga configuradas cada uno (`equipo.rs`, `como_se_trabaja`).

## C-283 — El inicio: novedades, Opciones y Reparar

Pedido P-261: tomar lo bueno del inicio de Imperium sin copiarlo, con los marcos y las letras del juego.

- **Novedades** (`novedades.rs`): el panel "Noticias" muestra `Init/coverao-novedades.txt`, que el pipeline copia de `server-rs/web/novedades.md`. No se
  escriben dos veces. Cada día lleva la cantidad de cambios y los dibujos de los objetos que nombra. Lo de antes quedó en "Cómo se juega".
- **Opciones** se abre antes de entrar (`cuadro`, en `main.rs`).
- **Reparar**: vuelve a abrir el juego con `--reparar`, y `ao_update::Opciones::reparar` compara todos los archivos con el manifiesto aunque la versión sea
  la misma. No vuelve a una versión anterior ni toca `coverao.toml`. Sin clave de firma (programa armado a mano) el botón lo explica y no hace nada.
- **Pantalla de actualización**: el fondo de carga del juego (`cargando.jpg` con el logo de LegionAO), lo que trae el parche y no se vio todavía, el archivo
  que baja, cuántos van y los MB. `Opciones::primero` baja las novedades antes que lo demás y `Progreso::adelanto` dice dónde quedaron.
- **Servidor**: explica qué es Mundo y qué es Battle. La dirección y el puerto quedaron en "Cambiar dirección".
- No se muestra cuánta gente hay conectada. El enlace a la página aparece solo cuando esté en línea (`app::SITIO`), y el de Discord, cuando exista (P-193).

## C-284 — Opciones, solapa Mouse

Pedido P-262, con las capturas de Imperium. El cuadro del mouse salió de Controles y es una solapa.

- A los tres botones se suman la ruedita para arriba y para abajo y los dos botones del costado. miniquad no informa los del costado: en Windows se le
  preguntan al sistema (`GetAsyncKeyState`), sólo si hacen algo y con el juego adelante.
- Con la ruedita no se apunta: ofrece atacar, usar el objeto elegido y los macros. Un macro con auto-usar se usa una vez por paso.
- Tamaño del puntero: normal, grande o enorme (`[video] cursor_tam`). El guantelete se agranda a escala entera para que no se deforme.
- De Imperium no se tomaron "Moverse", "Bloquear" ni "Mantener posición": cambian cómo se juega (P-263). La sensibilidad es la del sistema.
- Escape con una lista abierta cierra la lista y no toda la ventana.

## D-596 — Un aspecto por arma

Pedido P-254: los aspectos eran por tipo de arma y tenían que ser de cada báculo, cada espada, cada daga.

- `Tienda.dat`: `Objetos=744,747` dice en qué objetos se ve (el arma y sus mejoras). `Producto::tapa` recibe el número del objeto. `TipoArma` sigue andando.
- Se puede llevar uno por arma a la vez (`Producto::choca`). Si además hay uno por tipo, gana el de esa arma.
- Los que valían para un tipo entero (Cuervo, Viajero, Capitán y Fénix) y sus arsenales tienen `Hasta` vencido: no se venden y quien los compró los
  sigue usando en todas las armas de ese tipo. Los mismos dibujos se venden ahora para un arma cada uno. Los escudos no cambian.
- Quedan sin aspecto las herramientas de trabajo y las armas de newbie.
- `Tienda` lleva los nombres de las armas de cada aspecto y más de 255 productos: `VERSION_CLIENTE_NUEVO` y `VERSION_TIENDA` son 38. Un cliente sin
  actualizar no ve los aspectos y la tienda le avisa que cierre y vuelva a abrir el juego. Las pestañas de bóveda y los demás beneficios siguen desde la 29.
- La página (`ao-web`) lee los mismos gráficos para dibujar al personaje.

## C-285 — Brillo de los aspectos de armas

- El brillo es del arma misma: la silueta del cuadro, de un solo color y sumando luz, corrida uno, dos y tres píxeles (`dibujar_siluetas`). Nivel 1, un
  contorno que late; 2, más ancho y con un reflejo que recorre el arma; 3, además chispas. El efecto de fondo (D-591) sigue diciendo qué arma es de verdad.
- No se ve invisible ni muerto. En el probador de la tienda se ve igual que en el mapa.
- *Aspectos*: "Para mí" muestra los del arma que se lleva, y en las demás solapas esos van primero. El texto dice de qué arma es cada uno.

## D-597 — El cliente nuevo sabe qué hechizo ve

Pedido P-257: "revisar los efectos de hechizos, los sonidos de hechizos a ver si se pueden mejorar".

- `PaqueteExtra::Conjuro` (ID 193): qué hechizo es, quién lo lanza, a quién le cae y el FX y la partícula de siempre. Va en lugar de `CreateFX` y
  `CharParticleCreate`, en el mismo momento (`ao-game/src/conjuros.rs`). Es sólo el dibujo: no cambia el daño, el maná ni los tiempos.
- El `.exe` viejo recibe los mismos bytes que antes. `VERSION_CLIENTE_NUEVO` es 39; `[compat] conjuros = false` lo apaga para todos.
- Al que está invisible u oculto no lo delata: va sin decir quién lanza y el proyectil no sale de nadie.
- Los que no le caen a nadie (invocar, detectar) antes no mostraban nada; ahora se ven alrededor del que los lanza, sólo en el cliente nuevo.
- Quince sonidos nuevos (520 a 535, sin el 527) para hechizos que compartían uno: doce Metamorfosis, Materializar Bebida, Mirada penetrante y la
  segunda Bomba mágica. El VB6 sigue oyendo el de antes (`RESPALDO`). Sólo queda repetido Furia de Uhkrul con su copia de eventos.

## C-286 — Un efecto por hechizo

- `assets/conjuros.txt` dice cómo se ve cada uno (149): proyectil, caída del cielo, símbolos, círculo en el piso, chispas, y el FX o la partícula de
  siempre, que se pueden teñir. Un test controla que no haya dos iguales. El que no está en la lista se ve como antes: Apocalipsis, Implosión,
  Lamento de la Banshee y Terror quedan como son a propósito (P-263).
- Los dibujos (`assets/conjuros.png`) son tres hojas de PixelLab: `tools/graficos_nuevos/conjuros_pl.py` y `conjuros.py`.
- Opciones → Jugabilidad → "Un efecto por hechizo": sin marcar, se ven los del cliente viejo.

## C-287 — Los colores de las partículas estaban cruzados

El cliente nuevo mostraba todas las partículas con el rojo y el azul cambiados: el fuego salía celeste. El original arma el color con `RGB()` de VB6
(0x00BBGGRR) y Direct3D lo lee como ARGB, así que los `ColorSet` del `.ini` están elegidos al revés. Además cada esquina tiene su color (se promediaban
las cuatro), el negro es la luz del mapa y las que se agrandan van en blanco. Afecta también a las antorchas y demás partículas de los mapas.

## C-288 — Volumen y largo de los efectos de sonido

`nivel.rs`: al cargar un sonido se mide su medio segundo más fuerte y, si pasa de -13 dB, se toca más bajo; ninguno se sube. A diez hechizos de pelea que
duraban hasta 6 segundos se les apaga la cola a los 2,8. Los archivos no se tocan, y los sonidos ambientales en bucle siguen igual.

## D-598 — Los íconos nuevos se parecen a los clásicos

Pedido P-246: "no sé si mejorar un poco los gráficos de todos los ítems para que no queden tan distintos". Se cambian los nuevos, no los clásicos (P-263).

- 273 íconos de objetos pasan por `tools/graficos_nuevos/emparejar.py`, que les pone los tonos, el borde y el contraste medidos en los originales. Mismo
  GrhIndex: no cambian `obj.dat`, el protocolo ni lo que se ve puesto. El `.exe` viejo nunca tuvo estos dibujos.
- 47 de ellos tienen dibujo nuevo. Al suavizarlos, cuatro pares quedaban casi iguales (0,85 a 0,95 en la prueba de recoloreos): se redibujaron en vez de
  aflojar la prueba.
- Quedan afuera a propósito los aspectos de la Tienda Legión.
- Visto al comparar, sin tocar: hay ropa cuyo cuerpo no coincide con su nombre (P-265).

## D-599 — Cada ropa se ve puesta como dice su nombre

Pedido P-265: "Arreglar la ropa". Una revisión de toda la ropa que se consigue dio 66 defectos, 55 confirmados.

- `tools/graficos_nuevos/ropa_puesta.py` reparte los cuerpos de 197 objetos. Cambian sólo `NumRopaje` y `GrhIndex` de `obj.dat`: ni la defensa, ni el
  nivel, ni el precio, ni quién la usa. Detalle en `docs-migracion/GRAFICOS-NUEVOS.md`.
- Una misma prenda es la misma en altos y en bajos. Los uniformes de facción y los conjuntos nuevos tenían un dibujo distinto para cada altura.
- Las túnicas del Caos eran armaduras y sus guerreros de 2ª llevaban túnica: se cambiaron entre sí, y los guardias del Caos visten lo mismo que los
  jugadores de su clase.
- La "Armadura de Cuero de Wyvern" (nuestra) se llama Armadura de Escamas de Wyvern: el cuerpo que le va es de placas y escamas.
- Los cuerpos nuevos y los corregidos van en `cliente-editado/cuerpos-cliente.txt` (`Init/coverao-cuerpos.txt`), que sólo lee el cliente nuevo: en
  `graficos.ind` los números son `Integer` del VB6 y no quedaban libres. El `.exe` viejo ve la ropa como antes, con `cuerpos-nuevos.txt`.
- `revisar_datos.py` avisa si un `GrhIndex`, `NumRopaje` o `Anim` pasa de 32767. Con uno más grande, la carga de `obj.dat` se corta en ese objeto (error 6
  del VB6) y se pierden todos los que siguen.

## D-600 — Que te peguen no devuelve la energía

Pedido P-268. Un golpe cortaba el descanso y la energía volvía al ritmo normal: dejándose pegar y con pociones de vida se minaba sin fin. Ahora no vuelve
mientras el último intento de trabajo tenga menos de 10 segundos, pase lo que pase. Vale para todos los oficios.

## D-601 — 12, 24 y 36 minerales por lingote, y rinde más con poca habilidad

Pedido P-270. **Se aparta del original**, que pide 14, 20 y 35. Los números están en `Dat/Trabajo.dat`, `[LINGOTES]` y `[RENDIMIENTO]`; sin esas secciones, o con
`trabajo_continuo = false`, valen los del VB6.

- `SuerteTrabajo` del VB6 acierta 11 de cada 100 intentos con Minería 7, 17 con 50 y 83 con 100. Ahora va parejo de 12 a 83. Con la habilidad en 100 rinde
  lo mismo que antes. Pesca, tala y raíces usan la misma cuenta y sacan un quinto más.

## D-602 — Se deposita en la pestaña de la bóveda que está abierta

Pedido P-271. `MoverObjeto` con `PESTANIA_BOVEDA` avisa qué pestaña se ve, y `BankDeposit` pone ahí lo que entra: primero completa una pila de esa pestaña,
después usa un lugar libre de ella. Si está llena, avisa que pruebes en otra. El `.exe` viejo no manda nada y deposita como siempre.

## D-603 — El golpe de cada criatura

Pedido P-269. 111 criaturas no tenían sonido de ataque y usaban `10.wav`, que en un golem o una momia parecía un flechazo. Los golems y la momia tienen el suyo
y las demás el de su tipo: 28 sonidos (536 a 563) para 110 criaturas. Sólo el Arquero Pirata conserva el de antes. Suenan cuando el golpe acierta. El `.exe`
viejo sigue oyendo el 10 (`RESPALDO`). `tools/sonidos/golpes.py --revisar` corre en el pipeline.

## D-604 — El brillo del arma y el del colgante, a la vez y arriba de la montura

Pedido P-272. `PaqueteExtra::BrilloColgante` (ID 192) manda el del colgante, anillo, amuleto u orbe aparte del del arma, y ninguno de los dos se apaga al montar o
navegar. `brillo_armas.py` le da efecto también a esas joyas, más fuerte cuanto más nivel. `VERSION_CLIENTE_NUEVO` es 40.

## D-605 — Una sola unidad por ranura de equipo

Pedido P-273: "no quiero que cuando se equipa 1 arma y tengo 2 se guarden las 2, sino es un buff muy grande". Equipar algo repetido pone uno en la ranura y deja el
resto en el inventario. Al que ya tenía varios en una ranura se le devuelven al entrar, si tiene lugar. Las flechas y lo que se lanza van por pila, como antes.

## D-606 — Modo combate y seguro, como quedaron

Pedido P-278. Se guardan en el `.chr` (`[MODOS] Combate=` y `Seguro=`) y se reponen al entrar. El VB6 ignora esa sección. Sólo con el cliente nuevo.

## D-607 — `/AVISO`: hablarles a todos como GM

Pedido P-279. `/AVISO texto` le muestra a todos `[GM] Nombre: texto`, en el verde de los mensajes de GM. Lo pueden usar administradores, dioses y semidioses, y queda en
`Global.log`. Siguen `/RMSG` (a todos, sin nombre), `/SMSG` (un cartel a todos) y `/GMSG` (sólo entre GM).

## D-608 — Cada arma, con su dibujo en la mano

Pedido P-275: "el báculo del deseo tiene la skin default de báculo lvl 1... tiene que tener una y la capacidad de comprar otra". 92 armas compartían 9 dibujos.
83 tienen ahora uno propio, hecho con su ícono (`tools/graficos_nuevos/armas_propias.py`), con `Anim` del 97 al 179. Las 9 que quedan llevan el clásico, que era suyo.

- El cliente nuevo lee los dibujos de `Init/coverao-armas.txt` (`cliente-editado/armas-cliente.txt`, gráficos desde el 60000).
- El `.exe` viejo ve el dibujo de antes (D-610).
- No cambia nada más del arma: alcance, golpe, brillo de fondo y skins son los mismos.

## D-609 — Las skins, en ocho colores

Pedido P-276: "debería haber múltiples colores de cada diseño para que la gente los combine y vea cuál queda mejor con las otras skins que compró". Cada aspecto se
puede llevar como se dibujó o en rojo, dorado, verde, azul, violeta, blanco o negro. Se elige al ponérselo y se cambia sin pagar de nuevo.

- No hay imágenes nuevas: el cliente y la web tiñen el dibujo al cargarlo (`ao-recursos/src/tinte.rs`). El brillo del arma toma el mismo color.
- `TIENDA USAR producto color` lo elige. Se guarda por personaje en el `.chr` (`[ASPECTOS] Colores=producto:color`), también mientras no lo lleva puesto, y se
  borra al vender el personaje.
- En `Aspecto` el color va sumado al número (`tienda::tinte`, de a 4000), y `PaqueteExtra::Colores` (ID 191) manda los propios antes de cada `Tienda`.
  `VERSION_CLIENTE_NUEVO` es 41; a las versiones 38 a 40 les llega el aspecto sin color.
- Sólo las skins: los objetos del juego siguen sin réplicas de otro color.

## D-610 — El arma que ve el `.exe` viejo

Salió al revisar D-608. Sin el parche, el `.exe` viejo conoce 32 armas (`Init/armas.dat`): con un número mayor, `HandleCharacterChange` da error 9 y corta la
lectura del paquete. Ya pasaba con las armas 33 a 96. Además elige el aura por el número (`PonerAura`).

- `AnimViejo` en `obj.dat` dice qué arma ve ese cliente. Lo tienen las 123 armas con `Anim` mayor a 32 y lo escribe `armas_propias.py`: la que usaban antes de
  D-608 o, en las de los sets y las de facción, una parecida. Sin `AnimViejo` no se ve el arma.
- El cambio se hace al mandar (`send.rs`), en `CharacterCreate` y `CharacterChange`, también para las criaturas.
- La web muestra a los que no están jugando con el dibujo que hoy tienen su ropa y su arma, no con el que se guardó. La wiki lee las listas del cliente nuevo.

## D-611 — La cara con foto que no gustó

Pedidos P-282 y P-283: "¿Qué hago si no me gusta la foto o la generación fue mala? Sería plata desperdiciada por un cliente" y "compré 2 personajes con tu foto y no
puedo cambiarlos". Al elegir un dibujo se borraban los demás, y con un dibujo hecho ya no se devolvía.

- Cada compra trae 3 dibujos (`foto::INTENTOS`). Las compras viejas sin elegir ganan el tercero.
- Los dibujos quedan en `Fotos/` después de elegir: `FOTO ELEGIR k` cambia de uno a otro (cada 5 segundos) y se pueden usar los que falten. Mientras falten, la tienda no
  vende otra. Se borran al borrar la cara, al elegir de otra compra, si el staff la saca o si el personaje ya no está en la cuenta.
- `FOTO DEVOLVER`: devuelve la compra con dibujos hechos si no se puso ninguno, dentro de las 24 horas y una vez cada 30 días por cuenta (`Fotos/<compra>.devuelta`).
  La segunda vez se avisa antes de mandar la foto. El staff puede devolver igual con `/DEVOLVER`.
- `CARA BORRAR`: el jugador borra su cara y sus dibujos.
- Estado nuevo `foto::estado::ELEGIDA`, desde la versión 42 del cliente. A las anteriores les llega `NADA`, como antes.
- La compra pasa al personaje que se puso el dibujo: puede ser de otro que ya no está en la cuenta. El tope de fotos por día es por cuenta (12), no por compra. El backup
  lleva los dibujos.
- El servicio que dibuja se apagaba con menos de 22 generaciones y un dibujo gasta 21,1 como mucho: ahora el mínimo es 21,2.

## D-612 — Clanes sólo de los ejércitos (`[compat] clanes_de_faccion`)

Pedido P-286: "Los clanes sólo son de faccionarios... armadas, milicianos y caos... varias facciones en un mismo clan no".

- Para fundar o entrar hay que estar en la Armada Real, la Milicia o el Caos, y el clan es de ese ejército. Cuenta el
  ejército, no la reputación. Alineación nueva `MILICIA` (7): el VB6 no tenía. El cliente nuevo ya no pregunta la
  alineación: `GuildFundate` con `FUNDAR_DE_MI_EJERCITO` (6). Al `.exe` viejo se le rechaza la que no es la suya.
- Los clanes de antes que no son de un ejército quedan "Sin ejército": conservan gente, oro, bóveda, sede y rangos,
  pero no suman a nadie hasta que el líder los pase al suyo (`CLAN EJERCITO`, botón "Pasar a mi ejército"), y para eso
  tienen que estar todos en el mismo. Se dice quién falta; no se echa a nadie solo.
- Dos reglas del VB6 chocaban con eso y no corren con la opción puesta: el líder de un clan neutral no se podía
  enlistar, y enlistarse o llegar a nivel 25 sacaba del clan.
- Las alianzas entre clanes siguen igual. El maestro (`alineacion::MASTER`) también.

## D-614 — Lo que sale de la mano se junta

Pedido P-288: al equipar un báculo con otro puesto, el que salía quedaba en su propia casilla aunque hubiera iguales en
el inventario. `dejar_uno_en_ranura` sólo juntaba cuando se equipaba de una pila; ahora también al equipar uno solo
(`juntar_lo_que_salio`), en todas las ranuras.

## D-615 — Cazar con hechizos gasta maná de verdad (`ManaClase=`)

Pedido P-290: "los hechizos de level de mago gastan muy poco... debería gastar al menos unos 450 cada uno en lvl 50".
Furia de los elementos costaba 66 de 2455 de maná. La simulación con la que se calibraron la experiencia y el oro usaba
los hechizos de pelea, que gastan más, y no los de caza: por eso no se veía.

- La escalera de caza del 16 al 47 gasta una parte de la reserva que sube con el nivel: 6 % al 16, 8 % al 20, 12 % al 30,
  15 % al 38 y 19 % al 47. Para el Mago, de 50 a 450. Con el maná lleno alcanza para 15 lanzamientos al 16 y 5 al 50.
- Las demás clases mágicas gastaban la misma miseria (3 %): les toca la misma parte de su reserva. Paladín y Asesino ya
  gastaban más y sólo cambian desde el 30.
- Clave nueva `ManaClase=clase:maná,...` en `Hechizos.dat` para los que comparten varias clases (93, 94, 136 y 137);
  `ManaRequerido` queda con lo del Mago. `Hechizo::mana_de(clase)`. Las descripciones, la guía y la wiki lo dicen por clase.
- Los hechizos hasta el nivel 12 no cambian: a ese nivel ya se gasta una poción por lanzamiento. Los de pelea tampoco.
- `matriz_combate::caza_seguida` ahora caza con el hechizo de caza (`con_hechizo_de_caza`) y mide cuánto tiempo pasa sin
  maná.
- Medido (caza seguida, antes → ahora): el Mago 50 pasa de 1.072 a 8.061 pociones azules por hora, 244 mil de oro contra
  1,4 millones que gana; al 30, 166 mil contra 828 mil. Sin maná pasa el 1 % del tiempo.
- **Pendiente de decisión (P-293)**: medidas con el hechizo de caza, las clases mágicas llegan al 50 antes que las 243 a
  268 horas que decía D-532 (Mago 143, Nigromante 167, Druida 179, Clérigo 203, Bardo 213; las de golpe, 224 a 261).
  Emparejarlas es bajar `[MODDAÑOCRIATURAS]` (Mago 2,1 → 1,35, Nigromante 1,95 → 1,35, Druida 1,88 → 1,4, Clérigo
  1,2 → 1,05, Bardo 1,1 → 1: quedan entre 219 y 241). No se aplicó.

## D-616 — Los minerales que salen, según la habilidad

Pedido P-291: "podías extraer entre 1 y 6 minerales por cada vez que picabas; con poco skill fallabas y extraías entre 1
y 3, con 100 fallabas muy poco y extraías entre 3 y 6; un personaje herrero no fallaba casi nunca". Antes, de 1 a 6 el
Minero con cualquier habilidad y siempre 1 los demás (VB6).

- `[MINERALES]` en `Dat/Trabajo.dat`: de 1 a 3 con 0 y de 3 a 6 con 100, parejo en el medio, para todas las clases.
- `MinimaOficio`/`MaximaOficio` en `[RENDIMIENTO]`: el Minero y el Herrero aciertan 70 de cada 100 con 0 y 98 con 100. Las
  demás siguen con 12 y 83. La energía no cambia: 20 minutos seguidos el Minero y 8 los otros.
- Un Minero con 100 hace 1.037 lingotes de hierro por hora (antes 752): el equipo Sacro cuesta entre un 25 y un 28 % menos
  de trabajo. Vendidos al comerciante son unos 70 mil de oro por hora, muy por debajo de cazar. Talar, pescar y juntar raíces no cambian.

## D-617 — El Proveedor equipa en las casillas de equipo

Pedido P-294: lo que el Proveedor ponía quedaba puesto en el inventario. Usaba `equipar_inv_item` (el del VB6); ahora,
`equipar_con_ranuras`, el mismo del doble clic.

## D-618 — Con qué empieza un personaje

Pedidos P-295 y P-296. El VB6 da a todos 100 rojas, 100 azules y una barca, y al Paladín nada de maná. Con `[compat] comienzo_con_mas`:

- 300 rojas para todos, 100 manzanas y 50 botellas de agua (los objetos de novatos, que no se venden). Azules (300) sólo si la
  clase tiene maná; si no, 50 amarillas.
- El Paladín nace con 50 de maná, como el Clérigo y el Asesino. A los de antes se les sube el máximo al entrar a 50 más su Inteligencia por
  nivel, si tenían menos (sin contar lo que suma el anillo), y si no sabían ningún hechizo reciben los dos iniciales.
- Toda clase con maná nace con Proyectil mágico, que es el ataque más simple de todas (los propios de cada clase empiezan en el 16), y con
  Curar veneno, que baja de 8 a 3 de Magia para poder usarlo en el nivel 1.
- La barca (879) es el premio de un paso nuevo del tutorial, de nivel 4: `Tipo=JUNTAR` en `Tutorial.dat`, con `Objeto`, `Herramienta` y
  `TextoHerramienta`. La huella lleva a comprar el hacha y después al árbol más cercano donde se puede talar. El que ya tiene una barca se
  lo saltea. El `.exe` viejo no ve el tutorial: a ése le sigue viniendo.
- Los pasos 9 a 11 pasaron a ser 10 a 12: el que estaba en uno de esos lo repite una vez.

## D-619 — El oro que se agarra, en dorado

Pedido P-298. `GetObj` del VB6 suma el oro y no dice nada. Con `[compat] aviso_oro` sale "¡Agarraste 1.250 monedas de oro!" en dorado y negrita,
con los colores en el mismo texto (`~255~215~0~1~0`): también lo entiende el `.exe` viejo. Igual el oro que una criatura da directo y la parte
de un jefe. En *Opciones, Consola* va con las ganancias, que vienen prendidas (`mensajes.rs`), y ahí mismo se corrigió que "has extraído 5
minerales" no se reconocía como trabajo.

## D-620 — El arma de nacimiento es la peor

Pedido P-300. El Martillo de Piedra de novatos (2-10) pegaba en promedio lo mismo que la Espada Larga (4-8), que es la primera que se compra, y más
en el golpe alto. La daga de novatos (4-5) le ganaba a todas las dagas hasta la del nivel 6, los nudillos eran los mismos que se venden a
1.500, y el báculo (4-9) pasaba a la Espada Larga del Nigromante. Quedan: martillo y báculo 3-6, daga 2-3, nudillos 1-4. El arco y las
flechas ya estaban por debajo. Es el arma de los que ya la tienen también.

## D-621 — Las criaturas van contra el primero que les pegó

Pedido P-302. `[compat] foco_al_primero`, `foco.rs`. El VB6 no recuerda con quién pelea: `HostilMalvadoAI` le pega al primero que encuentra al
lado (aunque sea invisible) y termina en `RestoreOldMovement`, que borra `AttackedBy`; `IrUsuarioCercano` persigue al primero de la lista del
mapa, y `NPCAtacado` pone al último que pegó. Ahora cada criatura guarda en orden a los que le pegaron, jugadores, mascotas y familiares, y va
contra el primero que siga vivo, visible y en su rango (8 por 6). El que se pierde se borra: para volver a la lista tiene que pegarle otra vez.
La hostil a la que nadie le pegó elige al que tiene al lado, después al que ya perseguía y por último al más cercano. Si está inmovilizada o le
cierran el paso, le pega al de al lado sin olvidar al primero. Los jefes siguen la misma regla, ven a los invisibles y, cuando pierden al
primero, vuelven a la amenaza de D-524. Los guardias (D-120) y las mascotas no cambian.

## D-622 — El oro de las criaturas va al bolsillo

Pedido P-301. `[compat] oro_al_bolsillo`. `NPCTirarOro` dejaba en el piso todo lo que no pasara de 100.001 (D-506), también el de los jefes sin
reparto. Ahora lo cobra el que la mató o, en grupo, en partes iguales los mismos que cobran la experiencia (vivos y cerca). Los jefes de D-524
siguen repartiendo entre todos los que pelearon. Si no la mató un jugador, no deja oro.

## D-623 — El sacerdote cura con efecto y espera

Pedido P-303. `[compat] sacerdote_con_espera`. Curaba sin aviso y sin límite: pegado a un sacerdote no se moría nadie. Ahora se ve y se oye "Curar
heridas graves" sobre el curado y hay 10 segundos entre una curación y otra, con el clic o con /CURAR. Sin heridas no gasta el turno. Revivir no
tiene espera.

## D-624 — El clic en un portal dice a dónde lleva

Pedido P-308. `[compat] clic_en_portal`. Casi todos los portales se llamaban "Teleport" a secas. El clic, en el portal o en la baldosa de arriba, dice
"Este portal lleva a Nix."; en una salida sin portal, "Por acá se va a…". Avisa si sólo entran novatos. Al apuntar un golpe o un hechizo no dice nada.
Además (P-306), las misiones dicen dónde está el personaje que hay que ver.

## D-625 — Los mercaderes reponen

Pedido P-310. `[compat] mercaderes_reponen`. `QuitarNpcInvItem` sólo repone lo que es `Crucial` en `obj.dat`; lo demás deja la casilla vacía hasta que se
vende TODO el resto o se reinicia. Quedaban así 197 cosas en venta, entre ellas las flechas y los arcos del Carpintero. Ahora todo lo que en
`NPCs.dat` tiene más de uno vuelve a 9999 en la misma casilla. Lo que tiene uno solo, y lo que le vendieron los jugadores, se termina como
antes.

## D-626 — Las caras en tres niveles y Premium

Pedido P-284. `nivel_de_cara` (`ao-protocol/src/tienda.rs`) dice de qué nivel es cada cara: las clásicas del VB6 son libres; las dibujadas para el juego van con
Premium o a 250 créditos; las de mago, asesino y nigromante, sólo a 400. El servidor lo revisa al crear el personaje, al comprar y al cambiar de género, así que un
cliente tocado no se las pone gratis. El que ya tenía una la conserva. En el Battle, donde los personajes son gratis, se eligen sólo las clásicas.

Premium (`Tipo::Premium`) son 30 días para toda la cuenta. Las caras de su nivel salen a 0 y se acreditan 75 créditos de regalo al empezar cada semana, cuatro
veces. Cada semana tiene su referencia en el libro (`premium-{compra}-{semana}`): no se paga dos veces y la que se pasó sin entrar se cobra igual. Comprar antes de que
termine suma los días al final. No se devuelve, porque los créditos ya se pueden haber gastado.

## D-627 — Habilidades de las clases guerreras

Pedido P-292. `[compat] habilidades`, `habilidades.rs`. En el VB6 el que no tiene maná no lanza nada. Ahora los hechizos con `EsperaMs` son habilidades: se usan sobre
uno mismo, cuestan `VidaPct` o `EnergiaPct` de la barra máxima y los aprende cualquier clase que su libro permita. La tabla y las reglas están en
`docs-migracion/PLAN-PROGRESION-LENTA.md`.

- No pasan por los intervalos de golpe ni de hechizo, así que el ataque continuo no pierde un golpe. Las frenan su propia espera y una común de 10 segundos.
- Los porcentajes salen siempre del hechizo activo; en el personaje sólo se guarda cuál es, hasta cuándo y cuántos golpes seguros le quedan.
- `DefensaPct` cambia el daño final y no la armadura: a nivel 50 la armadura frena 49 de un golpe de 300, y bajarla en porcentaje no se nota.
- El tope del 85 % de la vida está porque con la suba varias clases mataban a un mago de un golpe.
- El paquete nuevo `Habilidad` le dice al dueño cuánto falta y a los demás qué tiene activo. El `.exe` viejo las lanza igual y se guía por la consola.

## D-630 — El color de una skin va sólo en el adorno

P-312. D-609 teñía el dibujo entero: un báculo blanco era todo blanco, con madera y oro incluidos. Ahora cada skin tiene anotado qué parte cambia: la bola, la gema,
la llama, las runas, la tela de la empuñadura, el campo de un escudo. La madera, el hueso, el cuero y el metal quedan como se dibujaron.

- `cliente-editado/tintes.txt` (`Init/coverao-tintes.txt`) dice, imagen por imagen, qué puntos se tiñen. Lo escribe `tools/graficos_nuevos/tintes.py` con las
  zonas de `tintes.json`. En las armas se elige sobre el ícono y se lleva a la mano con la misma cuenta que lleva el arma, así coinciden en cada paso.
- El adorno se pinta con una rampa de la sombra a la luz de cada color, según lo claro que era cada punto. Por eso sirve igual para una bola azul, una negra o una blanca.
- Una imagen que no está en la lista no cambia de color, y una prueba avisa si una skin se queda sin zona.
- El `.exe` viejo no ve skins. El que tenía un color elegido lo conserva.

## D-629 — Las ventas del mercado las aprueban sólo los nombrados

- `mercado_es_del_staff` aceptaba a cualquier Dios o Admin además de `[Mercado] Aprueba1..20`: al sumar un GM para pruebas, también podía aprobar ventas. Con alguien
  nombrado, ahora valen sólo ésos (hoy, uno). Sin nadie nombrado sigue el rango más alto.
- La defensa y la resistencia mágica que dan los hechizos (D-261, D-453) se cortan al morir. Las esperas y los rivales de `flags.pelea` no pasan al próximo jugador que
  ocupa el mismo lugar.

## D-628 — Tres arreglos de las cuentas y la tienda

De la revisión de D-626 y D-627.

- El libro de créditos nombraba las cuentas con `trim().to_uppercase()` y el juego con `normalize_name` (`UCase$` y `Trim$`): dos nombres distintos que se escriben casi
  igual eran la misma cuenta para el libro. Ahora usan la misma regla. Las cuentas nuevas no pueden llevar el espacio duro (U+00A0), que no se ve.
- Al crear un personaje se guardaba cualquier número de cabeza, también la del fantasma, que los demás clientes toman por un muerto. Ahora, si no es de su raza y su
  género, le toca la primera de las suyas (`cara_de_nacimiento`).
- Los 75 créditos de la semana de Premium llegan también al que sigue conectado, al abrir la tienda. Cambiar de cara gratis no queda como compra y tiene una espera de
  10 segundos.

## D-613 — Las listas del staff salen del `Server.ini` que se despliega

Kastoii entra como GM (`Dios3`). Al agregarlo apareció un problema: el servidor hace una copia de `Server.ini` en su carpeta la primera vez que se bate el récord
de conectados (D-011), y desde ahí leía las listas de staff de esa copia. Un GM agregado después no tomaba, y uno sacado del repositorio seguía siéndolo. Ahora
las listas se leen siempre del archivo desplegado (`DataPaths::staff_ini`); la copia queda sólo para el récord.

Los permisos van por nombre y el repositorio es público, así que un nombre de la lista que todavía no existe lo podía crear cualquiera. En el Battle ya estaba
reservado (D-484); ahora en el Mundo también, al crear y al cambiar de nombre.

## C-296 — Con cuánto conviene cada atributo

Pedido P-285: "cuando me creo un personaje no me recomienda qué subir... cómo distribuir los 40 puntos... después si
alguno quiere salir del molde tiene permiso". Sólo había un rombo dorado, sin números y sin mirar la raza.

- Al lado de cada atributo, en dorado, con cuánto conviene; desaparece al llegar. Botón "Usar los recomendados". La ayuda
  dice para qué sirve cada uno. Nada obliga: se reparte como se quiera.
- `atributos::repartir_para(clase, raza)`: tres a 18 y lo que sobra al cuarto. Al Asesino y al Paladín gnomos les
  recomienda inteligencia en vez de fuerza (con −5 no llegan a 16, desde donde suma daño), y al Druida carisma, para domar.
  El servidor del Battle usa el mismo.

## C-295 — La ventana del pirata

Pedido P-289: "que aparezcan con texto y en un desplegable los pasajes, porque sino hay que buscar uno por uno".

- El vendedor que sólo tiene pasajes abre su propia ventana (`viaje_directo.rs::v_pirata`): de dónde se sale, un
  desplegable con cada destino y su precio por orden alfabético, y dos botones, "Viajar ya" y "Comprar el pasaje".
  Las flechas cambian el destino y Enter viaja.
- El servidor no cambia: son los mismos paquetes de la tienda. El `.exe` viejo sigue viendo los íconos.

## C-289 — Un clic y sigue solo

Pedidos P-266 y P-267: "yo debería hacer 1 click y que ya quede cargando... lo del f8 para trabajar no me gustó" (`continuo.rs`).

- **Trabajar:** con la herramienta puesta, un clic en el yacimiento, el árbol o el agua y sigue hasta que camina, ataca o se queda sin energía. En la fragua, un
  clic funde todo.
- **Atacar:** en modo combate, el botón de interactuar sobre una criatura o un jugador le pega hasta que alguno de los dos se mueva, al ritmo de la tecla.
- Una veta son varias casillas y su dibujo sube bastante: si la del clic queda lejos, vale otra de las suyas que esté a mano.
- El puntero ya no queda con el pico ni se repite "Haz click sobre el yacimiento": el trabajo no pasa por `UseItem`.
- Las dos se apagan en Opciones → Mouse. F8 sigue andando para el que lo use.

## C-290 — Con la bóveda o una tienda abierta no se usa nada

Pedido P-271. Los macros, los atajos y el auto-usar no actúan con la bóveda, un comercio o un intercambio abiertos: Shift tomaba pociones mientras se guardaba.
Shift y doble clic mueve la pila entera.

## C-291 — El menú de la pluma del chat, afuera

Pedido P-277: "Hay un desplegable acá que no hace nada". Se sacó. La lista de canales que está al lado de donde se escribe sí se puede cliquear (otra zona le
ganaba el clic) y a los GM les suma el canal GM, que es `/AVISO`. En la consola, el azul de los GM y el rojo del chat global van más
claros: sobre negro no se leían.

## C-292 — El escudo de los bajos

`escudo_sube` bajaba el escudo sólo con la cabeza en -28 exacto. Los cuerpos de enanos y gnomos van de -24 a -32: en diez ropas el escudo quedaba 5 píxeles más
arriba y tapaba el pecho.

## C-293 — Los colores en el probador

Los ocho colores van al pie del probador de la Tienda Legión, y el personaje se ve con las demás skins que lleva puestas, así se prueba cómo combinan. En *Mis
cosas*, un clic en una skin la abre para cambiarle el color, y un cuadradito sobre el ícono dice cuál tiene. *Mis cosas* mostraba también las que no van con lo
equipado: ahora se ve lo mismo que ven los demás.

## C-294 — "Ninguna me gusta"

La ventana de la foto muestra hasta tres dibujos juntos y suma *Ninguna me gusta*, que explica la devolución antes de hacerla. Para el que ya se puso uno, el botón de
la tienda dice *Cambiar de dibujo*, y al lado de *Sacármela* y del casco está *Borrar*, que pregunta antes (D-611).

## C-297 — Las caras por nivel

Al crear un personaje se recorren las de siempre y después las otras, y debajo dice de qué nivel es. Las que piden Premium o una compra se pueden mirar, pero no
dejan crear, y la pantalla dice por qué. En la Tienda Legión, *Tu cara* tiene una entrada por nivel y cada una muestra sólo las suyas (D-626).

## C-298 — Las habilidades en la pantalla

`habilidades.rs` (D-627). Arriba a la izquierda, un renglón dice cuál está activa, cuántos ataques seguros quedan y cuántos segundos. Los atajos, los cuadros F1 a
F11 y la lista de conjuros muestran el ícono de su libro, y mientras no se puede usar, una sombra con los segundos. Al lado de cada personaje se ve un escudo si recibe
menos daño y una flecha roja para abajo si recibe más: el rival tiene que saber cuándo bajaste la guardia. Lanzar una habilidad no gasta el clic del mouse ni corre las
esperas de los hechizos. La guía de clase las incluye, con lo que cuestan.

## C-299 — El adorno, y no el arma entera

El cliente y la web tiñen con `tinte::Zonas` (D-630). El texto de la tienda dice que lo que cambia de color es el adorno. El brillo del arma sigue yendo del color elegido.

## D-631 — Skins de ropa, cascos y escudos

Pedidos P-276, P-313 y P-314: "hacé lo que precises". Eran una sola para todas las túnicas y otra para todas las armaduras. Ahora hay 48, dibujadas con PixelLab: 16 de ropa
(para altos y bajos), 16 de cascos y gorros y 16 de escudos, y 15 conjuntos que cuestan un 20 % menos que sus piezas sueltas.

- **Cada una es de una prenda** y de sus mejoras (`Objetos=`), como las de las armas (D-596). La de esa prenda le gana a la de todas las de su clase, así que el
  Manto del Cuervo se sigue viendo en las demás. Antes un aspecto de escudo tapaba cualquier escudo: ahora también respeta `Objetos=`.
- **Los números** van del 1001 en adelante en las cuatro listas (`Cuerpo`, `Arma`, `Escudo`, `Casco`), fuera de lo que usa el `.exe` viejo, que no las ve. Los dibujos
  están en `cliente-editado/aspectos-ropa.txt` y `Graficos/44000.bmp` en adelante.
- **Los bajos** llevan la misma, con diez filas menos: salen siempre del cuello para abajo, para que un ala o un cuerno no se achate.
- **El color** (D-630) cambia la tela, la capa, el penacho, la gema o el esmalte. Una caja de la zona puede valer para algunos rumbos.
- **Precios** por nivel de la prenda: ropa 250, 350 o 450; cascos y escudos 150, 200 o 300. Productos 219 a 266 y conjuntos 300 a 314.

## D-632 — El Archimago y el Basilisco, con su propia ropa

Pedido P-280. La Túnica del Archimago usaba el cuerpo de una túnica de la Armada pintada de violeta, y el Cuero de Basilisco, uno que parecía de placas con capa. Tienen
dibujo propio (cuerpos 570, 583, 622 y 623) y el ícono sale de ahí. Son sobrios a propósito: la skin es la que tiene más detalle (P-245).

## C-300 — La tienda dice en qué prenda se ve cada skin

"Se ve sobre Túnica de Druida": la de los bajos y la de mujer son la misma prenda y no se cuentan como mejoras. El cliente y la web leen `coverao-aspectos-ropa.txt`
con la misma lista de `ao-recursos/src/aspectos.rs`, que ahora también tiene escudos y cascos.

## D-633 — Monturas y barcas nuevas

Pedidos P-274 y P-314: "hay que hacer más barcas y monturas, con mejores diseños, también con skins". Ocho monturas y ocho barcas dibujadas con PixelLab
(`tools/graficos_nuevos/monturas_pl.py` y `monturas.py`).

- **Se consiguen jugando.** Los Caballos de los establos venden el Corcel de Batalla (nivel 34, Equitación 85), el Oso de Guerra (40 y 100) y el León Blanco (46 y 100),
  para altos y para bajos y para todas las clases: después de la Montura Reforzada, de nivel 20, sólo el Nigromante tenía otra. Los carpinteros hacen el Drakar, la
  Carabela y la Fragata de Guerra, que van entre la Barca, la Galera y el Galeón, y una por encima. Objetos 2080 a 2088.
- **Skins.** `Tipo=Montura` y `Tipo=Barca` en `Dat/Tienda.dat`, productos 340 a 349. Se ven sobre **cualquier** montura o barca: son una por personaje y se
  cambian poco; una por cada montura habría sido pagar dos veces por lo mismo al subir de nivel. No cambian la velocidad ni la defensa.
- **El `.exe` viejo** ve las que se consiguen como la montura o la barca de siempre que más se les parece (`cuerpos-nuevos.txt`, cuerpos 624 a 632), y las skins
  no las ve. El cliente nuevo tiene los dibujos en `cliente-editado/monturas.txt`.
- **Los números** de los cuerpos que son montura o barca están en un solo lugar, `ao-protocol/src/cuerpos.rs`: los usan el servidor y el cliente.
- **Los bajos** llevan la misma, achicada al 84 %, que es lo que miden las suyas en el juego original.
- La web mostraba mal las skins de ropa y escudo de una prenda cuando había otra de toda la clase: gana la de la prenda, como en el juego.

## D-634 — Cada barca se ve como es (`barcas_propias`)

El VB6 (`DoNavega`, Trabajo.bas) muestra el cuerpo 84, la Barca, al subir a cualquier embarcación: la Galera y el Galeón tienen el suyo en `obj.dat` (85 y 86) y no se
veían nunca salvo al revivir o entrar navegando. Con la opción prendida se ve el de la que se lleva, siempre el mismo y sin importar la facción, y nada en las manos.
Apagada, como el VB6. Muerto se sigue viendo la fragata fantasmal.

## C-301 — Monturas y barcas en la tienda

El filtro *Viaje* de *Aspectos* tiene las de monturas y barcas, y el probador las muestra andando: la montura con tu cabeza y la barca vacía. Un colgante o un
casco se ven sobre las monturas nuevas a la altura del jinete.

## D-635 — Golpe en área de las hachas y la Flecha Eléctrica

Pedido P-281, aprobado el 29/12 ("esta ok esto") sobre la medición de `docs-migracion/PLAN-PROGRESION-LENTA.md`. `GolpeEnArea=35` en las doce hachas y en la
Flecha Eléctrica (`obj.dat`): el 35 % del golpe les llega a las criaturas pegadas a la golpeada (las 8 casillas), hasta tres, las primeras que toca.
`ao-game/src/golpe_area.rs`.

- **Quién**: hachas, en manos de un Guerrero, un Mercenario o un Gladiador; la flecha, tirada por un Cazador. Las demás clases que usan hacha pegan a una sola.
- **A quién no**: jugadores, mascotas e invocaciones, guardias, jefes, mercaderes y criaturas mansas, ni a las que ese personaje no puede atacar.
- **La experiencia y el oro** de las alcanzadas se cuentan igual que con un golpe directo. Los colgantes de robo de vida y de maná cuentan sólo el golpe principal.
- **No hay hachas de más de nivel 38**: de ahí en adelante el arma pesada de los guerreros es la alabarda, que pega a dos casillas (D-595).
- Se apaga con `golpe_en_area = false`. En el VB6 no existe.

## D-636 — Las clases mágicas ya no suben más rápido

Pedido P-293: "el mago no debería subir de nivel tan rápido". Medido con los hechizos de caza, el Mago llegaba a 50 en 143 horas y los guerreros en 224 a 261.
Baja sólo el daño **contra criaturas** (`[MODDAÑOCRIATURAS]` de `Balance.dat`): Mago 2,1 a 1,35; Nigromante 1,95 a 1,35; Druida 1,88 a 1,4; Clérigo 1,2 a 1,05;
Bardo 1,1 a 1. Entre jugadores no cambia nada.

Horas de caza seguida hasta el nivel 50 (`caza_seguida`, con las hachas y la espera de área ya puestas): Paladín 211, Asesino 213, Clérigo 224, Guerrero 231,
Bardo 233, Mercenario 238, Druida 240, Gladiador 240, Mago 244, Nigromante 244, Cazador 255 y Ladrón 258.

## D-637 — Espera entre dos hechizos de área

Del mismo pedido: "fijate si los hechizos en área tienen enfriamiento entre uno y otro". No tenían: sólo la espera común entre dos hechizos cualquiera.
`EsperaAreaMs=5000` en los ocho que dañan en área (8, 15, 23, 57, 63, 65, 78 y 97): después de uno hay que esperar 5 segundos para **cualquier otro** de área, y
mientras tanto se puede lanzar el resto. Empieza a contar sólo si le pegó a alguien. Los que curan en área no esperan. Cuenta también entre jugadores y sigue
corriendo si el personaje sale y vuelve a entrar. Se apaga con `espera_hechizos_area = false`.

## C-302 — La espera de los hechizos de área se ve

`PaqueteExtra::EsperaHechizos` (188, versión 44): cuánto falta y para cuáles de los hechizos del libro. Se muestra igual que en las habilidades: sombra con los
segundos en los atajos y el nombre en gris con lo que falta en la lista. El `.exe` viejo recibe el aviso por consola al intentarlo.

## D-638 — Más skins para cada arma, con su propio efecto de fondo

Pedido P-315: "busco que hagas las skins de cada arma, por ejemplo el báculo de Garveloth, que tenga distinta variedad de skins, distintos efectos de fondo, que se
muestre distinto; también noto que son muy grandes muchas veces a comparación de los personajes". Las que había se quedan.

- **376 skins nuevas** (productos 400 a 775): de dos a cinco por cada arma que se puede conseguir. Cada una es otro dibujo y no otro color: el Báculo de Garveloth
  tiene un huevo de dragón, un colmillo, un árbol que rebrota y un eclipse. 200, 300 o 400 créditos según el nivel del arma.
- **18 efectos de fondo** (llamas, escarcha, rayos, humo, plumas, hojas, sangre, estrellas, runas, burbujas, agua, almas, pétalos, engranajes, brasas, destellos,
  cristales y notas): tercer dato de `brillo` en las listas de `ao-recursos/src/aspectos.rs`, dibujados en `ao-client/src/efectos.rs`. Van detrás del personaje.
- **Tamaño**: medidas contra las armas de siempre, las skins en la mano eran entre un 20 y un 50 % más grandes. Se achicaron todas, también las que ya estaban a la
  venta y las armas de cada una de `armas_propias.py`. El dibujo es el mismo.
- Los dibujos, `tools/graficos_nuevos/variantes_pl.py` y `variantes_armas.py`. El `.exe` viejo no ve skins.

## D-639 — Los colores de una skin se compran aparte

Pedido P-315: "la skin puede tener un precio y el chroma otro precio más económico si ya adquiriste la skin, y si no el combo completo".

- Una skin viene en su color original. **Un color** sale el 25 % de su precio y **los siete**, el 75 % (`PorcentajeColor` y `PorcentajeColores` en `[INIT]` de
  `Dat/Tienda.dat`), redondeado a 5 créditos: en una de 200, 50 y 150. Se compran con la skin, en el mismo paso, o después.
- El que ya tiene alguno paga por todos sólo los que le faltan. Un conjunto suma lo de sus piezas.
- **Lo que ya se había vendido conserva los ocho colores**: al abrir el libro de créditos por primera vez con esta versión se le anotan a cada compra anterior.
- El servidor cobra y decide qué color se puede poner. Un color sin usar se devuelve dentro de las 24 horas, igual que una skin; la skin no se devuelve mientras
  tenga colores comprados aparte.
- `PaqueteExtra::ColoresTienda` (187, versión 45). Desde esa versión la tienda manda completa sólo la primera vez y después lo que cambió: con 376 productos más,
  mandarla entera en cada compra era demasiado.

## D-640 — Monturas y barcas premium, apenas más rápidas

Pedido P-316: que las monturas y barcas nuevas sean también aspectos con precio, y que algunas premium den "un leve aumento en la velocidad, no tiene que ser pay to
win".

- **Las seis que se consiguen jugando también son skins** (productos 350 a 355): Corcel de Batalla, Oso de Guerra, León Blanco, Drakar, Carabela y Fragata de Guerra, de
  300 a 500 créditos. Siguen en el establo y en la carpintería como siempre.
- **Ocho premium** (356 a 363): Pegaso, Tigre de la Tormenta, Behemot de Lava y Dragón de Hueso, a 1000 créditos; Leviatán, Galera del Sol, Barco de Hielo y Barco
  Infernal, a 800.
- **Velocidad**: a pie es 100. Montado, 120, como siempre; con una montura premium, **125**. En barca, 100; con una premium, **105**. Está en
  `ao-protocol/src/cuerpos.rs`, por el número de cuerpo, igual para el servidor y el cliente. No dan defensa ni golpe, y hay que tener una montura o una barca de
  verdad para usarlas.
- El control de velocidad (D-285) ya aceptaba hasta un 30 % montado; en barca, el paso mínimo de una premium baja de 200 a 190 ms.
- Los colores se compran aparte, como en las otras skins (D-639).

## C-303 — La tienda muestra los colores y cuánto sale cada forma de comprar

En el probador, los colores que no se tienen llevan un candado y se pueden mirar igual. Debajo hay un renglón por cada forma de comprar: la skin sola, con el color
elegido o con todos; si ya es suya, el color o los que faltan. La pregunta antes de pagar dice qué se lleva y cuánto queda.

## D-641 — Cofres de pociones en vez de pociones sueltas

Pedido P-317: "Cuando mato bichos dropean pocas potas, porque no hacemos probabilidad de drop y que sea un cofre que tenga entre 100 y 500 potas". No existe en el VB6.

- **Datos**: se sacaron las pociones roja, azul, amarilla y verde de lo que tiran 98 criaturas (150 renglones de `NPCs.dat`); el resto de lo que tiran no cambió. El cofre
  es el objeto 2089, de un tipo nuevo (`ObjType=53`), con `CofreMinimo`, `CofreMaximo`, `ConMana` y `SinMana`. Se abre con doble clic también desde el `.exe` viejo.
- **Chance por hora y no por criatura**: `[COFRE] PorHora=2` en `DropGlobal.dat`. La chance es `PorHora × horas del nivel × experiencia que cobra / experiencia que pide el
  nivel`, con las mismas horas de las que sale `Niveles.dat` (D-532). Medido con la caza de D-635: de 1,8 a 2,8 cofres por hora entre el nivel 1 y el 50.
- **Al inventario y no al piso**, como el oro (D-622). En grupo cada uno sortea con la chance dividida entre los que cobran.
- Antes de abrirlo se mira que entre lo que traería el más lleno: si no hay lugar, avisa y no lo gasta.
- Como el drop global, el sorteo no usa `Rnd`. Lo que trae, sí.
- Las cuentas y la tabla están en `docs-migracion/ACCESORIOS-Y-BOTIN.md`.

## D-642 — Montado se ve la ropa propia, y cambiarse arriba de la montura no baja a nadie

Pedido P-318: "todas las monturas quedaron extremadamente chicas y desproporcionales, también le agrega un cuerpo al personaje que no es real".

- **Paquete nuevo** (id 186, `Jinete`, sólo para el cliente 46 en adelante): qué ropa lleva el que va montado y qué skin tiene encima, con su color. Sale al montar, al
  cambiarse de ropa o de skin montado y cuando alguien lo ve por primera vez. El `.exe` viejo no lo recibe y sigue viendo la montura de siempre que más se le parece.
- **Error del VB6 corregido**: al ponerse o sacarse la ropa montado, `UserChar.Body` quedaba con el cuerpo de la ropa, y al próximo aviso los demás lo veían a pie.
- El que sale montado aparece **a pie, con su ropa**, en la lista de personajes, en la web y en la vidriera del mercado, que dibujan el cuerpo y la cabeza sueltos. Lo guardado no
  cambia: al entrar sigue arriba de la montura.
- No cambia la velocidad, la defensa ni el golpe.

## C-304 — El personaje va sentado en la montura

- Las doce monturas nuestras (tres que se consiguen, cinco skins y cuatro premium) se dibujaron de nuevo **sin jinete** y entre un 25 y un 40 % más grandes: de 82 a 119 puntos
  de largo, contra 82 a 95 de las del juego. Las de razas bajas miden el 88 % (antes, el 84 %).
- El cliente arma al que va arriba (`ao-client/src/montado.rs`): el torso, la cabeza, el casco y el escudo suben a la silla. De frente el animal le tapa las piernas, de
  espaldas se corta en la cadera y de costado cada fila de la pierna se corre hacia adelante, así dobla la rodilla. Sirve con cualquier ropa, también con las skins.
- A qué altura está la silla lo dice `silla N=norte,este,sur,oeste` en `cliente-editado/monturas.txt`. Una montura sin ese renglón trae su jinete dibujado: son las clásicas,
  que no cambian.
- El probador de la tienda sienta al propio personaje, también si la abre montado, y achica las que tienen alas para que entren.
- Invisible, o detrás de un árbol, el personaje se dibuja con transparencia: ahí no se pone lo que el animal tapa, porque se vería a través.

## D-643 — El Cofre de Pociones usaba el gráfico de una armadura

El ícono del Cofre de Pociones (D-641) salió con el gráfico 32714, que era la caminata hacia el oeste de la Armadura de Placas Completa +2 (Bajos): con esa ropa, un gnomo o
un enano se veía como un cofre al ir para ese lado. El programa que escribe el ícono borraba el renglón que ya tenía ese número. La caminata volvió y el cofre usa el 17499.
Ahora el programa se niega a pisar un número ajeno, y una prueba (`los_graficos_de_d415_entran_en_el_cliente`) mira que cada ropa nueva camine.

## D-644 — El Cofre de Reliquias y sus 28 armas

Pedido P-319: "Faltarían cofres también que droppeen armas que solo se consiguen mediante cofres, esas sí suelen ser buenas, tienen mejoras de velocidad de ataque o
potenciadores buenos". No existe en el VB6.

- **El cofre** (objeto 2090, `Reliquias=` con la lista) cae con la cuenta del de pociones (D-641), uno cada 25 horas de caza: `[RELIQUIAS] PorHora=0.04`. Va al inventario, en grupo
  cada uno tiene su sorteo y lo puede vender. Al abrirlo da un arma de la clase de quien lo abre, del escalón más alto que alcanza (30, 40 o 50), y se enteran todos.
- Se decide **al abrirlo y no al caer**: el mismo cofre vale algo para cualquiera, y uno de nivel bajo lo puede guardar. Las clases de trabajo no lo abren.
- **Potenciadores** (`Potenciador=nombre,cuánto`, `ao-game/src/potenciadores.rs`): velocidad, robo de vida, perforar, daño a criaturas y ahorro de maná. Uno por arma. La
  velocidad pasa por los mismos intervalos que la clase, así que el control de velocidad y el cliente la conocen. El robo de vida y el daño a criaturas no sirven contra jefes.
- **Medido** contra la mejor arma de tienda o fabricada del mismo nivel: casi todas ganan entre 45 y 65 de cada 100 duelos iguales. Con más, la que decidiría es el arma.
- El golpe en área de las dos hachas es el de siempre (35 %).
- Están en la Guía de mi clase, en la wiki y en el editor de datos. En el Battle no aparecen: su tienda es aparte.
- La tabla, el método y cómo sumar una están en `docs-migracion/RELIQUIAS.md`.

## D-645 — Revisión general: 25 errores corregidos en el servidor

Una revisión del código por partes (cuentas, comercio y correo, pelea, mundo y Battle), con cada hallazgo comprobado por separado. Lo que cambió:

**Cuentas**
- Un personaje nuevo no puede tener espacios en las puntas ni dobles en el nombre, ni letras fuera del alfabeto inglés: el nombre se leía distinto en la cuenta que en su archivo.
  Al prender, el servidor saca de las cuentas los que hubiera, aparta sus archivos en `Borrados/` y avisa si un personaje figura en dos cuentas (`PersonajesBorrados.log`, "REVISAR").
- Una IP puede tener diez conexiones abiertas sin jugar, y sin entrar a la cuenta la conexión se corta a los minutos aunque mande mensajes.
- Las contraseñas que se comprueban en el hilo del juego (borrar un personaje, cambiarla) van hasta tres cada diez segundos por cuenta.
- Con los intentos de un código gastados, pedir otro avisa que hay que esperar un minuto. Antes contestaba "te lo mandamos" sin mandarlo.
- Un personaje nuevo, o uno que se cambia el nombre, no hereda el correo de uno viejo que se llamaba así. Borrar uno saca también su solicitud a un clan, y no se puede si tiene algo en subasta.

**Oro y objetos**
- En el comercio entre jugadores se anota qué objeto se ofreció: si en esa casilla hay otro al aceptar, se cancela.
- Una carta del sistema con un objeto u oro entra siempre, aunque la casilla esté llena; antes se perdía. Los avisos sin nada adentro son hasta cinco por remitente.
- Lo que sale del personaje hacia el correo, la casa de subastas o una transferencia se guarda en el momento: un corte no lo duplica ni lo pierde.
- En el comercio, una transferencia o un duelo se guardan los dos personajes a la vez. En medio de un duelo o anotado en un torneo se guarda con lo que apostó.
- No se transfiere oro a un personaje que está a la venta. Al apagar el servidor en medio de un duelo, cada uno recupera su apuesta.

**Pelea**
- Las mascotas tienen las protecciones de su dueño: no se atacan las de alguien del mismo bando, ni en zona segura, ni las de uno de nivel bajo. En una sala de duelo, sí.
  Atacar la de un enemigo no convierte a nadie en criminal. En el VB6 no había bandos y esa regla era la de ciudadanos y criminales.
- Un hechizo que mata a una criatura no le deja el veneno o la parálisis a la que nace en su lugar.

**Clanes, Battle y lo demás**
- Si el líder falta 30 días, el mando pasa al primero que sí juega; antes podía ir y venir entre dos ausentes. El Segundo también ofrece la paz y la alianza, como dice la guía.
- En el Battle, el nombre no se cambia ni se borra el personaje con una partida sin terminar, y un silencio sigue al nombre nuevo. El chat de voz del clan ahora es el del clan de Battle.
- El tutorial se abre también para quien nace fuera de un mapa de novatos.
- Un pedido de amistad o casamiento a la misma persona espera dos minutos, y diez segundos entre uno y otro: abren una ventana en la pantalla del otro.
- En Orac se entra a ocho mercaderes que estaban detrás de cuatro puertas con llave (`mapa180.csm`): subastas, general, los dos intendentes del Caos, los dos de magia, el
  carpintero y el minero. Las llaves no las vendía nadie. `tools/ciudades_orden.py` y la prueba
  daban por buenos los pisos de arriba, a los que sólo se llegaba por esas puertas.

## C-305 — El cliente nuevo no queda reconectando si lo rechazan

- Si el servidor no deja entrar a la cuenta (contraseña cambiada, código, límite), vuelve a la pantalla de entrada con el motivo. Antes reintentaba para siempre.
- Lo que pregunta otro jugador (amistad, casamiento) sale en un cartel chico arriba de la vista, como la invitación a un grupo, y se sigue jugando. Era una ventana: en medio
  de una pelea no dejaba caminar ni tomar pociones hasta contestarla.
- Si el servidor cierra sin decir nada (dos conexiones en el mismo segundo), prueba una vez más después de un segundo.
- La consola se queda en el renglón que se está leyendo cuando llegan mensajes nuevos.
- Un susurro con un espacio especial en el nombre no cierra el juego.
- Ver si el servidor está prendido ya no cuenta como una conexión.

## D-646 — Revisión general, segunda vuelta: 24 errores en el servidor y los datos

Lo que la primera (D-645) no había mirado: tienda y mercado, oficios y misiones, jefes y criaturas, y las guías contra lo que hace el juego.

**Tienda, mercado y oro**
- Una compra no se devuelve si otra posterior salió más barata por ella (un conjunto, o todos los colores): primero va esa otra. Se compara por orden de compra.
- El mercado no entrega un objeto a un personaje que ya no es de esa cuenta: la venta queda aprobada y se elige otro. Esa venta no traba al personaje en su cuenta nueva.
- `guardar_ahora` escribe siempre la apuesta de un duelo y la inscripción de un torneo, y dónde estaba el personaje. Antes lo hacía sólo una parte de los guardados.
- Los primeros personajes de cada cuenta, tantos como puede tener (10), empiezan con todo el oro (39.700) y 300 pociones. Los que se crean después, y desde el undécimo por día y por
  conexión, con 1.000 y 50. La cuenta anota cuántos lleva en `[PJS] Nacidos`; borrar uno no lo descuenta. `World::comienzo_completo`.

**Oficios y misiones**
- `HerreroConstruirItem` y `CarpinteroConstruirItem` aplican el mismo tope por clase con que la ventana arma la lista (`ModHerreria`, `ModCarpinteria`). El VB6 sólo lo aplicaba
  a la lista: con otro cliente, un Guerrero con 100 de herrería fabricaba todo.
- El alquimista ya no prepara la Poción de Metamorfosis (649) ni el Portal (895): gastaban cientos de raíces y no hacen nada al usarlos. `ObjDruida.dat` queda en 7.
- La misión 6 pide serpientes en vez de gallinas salvajes, que están sólo en el Newbie Dungeon: el que pasaba a nivel 13 con la misión a medias no podía volver a entrar a terminarla.
- El premio de un paso del tutorial que no entra en el inventario queda en el piso. Se perdía.

**Jefes y criaturas**
- `ReSpawn=1` quiere decir que no vuelve. Once criaturas comunes lo tenían (333 en los mapas, casi todas del inframundo) y morían una sola vez hasta reiniciar. `revisar_datos.py` lo mira.
- Las que vuelven en un lugar al azar vuelven a donde se puede llegar. El VB6 no lo miraba, y en `Arroyo de Nix` y `Montes del Silencio` hay recintos sin puerta. `alcance.rs`
  calcula al prender, desde las ciudades y los puertos, hasta dónde se llega; una puerta con llave no cuenta como paso. Ocho criaturas que empezaban encerradas se mudaron (`mapa26.csm`, `mapa782.csm`).
- El Leviatán vuelve siempre en el agua. Cuatro de cada diez veces quedaba clavado en la costa.
- El Gran Dragón Azul tira los hechizos de los otros dragones (36 y 25). Desde un barco se lo podía atacar sin que contestara.
- `Veneno` de 1 a 5 es la fuerza, como en los hechizos (D-291). El VB6 sólo envenenaba con 1, y las arañas, las Medusas o la Tejedora tienen de 2 a 4. El Escorpión, que es de
  nivel 5, baja a 1. El golpe que mata no deja envenenado al muerto, y al revivir se limpia.
- Los cuatro jefes que tenían `ReSpawn=1` ya no lo tienen: con `ReapareceMin` alcanza. Un jefe que trae un GM sin pedir que vuelva no vuelve. Reaparecía para siempre en cualquier lugar de ese mapa, con aviso a todos.

**Lo que decía mal**
- Guías: horas hasta los niveles 5 y 12, el oro de los que nacen en Rinkel, con qué herramienta trabaja el sastre, dónde está el oro del Dungeon Fârzhé, a qué nivel se llega
  a 90 de Liderazgo y qué muertes no dan méritos.
- `/AYUDA`, el Subastador y `/OFERTAR`: se oferta desde `/SUBASTA`, y el correo es frente a un banquero. Las Boleadoras dicen cuánto frenan a un jugador y cuánto a una criatura.

## C-306 — Textos del cliente que no coincidían

- Los botones de seguro y de combate dicen la tecla que está puesta en Controles; decían siempre X, Fin y C.
- Al pasar a renegado avisa cuánto cuesta volver, en vez de "no se puede deshacer".
- La ventana de voz manda a la solapa Controles, que es la que existe.

## D-647 — Revisión general, tercera vuelta: textos, clanes y facciones, mascotas, y respaldos

**Objetos y hechizos que no hacían lo que dicen**
- La Poción de Invisibilidad (1096) manda `SetInvisible`, como el hechizo, y sigue sus reglas (mapas sin invisibilidad, saliendo). El VB6 sólo ponía la marca: "Pasa de Mapa".
- El Pendiente del Sacrificio (1081) vale también hasta el nivel 12 y para el Mercenario que navegó en Galeón, y se rompe en vez de caer al piso. El oro se cae como siempre.
- La Lanza (656) y la Lanza +1 (742) dejan de ser arrojadizas (`subtipo=5`): con `Alcance=2` (D-595) tenían las dos cosas, y con un arma arrojadiza no se puede pegar.
  Golpe 5-8 y 7-10 (eran 9-13 y 10-14): como las otras armas largas, un poco menos que las de su nivel. Por 30 de oro le ganaban a las de nivel 9. El precio no cambia,
  porque quien tenga una pila la vendería más cara. La +1 tiene su dibujo en la mano (`armas_propias.py`).
- El Carro de Minería (880, `EfectoMagico=12`) conserva al morir `CuantoAumento` por ciento de los minerales, que es lo que dice el comentario de su dato. Ni el VB6 ni el
  servidor lo leían y se vendía igual.
- El carpintero ya no hace las flechas 1083, 1084 y 1085: su efecto estaba sólo en `SubTipo`, que nadie lee, y pegaban 1-3. Programarlas de verdad queda para cuando se pida.
- Textos: 68 y 70 decían "deshabilitado", 72 prometía no fallar, 99 prometía quitar la invisibilidad, y 79 y su pergamino, revivir mascotas. La ficha de los hechizos de área
  dice `2r+1` casillas por lado, con el mismo radio que usa el hechizo (`Hechizo::radio_de_area`).

**Clanes y facciones**
- `/CERRARCLAN` con `clanes_con_roles`: el cliente nuevo abre la ventana y el viejo pasa por las reglas de disolver (`clan_cerrar`). Borraba el clan con el oro y la bóveda adentro.
- El tope diario de la bóveda cuenta de a uno lo que no tiene precio, salvo flechas y pociones (también las de alquimia). Una gema valía 0 y entraba en la cuenta de a cien.
- `/NOREAL` y `/NOCAOS` a un conectado escriben la prohibición, lo dejan ciudadano o renegado y miran que sea de ese ejército.
- `[FACCIONES] RecompensasDadas` anota qué equipo de rango se entregó. Se empieza de nuevo al dejar el ejército. A los soldados de antes les cuenta, al entrar, lo que ya tienen.
- Irse o ser expulsado con el escudo de rango puesto lo saca por su lugar. Por el número del objeto (R-028) daba error 6: cortaba la conexión y dejaba el equipo.
- Fundar con el nombre de un clan disuelto dice que ese nombre fue de un clan que ya no existe.

**Mascotas, familiares y estados**
- Terminada la pelea con un jugador, `restore_old_movement` devuelve la mascota a seguir al dueño. Al desconectarse el agresor se borra de `attacked_by`: atacaba al que ocupaba su lugar.
- `warp_mascotas` sin tierra cerca guarda la mascota: vuelve al bajar del barco (`mascotas_a_tierra`) o en el mapa siguiente.
- Provocar pone al familiar primero en `foco` (D-621), que al turno siguiente volvía a elegir al dueño.
- Trabajo continuo: un clic con la energía en cero avisa y no cuenta como trabajo. Cada intento frenaba la recuperación.
- Terminar de invocar rompe la invisibilidad común (D-426). La pelea de torneo cura todos los estados (D-195). Al morir se mandan `Fuerza` y `Agilidad`.

**Respaldos y despliegue**
- `coverao-backup.sh`: tar sale con 1 si un archivo cambia mientras lo lee, y con `set -e` se perdía el respaldo de ese día. Los viejos se borran sólo si el de hoy salió bien.
- Si falta `creditos.db` y está `Dat/creditos-copia.db`, el libro empieza desde la copia, también con la tienda apagada. Al recuperar un respaldo se empezaba con uno vacío, que al segundo pisaba la copia.
- El despliegue deja los archivos del parche anterior hasta el siguiente: a quien lo estaba bajando le desaparecían.

## C-307 — El actualizador con cortes y con dos juegos abiertos

- Lo bajado para una versión que no se llegó a instalar se aprovecha en la siguiente si el archivo es el mismo.
- `actualizando.lock`: un solo juego por vez actualiza la carpeta. El segundo deshacía lo que el primero estaba instalando.
- Si el `.exe.old` está en uso, el programa viejo va a `.old2` y la actualización sigue.
- Hacer clic para trabajar sin energía lo avisa en el momento, sin mandar nada.

## D-648 — Cuarta revisión general: chat, salas, torneos, subastas y comandos de GM

Buscada en grupos y subastas, duelos y torneos, comandos de GM y editores, y ventanas del cliente: 25 errores comprobados.

**Peleas**
- `check_for_same_name` ponía `salir = 1`: entrar otra vez con la misma cuenta sacaba al personaje de una pelea en 1 s. En combate sale como con `/SALIR`: a la vista y con la espera de D-437, sin cortar ni reiniciar la que ya corre.
- `/DUELO`, `/DEATH` y `/RETAR` no andan hasta 10 s después de un golpe, como la runa (D-425).
- `resucitando` y `resucitar_completo` se limpian al dejar el lugar y al morir: los heredaba el que entraba después.
- `destino_warp_valido` busca la baldosa de al lado si hay otro jugador (`posiciones_validas`). Quedaban los dos en la misma y uno desaparecía para los demás.
- `encarcelar` termina el reto, la pelea de torneo y la sala: se salía de la cárcel con `/SALIRDEATH`.

**Torneos y subastas**
- `llamar_pelea` saca de la sala a los que entraron con `/DUELO`, solos o peleando: no tiene límite de tiempo. Un reto en curso se sigue esperando (D-197).
- El apagado cancela el torneo y devuelve y guarda las inscripciones, también si ya había empezado.
- Subir la oferta propia, o comprar ya yendo primero, cuesta la diferencia. Se cobraba entero y le llegaba "Superaron tu oferta".

**Chat**
- `talk_gritar` pasaba el usuario donde va el mapa, igual que el VB6 (Modulo_UsUaRiOs.bas:1687): el grito salía en otro mapa. Va al área y, por la consola, al resto del mapa, cada 3 s y con el silencio de los GMs.
- El prefijo `;` (`Talk` 3) pasa por `chat_global` (D-175): se salteaba el silencio de los GMs, el nivel, la espera y el registro.

**Comandos de GM y editor de datos**
- `/ANAME` usa el cambio de nombre de la tienda (`renombrar_personaje`). Copiaba el personaje, baneaba el viejo y no tocaba la cuenta: el jugador lo perdía. Al staff no, y en el Battle va `/CAMBIARNOMBRE`. Un torneo abierto sigue al nombre nuevo.
- `/APASS` y `/AEMAIL` dicen que eso es de la cuenta. Escribían el charfile, que no se usa para entrar.
- `/CI` avisa la cantidad de verdad, y el panel y la guía dicen que cae al piso.
- Publicar pide la línea para Novedades o marcar que no se nota: sin eso el pipeline no desplegaba (D-560). Corre también `revisar_al_dia.py`, sube las guías corregidas con los datos, no deja pasar un commit pendiente sin contar y no sube los `.bak` del editor.
- El nombre y la contraseña de una cuenta, hasta 30 letras: la entrada no deja escribir más.

## C-308 — Ventanas y comandos que no hacían lo que decían

- Susurrar sin tener a la persona a la vista avisa, y el botón de Amigos se apaga.
- El tutorial se limpia al cambiar de personaje.
- Los macros con auto-usar leen también las ranuras de equipo (`casilla`), una vez por apretada para la barca, la montura y la runa.
- En la interfaz nueva, subir y bajar hechizos cambia la lista (`mover_hechizo`).
- Los rechazos del cambio de contraseña se reconocen todos, y `/CONTRASEÑA` actualiza la guardada.
- Opciones se abre con lo que se cambió por tecla o comando.
- Panel de GM: "Ir" y "Borrar" de los pedidos de ayuda sacan bien el nombre, y `/BANIP` y `/TELEP` andan con nombres con espacios.
- Textos de la casa de subastas: la solapa se llama Vender y el correo se abre frente a un banquero.

## D-649 — Las flechas envenenante, incendiaria y paralizante hacen lo que dicen

Pedido del dueño (P-322): "las paralizantes tiene 30% de chances de paralizar, las enevenenantes envenenan y las incendiarias queman, un efecto
prolongado durante 3 segundos y supone que sean 30 de daño por segundo". Reemplaza lo que decía D-647 de estas tres: vuelven al carpintero con el
costo del original (15, 20 y 390 de madera).

- Datos nuevos de una flecha (`ao-data/src/objs.rs`): `Envenena` 1 a 5, `Quema` vida por segundo, `Paraliza=1`, `ProbEfecto` de cada 100 que aciertan
  (sin el dato, todas) y `DuracionEfecto` en milisegundos. El VB6 las distinguía sólo por `SubTipo`, que no lee.
- `ao-game/src/flechas.rs`, con `[compat] flechas_con_efecto`. Sale sólo si la flecha acertó y el otro quedó vivo.
- **Envenenante** (1083): veneno de fuerza 2, el del hechizo Envenenar. En una criatura, la parte que va por su vida tiene tope
  (`VENENO_DE_FLECHA_TOPE`, unos 30 por segundo en total): sin él, una flecha cada medio minuto le sacaba 135 por segundo a una de 40.500 de vida y el
  Cazador subía el doble de rápido desde el nivel 40. El veneno de los hechizos queda como estaba.
- **Incendiaria** (1084): 30 por segundo durante 3 segundos, sin restar armadura. Otra flecha empieza la cuenta de nuevo, no la suma. La muerte y la
  experiencia son del que tiró. Se apaga si uno de los dos muere, sale del juego, cambia de mapa, o entra o sale de una arena. Al que se hizo invisible le
  sigue sacando vida, pero no se ve.
- **Paralizante** (1085): 30 %. A una criatura la paraliza 4 segundos; a un jugador lo inmoviliza (D-523), con la pausa y la diferencia de nivel de las demás
  parálisis. A los jefes, 3 segundos por minuto (D-593). A los inmunes, nada.
- La espera entre dos parálisis de una criatura (`golpe_paraliza_hasta`) la heredaba la que nacía en su lugar. Pasaba también con los nudillos.
- Medido con el Cazador (`MATRIZ_FLECHA`, `MATRIZ_SOLO`), en miles de experiencia por hora a nivel 25/30/40/50: común 658/808/1364/2484, incendiaria
  781/1044/1466/2532, paralizante 571/726/1240/2192. En duelos, a nivel 50 con pociones gana 89, 91 y 85 de cada 100.
- El banco de pruebas (`caza_seguida`) le daba 500 flechas al arquero para toda la medición. A nivel 35 se quedaba sin ninguna y daba 0.

## D-650 — Fundar un clan pide nivel 40

Pedido del dueño (P-321): "el clan se debe fundar cuando SOS facción y para ser facción precisas lvl 40". `Dat/Clanes.dat`, `Nivel=40` (era 25), como
CoverAO V0.9 e Imperium Clásico. Estar en un ejército ya se pedía (`clanes_de_faccion`). El Liderazgo sigue en 90, que se alcanza en el nivel 36.
Los clanes que ya existen no cambian. El nivel para entrar a cada ejército no se tocó: 25 la Sagrada Orden y la Milicia, 40 el Caos.

## D-651 — A los tres ejércitos se entra desde el nivel 40

Pedido del dueño (P-323): "si lo subo, los tres quedan en 40 […] Si". El VB6 pedía 25 en la Armada y la Milicia (`ModFacciones.bas:102`, `:172`) y 40 en
el Caos. Opción nueva `[compat] nivel_enlistarse`: 40 en el servidor, 25 si no está la opción en el mundo de las pruebas del original. El que ya estaba
adentro conserva todo, con el nivel que tenga; las muertes de antes de los 40 cuentan. Los rangos que pedían menos de 40 quedan sin efecto en ese dato.
El que entró antes y todavía no llega a 40 confirma con un segundo `/RETIRAR`: si se va no puede volver hasta tenerlo. Como a un clan entran sólo los de su
ejército (D-612), en la práctica también es desde el 40 (hasta D-665).

## D-652 — Fundar un clan cuesta 30.000.000 de oro

Pedido del dueño (P-324): "deberia ser algo juntable entre 3 y 5 personas. No se si 5 millones quizas sea muy facil". `Dat/Clanes.dat`, `Oro=30000000`
(era 5.000.000). Con lo que mide `tools/economia.py`, un personaje de nivel 40 lleva ahorrados unos 40 millones y junta unos 0,6 por hora: entre cinco
son 6 millones cada uno (unas 10 horas de caza) y entre tres 10 millones (unas 17); solo, unas 50 horas. Se junta con `/TRANSFERIR`.

## D-653 — La Flecha Paralizante dura 15 segundos y cuesta 40 de madera

Pedido del dueño (P-325). Reemplaza los 4 segundos y los 390 de madera de D-649. `Madera=40`, `DuracionEfecto=15000`.

- A una criatura: no se mueve ni ataca. A los jefes, 3 segundos por minuto, como siempre (D-593).
- A un jugador: "suele permitirles moverse y lanzar hechizos". Queda inmovilizado (D-523): no camina, pero gira, pega, toma pociones y lanza hechizos.
  La diferencia de nivel lo acorta y al soltarse tiene la pausa de las demás parálisis. El aviso al que la recibe lo dice.
- Duelos del Cazador contra todas las clases (`MATRIZ_FLECHA`, 20 por rival), porcentaje que gana sin y con pociones: nivel 30, 79 y 80; nivel 40, 88 y
  91; nivel 50, 85 y 89. Con la flecha común a nivel 50 gana 89: la de 15 segundos no lo desbalancea, porque pega menos.

- Los 2 segundos sin que otro golpe paralice (nudillos, orbe y flecha, D-411) corren desde que se suelta. Contaban desde el final de la parálisis entera: el
  que se la sacaba con Remover quedaba a salvo de otra flecha hasta 17 segundos.
- El que se desconecta paralizado vuelve con lo que le faltaba, y si podía girar y pegar sigue pudiendo (`[MODOS] Paralisis`). El VB6 le ponía la parálisis
  entera (20 s) y la dura.

## D-654 — El personaje nuevo aparece siempre en la lista de la cuenta

Reporte del dueño (P-329): "cuando creo un personaje y despues salgo todavia no se refresca y no aparece". Creando uno de cada clase y raza y saliendo con
`/SALIR`, en las pruebas y con el cliente de verdad, aparece siempre; no se reprodujo tal cual. Se cerraron los tres caminos por los que podía faltar:

- La lista muestra de a 10 y volvía a la primera página: con más de 10 personajes el nuevo queda en la segunda y no se ve. Ahora queda elegido el último con
  el que se jugó, en su página.
- `WriteAddPj` tiraba el personaje entero si el dibujo del arma, el casco o el escudo no entraba en un byte. Se muestra sin ese dibujo. Lo que igual falle
  queda como aviso en el registro del servidor.
- El nombre de la cuenta se usaba como se había escrito al entrar; ahora se normaliza (`UCase`, sin espacios en las puntas) también al crear y al entrar.

Al cliente nuevo la lista le llega pegada a la salida: la espera de un segundo (D-065) es sólo para el `Hunter AO.exe`.

## C-309 — El lanzador

Pedido del dueño (P-326), con una captura de la pantalla de actualización y otra del lanzador de Imperium: "queda muy feo esto […] no podemos armar algo
mas lindo y prolijo". Reemplaza la pantalla de C-283.

- `ao-client/src/lanzador.rs` dibuja en toda la ventana (`visible`), no en el recuadro de 800×600: el castillo, las novedades en tarjetas, y abajo qué se
  hace, cuánto falta y Jugar. `actualizar.rs` lleva la búsqueda. Todo lo que muestra está incrustado: en Windows un archivo abierto no se reemplaza.
- Al terminar espera a que se toque Jugar o Enter; con `[juego] entrar_directo` pasa solo si está al día. Si falló, lo dice y deja reintentar o entrar.
- Reparar y Crear cuenta andan desde ahí. `--reparar` ya no se arrastra al reabrir.
- Las novedades se parten en `### Título <!-- dibujo -->` dentro de cada día. Un cliente viejo saltea esos renglones y muestra la lista seguida.
  `novedades-vistas.txt`, al lado del programa, guarda las que había al tocar Jugar: lo nuevo sigue marcado después de que el juego se reabre.
- Dibujos: `tools/graficos_nuevos/lanzador.py`, escenas del juego (orden `escena` de `bench.rs`). El castillo sin letras sale de las dos pinturas originales
  (`assets/clasica/logo/rehacer_logo.py`), y de ahí también los fondos del inicio de sesión y de la cuenta, que tenían manchas detrás del logo.
- La ventana se achica sin deformarse y se centra si no entra en el monitor: la del reporte se cortaba abajo. `pantalla::poner_tamano` es el único lugar que
  da el tamaño (al abrir, al salir de la pantalla completa y desde Opciones) y cuenta la escala de Windows. Con "completa sin bordes" el lanzador ya sale así.
- Con dos juegos abiertos, si el otro instaló la versión nueva, éste se vuelve a abrir al tocar Jugar. Las opciones se guardan sin pisar lo del otro.
- Con "Buscar actualizaciones" apagado el lanzador se ve igual, sin buscar. Sin sincronizar con la pantalla dibuja 60 cuadros por segundo como mucho, y
  minimizado, 10.
- El inicio de sesión y la cuenta llevan la pintura a los costados en vez de franjas negras.
- `COVERAO_DEMO_LANZADOR=buscando|comparando|bajando|listo|apagado|fallo|sinred` muestra cada etapa sin servidor.

## C-310 — Cambiar personaje, carteles en el chat y el nivel de `/MOD`

- "Volver a la cuenta" se llama "Cambiar personaje" (P-330).
- `ShowSignal` escribe "El cartel dice: ..." en el chat, que se ve en Todo (P-334: "yo ni abriria un modal, pondria el texto en el chat TODO nomas"). El VB6
  dibujaba una tabla de madera sobre el mundo. Con varios clics seguidos sale una vez.
- `/MOD` nivel (P-331) llegaba a 255 porque el campo es un byte. El panel ofrece hasta 60, el tope del servidor (D-450), y explica que cambia sólo el número: la
  vida, el maná y el golpe no se recalculan, como en el VB6. Para subir como jugando está la opción de experiencia.

## D-655 — Las criaturas buscan el camino (`[compat] caminan_bien`)

Reporte del dueño (P-333): "¿arreglaste el movimiento de los npcs? Habiamos hablado algo de hacerlo al estilo imitando un user, pero me parece que quedo mal,
a veces se bugea". D-536, D-537, D-593 y D-621 cambiaron a quién atacan y sus costumbres; el paso seguía siendo el `FindDirection` del VB6, que mira una baldosa
adelante, no se mueve si la del este del objetivo está ocupada (R-041) y para ir al norte pregunta por la del sur.

- `ao-game/src/pasos.rs`: cada paso sale de buscar el camino más corto hasta quedar al lado, con las reglas de `MoveNPCChar` (agua, tierra, techos, fantasmas). Busca
  hasta 8 baldosas más allá del objetivo y 24 como mucho. Si otra criatura tapa el paso y el rodeo es de más de 8, espera detrás.
- En cada turno pega o camina, y mira al que le pega. Si algo que puede atacar le cierra el camino, le pega a eso.
- Las que guardan distancia (D-537) eligen hacia dónde hay lugar mirando 5 pasos, sin salir de la vista del rival. Contra la Orbe de Inhibición se acercan a pegar.
- Los guardias vuelven a su puesto exacto. El familiar da su segundo paso medio turno después (190 ms), no en el mismo instante.
- Si para llegar tiene que dar la vuelta a una pared y perderlo de vista, no se lo olvida: hasta 24 pasos y 10 segundos, sin tirarle hechizos mientras no lo ve. Si la
  vuelta es más larga, se queda en lo más cerca desde donde lo ve. La que huye con poca vida sí se va de la vista.
- Prueba: 300 casos al azar en los mapas del juego; llegan los 300. Con rodeos de verdad (86 en 15 mapas) llegan todos los de hasta 24 pasos y ninguna se va de la pelea.
  Con `caminan_bien = false` queda el paso del VB6.

## C-311 — El paso de los demás dura lo que tarda en llegar el siguiente

El cliente movía a todos a la velocidad del jugador: una criatura que camina cada 380 ms llegaba en 222, frenaba y volvía a arrancar en cada baldosa.
`ao-client/src/andar.rs` mide cada cuánto da los pasos cada uno y los estira hasta el siguiente; lo que sobra de un cuadro pasa al otro. Las piernas no vuelven a
empezar en cada baldosa. El personaje propio se dibuja aunque el servidor haya puesto a otro en su lugar.

Como el dibujo viene más atrás que el servidor, un hechizo, una flecha o el clic derecho sobre alguien que camina van a la baldosa donde está de verdad
(`Mundo::blanco_en`). Y al cruzar un portal en medio de un paso la cámara ya no queda corrida una baldosa.

## C-312 — El arma se ve adelante de su brillo

P-327: "me gustan los efectos sobre los baculos, pero que tenga el borde recontra brilloso arruina el baculo, lo deja como en segundo plano". El efecto se dibuja detrás
del personaje entero, junto al arma queda un filo muy tenue, y encima sólo pasa el reflejo. Vale para todas las armas, a pie, montado y en la tienda.

## C-313 — Las skins de ropa se tiñen enteras

P-328: "la tunica del bosque cambia de color solo la parte de abajo. Debe suceder con otras tambien esto". La zona se elegía por grupos de color y dejaba afuera las
sombras y los bordados del mismo tono. Se revisaron las 18 ropas y los 20 cascos en los ocho colores; cambian 11 ropas y tres sombreros.

- `tintes.json`: `"familia": true` suma lo que tiene el mismo tono que lo elegido, y `"tambien"` agrega grupos con su propia caja. El oro, el acero, el cuero y la piel no.
- En la ropa el color pedido va en la tela más común y la luz es menos clara (`tinte::pintar`): el rojo de una tela blanca salía salmón. En `tintes.txt` esas imágenes
  llevan un asterisco. Las armas y las monturas no cambian.
- `tintes.py --revisar` falla si queda sin teñir más del 5 % del color de una ropa, salvo que la regla diga por qué.
- La esclavina blanca del Cardenal toma el color, igual que el velo del Espíritu y la mortaja del Rey Liche.

## D-656 — Manuales de experiencia en la Tienda Legión

Pedido del dueño (P-332): "en la tienda tiene que haber manuales de bonus de experiencia, tienen que salir caros porque la idea es que sea progresivo, maximo 25%
extra". Cambia lo que decía el plan premium (M6: nada de experiencia multiplicada).

- Tres, de 10 horas cada uno: +10 % a 300 créditos, +15 % a 500 y +25 % a 1.000 (`Tipo=Manual` en `Dat/Tienda.dat`, productos 776 a 778; `ao-game/src/manuales.rs`).
- El tiempo corre sólo cazando: cada vez que una criatura da experiencia sigue un minuto más. Parado en la ciudad, trabajando o desconectado no corre.
- Suma sobre lo que cobra ese personaje de una criatura, solo o en grupo. No cambia la parte de los compañeros, ni las misiones, ni la chance de un cofre. En el
  Battle y en el nivel máximo no se vende.
- No se suman: corre el mejor y los demás esperan. De cada uno se juntan hasta 30 horas. Son del personaje y no se devuelven. Uno cobrado que no llegó a
  aplicarse se da al entrar, y hasta entonces ese personaje no se puede vender.
- Usándolos siempre, de las 245 horas hasta el 50 se ahorran 22 (23 manuales, 6.900 créditos), 32 (22, 11.000) o 49 (20, 20.000).

## D-657 — Las monturas van por niveles

Pedido del dueño (P-335): "las monturas reforzadas deberian ser mas rapidas y con un poco de defensa a diferencia de la simple. Esta todo igual". La defensa ya subía
pero no se veía en ningún lado, y todas corrían lo mismo. Son tres niveles, como las barcas: común (120 % de lo que se camina), reforzada (125) y de guerra (130). La
tabla está en `ao-protocol/src/cuerpos.rs`, por número de cuerpo, y la usan el servidor y el cliente. Todo el sistema: `docs-migracion/MONTURAS.md`.

- El control de velocidad (D-285) le cobra a cada paso lo que corre esa montura, con el mismo 11 % de margen que a pie. Antes dejaba ir con cualquiera al ritmo de 130.
- Las skins premium (D-640) corren 125 o 2 más que la montura de verdad: nunca la frenan. Es lo que se paga y es menos que pasar de nivel jugando.
- Velocidad, defensa y para quién es se ven en la ventana del objeto y en la wiki.
- `revisar_datos.py` da error si una montura no está en la tabla o si una que pide más nivel corre o defiende menos.
- Quien da en un comercio la montura en la que va se baja. Antes quedaba montado en nada y al volver a entrar no le hacían daño los golpes; al que quedó guardado así se
  lo baja al entrar.
- El cliente ya no dice que las cuatro Montura Reforzada son de pocas clases: con `ClaseTipo` la lista de clases no cuenta.
- El `.exe` viejo no conoce la tabla: camina a su ritmo y ve la montura clásica que más se parece.

## D-658 — Los huargos son de los orcos

El Huargo y el Huargo Reforzado decían "(Orcos)" pero la lista de clases del VB6 los dejaba sólo al Guerrero, de cualquier raza. En V0.9 eran de los orcos de cualquier
clase. Ahora `RazaTipo=3` es "sólo orcos"; pueden seguir usando los caballos.

- A quien ya tiene uno y no es orco se le cambia por la montura del mismo precio (`OtraRaza` en `obj.dat`) al usarlo o al entrar montado, con un aviso. Sirve también
  para lo que está en la bóveda.
- Las cuatro Montura Reforzada decían "Mágicos" y "Guerreros", y las usa cualquier clase: se llaman Blanca y Acorazada, por su dibujo.

## D-659 — Cuatro monturas para conseguir jugando y cinco skins

"Las monturas nuevas deberian ser items, no skins. Tenes que tener ambos, completamente nuevos." Dibujos de PixelLab, sin jinete (D-642), con ocho pasos por rumbo.

- Objetos: Jabalí Acorazado (2119, enanos y gnomos, nivel 20) y Huargo de Guerra (2120, orcos, nivel 28), en los establos; Unicornio (1351 y 2121, nivel 34, 10 de
  resistencia mágica), 2 % de Garveloth; Guiverno (2122 y 2123, nivel 50), 1 % de los cuatro dragones más grandes (uno pide cinco jugadores y los demás ocho, D-527). El Unicornio estaba en los datos y no lo daba nadie.
  No tienen precio, y por eso los vendedores no los compran (los pagarían 0 y los revenderían gratis), como las reliquias.
- Skins: Alce de las Cumbres, Pantera de las Sombras, Rinoceronte Rúnico, Escorpión del Desierto y Fénix (productos 364 a 368, de 500 a 700 créditos), en ocho colores.
  No corren más: ningún objeto se ve así.

## C-314 — Lo que sobra de una baldosa pasa a la siguiente

Al terminar una baldosa el cliente tiraba lo que se había pasado en ese cuadro, así que la velocidad dependía del monitor: a 60 cuadros por segundo, 125 y 130 daban lo
mismo. Ahora se suma al paso que sigue, en la cámara y en el personaje. De paso, a pie y a 60 cuadros se camina a los 222 ms que correspondían, y no a 233.

## D-660 — De la montura se baja recién adentro

"Si vas de frente hacia una casa o cualquier lugar se baja de la montura por más que no haya puerta, con la puerta cerrada sucede lo mismo, recién en el 1er tile
entrando al lugar tiene que bajarse." D-290 (Montura y barca) miraba la baldosa de adelante, a pedido, para bajarse un paso antes, y así alcanzaba con quedar de frente a
una pared. Ahora se mira sólo la baldosa que se pisa: bajo techo se baja, y con la puerta cerrada no pasa nada.

## D-661 — Los "bloques de 0" eran objetos que faltaban

"Sigue habiendo bloques de 0." Lo que se veía era el cartelito con el nombre: 20 números de objeto están puestos en los mapas (unas 8.600 veces) y no estaban en `obj.dat`.
Un objeto que no existe se llama "0", tapa el paso y no hace nada. Se repusieron con los datos de CoverAO V0.9, que usa los mismos números:

- 750, 756, 863 y 898, Correo: los buzones de 11 ciudades. D-177 decía que en los mapas no había buzones; había, pero sin datos. Doble clic abre el correo, y `/CORREO`
  también anda a dos baldosas de uno. Frente a un banquero sigue andando.
- 605, Árbol: 8.138 en 263 mapas. Ahora se talan.
- 549, 556, 558, 560, 561 y 602, puertas; 379 y 383, estatua y lápida; 983, un portal; 985, 986 y 1018 a 1021, carteles de interiores.
- El 492, ocho veces en el mapa 791, no existe tampoco en V0.9: se sacó.
- Lo que no se puede agarrar ya no muestra la cantidad: decía "0 (1)", y ahora un buzón dice "Correo".
- Control: `revisar_datos.py` da error si en cualquier mapa hay un objeto que no existe, y la prueba `todo_lo_que_hay_en_los_mapas_existe`.

## D-662 — Sin carteles en los puertos

"Ese cartel está desubicado, no hace nada." Los diez carteles de los muelles (objetos 1928 a 1937, D-451 y D-479) se sacaron de los mapas. A dónde lleva cada barco lo dice
la ventana del pirata (P-289). Los objetos quedan definidos.

## C-315 — 248 skins de armas dibujadas de nuevo

"Hay skins que son nada que ver, el báculo de Larzüll del engranaje es horrible, el de Larzüll de la tormenta está buena la idea, pero no da que tenga un frasco con un
rayo." Se miraron las 376 de D-638 una por una: 248 no parecían el arma (un gato, un barril, un reloj, un laúd, un ancla) o eran más toscas que la original. Se cambiaron el
dibujo y, casi siempre, el nombre, el efecto y el texto. Quedaron las otras 128 y las 135 primeras, que gustaron.

- La Tormenta es ahora una vara oscura con un cristal de tormenta entre dos garras de plata. El Engranaje pasó a ser el Báculo de Larzüll del Fénix.
- Los números de producto no cambian: el que ya había comprado una la tiene con el dibujo nuevo, en los ocho colores.
- Se pidieron con armas del juego como muestra y con la regla "una sola arma, fina, y el adorno chico" (`variantes_pl.py`, hojas 28 a 44, 170 generaciones). Las chispas
  sueltas del dibujo se sacan: el efecto de fondo ya lo mueve el cliente.
- Ya no se usan los efectos `engranajes` ni `notas` en esta lista.

## D-663 — El Cofre de la Legión

"Hay que sumar factores de azar, que sean con créditos." Se programó el plan aprobado (`docs-migracion/PLAN-COFRE-CREDITOS.md`) con las seis respuestas recomendadas.

- **Datos**: `Dat/Cofres.dat`, con los premios, los porcentajes, las garantías, los topes y los fragmentos. Con algo mal escrito, o si no suman 100, no hay cofre.
- **Dinero** (`ao-creditos/src/cofres.rs`): cobrar, sortear y anotar es una sola transacción del libro. La tabla `tiradas` no se edita ni se borra. Un pedido repetido
  devuelve lo que salió, sin cobrar ni sortear.
- **Sorteo** (`ao-game/src/cofre_legion.rs`): con `getrandom`, de a 1 en 120.000 para que el 20 % de los colgantes se reparta justo entre los que faltan. La tabla con que
  se sortea es la misma que se manda a la ventana.
- **Entregas**: los objetos y el oro esperan en la cuenta y pasan al personaje con la marca del Mercado (`C<número>.<fecha>` en `[MERCADO] Hechas`), en el mismo guardado. Si
  el servidor se corta en el medio, la marca dice si llegaron.
- **Fragmentos**: los dan los jefes de `Cofres.dat` a los que cobran su oro, hasta 6 por día por cuenta, y encontrar un Cofre de Reliquias. El que cobra sin haber hecho el
  5 % de la amenaza (el compañero que cura, o el que da el último golpe) los recibe desde el nivel 40, para que no sirva llevar personajes nuevos.
- **Las dos garantías a la vez**: sale el arma y el colgante va al siguiente. Con cuatro colgantes no llega a pasar; con un quinto, la ventana ya lo cuenta.
- **Protocolo**: `PaqueteExtra::Cofre` (185), versión 47 del saludo. El `.exe` viejo no lo recibe.
- `[premium] cofres` y `cofres_solo_regalo` en `server.toml`. El segundo viene prendido: se paga sólo con créditos de regalo.
  Los 75 créditos por semana de Premium van ahora al bolsillo con que se pagó: si no, lo comprado con plata volvía como regalo y abría cofres.
- Las cuentas con algún personaje del staff no abren ni juntan. Un cofre abierto, y lo que trajo, no se devuelve ni con `/DEVOLVER`.
- La skin sale entre las de armas de la clase elegida, mientras quede alguna que no se tenga.

## D-664 — Las 20 armas del cofre y el potenciador `Paraliza`

Objetos 2124 a 2143, de nivel 50: una para cada clase que pelea y ocho legendarias.

- `QuedaAlMorir=1`: no se caen al morir ni se roban, pero se comercian, se subastan y se mandan por correo. `NoSeCae` no servía porque impide las tres cosas.
- `SinMercado=1`: no se venden por plata en la web, ni sueltas ni con el personaje que las lleva o las tiene en la bóveda.
- `Potenciador=Paraliza,15`: 15 de cada 100 golpes, 4 segundos y no los 10 de los nudillos. Vale la pausa entre jugadores, el anillo antiparálisis lo frena, los jefes son
  inmunes y no se suma a la Orbe Acuática.
- Medidas en duelos contra la misma clase con lo mejor que había (`reliquias_contra_lo_mejor`): las de clase ganan entre 48 y 60 de cada 100 y las legendarias entre 47 y 64.
  Cazando, el tiempo queda entre el 91 y el 102 % del de antes. Las que daban cerca del límite se repitieron con 700 peleas. La Ganzúa del Rey bajó de 27/31 a 26/30 (ganaba 66)
  y el Sable del Almirante Negro de 26/30 y 5 % a 25/30 y 3 % (ganaba 72): las dos quedaron en 60.
- Ningún vendedor las compra, ni tampoco las reliquias (D-644): las pagaban 1.433 de oro y el General las revendía a cualquiera por 4.300.

## C-316 — La solapa Cofre de la Tienda Legión

`ao-client/src/cofre.rs`. A la izquierda, la tabla entera con los porcentajes de esa cuenta; a la derecha, la clase de las armas, las dos garantías, los topes, el botón,
los fragmentos y lo que espera lugar. Sólo aparece si el servidor manda el paquete.

- Lo que salió se muestra de una, sin ruleta ni "casi". Para abrir otro vuelve primero la tabla: se paga con los porcentajes a la vista.
- El número de pedido se guarda hasta que llega lo que salió. Con un doble clic, 10 segundos sin respuesta o un corte, se manda otra vez el mismo y no se cobra dos veces.
  Si el que se cortó se llevó los últimos créditos o llenó el tope, el botón pasa a decir "Ver qué trajo".
- El cartel de los objetos dice "No se cae al morir." y "No se vende por plata." cuando corresponde.

## D-665 — A un clan se entra desde el 13 con ser del bando; desde el 40, en el ejército

P-342: el dueño aprobó dejar entrar a un clan a los de su bando antes del nivel 40. Con D-651 nadie de menos de 40 podía estar en uno.

- Entra el que está en el ejército del clan (D-612) o, sin ejército y con menos nivel del que pide ese ejército (`nivel_enlistarse`; 40 en el Caos), el que es del bando que
  se enlista ahí: ciudadano en la Armada, republicano en la Milicia, renegado en el Caos. Los newbies (hasta 12) siguen sin poder. Fundar no cambia.
- **El que llega al 40 adentro se queda**, y se le avisa que ya puede enlistarse. Echarlo el día que sube de nivel sería un castigo, porque enlistarse pide entre 15 y 30 muertes.
  El que se enlistó antes de D-651 y deja el ejército con menos de 40 también se queda: afuera, podría volver a entrar enseguida.
  Para distinguirlo del que dejó el ejército, que sale como siempre, la ficha del clan guarda `por_enlistarse`: se prende con menos de 40 y se apaga al enlistarse.
- **El líder es del ejército** mientras haya con quién: no se le puede dejar el mando a uno que no está si hay otro que sí. Si el líder no juega hace 30 días o deja el
  ejército, sigue uno del ejército que juegue y ya no sea Recluta. Si no hay, el que lo dejó con menos de 40 conserva el mando, y en los otros casos sigue el de más rol. Sin eso, el que heredaba el mando sin estar en el ejército
  no podía irse ni dejárselo a nadie.
- Matar a uno del mismo clan no suma méritos: en uno del Caos ahora puede haber renegados, que para el Caos cuentan como enemigos.
- Para un clan de antes que pasa a un ejército vale la misma regla para los miembros.
- Vale igual para el que está desconectado, que se lee del charfile. El Battle no cambia: sus clanes no son de los ejércitos.

## D-666 — Las skins de Corcel, Oso y León dejan de venderse

P-341: son monturas que se consiguen jugando, en los establos (D-633), y no tiene sentido cobrar por verlas. Los productos 350 a 352 llevan `Hasta=2026-12-30`; los números no se reutilizan. El
que compró una la conserva, la puede usar sobre cualquier montura y comprarle los colores que le falten. Las barcas 353 a 355 siguen a la venta.
