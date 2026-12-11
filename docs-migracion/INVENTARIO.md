# Inventario del servidor VB6 de CoverAO

Relevamiento de `Servidor/` (Fase 0). Base: Argentum Online 0.12.2 / protocolo binario
de Maraxus (0.13-like), modificado por CoverAO (cuentas, partículas, duelos, montura,
milicia/republicanos, etc.). Todas las fuentes están en **Windows-1252** (en el repo con fin de línea LF).

## Proyecto (`Servidor/SERVER.VBP`)

| Clave | Valor |
|---|---|
| Tipo | `Exe`, `Startup="Sub Main"` (General.bas:194) |
| Exe | `ServerIAO AU.exe`, versión 0.12.116 |
| Compilación condicional | `UsarQueSocket = 1 : ConUpTime = 1` → **`SeguridadAlkon` NO está definido**: no hay cifrado de paquetes (los bloques `#If SeguridadAlkon` y `Encriptacion.*` no se compilan). |
| Opciones de compilación | Código nativo (`CompilationType=0`), `BoundsCheck=0`, `OverflowCheck=0`, `FlPointCheck=0`: en el .vbp el valor 0 significa que las casillas "Remove ... checks" están **desmarcadas**, o sea que **los chequeos están activos**: un desborde de `Integer`/`Long`/`Byte` lanza el error 6 (Overflow) y un índice fuera de rango el error 9, que atrapan los `On Error` de cada rutina (ver MIGRATION_LOG). |
| Referencias | `COMCTL32.OCX` (sólo UI: barra de progreso de frmCargando). Winsock vía API directa (`wsksock.bas`, `wskapiAO.bas`, WSAAsyncSelect sobre la ventana de frmMain). |

Archivos presentes en `Codigo/` pero **fuera del proyecto** (no se compilan, se ignoran):
`Carteles.bas`, `ModBot.bas`, `ModBotSistCombate.bas`, `ModBotStats.bas`, `*.log`.

## Módulos (`.bas`)

| Archivo | Líneas | Subs/Funcs | Responsabilidad |
|---|---:|---:|---|
| Protocol.bas | 17030 | 387 | Protocolo binario: `HandleIncomingData` (despacho de 248 paquetes de cliente), un `Handle*` por paquete, `Write*`/`PrepareMessage*` para los 115 paquetes de servidor. Contiene también mucha lógica de comandos GM y de juego embebida en los handlers. |
| FileIO.bas | 2110 | 33 | Carga de datos: hechizos, objetos, NPCs (vía MODULO_NPCs), mapas `.csm`, `Server.ini` (`LoadSini`), balance, herrería/carpintería, MOTD, charfiles (`LoadUserInit`, `LoadUserStats`, `SaveUser`), backups de mapas/NPCs, bans. `GetVar`/`WriteVar` = `Get/WritePrivateProfileString`. |
| Modulo_UsUaRiOs.bas | 1785 | 44 | Usuarios: creación/borrado de char visual (`MakeUserChar`, `EraseUserChar`), movimiento (`MoveUserChar`), subida de nivel (`CheckUserLevel`), resucitar, warp, info/estadísticas, mascotas al warpear. |
| modHechizos.bas | 1743 | 20 | Hechizos: NPC→usuario, NPC→NPC, usuario→usuario/NPC/terreno, invocaciones, chequeos `PuedeLanzar`, palabras mágicas. |
| modGuilds.bas | 1609 | 55 | Clanes: carga de `guildsinfo.inf`, fundación, miembros, aspirantes, elecciones, alineación, guerras/paz/alianzas, noticias, codex. |
| TCP.bas | 1644 | 32 | Conexión de usuarios: validación de nombres, `ConnectNewUser` (creación de PJ), `ConnectUser` (login), `CloseSocket`, `ResetUserSlot`, envío de datos (`EnviarDatosASlot`), áreas de visión (`EstaPCarea`). |
| Declares.bas | 1542 | 0 | Tipos (`User`, `npc`, `ObjData`, `tHechizo`, `MapBlock`, `MapInfo`…), constantes y variables globales (UserList, Npclist, MapData, intervalos…). |
| Trabajo.bas | 1541 | 41 | Oficios: ocultarse, navegar, montar, minar, talar, pescar, fundir, herrería, carpintería, domar, robar, apuñalar (`DoApuñalar`), meditar, desequipar, etc. |
| InvUsuario.bas | 1532 | 26 | Inventario: tirar/levantar objetos, equipar (`EquiparInvItem`), usar (`UseInvItem`: pociones, comida, pergaminos, llaves, barcos…), restricciones de clase/raza/sexo, caída de items al morir. |
| SistemaCombate.bas | 1444 | 31 | Combate físico: poder de ataque/evasión, impacto, daño de usuario/NPC, apuñalar, críticos, PvP, reputación/criminalidad por ataques, exp por daño. |
| General.bas | 1371 | 54 | `Sub Main` (arranque), utilitarios (`ReadField`, `FileExist`), efectos por timer (hambre/sed, regeneración, veneno, paralisis, invisibilidad, frío/lava, meditación), limpieza de mundo, logs. |
| GameLogic.bas | 1290 | 36 | Reglas generales: facciones (`esArmada`, `criminal`…), eventos de tile (teleports), `LegalPos`, búsqueda de posición libre (`ClosestLegalPos`), `LookatTile` (click izquierdo), `FindDirection`, heading. |
| MODULO_NPCs.bas | 887 | 24 | NPCs: `CrearNPC`, `OpenNPC` (carga desde NPCs.dat), muerte (`MuereNpc`: exp, drops, respawn), mascotas, `MoveNPCChar`, reset de estructuras. |
| AI_NPC.bas | 870 | 18 | IA de NPCs: guardias, hostiles malvados/buenos, seguir amo, perseguir, NPC ataca NPC, despachador `NPCAI`. |
| praetorians.bas | 2070 | 30 | IA especial del clan pretoriano (mapa `MapaPretoriano`): rey, magos, clérigos, guerreros, cazadores. |
| ModFacciones.bas | 609 | 16 | Facciones: enlistar (Armada Real, Caos, Milicia), recompensas, expulsión, títulos por rango. |
| modSendData.bas | 589 | 11 | Ruteo de mensajes (`SendData` con `SendTarget`: a un usuario, área, mapa, todos, admins, clan, party, muertos…). |
| ModAreas.bas | 450 | 7 | Sistema de áreas (visión por cuadrantes de 9×9) que decide qué chars/objetos ve cada usuario. |
| PathFinding.bas | 399 | 7 | A* simple para NPCs que persiguen (`SeekPath`). |
| mdParty.bas | 383 | 15 | Party: crear, unir, aprobar, echar, líder, reparto de experiencia. |
| Admin.bas | 487 | 20 | WorldSave, cárcel (`Encarcelar`), bans, purga de penas, versión, MD5 de clientes. |
| Acciones.bas | 391 | 6 | Doble click sobre tile: puertas, carteles, foro, correo, fogatas (ramitas), NPCs especiales. |
| SecurityIp.bas | 317 | 9 | Anti-flood de conexiones por IP (intervalo y límite de conexiones simultáneas). |
| modCentinela.bas | 313 | 10 | "Centinela" anti-macro de trabajo (pregunta clave al usuario que trabaja). |
| modBanco.bas | 296 | 11 | Bóveda (banco de items). |
| mdlCOmercioConUsuario.bas | 290 | 4 | Comercio entre usuarios. |
| Comercio.bas | 287 | 6 | Comercio con NPCs (compra/venta, descuentos). |
| Modulo_InventANDobj.bas | 226 | 7 | Inventario de NPCs (vendedores), drops de NPC. |
| Statistics.bas | 511 | 7 | Estadísticas de conexión, frags, análisis de chat (sólo logging). |
| modNuevoTimer.bas | 201 | 8 | Intervalos de acción por usuario (lanzar hechizo, atacar, usar, trabajar, arco, combos golpe/magia) con `GetTickCount`. |
| History.bas | 147 | 0 | Sólo comentarios (historial de cambios). |
| Cuentas.bas | 112 | 4 | Sistema de cuentas CoverAO (`Cuentas/*.cnt`): crear, conectar, listar PJs. |
| Queue.bas | 93 | 5 | Cola de posiciones para pathfinding. |
| Modulo_SysTray.bas | 73 | 1 | Icono de bandeja (UI, no se porta). |
| modHexaStrings.bas | 63 | 3 | Conversión hex↔ascii para MD5 de clientes. |
| Matematicas.bas | 56 | 4 | `Porcentaje`, `Distancia`, `Distance`, `RandomNumber`. |
| Characters.bas | 53 | 1 | `CharIndexToUserIndex`. |
| modInvisibles.bas | 41 | 1 | `PonerInvisible`. |
| modTorneo.bas | 36 | 1 | Torneo (stub mínimo). |
| wskapiAO.bas | 614 | 14 | Capa de sockets asíncronos sobre WinAPI (accept/read/close/send, slots). |
| wsksock.bas | 957 | 35 | Declaraciones Winsock API. |

## Clases (`.cls`)

| Archivo | Líneas | Responsabilidad |
|---|---:|---|
| clsByteQueue.cls | 1234 | Buffer FIFO de bytes (10240 B) con Read/Write/Peek de tipos VB6 little-endian. Base del protocolo. |
| clsClan.cls | 825 | Un clan: miembros, aspirantes, relaciones, votos, persistencia en archivos de `guilds/`. |
| clsParty.cls | 459 | Una party: miembros, exp acumulada, reparto. |
| clsIniReader.cls | 419 | Lector INI en memoria (quicksort + búsqueda binaria; claves en mayúsculas, sin trim). Usado para charfiles, obj.dat, NPCs.dat. |
| ConsultasPopulares.cls | 198 | Encuestas (`/ENCUESTA`). |
| ModCola.cls | 187 | Cola genérica (cola de SOS de GMs). |
| clsdicc.cls | 145 | Diccionario simple (estadísticas de chat). |
| clsMapSoundManager.cls | 129 | Sonidos ambientales por mapa. |
| cColaArray.cls | 117 | Cola sobre array. |
| clsEstadisticasIPC.cls | 113 | Envío de estadísticas a otra ventana (IPC Windows; no se porta). |
| clsAntiMassClon.cls | 85 | Límite de personajes por IP. |
| cSolicitud.cls / cGarbage.cls | 51 / 48 | Estructuras auxiliares (solicitudes de clan, slots basura). |

## Formularios (`.frm`)

| Archivo | Líneas | Rol |
|---|---:|---|
| frmMain.frm | 1046 | Ventana principal: **contiene los Timers del game loop** (AI de NPCs, efectos de usuarios, autosave, lluvia, etc.) y el WndProc de sockets. |
| frmServidor.frm | 841 | Panel de administración (botones: recargar, backup, apagar...). Se reemplaza por comandos/config. |
| FrmInterv.frm | 718 | Edición/aplicación de intervalos (`AplicarIntervalos`). |
| frmCargando, frmConID, frmDebugNpc, frmTrafic, frmUserList, frmAdmin, FrmStat | ≤151 | UI de diagnóstico. No se portan (se reemplazan por logs). |

Total: **55 063 líneas** (de las cuales ~1 200 son UI pura).

## Dependencias externas / runtime

- **Winsock** por API (WSAAsyncSelect): TCP, un slot por conexión, `MaxUsers` de Server.ini (550).
- **Timers de VB** en frmMain (ver `docs-migracion/formulas/02-usuarios-trabajo.md`, sección Timers).
- **GetTickCount** para intervalos por acción (modNuevoTimer.bas).
- **GetPrivateProfileString/WritePrivateProfileString** (kernel32) para INIs.
- **Rnd** de VB6 **sin `Randomize`** en todo el proyecto: la secuencia arranca con la semilla por defecto en cada inicio del servidor.
- Archivos de log en `logs/`.

## Archivos de datos (`Servidor/`)

| Ruta | Formato | Contenido / quién lo lee |
|---|---|---|
| `Server.ini` | INI (cp1252) | Config general: puerto (`StartPort=7666`), `MaxUsers`, intervalos, armaduras faccionarias, dioses/GMs, `StartPos`, `MapaPretoriano`. `LoadSini` (FileIO.bas:1553). |
| `Hechizos.dat` (raíz) | INI | Copia de `Dat/Hechizos.dat` (la que se usa es `Dat/`). |
| `Dat/obj.dat` | INI **UTF-16LE con BOM** | 19 790 líneas; objetos. Lee `LoadOBJData` con `clsIniReader`. ⚠ ver MIGRATION_LOG. |
| `Dat/NPCs.dat` | INI | 278 secciones `[NPCn]`. `OpenNPC`. |
| `Dat/Hechizos.dat` | INI | 105 secciones `[HECHIZOn]`. `CargarHechizos`. |
| `Dat/Balance.dat` | INI | Modificadores de raza (`[MODRAZA]`), de clase, vida por clase, etc. `LoadBalance`. |
| `Dat/ArmasHerrero.dat`, `ArmadurasHerrero.dat`, `ObjCarpintero.dat` | INI | Listas de crafteables. |
| `Dat/Map.dat` | INI | `NumMaps=851`, `MapPath=\Maps\`. |
| `Dat/Ciudades.Dat` | INI | Posiciones de ciudades (hogar). |
| `Dat/Head.dat` | INI | Rangos de cabezas por raza/sexo. |
| `Dat/Invokar.dat` | INI | Lista de spawn para GMs (`/CC`). |
| `Dat/Help.dat`, `Motd.ini` | INI | Textos de ayuda y MOTD. |
| `Dat/BanIps.dat`, `NombresInvalidos.txt` | texto, una entrada por línea | IPs baneadas, palabras prohibidas en nombres. |
| `Dat/consultas.dat`, `apuestas.dat`, `AreasStats.dat`, `triggers.dat`, `guilds.dat`, `GeniuX.ini` | INI | Encuestas, estadísticas de apuestas, stats de áreas, nombres de triggers, (guilds.dat es copia de ObjCarpintero), anticheat (no usado). |
| `Maps/mapaN.csm` | binario CSM | 873 archivos (se cargan 1..851). Ver FORMATOS.md. |
| `Maps/mapaN.dat` | INI | Sólo 9 mapas tienen `.dat` (flags extra por mapa: `Pk`, `MagiaSinEfecto`…). |
| `Maps/Mapa1.map/.inf` | binario AO clásico | Formato viejo (`CargarMapaOld`, no usado). |
| `WorldBackup/MapaN.{Map,Inf,dat}` | binario AO clásico + INI | Backups de mapas (`GrabarMapa`); sólo se leen si `IniciarDesdeBackUp=1`. |
| `Charfile/NOMBRE.chr` | INI | Personajes (19). Ver FORMATOS.md. |
| `Cuentas/NOMBRE.cnt` | INI | Cuentas (6). |
| `guilds/guildsinfo.inf`, `*-members.mem`, `*-solicitudes.sol` | INI | Clanes. |
| `logs/*.log` | texto | Logs. |

⚠ Windows no distingue mayúsculas en rutas: el código pide `Mapa1.csm`, `Obj.dat`, `Ciudades.dat`
pero en disco hay `mapa1.csm`, `obj.dat`, `Ciudades.Dat`. El servidor Rust resuelve rutas sin
distinguir mayúsculas.

## Cliente (sólo para referencia de protocolo)

`Cliente/Cliente.vbp` usa `Cliente/Codigo/Modules/Protocol.bas` (9 180 líneas). Los enums
`ServerPacketID` (115) y `ClientPacketID` (248) son **idénticos** a los del servidor
(única diferencia: mayúsculas en `PlayMIDI`). `Cliente/Codigo/*.bas` en la raíz de esa carpeta
son una copia vieja del servidor (no forman parte del proyecto del cliente).
