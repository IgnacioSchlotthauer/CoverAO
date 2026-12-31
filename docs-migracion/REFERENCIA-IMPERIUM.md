# Referencia Imperium / HunterAO / CoverAO — qué tenía el juego y qué falta acá

Complemento de `REFERENCIA-AO.md` (AO Libre / AO20). Este documento compara CoverAO contra **su propia
familia**: Imperium AO, los clones de Imperium (IAO Clon, InmortalAO, Imperium Clásico) y una versión
**posterior de CoverAO** (V0.9, 2023) que no está en este repo.

Convenciones:

- "VB6" = `Servidor/Codigo/` de este repo (lo que replica `server-rs/crates/ao-game`). "Rust" = `server-rs/crates/ao-game/src/`.
  "Cliente nuevo" = `server-rs/crates/ao-client/src/`. "Cliente viejo" = `Cliente/Codigo/`.
- Las fuentes externas están clonadas en `/tmp/claude-0/s/767515141981/scratchpad/ref2/` (sólo se leyeron).
  Abreviaturas de ruta:
  - `V09/` = `ref2/sf_coverao/x/Servidor/Codigo/` (servidor CoverAO V0.9); `V09C/` = `ref2/sf_coverao/xc/Cliente/CODIGO/`
  - `INM/` = `ref2/Comunidad-Winter_InmortalAO/inmortalao-vb6/server/Codigo/`
  - `IAOC/` = `ref2/Comunidad-Winter_IAO-Clon/GameServer/Codigo/`
  - `ICL/` = `ref2/Comunidad-Winter_Imperium-Clasico/Server/Codigo/`
  - `IAO/` = `ref2/Comunidad-Winter_ImperiumAO/Client/Codigo/` (cliente oficial)
- Datos: siempre con `datos-editados/` encima de `Servidor/` (como se despliega). Las líneas de `obj.dat` son
  del archivo convertido a UTF-8.
- Prioridades: **P0** = el sistema no se puede usar / deja al jugador trabado · **P1** = algo que Imperium/CoverAO
  tenía y acá falta o anda mal · **P2** = mejora o sistema grande opcional.
- La investigación no tocó código ni datos; lo implementado después está anotado al principio de §6.

---

## 1. Fuentes encontradas

| # | Fuente | URL | Versión / fecha | Licencia | Qué trae | Cercanía a este repo |
|---|---|---|---|---|---|---|
| 1 | **CoverAO V0.9** (Shermie80 / Mermas) | `sourceforge.net/projects/coverao/files/Source V0.9/` (`Server.zip` 13 MB, `Client.zip` 239 MB; además `CoverAOSetup.exe` 1,2 GB de 2024-03-30) | fuentes subidas el 2023-03-12 | SourceForge lo declara GPLv2; los fuentes conservan la cabecera GPL/AGPL de AO. Sin archivo `LICENSE` en el zip | Servidor y cliente VB6 **de CoverAO, varios años más avanzados** que este repo: `Faccion.Status`, perdón, `/RETIRAR` a renegado, hogar por sacerdote, runa con posición de muerto, correo, casamiento, amigos, premios/donador, skins, auras, alquimia, sastrería, cascos/escudos de herrero, transferir oro, `Niveles.dat`, `NACIMIENTO.ini`, `DropGlobal.dat`. Trae `CHANGELOG - SHERMIE.txt` | **La mejor referencia de "cómo tenía que ser CoverAO"**. Mismos nombres de ciudades, NPC y objetos. Protocolo distinto (114 paquetes de cliente con `GMCommands` agrupado, contra 248 acá) |
| 2 | **DazedNConfused-/CoverAO** | `github.com/DazedNConfused-/CoverAO` @ `21580af` | 2017-02-03 | README cita la GPL de AO; sin `LICENSE` | Es **este mismo código**: `diff -r` de `Servidor/Codigo` y `Cliente/Codigo` contra el repo local no da diferencias | Idéntico (origen del repo) |
| 3 | mermass/coverao | `github.com/mermass/coverao` @ `4720915` | 2022-07-21 | AGPL-3.0 | Sólo `README` y `LICENSE` (repo vacío del mismo autor que aparece en el changelog de V0.9 como "MERMAS") | Sin código |
| 4 | **InmortalAO (VB6)** | `github.com/Comunidad-Winter/InmortalAO` @ `89cb2b1`, carpeta `inmortalao-vb6/` | commit 2021-11-15 (código ~2012-2017, servidor 0.12.830) | AGPL (`LICENSE` + `AFFERO GENERAL PUBLIC LICENSE.doc`) | "Mod de AO ambientado en ImperiumAO 1.4", créditos a Mannakia (autor de IAO Clon). Servidor y cliente con el **mismo sistema de 3 alineaciones + 3 ejércitos** que CoverAO (Ciudadano/Republicano/Renegado, Armada/Milicia/Caos), `ModBot`, `Cuentas`, `modTorneo`, familiares, correo, subastas, alquimia/sastrería, casamiento, arenas, torneos, captura la bandera, amigos | **Hermano directo**: mismos módulos y mismos nombres de campos (`Faccion.Renegado`, `NPCtype = 18`, `esRene`). Es donde se ve cómo era cada rutina antes de que HunterAO/CoverAO la recortara |
| 5 | **[cliente ✔ C-003 (confirmación)]** IAO Clon | `github.com/Comunidad-Winter/IAO-Clon` @ `dc06c58` | 2021-11-15 (servidor 0.12.330) | sin `LICENSE` (cabeceras GPL de AO) | Servidor + cliente. Protocolo casi igual al de este repo (252 paquetes de cliente contra 248; ver §2.2). Trae `modQuestIAO.bas`, `mod_subastas.bas`, `ModClimas.bas`, `Quests.dat`, `Objalquimia.dat`, `Objsastrero.dat` | Antepasado según el README de CoverAO ("Imperium AO → IAO Clon → HunterAO → CoverAO"). Esta copia usa facciones clásicas (Armada/Caos), no las de Imperium |
| 6 | **Imperium Clásico** | `github.com/Comunidad-Winter/Imperium-Clasico` @ `c003a76` | 2026-05-05 | AGPL-3.0 (`Server/LICENSE`) | Fork de ImperiumAO 1.3/1.4 sobre base AO 0.13, con MySQL. Servidor (83 módulos) + cliente (53 formularios) + `docs/`. Familiares (`modFamiliar.bas`), retos (`Retos.bas`), subastas, casamiento, transferencia de oro, chat global, macros, Goliath, sastrería/alquimia, 15 rangos de facción | Más lejos en código (protocolo 0.13, sólo Imperial/Caos), pero es la referencia más completa y documentada de los **sistemas** de Imperium |
| 7 | **ImperiumAO oficial (cliente)** | `github.com/Comunidad-Winter/ImperiumAO`, rama `ThirdRelease` @ `d0dd8c1`; otras ramas `1.3-2005`, `1.3-2006`, `1.5`, `1.6`, `1.7`, `Recursos-1.4.5/1.6.2/1.6.4`, `Mapeadores` | cliente "v1.4.5 R5" (`.vbp` 1.42, © 1999-2008) | cabecera LGPL 2.1 en los módulos | **Sólo cliente** (y en 1.5/1.7 sólo recursos y editor de mapas en `.rar`). 44 formularios: `frmQuest`, `frmQuestActual`, `frmSeleccionFamiliar`, `frmSastre`, `frmDruida`, `frmTorneo`, `frmGoliath`, `frmBuscadoInfo`, `frmagregarusuariobuscado` | El servidor oficial de Imperium **nunca se liberó**; no se encontró en ningún lado |
| 8 | ImperiumAO-Battle | `github.com/Comunidad-Winter/ImperiumAO-Battle` @ `bcf2392` | 2024-05-09 | sin licencia | Battle server (AO 0.11, `TCP_HandleData`) "ambientado" en IAO: auras, macros, minimapa | Lejano; no se usó |
| 9 | WikiIao | `github.com/Phiiliip/WikiIao` | 2018-10-26 | sin licencia | App Android de wiki de ImperiumAO (2,5 MB) | No se analizó a fondo |
| — | HunterAO | — | — | — | **No se encontró** código ni documentación pública de HunterAO (GitHub y buscadores). Lo único que queda es lo que cita el README de CoverAO y el `Hunter AO.exe` del repo | — |
| — | Wikis / manuales de Imperium | — | — | — | No se obtuvo ninguna página de reglas (la web oficial no se consultó; las búsquedas no devolvieron manuales). Las reglas de este documento salen **del código** de las fuentes 1, 4 y 6 | — |

No hubo repos que fallaran al clonar. `gh search` funcionó para descubrirlos.

**Corrección a `REFERENCIA-AO.md` §1:** ahí dice "ImperiumAO: no se encontró código fuente público". Sí hay: el
cliente oficial (fuente 7) y, sobre todo, los clones 4, 5 y 6 y CoverAO V0.9 (fuente 1).

---

## 2. Protocolo: qué sabe el cliente nuevo y qué no

### 2.1 Paquetes de este repo

> **Hecho del lado cliente (C-003):** `ForumPost`, `SetMOTD` y `RequestUserList` ya se mandan;
> `SendNight`, `ParticleCreate`/`DestParticle`, `ShowGMPanelForm`, `ShowMOTDEditionForm` y
> `EquitateToggle` ya se usan; `ShowCorreo` abre la ventana (sin paquetes de correo no envía). Las
> tablas de abajo quedan como estaban al investigar.

`Servidor/Codigo/Protocol.bas:51-173` (`ServerPacketID`, 115) y `:175-426` (`ClientPacketID`, 248).
Se cruzó cada variante de `ao-protocol` contra el código de `ao-client`:

**Paquetes de cliente que el cliente nuevo nunca manda (4 de 248):**

| Paquete | VB6 | Cliente viejo | Efecto |
|---|---|---|---|
| `ForumPost` | `Protocol.bas:218`, handler portado (`protocol.rs:307`) | `frmForo.frm` | El foro se puede leer (`juego.rs:662-672`) pero **no se puede publicar** |
| `SetMOTD` | `Protocol.bas:386` | `frmCambiaMotd.frm` | `/MOTDCAMBIA` muestra el texto actual (`juego.rs:743-748`) pero no hay forma de guardar uno nuevo |
| `RequestUserList` | `Protocol.bas:302` | botón del `frmPanelGm.frm` | El cliente nuevo maneja la respuesta (`UserNameList`, `juego.rs:758`) pero nada la pide |
| `UseSpellMacro` | `Protocol.bas:201`, `HandleUseSpellMacro` `:2234` | `frmMain.frm:1523` | Es el aviso anti-macro (echa al usuario). Correcto no mandarlo |

**Paquetes de servidor que el cliente nuevo recibe y no usa (de 115):**

| Paquete | Dónde | Qué debería hacer |
|---|---|---|
| `ShowCorreo` | `juego.rs:675` → "El correo todavía no está disponible" | Ver §3.13 (en el VB6 de este repo el correo también es una ventana vacía) |
| `SendNight` | `juego.rs:626` (`=> {}`) | El servidor lo manda al entrar (`TCP.bas:1629`). Oscurecer el mundo de noche |
| `ParticleCreate` | `juego.rs:903` (`=> {}`) | Partícula en una posición del mapa (el viejo lo dibuja) |
| `ShowGMPanelForm` | `juego.rs:749-757` → "El panel de GM no está en este cliente" | Ver §4 (`frmPanelGm`) |
| `ShowMOTDEditionForm` | `juego.rs:743` | Sólo lectura (ver `SetMOTD`) |
| `EquitateToggle` | `juego.rs:191` guarda `user.montando` y **nadie lo lee** | Ver §3.9 |
| `UserIndexInServer`, `TradeOK`, `BankOK` | `juego.rs:329`, `:608` | Correcto ignorarlos |

El resto (108 de servidor, 244 de cliente) tiene manejador o comando. La lista de comandos está en
`comandos.rs:91-790`. **Conclusión: los "faltantes" casi nunca son del protocolo; son del VB6 de este repo, que
es una versión recortada, y el port los replica fielmente.**

### 2.2 Qué paquetes tenían los parientes y acá no existen

Comparando los `Enum` (script `scratchpad/enums.py`):

- **IAO Clon** (`IAOC/Protocol.bas`): tiene y acá faltan `ThrowDices`/`DiceRoll`, `Yell`, `RequestAtributes`,
  `RequestFame`/`Fame`, `RequestSkills`, `RequestMiniStats`, `CraftAlquimia`/`AlquimiaObjects`/`ShowAlquimiaForm`,
  `CraftSastreria`/`SastreriaObjects`/`ShowSastreriaForm`, `pPrivate`, `ofertar`/`Subastar`, `TransferGLD`,
  `RequestPartyForm`/`ShowPartyForm`, `IniciarAyuda`, `QuestAceptar`/`QuestAbandonar`/`QuestInformacion`/`QuestInfo`/`QuestForm`,
  `GlobalMessage`/`GlobalStatus`, `LevelUp`, `ShowMapaForm`, `online`.
  Acá hay y allá no: `ConnectAccount`/`CreateNewAccount`/`AddPJ`/`ShowAccount` (cuentas), `Hogar`, `Reward`,
  `Duelo`/`Death`/`SinDuelo`/`SinDeath`, `SearchObj`, `CleanWorld`, `CloseGuild`, `Beta`, `ShowCorreo`.
- **InmortalAO** (`INM/Protocol.bas`): además `Casamiento`/`Acepto`/`Divorcio`, `BankTransferGold`, `Subasta`,
  `EnviarMensaje`/`BorrarMensaje`/`ExtraerItem` (correo), `AdoptarMascota`/`ShowFamiliarForm`, `ChatFaccion`,
  `DragAndDrop`, `Participar` (torneos), `Friends`, `DelClan`, `Pena`.
- **CoverAO V0.9** (`V09/Protocol.bas`): `RetirarFaccion`, `RegresarHogar`, `SeleccionarHogar`, `Casamiento`/`divorciar`,
  `AddAmigos`/`DelAmigos`/`OnAmigos`/`MsgAmigos`, `EnviarCorreo`/`Packets_Correo`/`CorreoList`, `PidePremios`/`RPremios`/`Premios`,
  `Craftalquimia`/`CraftSastre`/`InitCrafting`, `BlacksmithHelmet`/`BlacksmithShield`, `EquiparSkin`/`CargarSkin`, `AuraToChar`,
  `TransferGOLD`, `SwapObjects`, `MoveBank`, `DropDestroy`, `HayEventos`, `MostrarUbicacion`, `DesconectarCuenta`.

---

## 3. Sistema por sistema

### 3.1 Alineación: renegado, ciudadano imperial, republicano

**Cómo es en Imperium (InmortalAO y CoverAO V0.9):**

- Tres estados civiles y tres ejércitos. V0.9 lo guarda en un solo campo `Faccion.Status`: 1 renegado, 2 ciudadano,
  3 republicano, 4 Caos, 5 Armada, 6 Milicia (`V09/GameLogic.bas:52-78`); InmortalAO y este repo usan seis bytes
  (`Renegado`, `Ciudadano`, `Republicano`, `ArmadaReal`, `Milicia`, `FuerzasCaos`).
- **Se nace con alineación.** InmortalAO: `Hogar = 0` → `Ciudadano = 1`, `Hogar = 1` → `Republicano = 1`
  (`INM/TCP.bas:443-448`). V0.9: hogar Illiandor → republicano, cualquier otro → imperial, y se nace en el
  Dungeon Newbie (`V09/TCP.bas:501-508`; changelog: "Nacer con cualquier facción en Dungeon Newbie").
- **Renegado por voluntad:** `/RETIRAR` sin ejército. V0.9 `HandleRetirarFaccion` (`V09/Protocol.bas:15529-15570`):
  nivel > 14, sin clan; si es de un ejército lo expulsa, si no `Status = 1` y `Hogar = Rinkel`. InmortalAO
  (`INM/Protocol.bas:5393-5440`): el ciudadano/republicano que escribe `/RETIRAR` recibe una pregunta y, al
  confirmar, pasa a renegado y sale del clan.
- **No se puede atacar al propio bando.** InmortalAO `PuedeAtacar` (`INM/SistemaCombate.bas:1228-1275`):
  (ciudadano o Armada) contra (ciudadano o Armada) → "Para poder atacar ciudadanos de un mismo ejercito escribe
  /RETIRAR…"; ídem (republicano o Milicia). V0.9 igual, caso por caso (`V09/SistemaCombate.bas:1504-1570`), más
  mismo clan y pareja. El guardia ataca al renegado (`V09/AI_NPC.bas:71-120`).
- **Volver de renegado ("perdón"):** NPC "convertidor" (`NPCtype = 18`) con `Faccion`/`Status` 1 (Imperio) o 2
  (República). InmortalAO (`INM/Acciones.bas:274-349`): con sólo hacerle clic pasás a ciudadano/republicano; si
  habías matado gente de ese bando igual te acepta y te pone los matados en 0; el fundador de un clan no puede.
  V0.9 (`V09/ModFacciones.bas:38-147`, llamado desde `V09/Acciones.bas:253-266`): sólo renegados, sin clan, y
  **cuesta 100.000 de oro** (`PERDON`); además te cambia el hogar.
- **Muertes que cuentan:** una por tipo de víctima — renegados, ciudadanos, republicanos, Armada, Milicia, Caos
  (`V09/Modulo_UsUaRiOs.bas:1480-1500`; `INM/Modulo_UsUaRiOs.bas:1530-1580`). V0.9 no cuenta si el matador tiene
  más de 10 niveles sobre el muerto, ni newbies, ni desnudos; InmortalAO además no cuenta dos veces al mismo
  (`INM/AntiFrags.bas:8`).

**Cómo está acá (VB6 y Rust iguales):**

| Punto | Estado | Evidencia |
|---|---|---|
| Nacer | **Sin alineación**: `ResetFacciones` no toca `Ciudadano`/`Republicano`/`Renegado` y nadie los pone; los tres quedan en 0 | `TCP.bas:464`, `:1226-1243`; charfiles de ejemplo con los tres en 0 (`Servidor/Charfile/ANHUAK.chr:21-24`); Rust `tcp.rs:1518-1530` |
| Qué es un "0/0/0" | No es ciudadano ni renegado: nombre gris (`UserTypeColor` cae en el `Else`, `Modulo_UsUaRiOs.bas:1740-1756`), sin etiqueta en el clic (`GameLogic.bas:788-794`), y para las ciudades por facción no tiene bando (`ciudades.rs:20-37` devuelve `None`): ninguna ciudad lo protege | — |
| Hacerse ciudadano imperial | **Roto.** El NPC 171 "Demedor Falentus" (`NPCtype 18`, `Faccion 1`) revisa `UserList(tempIndex)` donde `tempIndex` es **el índice del NPC**; casi siempre termina en "Has asesinado ciudadanos del Imperio… escribiendo /PERDON" y no convierte | `Acciones.bas:118-134`; Rust lo replica a propósito (R-048, `acciones.rs:195-226`) |
| Hacerse republicano | Anda (NPC 173 "Halinte Ganre"), salvo que hayas matado milicianos o republicanos | `Acciones.bas:135-147`; `acciones.rs:227-246` |
| Dónde están esos NPC | **Sólo en Rinkel (mapa 20)**, los dos | `datos-editados/Dat/NPCs.dat:3820` (173) y `:3832` (171); mapas |
| `/PERDON` | **No existe para jugadores.** El mensaje del NPC lo nombra, pero `/PERDON` es un comando de GM que sólo llama a `VolverCiudadano` (que no cambia nada) y sólo para newbies | `Protocol.bas:8721-8760`; `Modulo_UsUaRiOs.bas:1629-1635` |
| Hacerse renegado | **Imposible** salvo saliendo del Caos (`ExpulsarFaccionCaos` es el único lugar que pone `Renegado = 1`). `VolverCriminal` no toca la alineación (sólo echa de la Armada) y `/RETIRAR` exige un Noble y un ejército | `ModFacciones.bas:416-418`; `Modulo_UsUaRiOs.bas:1612-1627`; `Protocol.bas:6214-6260`; Rust `muerte.rs:577-589`, `facciones.rs:603-651` |
| Atacar al propio bando | Sólo se impide Armada→ciudadano, Armada→Armada y Milicia→republicano. Ciudadano→ciudadano, republicano→republicano, ciudadano→Armada, republicano→Milicia y Milicia→Milicia **se pueden**, sin consecuencia | `SistemaCombate.bas:1153-1165`; Rust `combate.rs:1157` |
| Muertes que cuentan | **Sólo** Armada, Milicia y Caos. `RenegadosMatados`, `CiudadanosMatados` y `RepublicanosMatados` nunca se incrementan | `Modulo_UsUaRiOs.bas:1291-1300`; Rust `muerte.rs:221-243` |

Consecuencia: en un servidor nuevo nadie tiene alineación, nadie puede ser imperial, nadie puede ser renegado, y
(ver 3.2) nadie puede enlistarse. Las ciudades por facción de D-075 quedan sin jugadores a quienes aplicarse.

### 3.2 Ejércitos: Sagrada Orden (Armada), Milicia, Caos

**Imperium / V0.9:** el Noble (`NPCtype 5`) de cada facción enlista con `/ENLISTAR`. Requisitos V0.9
(`V09/ModFacciones.bas:148-431`): Armada = ser ciudadano, 15 enemigos (renegados + Caos + republicanos +
milicianos), nivel 25; Milicia = ser republicano, 15 enemigos (renegados + Caos + Armada + ciudadanos), nivel
25; Caos = ser renegado, 30 muertes de cualquier bando, nivel 40. Al entrar da la ropa de 1ª jerarquía según
clase y raza; `/RECOMPENSA` sube de rango por muertes y da la de 2ª jerarquía. `/RETIRAR` frente al Noble
devuelve al estado civil (Caos → renegado). InmortalAO es igual con otras cifras (`250 / DIVFACCION`,
`INM/ModFacciones.bas:5`, `:180`).

**Acá:** las mismas rutinas, heredadas (`ModFacciones.bas:9-240` enlistar, `:242-386` recompensas, `:388-468`
expulsiones, `:470-534` títulos, `:536-594` tablas; `Protocol.bas:5195-5232` `/ENLISTAR`, `:5279` `/RECOMPENSA`,
`:5234` `/INFORMACION`, `:6214` `/RETIRAR`). Rust: `facciones.rs:224-651`. Nobles en los datos: 72 "Jerek"
(Imperio, mapas 60 y 248), 172 "Barinke Fauster" (República, 184 y 248), 98 "Demonio" (Caos, 239, 248 y 745)
(`datos-editados/Dat/NPCs.dat:3784`, `:3797`, `:3808`). Ropas 1500-1593 existen todas en `obj.dat`.

Problemas:

| Problema | Evidencia |
|---|---|
| **Enlistarse es imposible en la práctica.** Armada: hay que ser `Ciudadano = 1` (roto, 3.1) y sumar 15 entre renegados, republicanos, milicianos y Caos, pero sólo se cuentan milicianos y Caos (que no existen porque nadie pudo entrar). Milicia: 10 entre renegados, Armada y ciudadanos → sólo cuenta Armada. Caos: 30 de cualquiera → sólo cuentan miembros de ejércitos | `ModFacciones.bas:9-22` (Caos), `:77-100` (Milicia), `:151-172` (Armada); `Modulo_UsUaRiOs.bas:1291-1300` |
| El Caos acepta a cualquiera que no sea ya del Caos (no exige ser renegado): un ciudadano imperial entra y queda `Ciudadano = 1` + `FuerzasCaos = 1` | `ModFacciones.bas:13-29` (sólo pone `Renegado = 0`) |
| La Milicia le da a enanos y gnomos el objeto **1587**, que es "Armadura de Nigromante Imperial de 2ª Jerarquía (Bajos)" (`Real=1`, no la pueden usar). La correcta es 1589 "Vestimentas de Miliciano de 1ª Jerarquía (Bajos)" | `ModFacciones.bas:128-132`; `obj.dat` OBJ1587 (l. 17438), OBJ1589 (l. 17465) |
| `RecompensaMilicia` compara contra `matadosArmada(Rango)` (25, 35, 45…) en vez de `matadosMilicia` (20, 30, 40…), que queda sin uso | `ModFacciones.bas:307-308` (dentro de `RecompensaMilicia`, `:299`), tabla `:580-594` |
| El `Case eClass.nigromante` está duplicado donde tendría que haber otra clase (Ladrón y las clases trabajadoras no reciben ropa: `MiObj.ObjIndex = 0`) | `ModFacciones.bas:63-65`, `:287-289` |
| Expulsar de la Armada deja `Ciudadano = 1` aunque el motivo haya sido atacar ciudadanos | `ModFacciones.bas:388-391` |
| NPC sin colocar en ningún mapa: 174 "Enlistador de Piratas" (`Faccion=4`), 175 y 176 "Enlistador de Corsarios" del Imperio y la República | `datos-editados/Dat/NPCs.dat:3844-3868` |

### 3.3 Ciudades, guardias y zonas seguras

**Imperium / V0.9:** las ciudades son mapas con `Pk = 0` (zona segura); el PvP se bloquea por mapa
(`V09/SistemaCombate.bas`, mensaje "zona segura") y al entrar/salir el cliente avisa (changelog: "textos de salir
a insegura y segura"). Los guardias atacan al renegado (o al no-renegado si son del Caos). `Ciudades.Dat` de V0.9
tiene 15 ciudades con **dos posiciones**: la de vivo y la de muerto (`X_DEAD/Y_DEAD/MAPA_DEAD`), y `eCiudad`
completo (`V09/Declares.bas:149-166`: Nix, Illiandor, Ullathorpe, Banderbill, Rinkel, Dungeon Newbie, Lindos,
Arghal, Tiama, Orac, Suramei, Nueva Esperanza, Prisión, Libertad, Intermundia). InmortalAO tiene `eCiudad` con
la facción de cada una (`INM/Declares.bas:85-97`).

**Acá:** `eCiudad` sólo tiene `cNix` (`Declares.bas:116-119`). Todos los mapas tienen `Pk` verdadero (inseguros).
El dueño ya pidió y se hizo: `CiudadesFaccion.dat` + guardias por facción (D-070, D-075), sacerdotes por facción
(D-088), colores de NPC (D-093). Eso **depende de que los jugadores tengan alineación** (3.1).

Quedan:

- Al dejar de ser newbie dentro de un mapa `Restringir=NEWBIE` el VB6 manda **siempre a Ullathorpe (1, 50, 50)**
  (`Modulo_UsUaRiOs.bas:612-617`; Rust `niveles.rs:341`). Ullathorpe es de la Sagrada Orden: a un republicano o
  renegado lo atacan los guardias. InmortalAO manda a Nix / Suramei / Rinkel según alineación
  (`INM/Modulo_UsUaRiOs.bas:472-483`); V0.9 "te lleva a tu ciudad".
- No hay aviso al entrar o salir de una ciudad segura / enemiga.
- Beneficios viejos en `PuedeAtacar` con mapas fijos (Armada en 58/59/60, Caos en 151/156) que ya no coinciden
  con las ciudades de D-075 (151/156 hoy son Arghâl, de la Sagrada Orden) y que además son código muerto porque
  ningún mapa tiene `Pk = False` (`SistemaCombate.bas:1167-1188`).

### 3.4 Hogar y runa

**Imperium / V0.9:** `/HOGAR` con un sacerdote seleccionado fija el hogar (InmortalAO `HandleHogar`,
`INM/Protocol.bas:5200-5228`, por mapa: Nix, Illiandor, Nueva Esperanza, Rinkel). V0.9 separa: `SeleccionarHogar`
(clic al sacerdote → pregunta → fija; sólo ciudades de tu bando o neutrales: Rinkel, Arghal, Tiama, Orac, Nueva
Esperanza para todos; Ullathorpe/Nix/Banderbill para imperiales; Illiandor/Lindos/Suramei para republicanos,
`V09/Protocol.bas:16269-16356`) y `RegresarHogar` (muerto → te lleva a la posición de muerto de tu ciudad,
`V09/Protocol.bas:15592-15600`). La runa: muerto → posición de muerto del hogar; vivo → sólo en zona segura
(`V09/InvUsuario.bas:1365-1375`). Al hacerse renegado el hogar pasa a Rinkel; al perdonarse, a Nix.

**Acá:** ya está resuelto a pedido del dueño (D-071 runa muerto, D-074 `/HOGAR` con sacerdote, D-089 hogar por
facción) y coincide con V0.9. Faltantes menores:

- La runa no se vende en ningún lado: se nace con la 854 (`TCP.bas:421`) y la 606 sólo está tirada en el
  piso de los mapas 60, 62, 117 y 257. Quien la pierda (no cae al morir, `NoSeCae=1`, pero se puede tirar o
  vender) no la recupera.
- V0.9 tiene ventana `FrmHogar.frm` (cliente) para elegir; acá es sólo el comando.
- En V0.9 `/HOGAR` muerto **teletransporta** (lo que D-073 hacía y D-074 quitó). Hoy el muerto sin runa no tiene
  cómo volver.

### 3.5 Muerte y resurrección

- V0.9 sólo tira el inventario si el mapa es inseguro (`MapInfo.Pk = True`) y no es arena
  (`V09/Modulo_UsUaRiOs.bas:1339-1345`). Acá se tira en cualquier lado salvo arena, y **el newbie renegado
  ("criminal") pierde todo** (`UserDie`, `Modulo_UsUaRiOs.bas:1101`, `:1197-1202`: `If Not EsNewbie Or criminal Then TirarTodo`;
  Rust `muerte.rs:255-350`). Con las ciudades seguras de D-075 convendría no tirar dentro de la ciudad que te
  protege.
- "Pendiente del Sacrificio" (obj 1081): el código lo respeta (`inv.rs:1811`), pero **ningún NPC lo vende ni lo
  tira** (§5).
- Resucitar: sacerdote (D-078 lo arregló), `/RESUCITAR`, hechizo. Igual que la familia.
- En `/DEATH` el que muere revive en el acto y `EnDeath` nunca vuelve a 0 al morir
  (`Modulo_UsUaRiOs.bas:1119-1123` comentado) — ver 3.10.

### 3.6 Colores de nombre y etiquetas

Tabla igual en toda la familia: 1 renegado (gris), 2 ciudadano (azul), 3 Caos (rojo), 4 república/Milicia
(naranja), 5 GM, 6 Armada (`Modulo_UsUaRiOs.bas:1740-1756`; `V09/General.bas:1601-1615`). El cliente nuevo ya
tiene la tabla (`mundo.rs:150-161`, C-001). Lo que falta es lo de 3.1: un personaje sin alineación sale gris
"renegado" aunque no lo sea, y el clic no muestra `<Imperial>`/`<Republicano>`/`<Renegado>`.

### 3.7 NPC con función en Imperium que acá no hacen nada

`Accion` (doble clic) sólo atiende comerciantes, banqueros, sacerdotes y el tipo 18 (`Acciones.bas:90-147`).
El `Enum eNPCType` del VB6 (`Declares.bas`, `Comun=0 … Timbero=7 … Pirata=10, Bot=11`) **no coincide con los
números de `NPCs.dat`**, que siguen la tabla de Imperium comentada en `Declares.bas:322-335` (7 transportadores,
10 paga recompensas, 11 veterinarias, 12 apuestas, 13 presentadores de quest, 14 objetivos de quest,
16 subastadores) y que V0.9 sí usa (`V09/Declares.bas:389-405`).

| NPC (número, `NpcType`) | Dónde está | En Imperium | Acá |
|---|---|---|---|
| **Timbero** 144 (12) | Banderbill (59) | `/APOSTAR` | `/APOSTAR` exige `eNPCType.Timbero = 7` (`Protocol.bas:6094`): **no funciona con el Timbero** y sí con los piratas (tipo 7) |
| Piratas 106-109, 116, 139, 141-143 (7) | puertos de 9 ciudades | Venden pasajes y transportan (V0.9 exige `transportadores` y estar en el mapa `Desde` del pase, `V09/InvUsuario.bas:1378-1400`) | Funciona por nombre (`Left$(name, 6) = "Pirata"`, `InvUsuario.bas:1365`); no valida `Desde` (cualquier pirata acepta cualquier pase); `CantidadSkill` nunca se carga y compara contra el skill 5 (Arrojadizas) |
| **Subastador** 164 (16) | 12+ ciudades | Subastas (`INM/Acciones.bas:351`, `INM/modSubastas.bas`; `IAOC/mod_subastas.bas`; `ICL/modSubastas.bas`) | Nada. Su texto dice "Deja el objeto que deseas subastar bajo tuyo y hazme click derecho" |
| **Veterinaria** 121 (11) | 12+ ciudades | Cura/resucita al familiar; con Domar ≥ 65 abre la adopción (`INM/Acciones.bas:250-273`) | Nada |
| **Presentadores de quest** 150 Aleroy (181), 151 Markman y 152 Namatuflê (20), 153 Johnson (770, 815), 170 Malvor (sin colocar) (13) | — | `frmQuest` / `modQuestIAO` | Nada |
| Objetivos de quest 160 Beholder Divino, 161 Ent Mágico, 162 Bruja Maligna (14) | sin colocar | Jefes de quest | Nada |
| **Cazarecompensas** 117 (10) | 185, 194, 806, 814, 815, 823 | Sistema de "buscados" (`IAO/frmBuscadoInfo.frm`, `IAO/frmagregarusuariobuscado.frm`) | Nada |
| "Propiedades <ciudad>" 34, 35, 52, 62, 113, 115, 118, 119, 120, 168 | sin colocar | Venta de casas (hay 99 llaves de casas en `obj.dat` que nadie vende) | Nada |
| Entrenador 60 (3) | sin colocar | `/ENTRENAR` | El sistema existe y anda; no hay ningún entrenador en el mundo |

### 3.8 Oficios

Skills que existen (`Declares.bas`, `eSkill`): Alquimia 24, Sastrería 25, Botánica 21, Navegación 26,
Equitación 27; clases Sastre 16, Pescador, Herrero, Leñador, Minero, Carpintero. Sólo hay fabricación de
herrería (armas y armaduras) y carpintería.

- **Alquimia** (druida): en IAO Clon `CraftAlquimia` + `Objalquimia.dat`; InmortalAO `HandleCraftalquimia`
  (`INM/Protocol.bas:1911`); V0.9 `HandleCraftalquimia` (`V09/Protocol.bas:2531`) + `ObjDruida.dat` +
  `frmAlquimia.frm`. Acá hay **9 pociones "(Alquimia)"** en `obj.dat` (889-896, 649, 1096) que nadie puede
  fabricar ni comprar, raíces (`otRaces = 42`) sin uso y el skill Botánica sin uso.
- **Sastrería**: IAO Clon `CraftSastreria` + `Objsastrero.dat`; InmortalAO `HandleCraftSastre`
  (`INM/Protocol.bas:1948`); V0.9 (`V09/Protocol.bas:2570`) + `ObjSastre.dat` + `frmSastre.frm`; Imperium
  oficial `IAO/frmSastre.frm`. Acá: pieles que caen de los bichos (D-080) y que sólo se pueden vender.
- **Herrería**: V0.9 agrega cascos y escudos (`CascosHerrero.dat`, `EscudosHerrero.dat`,
  `BlacksmithHelmet`/`BlacksmithShield`).
- Ningún skill sube por uso salvo los de combate, magia, meditar, ocultarse, domar, robar, comerciar,
  supervivencia, pesca, minería, tala, herrería y carpintería (lista de `SubirSkill` en el VB6). **Navegación y
  Equitación sólo suben repartiendo puntos libres**, y las monturas piden 25 a 70 de Equitación.

### 3.9 Monturas

Acá: 11 monturas en `obj.dat` (1342-1351, 1359; `MinSkill` 25-70; 280.000 a 700.000 de oro), vendidas por el
NPC 147 "Vendedor de Caballos"; `DoEquita` (`Trabajo.bas:173-225`; Rust `trabajo.rs:142`) cambia el cuerpo y
manda `EquitateToggle`. No se puede montar bajo techo (`Trigger >= 20`), ni ocultarse montado
(`Protocol.bas:2206`). El Unicornio (1351) no lo vende nadie.

Diferencias:

- **Cliente nuevo:** guarda `user.montando` (`juego.rs:191`) y no lo usa. El cliente viejo impide caminar montado
  a baldosas con trigger 1, 2, 4 o ≥ 20 (`Cliente/Codigo/Modules/TileEngine.bas:684-688`) y calla los pasos
  (`:501`). En el nuevo el cliente camina, el servidor rechaza y el personaje "rebota".
- **Velocidad:** en este repo la montura no da velocidad (es sólo el cuerpo). V0.9 tiene `Velocidades` por
  montura (`V09/Declares.bas:928`) y prohíbe montar en dungeons y navegando, y te hace visible
  (`V09/Trabajo.bas:2344-2370`).
- Al desmontar el VB6 no restaura arma/escudo/casco (V0.9 sí, `V09/Trabajo.bas:2395-2400`).

### 3.10 Duelos, deathmatch, torneos

**Imperium / parientes:** InmortalAO: reto 1 a 1 por clic con pregunta de aceptación, sólo en zona segura
(`INM/Protocol.bas:14781-14850`), arenas con lista de espera (`INM/Arenas.bas`), torneos automáticos
(`INM/Torneos.bas`, comando `Participar`), captura la bandera (`INM/CapturaLaBandera.bas`). Imperium Clásico:
`Retos.bas` (1v1/2v2/3v3 por oro, con rondas, `Retos.dat`, `FrmRetos.frm`). Imperium oficial: `IAO/frmTorneo.frm`.

**Acá:** `/DUELO`, `/SALIRDUELO`, `/DEATH`, `/SALIRDEATH` (`Protocol.bas:16671-16777`; Rust
`usercmds.rs:1000-1120`) y un `modTorneo.bas` de 36 líneas que sólo arma un texto (y usa una variable
inexistente `efaccion`; nadie lo llama).

| Problema | Evidencia |
|---|---|
| **`MapaDuelo = 1` y `MapaDeath = 1`**: la "sala" es Ullathorpe. `/DUELO` te mueve a (50-54, 50-55) del mismo mapa 1; "sala llena" se decide con `MapInfo(1).NumUsers = 2`, o sea cuando hay exactamente 2 personas en Ullathorpe; con 15 en Ullathorpe no hay deathmatch | `Declares.bas:32-33`; `Protocol.bas:16681`, `:16698`, `:16722`, `:16739`; `usercmds.rs:17-20` |
| Sólo se puede entrar "desde el mapa 1" y se chequea la cárcel como mapa 66, pero `Prision.map = 47` (Isla Beleta) | `Protocol.bas:16684-16689`, `:16725-16730`; `General.bas:204` |
| No hay reto a un jugador, ni apuesta, ni aceptación: es una sala común | — |
| En deathmatch morir revive y nunca se sale del modo | `Modulo_UsUaRiOs.bas:1119-1123` |
| Arenas sin salida: 238 (entrada desde 248), 840 (desde 836), 841 (desde 837); 861 y 868 (sin nombre). 237, 745 y 751 son arenas sin entrada ni salida | análisis de `Servidor/Maps/*.csm` |

### 3.11 Quests

IAO Clon: `modQuestIAO.bas` (245 líneas: `LoadQuest` `:33`, `AceptarQuest` `:104`, `InfoQuest` `:174`,
`FinalizarQuest` `:210`) + `Dat/Quests.dat` + paquetes `QuestAceptar/Abandonar/Informacion`, `QuestInfo`,
`QuestForm`. Imperium oficial: `IAO/frmQuest.frm`, `IAO/frmQuestActual.frm`. Imperium Clásico las trae en la
base 0.13. **Acá no hay nada** (ni módulo, ni `Quests.dat`, ni paquetes), sólo los NPC de 3.7.

### 3.12 Familiares y mascotas

Imperium: el druida/mago/cazador tiene un **familiar** propio con nombre, nivel, experiencia y habilidades
(`ICL/modFamiliar.bas`, 17 rutinas: crear al nacer `:62`, invocar `:167`, nivel `:471`, aprender habilidad `:666`;
`IAO/frmSeleccionFamiliar.frm`; InmortalAO `masc.TieneFamiliar`, `HandleAdoptarMascota` `INM/Protocol.bas:15402`,
veterinaria `INM/Acciones.bas:250`). Hechizos tipo 6.

Acá: mascotas de AO clásico (domar, `/QUIETO`, `/ACOMPAÑAR`, invocaciones; Rust `mascotas.rs`). `TipoHechizo`
sólo conoce 1, 2 y 4 (`Declares.bas:234-239`), así que:

- Hechizos 59 "Llamado al familiar" y 61 "Señal a tu mascota" (tipo 6, `Hechizos.dat` l. 1487 y 1531) no hacen
  nada y no tienen pergamino.
- **Hechizos 55 "Materializar: Comida" y 60 "Materializar: Bebida" (tipo 7) tienen pergamino en venta (objetos
  758 y 871) y no hacen nada**: el jugador paga por un hechizo vacío.
- Hechizo 66 "Terror" (tipo 8) igual, sin pergamino.

### 3.13 Correo, casamiento, amigos, subastas, transferencias, premios

| Sistema | Referencia | Acá |
|---|---|---|
| Correo | V0.9 `mod_Correos.bas` (277 líneas: enviar con objeto adjunto `:38`, retirar `:242`), `HandleEnviarCorreo` `V09/Protocol.bas:16023`, `frmcorreo.frm`. InmortalAO `HandleEnviarMensaje` `INM/Protocol.bas:15285` | Objeto buzón (`otCorreo = 48`) → `AccionParaCorreo` → `WriteShowCorreo` (`Acciones.bas:204-222`, `Protocol.bas:15157`). El `frmCorreo.frm` del cliente viejo **no manda ningún paquete**: es una ventana muerta. El cliente nuevo avisa que no está disponible |
| Casamiento | V0.9 `HandleCasamiento` `V09/Protocol.bas:16357`, `handleDivorciar` `:16412`, y no se puede atacar a la pareja. Imperium Clásico `HandleAcepto` `ICL/Protocol.bas:23434`, `HandleDivorcio` `:23514` | No existe |
| Amigos | V0.9 `AddAmigos/DelAmigos/OnAmigos/MsgAmigos`; InmortalAO `HandleFriends` `INM/Protocol.bas:5601`; Clásico `frmListaAmigos.frm` | No existe |
| Subastas | 3.7 | No existe |
| Transferir oro entre personajes | V0.9 `HandleTransferGOLD` `V09/Protocol.bas:15799`; InmortalAO `HandleBankTransferGold` `:5308`; Clásico `HandleTransferenciaOro` `ICL/Protocol.bas:23587`; IAO Clon `TransferGLD` | No existe |
| Premios / donador / skins / auras | V0.9 `HandleRPremios` `V09/Protocol.bas:16509`, `frmDonador`, `frmShop`, `frmSkins`, `mod_Auras.bas` | No existe |
| Chat global / de facción / privado | IAO Clon `GlobalMessage`, `pPrivate`; InmortalAO `HandleChatFaccion` `INM/Protocol.bas:15582`; Clásico `HandleChatGlobal` `ICL/Protocol.bas:22710` | Hay `/CMSG`, `/PMSG`, `/BMSG` (consejo) y susurro; no hay global ni de facción para jugadores (los `/REALMSG`, `/CAOSMSG`, `/CIUMSG` son de GM) |
| Ranking | No apareció en ninguna fuente como sistema de servidor (Clásico tiene `RECORDS.DAT` / `modUserRecords.bas`, que es otra cosa) | No existe |
| Sets de armadura | No apareció en ninguna fuente | No existe (no es un faltante de Imperium) |

### 3.14 Party / grupo

Acá: party de AO 0.12 por comandos (`mdParty.bas`, `clsParty.cls`; Rust `party.rs`), con ventana en el cliente
nuevo (`ventanas.rs:863`). IAO Clon y Clásico tienen `ShowPartyForm`/`RequestPartyForm` (ventana con miembros y
porcentajes); V0.9 cambió a "grupo style IAO". Equivalente funcional: sin faltante salvo invitar con clic.

### 3.15 Comandos de prueba y seguridad

- `HandleBeta` (`Protocol.bas:16908`): cualquier jugador se pone nivel 50 y skills 100. En producción está
  apagado (`server-rs/deploy/server.toml:22` `beta_packet_enabled = false`), pero el cliente nuevo todavía tiene
  el comando `/BETA` (`comandos.rs:133-139`). Conviene quitarlo del cliente.
- `ModBot*.bas` (1.092 líneas de bots de combate, `NPCType Bot = 11`) es **código muerto** en el VB6: nada llama
  a `BotAI`. No se portó y no hace falta.
- Pretorianos (`praetorians.bas`): no portado (D-028) porque los NPC 900-904 no existen en `NPCs.dat`.

---

## 4. Ventanas del cliente viejo contra el cliente nuevo

47 formularios en `Cliente/Codigo/Forms/`. "✔" = tiene equivalente y manda los mismos paquetes.

> **Hecho (C-003):** `frmPanelGm`, `frmCambiaMotd`, `frmForo` (con publicar), `frmCorreo` (ventana;
> falta el servidor), `frmMessageTxt`, `frmtip`, los enlaces del `frmLauncher` y editar web / códice
> del clan en la interfaz nueva (`gm.rs`, `foro.rs`, `pantallas.rs`, `ventanas.rs`).

| Formulario viejo | Función | Cliente nuevo |
|---|---|---|
| `frmConnect`, `frmCrearCuenta`, `frmPanelAccount`, `frmCrearPersonaje`, `frmCargando`, `frmPresentacion` | Entrar, cuenta, personajes | ✔ `pantallas.rs`, `cuenta.rs` |
| `frmLauncher` | Lanzador con enlaces (web, foro, manual) | ✘ lo reemplaza el actualizador (`actualizar.rs`); sin enlaces |
| `frmMain` | Juego, inventario, hechizos, minimapa | ✔ `hud.rs`, `clasica.rs` |
| `frmComerciar`, `frmBancoObj`, `frmBanco`, `frmComerciarUsu`, `frmCantidad` | Comercio, bóveda, oro, comercio entre usuarios | ✔ `ventanas.rs:224-404`, `:909` |
| `frmHerrero`, `frmCarp` | Fabricar | ✔ `:404`, `:458` (+ fabricar N) |
| `frmEntrenador` | Lista de criaturas del entrenador | ✔ (`TrainerCreatureList` → lista; `Train`) |
| `frmEstadisticas`, `frmSkills3` | Estadísticas y skills | ✔ `:779`, `:825` |
| `frmOpciones`, `frmCustomKeys`, `frmBindKey`, `frmNewPassword` | Opciones, teclas, macros, contraseña | ✔ `:979`, `teclas.rs`, `atajos.rs` |
| `frmMapa`, `frmMap` | Mapa del juego | ✔ `mapa_mundo.rs` (mejor que el viejo) |
| `frmGuildAdm`, `frmGuildBrief`, `frmGuildDetails`, `frmGuildFoundation`, `frmGuildLeader`, `frmGuildNews`, `frmCharInfo`, `frmSolicitud`, `frmCommet`, `frmPeaceProp`, `frmUserRequest`, `frmEligeAlineacion` | Clanes | ✔ `v_lista`, `v_lider`, `v_fundar`, `v_solicitud_clan`, `v_peticion`. **Parcial:** editar la web (`GuildNewWebsite`) y el codex (`ClanCodexUpdate`) sólo están en la interfaz clásica (`clasica_ventanas.rs`), no en la nueva (`ventanas.rs`); `frmGuildURL` idem |
| `frmSpawnList`, `frmMSG` | GM: lista de criaturas, pedidos SOS | ✔ `VLista` (`juego.rs:725`, `:734`) |
| `frmPanelGm` | GM: panel con ~70 comandos por botón | ✘ `juego.rs:749` ("usá los comandos") |
| `frmCambiaMotd` | GM: editar el mensaje del día | ✘ sólo muestra (`SetMOTD` no se manda) |
| `frmForo` | Leer **y publicar** en el foro | ✘ parcial: sólo lee (`ForumPost` no se manda) |
| `frmCorreo` | Correo | ✘ (y en el viejo tampoco hacía nada) |
| `frmMessageTxt` | 10 mensajes predefinidos | ✘ (los macros de comando cubren parte) |
| `frmtip` | Consejo del día al entrar | ✘ |
| `frmMensaje` | Cartel de mensaje del servidor | ✔ `mensaje()` |
| `Form1`, `FormTrasparencia`, `frmBot` | Pruebas del desarrollador | no hace falta |

Ventanas que tenían los parientes y que harían falta si se suman los sistemas de §3: `frmQuest`/`frmQuestActual`,
`frmSastre`, `frmAlquimia`/`frmDruida`, `frmSeleccionFamiliar`, `frmTorneo`/`FrmRetos`, `frmSubastar`,
`frmcorreo`, `FrmHogar`, `frmListaAmigos`, `frmBorrarPersonaje`, `frmRecuperarCuenta`, `frmShop`/`frmSkins`.
Nota: **no hay forma de borrar un personaje ni de recuperar una cuenta** en ninguno de los dos clientes de este
repo (V0.9 y Clásico tienen ambas).

---

## 5. Datos vacíos o inconsistentes

(Generado con `scratchpad/tools/datos.py` sobre `Servidor/` + `datos-editados/`.)

- **Objetos que ningún NPC vende ni tira, no se fabrican y no están en el piso** (por tipo):
  armas 40 de 94 (entre ellas Daga +4/+5, Espada de Lazurt, Espada Argentum, Arco Élfico, Arco Caza Demonios,
  Báculo de Larzüll, Arpones 1594-1596); armaduras 93 de 292 (todas las de Dragón 481-483, 873-878, 1213-1218,
  Legendaria, Placas +1/+2, Mithril mujer); **anillos y pendientes 24 de 26** (Pendiente del Sacrificio 1081,
  Anillo de Regeneración 670, Pendiente del Experto 1149, Brazalete del Ogro, Orbes…); flechas especiales 6 de
  10 (1082-1086); pociones de alquimia 9 de 15; llaves 99 de 100; Nudillos de Oro 1333; Unicornio 1351;
  Esposas 870; sacos de oro 753/754. Los "(Newbies)" se dan al crear el personaje (`TCP.bas:421-451`).
- **Hechizos:** 124 declarados; del 102 al 120 no existe la sección. Sin pergamino: 59, 61, 66, 97 "Bomba mágica",
  98, 100 "Llamarada", 101 "Tempestad", 121-124 (y 36/37/51, que son de NPC). Con pergamino y sin efecto: 55 y 60.
- **NPC definidos y sin colocar:** 55 (lista en 3.7 más fauna: Tigre 130, Oso pardo 131, Lobo Invernal 169,
  Dragón Rojo 520, Dark PleXus 602, Asolador de la Muerte 618/619, Vampiro Transformado 620, Guardia Imperial
  73/100, Alma de Morgolock 90).
- **Mapas:** 873. Con entrada y sin salida: 238, 355 (sin nombre, con los NPC 512 y 616), 840, 841, 861, 868.
  Aislados (ni entrada ni salida): 23, entre ellos las arenas 237, 745, 751 y "Instalaciones Secretas" 249.
- `MapaDuelo`/`MapaDeath` = 1 y `Prision.map = 47` (3.10).
- Ropa de la Milicia para bajos: objeto equivocado (3.2).

---

## 6. Lista priorizada de faltantes

Dónde: **S** servidor (`ao-game`, con opción `[compat]` como las D-0xx), **C** cliente nuevo, **D** datos
(`datos-editados/`). Esfuerzo: S (< 1 día), M (1-3 días), L (más).

**Estado (fila 69 de `PLANES.md`):** hecho en servidor/datos, cada uno con su opción `[compat]`:
#1-#7, #15, #52 y #53 (D-094, `alineacion`), #8 (D-105), #9 (D-095), #10 (D-096), #11-#13 (D-097),
#14 (D-098), #16 (D-105 runa en venta, D-099 `/HOGAR` muerto), #18 (D-100), #19 (D-101), #23 (D-102),
#24 (D-105, textos), #28 (D-105, salvo 861/868 que el servidor no carga), #30 (D-103), #44 (D-104).
Falta la parte de cliente de #5 (confirmación; el servidor pide `/RETIRAR` dos veces) y elegir el
hogar al crear el personaje (hoy los clientes mandan siempre Nix: todos nacen imperiales).
Después: #21, #22, #29, #31 y #38 en D-175..D-179; #25/#26 en D-162..D-164; #43 en D-160; #34
quests y #39 torneos en D-190..D-198; #36, #37 y #47 en D-205..D-208; `PuedeAyudar` de #6 en D-260;
#42 (servidor) en D-252/D-264; #50 en D-263; #27 en D-265; #51 en D-266; #40 en D-267.
**Siguen abiertos:** #35 familiares y #41 casas (sistemas grandes, ver D-266/D-267 y abajo), la
velocidad montado de #42 (sólo cliente) y lo de cliente de #5 y del hogar al crear el personaje.

### P0 — hoy no se puede jugar el sistema

| # | Qué falta o está roto | Evidencia | Cambio propuesto | Dónde | Esf. |
|---|---|---|---|---|---|
| 1 | Los personajes nacen sin alineación (0/0/0) | `TCP.bas:464`, `:1226-1243`; `tcp.rs:1518` | En `connect_new_user`, después de `reset_facciones`: `ciudadano = 1` (o `republicano = 1` si el hogar elegido es de la República), como `INM/TCP.bas:443-448` y `V09/TCP.bas:501-506`. Al entrar un personaje existente con los seis campos en 0, ponerle `ciudadano = 1` (migración, con log) | S | S |
| 2 | No se cuentan las muertes de renegados, ciudadanos ni republicanos | `Modulo_UsUaRiOs.bas:1291-1300`; `muerte.rs:221-243` | En `contar_muerte` sumar además `renegados_matados`, `ciudadanos_matados`, `republicanos_matados` según el estado civil del muerto cuando no es de un ejército (`V09/Modulo_UsUaRiOs.bas:1480-1500`). Opcional como V0.9: no contar si el matador tiene > 10 niveles más o el muerto está desnudo | S | S |
| 3 | El NPC que convierte en ciudadano imperial mira el índice del NPC en vez del usuario | `Acciones.bas:118-134`; `acciones.rs:195-226` (R-048) | Usar al usuario (`ui`) en el chequeo y en `rango = 0`. Aceptar sólo renegados (o sin alineación); si mató gente del bando, aplicar el perdón del #4 | S | S |
| 4 | El "perdón" no existe: el NPC nombra `/PERDON`, que es de GM | `Acciones.bas:126`, `:138`; `Protocol.bas:8721-8760` | Elegir una de las dos reglas de la familia y aplicarla en el clic al NPC 18: (a) V0.9: cobrar 100.000 de oro (`V09/ModFacciones.bas:38`, `:63-70`), o (b) InmortalAO: gratis, poniendo en 0 los matados de ese bando (`INM/Acciones.bas:286-322`). Corregir el texto del NPC para que no hable de `/PERDON` ni de experiencia. El fundador de un clan no puede cambiar (`INM/Acciones.bas:279-284`) | S | S |
| 5 | No hay forma de volverse renegado | `ModFacciones.bas:416-418`; `Protocol.bas:6214-6260`; `facciones.rs:603-651` | `/RETIRAR` sin Noble seleccionado y sin ejército: si es ciudadano o republicano, nivel > 14 y sin clan → `renegado = 1`, los otros dos en 0, hogar Rinkel, `CharStatus` al área (`V09/Protocol.bas:15529-15570`). En el cliente, pedir confirmación antes de mandar `LeaveFaction` | S + C | S |
| 6 | **[✔ D-094, D-260]** Se puede atacar al propio bando sin consecuencia | `SistemaCombate.bas:1153-1165`; `combate.rs:1157` | En `puede_atacar`: bloquear (ciudadano o Armada) ↔ (ciudadano o Armada) y (republicano o Milicia) ↔ (republicano o Milicia) con el mensaje que ya existe ("…escribe /RETIRAR…"), como `INM/SistemaCombate.bas:1241-1250`. Aplicar lo mismo a robar (`INM/SistemaCombate.bas:1340-1350`) y a los hechizos de ayuda si se quiere (`PuedeAyudar`, `INM/SistemaCombate.bas:1365-1395`) | S | S |
| 7 | Enlistarse es inalcanzable aun con 1-6 (requisitos mal armados) | `ModFacciones.bas:9-29`, `:77-100`, `:151-172` | Con #2 los contadores ya suman. Además: el Caos debe exigir `renegado = 1` (`V09/ModFacciones.bas:157-160`) y dejar limpio el estado civil; revisar las cifras con el dueño (hoy 15/10/30 muertes y niveles 25/25/40; V0.9 usa 15/15/30) | S | S |
| 8 | Los convertidores sólo están en Rinkel | `datos-editados/Dat/NPCs.dat:3820`, `:3832`; mapa 20 | Colocar el 171 en una ciudad imperial (Nix 34 o Banderbill 59/60) y el 173 en una republicana (Illiandor 194 o Suramei 184), cerca del sacerdote; dejarlos también en Rinkel (neutral, donde llega el renegado) | D | S |
| 9 | `/DUELO` y `/DEATH` usan Ullathorpe como sala | `Declares.bas:32-33`; `usercmds.rs:17-20`; `Protocol.bas:16671-16746` | Mover a opciones de `server.toml` (`mapa_duelo`, `mapa_death`, posiciones) apuntando a una arena real (238 u 840/841, que hoy no tienen salida y por eso sirven: se sale con `/SALIRDUELO`). Quitar "sólo desde el mapa 1" (permitir desde cualquier ciudad segura) y usar `Prision.map` para el chequeo de cárcel. Al morir en deathmatch, dejar `EnDeath` coherente | S + D | S |

### P1 — lo tenía Imperium / CoverAO y acá falta o anda mal

| # | Qué falta o está roto | Evidencia | Cambio propuesto | Dónde | Esf. |
|---|---|---|---|---|---|
| 10 | `/APOSTAR` no funciona con el Timbero (y sí con los piratas) | `Protocol.bas:6094`; `usercmds.rs:870`; NPC 144 `NpcType=12`, piratas `NpcType=7` | Aceptar `NpcType = 12` como timbero (y dejar de aceptar el 7), como `V09/Declares.bas:389-405` | S | S |
| 11 | Milicia: ropa equivocada para enanos y gnomos (1587 imperial) | `ModFacciones.bas:128-132`; `obj.dat` OBJ1587/OBJ1589 | Dar 1589 | S | S |
| 12 | `RecompensaMilicia` usa la tabla de la Armada | `ModFacciones.bas:307-308`, `:580-594` | Usar `matados_milicia` | S | S |
| 13 | Ropa de facción: clases sin ropa (Ladrón y trabajadoras) por `Case` duplicado | `ModFacciones.bas:63-65`, `:287-289` | Definir con el dueño qué ropa reciben (p. ej. la del Mercenario) o impedirles enlistarse con un mensaje | S | S |
| 14 | El newbie que sube de nivel dentro del dungeon va siempre a Ullathorpe | `Modulo_UsUaRiOs.bas:612-617`; `niveles.rs:341` | Mandarlo a su ciudad de hogar / de su bando (misma función que usa la runa, D-089), como `INM/Modulo_UsUaRiOs.bas:472-483` | S | S |
| 15 | Clic sobre un personaje sin alineación no muestra estado; color gris "de renegado" | `GameLogic.bas:788-794`; `Modulo_UsUaRiOs.bas:1740-1756` | Se resuelve con #1. Mientras tanto, tratar 0/0/0 como ciudadano en `user_type_color` y `LookatTile` | S | S |
| 16 | El muerto sin runa no puede volver; la runa no se vende | 3.4; `datos.py` (606 sólo en el piso de 60, 62, 117, 257) | (a) Vender la runa 606 en los comerciantes generales de cada ciudad (NPC 80 y equivalentes). (b) Decidir con el dueño si `/HOGAR` muerto y sin sacerdote seleccionado lleva al sacerdote del hogar (como `V09/Protocol.bas:15592-15600`), manteniendo el uso de D-074 cuando hay un sacerdote seleccionado | D + S | S |
| 17 | **[✔ C-003]** Montura en el cliente nuevo: `montando` no se usa | `juego.rs:191`; `Cliente/Codigo/Modules/TileEngine.bas:684-688` | En `posicion_legal` (`mundo.rs:308`), si `montando`, no permitir baldosas con trigger 1, 2, 4 o ≥ 20; no reproducir pasos; mostrar "Montando" en el estado (`hud.rs:597`) | C | S |
| 18 | Equitación y Navegación no suben nunca por uso | lista de `SubirSkill` (3.8) | Subir Equitación al caminar montado y Navegación al navegar (con el mismo intervalo que usa Supervivencia), o bajar los `MinSkill` de las monturas | S (o D) | S |
| 19 | Pergaminos en venta de hechizos que no hacen nada (55 Materializar: Comida, 60 Materializar: Bebida) | `Hechizos.dat` l. 1372 y 1507 (`Tipo=7`); `Declares.bas:234-239`; objetos 758 y 871 | Implementar el tipo 7 (crear el objeto indicado a los pies del lanzador; en la familia es "materializa") o sacar los dos pergaminos de la venta | S o D | S |
| 20 | **[✔ C-003]** Foro: no se puede publicar | `comandos.rs` (sin `ForumPost`); `juego.rs:662-672`; `frmForo.frm` | Agregar a la ventana del foro "Nuevo mensaje" (título + texto) que mande `ForumPost` | C | S |
| 21 | **[cliente: ventana ✔ C-003; falta servidor y protocolo]** Correo: buzones en los mapas que no hacen nada | `Acciones.bas:204-222`; `juego.rs:675` | Corto: sacar el aviso y no hacer nada, o quitar los buzones. Completo: portar `V09/mod_Correos.bas` (mensaje + un objeto adjunto, guardado en el charfile) con paquetes nuevos y ventana | S + C | L |
| 22 | Subastadores (12+ ciudades) sin función | NPC 164; 3.7 | Portar la subasta simple de IAO Clon (`IAOC/mod_subastas.bas`, 183 líneas: una subasta a la vez, anuncio global, `/SUBASTAR precio` y `/OFERTAR monto`, cierre por minutos); o quitar los NPC | S + C | M |
| 23 | Veterinarias (12+ ciudades) sin función | NPC 121; `INM/Acciones.bas:250-273` | Mínimo sin familiares: que curen/reaparezcan las mascotas domadas del jugador. Completo: ver #35 | S | S |
| 24 | Cazarecompensas (6 mapas), presentadores de quest (4 colocados) y sus textos prometen sistemas que no existen | 3.7 | Hasta implementar #34/#40: cambiar el `Desc` para que no prometan nada, o retirarlos de los mapas | D | S |
| 25 | **[✔ D-163]** Alquimia: skill, clase druida y 9 pociones sin forma de fabricarlas | 3.8; `obj.dat` 889-896, 649, 1096 | Portar `CraftAlquimia` (`V09/Protocol.bas:2531`, `V09` `ObjDruida.dat`; `IAOC` `Objalquimia.dat`): lista de recetas (raíces + botella), ventana como la del carpintero. Reusa `ShowCarpenterForm`/`CarpenterObjects` si no se quiere tocar el protocolo | S + C + D | M |
| 26 | **[✔ D-164]** Sastrería: skill y clase Sastre sin uso; las pieles sólo se venden | 3.8 | Portar `CraftSastre` (`V09/Protocol.bas:2570`, `ObjSastre.dat`; `IAOC` `Objsastrero.dat`) igual que #25 | S + C + D | M |
| 27 | **[✔ D-265]** Objetos de alto nivel inalcanzables (armaduras de dragón, anillos/pendientes, flechas especiales, Pendiente del Sacrificio) | §5 | Repartirlos como drops de jefes (formato `ObjN=idx-cant-prob` de D-080) o en vendedores; definir con el dueño cuáles quedan como premio de evento | D | M |
| 28 | Arenas sin salida y mapas trampa | §5: 238, 355, 840, 841, 861, 868 | Agregar una salida (teleport) o marcarlas como destino sólo de `/DUELO`; revisar 355 | D | S |
| 29 | Reto 1 a 1 a un jugador (con aceptación) | `INM/Protocol.bas:14781-14850`; `ICL/Retos.bas` | Sobre #9: `/RETAR` al último jugador cliqueado en zona segura, pregunta al otro, los dos van a la arena y vuelven al terminar (ganador anunciado). Apuesta de oro opcional como `ICL/Retos.bas:175` | S + C | M |
| 30 | Morir dentro de la ciudad que te protege tira todo el inventario | `UserDie` (`muerte.rs:255-350`); `V09/Modulo_UsUaRiOs.bas:1339` | No tirar objetos si el mapa es ciudad segura para el muerto (`ciudades.rs`), como el `Pk = False` de V0.9 | S | S |
| 31 | Transferir oro a otro personaje | `V09/Protocol.bas:15799`; `ICL/Protocol.bas:23587` | Comando `/TRANSFERIR nick cantidad` frente al banquero (del banco al banco del otro, conectado o no) | S + C | S |
| 32 | **[✔ C-003]** Panel de GM, edición del MOTD y lista de usuarios | §2.1, §4 | Ventana de GM con los botones del `frmPanelGm` (los comandos ya existen en `comandos.rs`); en la ventana del MOTD, caja de texto + "Guardar" que mande `SetMOTD`; botón "Usuarios" que mande `RequestUserList` | C | M |
| 33 | **[✔ C-003]** Editar web y codex del clan en la interfaz nueva | `clasica_ventanas.rs` (sí), `ventanas.rs` (no) | Llevar los dos botones a `v_lider` | C | S |

### P2 — sistemas grandes u opcionales, y pulido

| # | Qué falta | Evidencia | Cambio propuesto | Dónde | Esf. |
|---|---|---|---|---|---|
| 34 | Quests | 3.11 | Portar `IAOC/modQuestIAO.bas` + `Quests.dat` (matar N criaturas / traer N objetos, premio en oro, experiencia y objeto), con los NPC 150-153 y los jefes 160-162; ventana tipo `frmQuest` | S + C + D | L |
| 35 | **[abierto: L]** Familiares | 3.12 | Portar la versión reducida de InmortalAO (adoptar con la veterinaria si Domar ≥ 65, invocar con el hechizo 59, curar/resucitar) antes que la completa de Clásico (`ICL/modFamiliar.bas`) | S + C + D | L |
| 36 | Casamiento | 3.13 | `/CASAR`, `/ACEPTO`, `/DIVORCIO` frente al sacerdote; no atacar a la pareja (`V09/Protocol.bas:16357-16450`) | S + C | M |
| 37 | Lista de amigos | 3.13 | Lista por personaje, aviso de conexión y mensaje privado (`INM/Protocol.bas:5601`) | S + C | M |
| 38 | Chat global y de facción para jugadores | 3.13 | `/GLOBAL texto` con intervalo y nivel mínimo; `/FMSG` a los de tu ejército (`INM/Protocol.bas:15582`) | S + C | S |
| 39 | Torneos automáticos y eventos | 3.10; `INM/Torneos.bas`, `INM/Arenas.bas`, `INM/CapturaLaBandera.bas` | Después de #9 y #29. `modTorneo.bas` de este repo no sirve de base | S + C | L |
| 40 | **[✔ D-267; cliente: botones/ventana]** Sistema de "buscados" del Cazarecompensas | `IAO/frmBuscadoInfo.frm`, `IAO/frmagregarusuariobuscado.frm` | Sólo hay cliente oficial como referencia; habría que diseñarlo | S + C | L |
| 41 | **[abierto: L]** Casas en venta ("Propiedades <ciudad>", 99 llaves) | 3.7; §5 | Sin referencia de servidor; diseñar o descartar | S + D | L |
| 42 | **[servidor ✔ D-252, D-264; falta cliente: velocidad ×1,2 montado]** Velocidad de monturas y reglas de V0.9 (no en dungeons, no navegando, restaurar arma/escudo al bajar) | `V09/Trabajo.bas:2344-2400`; `V09/Declares.bas:928` | Campo `Velocidad` en `obj.dat` y aviso al cliente; hoy la montura es sólo estética | S + C + D | M |
| 43 | **[✔ D-160]** Cascos y escudos en la herrería | `V09` `CascosHerrero.dat`, `EscudosHerrero.dat` | Dos listas más en la ventana del herrero | S + C + D | M |
| 44 | Pasajes: validar que el pase sea del puerto donde estás y usar `NpcType = 7` en vez del nombre | `InvUsuario.bas:1358-1385`; `V09/InvUsuario.bas:1378-1400` | Comparar `obj.desde_map` con el mapa del jugador | S | S |
| 45 | **[✔ C-003]** Noche y partículas de mapa en el cliente nuevo | `juego.rs:626`, `:903`; `TCP.bas:1629` | Oscurecer con `SendNight`; dibujar `ParticleCreate` | C | S |
| 46 | **[✔ C-003]** Aviso al entrar/salir de zona segura o ciudad enemiga | changelog de V0.9; `coverao-datos.json` ya trae `faccion`/`ciudad_segura` por mapa | Mensaje en consola al cambiar de mapa | C | S |
| 47 | Borrar personaje y recuperar cuenta | §4; `V09C` `frmBorrarPersonaje.frm`, `frmRecuperarCuenta.frm` | Paquetes nuevos + pantallas (la cuenta ya guarda pregunta/respuesta al crearse, `Protocol.bas:16780-16799`) | S + C | M |
| 48 | **[✔ C-003]** Mensajes predefinidos, consejo del día, enlaces del lanzador | §4 | Menores; los macros cubren los mensajes | C | S |
| 49 | **[✔ C-003]** Quitar `/BETA` del cliente nuevo | `comandos.rs:133-139`; `server.toml:22` | Borrar el comando | C | S |
| 50 | **[✔ D-263]** Hechizos sin pergamino (97 Bomba mágica, 100 Llamarada, 101 Tempestad, 121-124) y secciones 102-120 inexistentes | §5 | Decidir cuáles son de jugador y crear el pergamino; bajar `NumeroHechizos` o completar | D | S |
| 51 | **[✔ D-266]** NPC definidos sin colocar (fauna y jefes: Dragón Rojo 520, Dark PleXus 602, Asolador 618/619, Vampiro 620, entrenador 60) | §5 | Colocarlos o borrarlos; con un entrenador colocado `/ENTRENAR` vuelve a servir | D | S |
| 52 | Beneficios de ataque en ciudad con mapas viejos (58-60, 151, 156) | `SistemaCombate.bas:1167-1188` | Código muerto; eliminar o rehacer con `CiudadesFaccion.dat` | S | S |
| 53 | El Caos como salida del Caos deja `Renegado = 1` pero la Armada deja `Ciudadano = 1` aun expulsado por atacar ciudadanos | `ModFacciones.bas:388-391` | Si la expulsión es por agresión, dejar renegado (`INM/Modulo_UsUaRiOs.bas:1878-1890` `VolverRenegado`) | S | S |

**Totales:** P0 = 9 · P1 = 24 · P2 = 20 · total 53.

Orden sugerido: 1 → 2 → 3/4 → 5 → 6 → 7 → 8 (todo el bloque de alineación es chico y se prueba junto, con un test
tipo `ao-server/tests/facciones.rs`), después 9, 10-16, y recién ahí los oficios (25, 26) y los sistemas grandes.

---

## 7. Qué se verificó y qué no

- Verificado leyendo código y datos: todo lo de §2, §3.1-3.10, §4 y §5. Los conteos de §5 salen de un script
  (`scratchpad/tools/datos.py`) que lee los `.csm` con el mismo formato que `server-rs/tools/csm_check.py`.
- "Inalcanzable" en §5 significa: ningún NPC colocado lo vende, ningún NPC lo tiene como drop, no está en las
  listas de herrería/carpintería, no está en el piso de ningún mapa y no lo entrega el código. No se revisaron
  cofres ni entregas de GM.
- No se ejecutó ningún servidor de referencia. Las reglas de Imperium son las de sus clones y de CoverAO V0.9;
  el servidor oficial de Imperium no es público, así que las cifras exactas del Imperium original (muertes para
  enlistarse, costo del perdón) **no se pudieron confirmar**: se dan las de V0.9 e InmortalAO.
- De CoverAO V0.9 se leyó el servidor a fondo en facciones, hogar, runa, muerte y monturas; del cliente sólo la
  lista de formularios. El `CoverAOSetup.exe` de 2024 (1,2 GB) no se descargó.
- Los rangos de línea de las fuentes externas (`V09/`, `INM/`, `ICL/`, `IAOC/`) marcan dónde empieza la rutina
  citada; el final del rango es aproximado.
