# Referencia AO — cómo lo resuelven otros Argentum Online y qué le falta a CoverAO

Documento de consulta para terminar CoverAO comparando contra Argentum Online de código abierto
más maduros. Cada afirmación sobre CoverAO lleva `archivo:línea`. "VB6" = `Servidor/Codigo/`
(lo que replica el servidor Rust en `server-rs/crates/ao-game`). Los clones de referencia están en
`/tmp/claude-0/s/767515141981/scratchpad/ref/` (se leyeron, no se ejecutó nada).

Veredictos: **igual** · **bug en CoverAO** · **CoverAO no lo tiene** · **diferencia de diseño**.

---

## 1. Referencias usadas

| Referencia | Repo / commit | Licencia | Qué es | Qué tan cerca está de CoverAO |
|---|---|---|---|---|
| **AO Libre, servidor** | `github.com/ao-libre/ao-server` @ `ca6ad7ff428a585475373474ec5640eabe05961b` (2024-02-26) | AGPL-3.0 | Servidor VB6 0.13.x (changelog hasta 0.13.8.1) mantenido por la comunidad | **Muy cerca**: mismo árbol de módulos (`Modulo_UsUaRiOs.bas`, `InvUsuario.bas`, `Trabajo.bas`, `modGuilds.bas`, `mdParty.bas`…), mismas fórmulas base (vida por nivel, comercio, `Balance.dat`). Es la mejor referencia "de servidor". |
| **AO Libre, cliente** | `github.com/ao-libre/ao-cliente` @ `7d32d61759d6b95069aba72ae12bed03c1d13700` (2025-09-22) | AGPL-3.0 | Cliente VB6 0.13.x | Cerca del cliente viejo de CoverAO (mismas pantallas: `frmOpciones`, `frmCustomKeys`, `frmMapa`, `ChangeInventorySlot`). |
| **Argentum 20 (AO20 / ao-org), cliente** | `github.com/ao-org/argentum-online-client` @ `2fec5916ed2c8c56f1747938ed0085585429a735` (2026-12-11) | AGPL-3.0 | Cliente VB6 "AO20", el más avanzado y vivo (su README dice que el cliente VB6 llegó a fin de vida en v5.6.64; el servidor VB6 sigue) | Más lejos (protocolo nuevo, multilenguaje), pero es la mejor referencia de **interfaz**: descripción de objetos, mapa del mundo con criaturas/drops, teclas configurables, opciones. |
| **AO20, recursos** | `github.com/ao-org/Recursos` @ `0097eeba59fdbf309f68e3b2aaab56d364ab2730` | Licencia propia de Noland Studios (no comercial, ver `license.txt`) | `Dat/obj.dat`, `Dat/npcs.dat`, `init/SP_LocalMsg.dat` (mensajes del servidor AO20), `OUTPUT/DefaultKey.ini` | Sirve para ver datos y mensajes del servidor AO20 (runas, `/HOGAR`, formato de drops). **No copiar recursos** (licencia). |
| AO20, servidor | `github.com/ao-org/argentum-online-server` | — | — | **No se pudo clonar**: `git clone` pidió credenciales y `raw.githubusercontent.com` / la API devolvieron 404/403 (hoy parece privado o movido). Su comportamiento se dedujo de los mensajes de `Recursos/init/SP_LocalMsg.dat` y del cliente. |
| ImperiumAO | — | — | — | No se encontró código fuente público. Dato curioso: el `obj.dat` de CoverAO arranca con `'ImperiumAO DAT: obj.dat` (`Servidor/Dat/obj.dat`, línea 1, UTF-16), o sea que los datos de objetos vienen de ImperiumAO. |
| AO 0.11/0.12 "oficial" | — | — | — | No se clonó un 0.12 aparte: AO Libre 0.13 contiene los comentarios de cambios desde 0.11/0.12 (ToxicWaste, Maraxus, ZaMa…), así que sirve de proxy. Donde cito 0.12 de memoria lo digo. |

Ambos (CoverAO y AO Libre) descienden de AO 0.11/0.12: CoverAO viene de **HunterAO** sobre 0.12 (los comentarios
de `CheckUserLevel` son idénticos hasta 2009, `Servidor/Codigo/Modulo_UsUaRiOs.bas:326-339`), con agregados propios
(Milicia/República, monturas, runas, pases, nudillos, bots, torneos).

---

## 2. Sistema por sistema

### 2.1 Creación de personaje y atributos

**Referencia (AO Libre 0.13):** los atributos los **tira el servidor** con dados: `HandleThrowDices`
pone cada atributo en `RandomNumber(DiceMinimum, DiceMaximum)` (`ao-server/Codigo/Protocol.bas:1746-1764`), con
`MinDados=18`, `MaxDados=20` en `Server.ini:21-22`. Después suma el modificador de raza de `Balance.dat [MODRAZA]`.
Un personaje típico arranca con Constitución 18-22. (En el 0.12 clásico, de memoria, era
`MaximoInt(15, 13 + RandomNumber(0,3) + RandomNumber(0,2))` ⇒ 15-18; no verificado en un clon.)
El cliente nunca manda los atributos: sólo pide tirar dados.

**CoverAO:** reparto de puntos **en el cliente**: 40 puntos, cada atributo arranca en 6 y va de 6 a 18
(`server-rs/crates/ao-client/src/pantallas.rs:35` `PUNTOS_ATRIBUTOS = 40`, `:50` `atributos: [6; 5]`,
`:470-474` tope 18 / piso 6; igual que el cliente viejo `Cliente/Codigo/Forms/frmCrearPersonaje.frm:1775-1780`).
El cliente manda los cinco valores en `LoginNewChar` (`Servidor/Codigo/Protocol.bas:1402-1406`) y el servidor sólo
les suma `ModRaza` (`Servidor/Codigo/TCP.bas:332-336`) y rechaza si Fuerza = 0 (`TCP.bas:338-342`).
**No valida** que sumen 70, ni el rango 6..18 (Rust igual: `server-rs/crates/ao-game/src/tcp.rs:490-505`).
Skills: valida que el total no pase de 10 (`TCP.bas:350-355`). Oro inicial 39.700 (`TCP.bas:412`).

Además, el formulario muestra **modificadores de raza que no son los del servidor**. Cliente
(`pantallas.rs:22-29`, orden F/A/I/C/Con, razas Humano, Elfo, Drow, Gnomo, Enano, Orco = `eRaza`,
`Servidor/Codigo/Declares.bas:121-128`) contra `Servidor/Dat/Balance.dat:1-31`:

| Raza | Cliente muestra | Servidor aplica |
|---|---|---|
| Humano | +1 +1 0 0 +2 | +2 +1 +1 0 +2 |
| Elfo | 0 +3 +1 +2 +1 | 0 +3 +3 +2 0 |
| Drow | +1 +1 +2 −3 0 | +1 0 +2 −1 +1 |
| Gnomo | −5 +4 +3 +1 0 | −5 +2 +4 0 −1 |
| Enano | +3 −1 −6 −3 +3 | +3 −1 −7 −1 +4 |
| Orco | +5 −2 −6 −2 +6 | +5 −2 −6 −4 +3 |

Veredicto: **diferencia de diseño** (reparto vs dados) + **bug en CoverAO** (servidor confía en el cliente; el
cliente muestra modificadores equivocados). El reparto es lo que provoca la vida baja de los magos (2.2).

### 2.2 Vida, maná y energía al subir de nivel

**Fórmula (igual en los dos):** `Promedio = ModVida(clase) − (21 − Constitución) × 0,5`
(CoverAO `Servidor/Codigo/Modulo_UsUaRiOs.bas:412`; AO Libre `ao-server/Codigo/Modulo_UsUaRiOs.bas:730`).
Se tira `aux = RandomNumber(0,100)` y el aumento es Promedio ± algo según `Balance.dat [DISTRIBUCION]`.
Vida inicial: `15 + RandomNumber(1, Con \ 3)` (CoverAO `TCP.bas:369-372`; AO Libre `TCP.bas` ~504-508, igual).

Diferencias:

| | CoverAO | AO Libre 0.13 |
|---|---|---|
| `ModVida` Mago | 7 (`Servidor/Dat/Balance.dat:181`) | 7,5 (`ao-server/Dat/Balance.dat:150`) |
| Otras | Guerrero 10, Cazador 10, Paladín 9,5, Clérigo 8,6, Bardo 8,1, Druida 8,2, Asesino 8,7, Ladrón 7… (`Balance.dat:171-189`) | Guerrero 10, Cazador 9,5, Paladín 9,5, Ladrón 10, Clérigo/Bardo/Druida/Asesino 8,5 (`Balance.dat:140-152`) |
| Distribución | E1..E5 = 20 c/u, S1..S4 = 25 c/u (`Balance.dat:191-202`) ⇒ mucha varianza | E = 10/20/40/20/10, S = 10/40/40/10 (`Balance.dat:154-165`) ⇒ casi siempre el promedio |
| Promedio entero | El mago usa un caso aparte 33/33/34 % de +1/0/−1 (`Modulo_UsUaRiOs.bas:436-443`); el resto usa `DistribucionSemienteraVida(1)` en vez de `DistribucionEnteraVida(1)` (`:445`) | Corregido el 08/04/2011 (Amraphen, `Modulo_UsUaRiOs.bas:663`); el caso especial del mago se sacó (el TODO de CoverAO `:435` decía "sacar en la 0.13") |
| Maná mago | `2,7 × INT` (`:489`) | `2,8 × INT` |
| Constitución típica | la que el jugador deje: un mago suele dejarla en 6 | 18-22 (dados 18-20 + raza) |

En el Rust: misma fórmula (`server-rs/crates/ao-game/src/niveles.rs:14-61` y `:193-213`), más un **piso** opcional
`vida_minima_por_nivel` (D-067): `server-rs/deploy/server.toml:27` lo pone en **1**, y `tcp.rs:322-345`
(`reparar_vida_maxima`) sube al entrar a quien tenga menos de `15 + (nivel−1)·1`.

Veredicto: **diferencia de diseño con efecto de bug**: la fórmula de AO supone Constitución ≈ 18-21; con el
reparto de CoverAO la Constitución baja da promedios ≤ 0. Ver respuesta (a) en la sección 4.

Energía: `AumentoSTDef = 15`, mago 14, leñador 38, minero 40, pescador 35, ladrón 18
(`Declares.bas:444-449`) — **igual** al 0.12/0.13. Golpe: +1..+3 por clase (`Modulo_UsUaRiOs.bas:465-531`) — igual.
Experiencia por nivel: ×1,4 / ×1,35 / ×1,3 / ×1,225 / ×1,25 con tope nivel 50 (`:388-400`); AO Libre usa
otros tramos (`ao-server/Codigo/Modulo_UsUaRiOs.bas:713-727`) — diferencia de diseño.

### 2.3 Pociones (`TipoPocion`)

Ambos: `If muerto Then Exit` y luego intervalo `IntervaloPermiteGolpeUsar` (CoverAO `InvUsuario.bas:1070-1080`;
AO Libre `InvUsuario.bas:1796-1806`).

| Tipo | CoverAO VB6 | AO Libre 0.13 | Veredicto |
|---|---|---|---|
| 1 Amarilla (agilidad) | +Min..MaxModificador, tope `MAXATRIBUTOS`, dura `DuracionEfecto` (`InvUsuario.bas:1086-1098`) | igual + tope 2× atributo original | igual (sin tope 2×) |
| 2 Verde (fuerza) | ídem (`:1100-1113`) | ídem | igual (sin tope 2×) |
| 3 Roja (vida) | +Min..Max (`:1115-1123`) | igual | igual |
| 4 Azul (maná) | `+4 % MaxMAN + ELV\2 + 40/ELV` (`:1125-1134`) | igual | igual |
| **5 Violeta** | **saca la parálisis**; si no estás paralizado dice "Solo puedes utilizarla si estas paralizado" y no la gasta (`:1136-1146`) | **cura veneno** (`otCuraVeneno`, `InvUsuario.bas:1897-1902`); se consume siempre | **bug en CoverAO** |
| 6 Negra | pone Liderazgo en 100 (`:1148-1150`; la usa el "Manual de Liderazgo", obj 1110) | mata al usuario ("pierdes el conocimiento") | diferencia de diseño |
| 7 Remover parálisis | **inalcanzable**: escribe "Solo puedes usarla si te encuentras vivo" y `Exit Sub` antes del código (`:1152-1165`) | no existe | bug en CoverAO |
| 8 (Portal, obj 895), 9 (Anti-Estupidez, obj 896) | sin `Case`: no hacen nada | no existen | CoverAO no lo tiene |

Datos (`Servidor/Dat/obj.dat`, UTF-16; líneas del archivo convertido): 166 "Poción Violeta" (≈ l. 485) y 890
"Poción Violeta (Alquimia)" (≈ l. 547) tienen `TipoPocion=5`, y **también** 893 "Poción de Remover Parálisis
(Alquimia)" (≈ l. 557) tiene `TipoPocion=5`. El veneno existe y mata: lo aplican NPCs y golpes
(`MODULO_NPCs.bas:606`, `SistemaCombate.bas:1435`, hechizo `modHechizos.bas:670`) y descuenta 1-5 de vida por tick
(`General.bas:1110-1124`). Hoy la única cura es el hechizo (`modHechizos.bas:707`).
Rust replica todo (`server-rs/crates/ao-game/src/inv.rs:1180-1214`).

### 2.4 Runa / teletransporte / volver a la ciudad

**Referencias:**
- AO Libre 0.13 no tiene runa. Tiene **`/HOGAR` sólo para muertos** (`ao-server/Codigo/Protocol.bas:1552-1582`):
  exige estar muerto ("Debes estar muerto para utilizar este comando."), no estar en mapa restringido ni en la cárcel,
  y arranca un viaje a la ciudad `Hogar` que tarda `(distancia+1)×20` s con tope 60 s; repetir el comando lo cancela
  (`goHome`, `Modulo_UsUaRiOs.bas:2958-2990`).
- AO20 tiene las dos cosas (mensajes del servidor en `Recursos/init/SP_LocalMsg.dat`): `/HOGAR` sólo muerto
  (Msg524 "Escribe /HOGAR si deseas regresar rápido a tu hogar." al morir; Msg1272/1995 "Debes estar muerto…";
  Msg1994 "Volverás a tu hogar en ¬1 segundos.") y **"Runa Hogar"** (`Recursos/Dat/obj.dat`, OBJ6280, `ObjType=45`,
  `Cooldown=45`, se consume, viaje con barra de progreso `Accion_Barra.Runa` en
  `argentum-online-client/CODIGO/ModUtils.bas:305-306`) que se usa **vivo** y sólo en zona segura (Msg692
  "Solo podes usar tu runa en zonas seguras", Msg691 no en cárcel). Los objetos en general no se usan muerto (Msg752).

  O sea: **en ningún AO de referencia el muerto usa la runa; el muerto usa `/HOGAR`.**

**CoverAO:**
- La runa (`otRuna = 38`, que choca con `otMapas = 38`, `Declares.bas:` enum `eOBJType`) no está en `UseInvItem`
  sino en **`EquiparInvItem`** (`InvUsuario.bas:799-827`): exige zona segura (`MapInfo.Pk = False`), manda siempre a
  **Nix (34,40,87)** aunque el objeto 854 diga "Te lleva a tu hogar de nacimiento", no se consume, y termina con
  `If muerto = 1` sobre una variable `String` vacía ⇒ error 13 (el warp ya se hizo; Rust lo replica devolviendo
  `TypeMismatch`, `inv.rs:789-804`).
- Como se activa con el paquete `EquipItem`, y `HandleEquipItem` corta a los muertos
  (`Protocol.bas:2904-2908`; Rust `protocol.rs:828-836`), **el muerto no puede usar la runa**. El cliente Rust
  ni siquiera manda `EquipItem` si estás muerto (`ao-client/src/clasica.rs:308-310`).
- CoverAO **sí tiene `/HOGAR` para muertos**, pero está roto: `Call WarpUserChar(1, UserIndex, 34, 40, 87)`
  (`Protocol.bas:4843`) tiene los argumentos corridos (firma `WarpUserChar(UserIndex, Map, X, Y, FX)`,
  `Modulo_UsUaRiOs.bas:1350`): mueve **al usuario 1** al **mapa número UserIndex**. Rust lo replica a propósito
  (R-067, `ao-game/src/usercmds.rs:367-382`). El cliente Rust manda el comando (`ao-client/src/comandos.rs:127`).

Veredicto: runa muerto = **igual que AO** (no se puede); `/HOGAR` = **bug en CoverAO (P0)**; runa siempre a Nix
y nunca consumida = diferencia de diseño/bug menor.

### 2.5 Uso de objetos estando muerto

CoverAO bloquea al muerto en casi todos los tipos dentro de `UseInvItem`: comida (`InvUsuario.bas:958`), poción
de invisibilidad (`:983`), oro (`:999`), armas (`:1013`), pociones (`:1070`), bebidas (`:1171`), llaves (`:1189`),
botellas (`:1232`, `:1250`), pergaminos (`:1269`), minerales (`:1286`), instrumentos (`:1293`), monturas
(`:1327`), pasajes (`:1358`). Los barcos no chequean (`:1346`), como en 0.12/0.13 (navegar muerto se permite).
Equipar está bloqueado en el handler (`Protocol.bas:2904`). Veredicto: **igual** a AO Libre/AO20.

### 2.6 Macros y auto-usar

**Referencias:**
- AO Libre: la tecla Usar (U) se atiende en `Form_KeyUp` con un timer de **450 ms**
  (`ao-cliente/CODIGO/Formularios/frmMain.frm:1737-1743`, `Declares.bas:120` `INT_USEITEMU = 450`); doble click
  **125 ms** (`INT_USEITEMDCK`, `:121`). Como es `KeyUp`, **mantener apretada la tecla no repite**: una apretada = un
  uso. Macros: sólo "macro de hechizo" (F7, 2000 ms) y "macro de trabajo" (F8, 900 ms) (`Declares.bas:113-114`,
  `clsCustomKeys.cls:408-409`).
- AO20: también en `KeyUp` (`ModGameplayUI.bas:529-532` → `Accionar`, `modBindKeys.bas:286`, U en `:359`);
  los intervalos `UseItemKey`/`UseItemClick` los manda el servidor al conectar (`Protocol.bas:1207-1221`) y el
  cliente tiene limitador propio (`Protocol_Writes.bas:107-115`). El "macro" de AO20 es de **fabricación** (repite
  construir N veces: `frmHerrero.frm:440-445`, `FrmSastre.frm:268-273`). Hotkeys 1-0 para hechizos/objetos.

**CoverAO:** cliente viejo con `Macros.dat` (F1-F11, acciones: comando, hechizo, equipar, usar —
`Cliente/Macros.dat`, `frmBindKey`) atendidos una vez por apretada. El cliente Rust agrega **auto-usar**
(acción 5, sólo F10/F11): mientras la tecla o el botón están apretados manda `UseItem` cada 150 ms si el servidor
contestó, o cada 600 ms si no (`ao-client/src/clasica.rs:32-44`, `:556-590`). Macro "usar" (acción 4) a 450 ms
(`:534-539`); tecla U a 450 ms y doble click a 125 ms (`hud.rs:27-28`, `:162-173`).
El servidor expulsa al 20.º `UseItem` adelantado (`IntervaloPermiteUsar`).

Veredicto: auto-usar con tecla mantenida **no existe en los AO de referencia** (diferencia de diseño, a favor
de CoverAO si se mantiene el límite del servidor). Lo que falta es lo que AO20 sí tiene: **hotkeys numéricas**
y macro de fabricación con cantidad.

### 2.7 Configuración de teclas

- AO Libre: `frmCustomKeys` (Ctrl+0 o desde Opciones), 27 acciones (`clsCustomKeys.cls:110-138`), por defecto:
  flechas, M música, S sonido, F efectos, L actualizar, N nombres, A agarrar, E equipar, D domar, R robar,
  C seguro, V seguro resurrección, O ocultarse, T tirar, U usar, Ctrl atacar, Enter hablar, Supr clan, F2 foto,
  F5 opciones, F6 meditar, F7 macro hechizos, F8 macro trabajo, F12 salir (`clsCustomKeys.cls:384-410`).
  Guarda en `INIT/BindKeys.bin` (+ juego alternativo `BindAlternativeKeys.bin`).
- AO20: `DefaultKey.ini` con dos juegos, "clásico" (flechas) y "moderno" (WASD), 41 acciones incluyendo
  hotkeys 1-0, mapa, lista de grupo, quests, auto-combate (`modBindKeys.bas:43-86`,
  `Recursos/OUTPUT/DefaultKey.ini`); el usuario guarda en `Teclas.ini`.
- CoverAO Rust: `[teclas]` en `coverao.toml` con los mismos defaults del cliente viejo
  (`ao-client/src/config.rs:150-230`), opción WASD, y editor en Opciones (`ventanas.rs:1020-1050`,
  `teclas_editables` `:1134`). Veredicto: **igual** (a la par de AO Libre); le faltan hotkeys 1-0 y el juego WASD
  "moderno" completo de AO20.

### 2.8 Descripción de objetos en el cliente

- AO Libre: todo viene del servidor en `ChangeInventorySlot` (nombre, cantidad, equipado, grh, tipo, MaxHit,
  MinHit, MaxDef, MinDef, valor, "incompatible") (`ao-cliente/CODIGO/Red/Protocol.bas:3305-3360`); muestra golpe y
  defensa del equipo en etiquetas (`:3355`). No hay texto descriptivo.
- **AO20**: el cliente tiene **su propia copia de los objetos y NPCs**: `Recursos/init/<idioma>_localindex.dat`,
  generado desde los `.dat` del servidor por `argentum20-creador-indices` (README del cliente). Lo carga
  `CargarIndicesOBJ` (`argentum-online-client/CODIGO/Recursos.bas:1252-1390`): por objeto lee `Name`, `Texto`,
  `Info`, `GrhIndex`, `MinHit/MaxHit`, `MinDef/MaxDef`, `ObjType`, materiales de crafteo, `Valor`, cooldown…; por
  NPC lee nombre, cuerpo, `exp`, `oro`, HP, golpe, nivel, `DropCount` y `DropN = obj-chance-min-max`.
  Al pasar el mouse por el inventario arma `ObjLbl` = "Nombre (cantidad)" + "Daño: min/max" (armas) o
  "Defensa: min/max" (armaduras, cascos, escudos) o el `Texto` del objeto (resto)
  (`frmMain.frm:3394-3430`; misma lógica en `clsGrapchicalInventory.cls:735-750`). El servidor sólo manda el
  `ObjIndex`.
- **CoverAO**: `ChangeInventorySlot` trae nombre, grh, tipo, MaxHit, MinHit, **una sola** defensa, precio y
  `can_use` (`server-rs/crates/ao-protocol/src/server.rs:227-241`). El cliente Rust muestra el nombre y, como
  ayuda, "Golpe min/max" y "Defensa N" (`ao-client/src/clasica.rs:262-279`; comercio/banco
  `clasica.rs:960-977`, `ventanas.rs:11-51`). No hay descripción, ni clases/razas/facción/nivel requeridos.
  El `obj.dat` de CoverAO casi no tiene texto: **una sola** línea `Desc=` en 1.492 objetos (la runa 854); los
  `LocaleID=` (1.476 objetos) son restos de ImperiumAO que nadie lee.

Veredicto: **CoverAO no lo tiene**. Ver respuesta (d).

### 2.9 Mapa del mundo e info por mapa

- AO Libre: `frmMapa` es una imagen estática (igual que el cliente viejo de CoverAO,
  `Cliente/Codigo/Forms/frmMapa.frm`, `imgMap`/`imgMapDungeon`).
- **AO20** (`frmMapaGrande.frm`): grilla de mapas; al elegir un mapa, `CargarDatosMapa` (`Recursos.bas:674-800`)
  abre el `.csm` del mapa, **cuenta los NPC del bloque de NPCs del archivo** (salta los `NoMapInfo=1`) y llena una
  lista "criatura × cantidad". Al elegir una criatura muestra vista animada, HP, experiencia, oro, golpe min/max,
  exp de clan y la lista de drops con su porcentaje (`frmMapaGrande.frm:740-790`): para `DropN` el porcentaje es
  `Round(100 / chance, 2)` (`GetNpcDropPercentageFromDenominator`, `:1215-1225`; `chance` es un denominador,
  10000 ⇒ 0,01 %), y los `ObjN` de un NPC que no comercia se muestran como 100 %.
- **CoverAO Rust**: `mapa_mundo.rs` arma la imagen del mundo con los mapas reales desde `mapsworlddata.ini` y el
  minimapa (`ao-client/src/mapa_mundo.rs:1-60`), con nombre de cada casilla. **No** muestra criaturas, exp, oro ni
  drops. El `.csm` de CoverAO tiene el mismo bloque de NPCs (`NumeroNPCs × {X, Y, NpcNumber}`,
  `docs-migracion/FORMATOS.md:73,102`), así que se puede hacer igual que AO20.

Formato de drops: ver respuesta (e). Veredicto: **CoverAO no lo tiene** (P1 cliente + datos).

### 2.10 Comercio con NPC

Precio de compra `Valor / Descuento × cantidad`, con `Descuento = 1 + skill Comerciar / 100`
(`Comercio.bas:75`, `:238-244`); venta `Valor / REDUCTOR_PRECIOVENTA` (`:281-286`). AO Libre: misma
`Descuento` (`ao-server/Codigo/Comercio.bas:252-259`) y `SalePrice` (`:338-349`, que además no compra newbies).
CoverAO agrega: no vende armaduras faccionarias salvo a "SR"/"SC" (`Comercio.bas:127-140`) y reescribe
`NPCs.dat` al vender llaves de casas (`:105-108`). Veredicto: **igual** (con agregados).
Comercio entre usuarios: mismo módulo 0.12 (`mdlCOmercioConUsuario.bas`); ver `AUDITORIA-2.md` (A2-01).

### 2.11 Banco

`modBanco.bas` (`IniciarDeposito :25`, `UserRetiraItem :83`, `UserDepositaItem :188`), 40 casillas
(`Declares.bas:912`), igual que AO Libre (`Declares.bas:1199`). Veredicto: **igual**. (AO Libre tiene 35 casillas de
inventario contra 25 de CoverAO, `Declares.bas:497` — diferencia de diseño.)

### 2.12 Trabajo

Mismos procedimientos 0.12 (`Trabajo.bas`: `DoPescar :811`, `DoPescarRed :870`, `DoTalar :1229`,
`DoMineria :1293`, `DoLingotes :496`, `HerreroConstruirItem :360`, `CarpinteroConstruirItem :428`,
`DoMeditar :1352`, `DoDomar :607`, `DoRobar :939`). CoverAO agrega `DoEquita` (monturas, `:173`), `DoHurtar :1433`,
`DoHandInmo :1463`, `Desarmar :1492`. AO Libre agrega artesanía (`ObjArtesano.dat`) y pesca especial.
AO20 suma sastre, alquimia con recetas, runas elementales. Veredicto: **igual en lo base**; a CoverAO le falta
el macro de fabricación con cantidad (2.6). Alquimia: CoverAO tiene objetos con `SkPociones`/`Raices`
(`obj.dat`, 889-896) — revisar que haya un NPC/formulario que los fabrique.

### 2.13 Facciones (Armada / Caos / Milicia)

CoverAO tiene **tres** facciones más renegados: Armada Real (`ModFacciones.bas:151`), Caos (`:9`) y **Milicia
republicana** (`:77`), con títulos (`:470-535`), recompensas (`:242-387`) y expulsión (`:388-469`).
Requisitos Armada: ser ciudadano, no estar en otra facción, ≥ 15 muertes de enemigos (renegados + republicanos
+ milicianos + caos), nivel 25, fundador de clan neutral no (`ModFacciones.bas:152-185`). Caos: ≥ 30 muertes,
**nivel 40** (`:13-24`). Milicia: republicano, ≥ 10 muertes, nivel 25 (`:82-105`). Enanos y gnomos reciben otra
armadura (`:196`, `:38`, `:128`).
AO Libre: Armada pide 30 criminales matados, nivel 25, no criminal, 0 ciudadanos matados, ≤ 4 reenlistadas,
nobleza ≥ 1.000.000 (`ao-server/Codigo/ModFacciones.bas`, `EnlistarArmadaReal`, chequeos en las líneas
relativas 13-62); 15 rangos (`NUM_RANGOS_FACCION`, `:80`), recompensas por `Balance.dat [RECOMPENSAFACCION]`.
Veredicto: **diferencia de diseño** (HunterAO). Lo que falta frente a 0.13: tope de reenlistadas y control de
"matados al ingresar".

### 2.14 Clanes

Mismo diseño 0.12 (`modGuilds.bas` + `clsClan.cls`): fundar (`PuedeFundarUnClan :464`, `CrearNuevoClan :324`),
aspirantes (`a_NuevoAspirante :1460`, `a_AceptarAspirante :1514`), relaciones guerra/paz/alianza
(`r_DeclararGuerra :963` y siguientes), elecciones (`v_AbrirElecciones :685`), noticias, codex.
Al llegar a nivel 25 te echa de un clan faccionario si no sos de la facción (`Modulo_UsUaRiOs.bas:597-607`).
AO Libre: igual con clan vs clan (`Mod_ClanvsClan.bas`). Veredicto: **igual**.

### 2.15 Party

`mdParty.bas` + `clsParty.cls`, 5 miembros (`mdParty.bas:40`), reparto de experiencia con
`ExponenteNivelParty = 1,75` (`Balance.dat [PARTY]`, `FileIO.bas:645`). AO Libre: mismo módulo y mismo
exponente (`ao-server/Dat/Balance.dat:170`, `mdParty.bas:38`). Veredicto: **igual**.

### 2.16 Mascotas

3 mascotas (`Declares.bas:375`), 7 del entrenador (`:169`), domar con `DoDomar` (`Trabajo.bas:607`,
`ModDomar :579`), invocaciones por `Invokar.dat`. AO Libre: mismas constantes (`Declares.bas:277`, `:544`).
Veredicto: **igual**.

### 2.17 GM

Comandos en `Protocol.bas` + `frmPanelGm` del cliente viejo; en Rust `ao-game/src/gm_a.rs`, `gm_b.rs`. AO Libre
tiene el mismo panel (`frmPanelGm.frm`) y comandos 0.13. Veredicto: **igual** en lo esencial (no se hizo una
comparación comando por comando).

### 2.18 Ventana de opciones

- AO Libre (`ao-cliente/CODIGO/Formularios/frmOpciones.frm:31-232`): una sola ventana con casillas de imagen:
  música, sonidos, efectos de sonido, pantalla completa, consola, mostrar/no mostrar noticias, "nivel requerido"
  para mensajes, desactivar frag shooter, "al morir", volúmenes (dos `Slider`), cantidad de mensajes, idioma y
  skin; botones: configurar teclas, mensajes personalizados, mapa, manual, cambiar contraseña, soporte, tutorial,
  radio, salir.
- AO20 (`argentum-online-client/CODIGO/frmOpciones.frm:28-506`): **tres solapas** (`BtnSolapa`): *Jugabilidad*
  (idioma, tutorial, render de NPCs, sensibilidad del mouse, bloqueo de hechizos, estilo de equipamiento
  clásico/moderno, color y posición de textos), *Audio* (volúmenes de música, efectos, pasos, MIDI, invertir
  canales, voces de NPCs/quests) y *Video* (pantalla completa, VSync, FPS, luces, VRAM, minimapa centrado, nombre
  del mapa en pantalla, barra de exp, ítems en el render, respiración); abajo cambiar contraseña, web y redes.
- CoverAO Rust (`ao-client/src/clasica_ventanas.rs:728-` y `ventanas.rs:953-`): idioma (deshabilitado), música,
  sonido, efecto de navegación, volúmenes, MIDI, nombre en el mapa, interfaz clásica/nueva, nombres, pantalla
  completa, VSync, suavizado, mostrar FPS, límite de FPS, preguntar cantidad al tirar, recordar cuenta, WASD, teclas,
  luz en mouse, mapa, manual (`/AYUDA`), cambiar contraseña (dice que el servidor no lo permite).
  Veredicto: **igual o más** que AO Libre; le falta ordenar en solapas como AO20 y "cambiar contraseña".

---

## 3. Lista de falencias priorizada

P0 = rompe el juego · P1 = falta algo que todo AO tiene · P2 = mejora.

Además (D-087): el paquete 16 (fin de comercio) sin comercio abierto ya no desconecta (`ignorar_fin_comercio_sin_comercio`).

| # | Prio | Qué | Cambio propuesto | Dónde |
|---|---|---|---|---|
| 1 | **P0** | `/HOGAR` muerto teletransporta al usuario 1 a un mapa cualquiera (`Protocol.bas:4843`, R-067 en `usercmds.rs:367-382`) | `warp_user_char(ui, mapa, x, y, true)` a la ciudad `Hogar` del personaje (`Ciudades.Dat`; por defecto Nix 34,40,87). Ideal como AO 0.13: no en mapas restringidos ni cárcel, demora `(dist+1)×20` s tope 60, cancelable | servidor |
| 2 | **P0** | Magos (y toda clase con Constitución baja) con vida ridícula: 34 a nivel 19 | Ver 4(a): o dados en servidor como AO, o validar el reparto y calcular la vida con una Constitución mínima; recalcular personajes existentes | servidor + cliente + datos |
| 3 | **P0** | Poción violeta no cura veneno; el veneno mata y sólo se cura con hechizo | `TipoPocion 5` = cura veneno (`flags.envenenado = 0`, consume siempre, mensaje "Te has curado del envenenamiento."); `TipoPocion 7` = remover parálisis (sacar el `Exit Sub` de `InvUsuario.bas:1153`) y cambiar obj 893 a `TipoPocion=7` | servidor + datos |
| 4 | P1 | El servidor acepta cualquier atributo del cliente (sin suma ni rango) | ✅ **Hecho (D-079)**: `validar_atributos_creacion`, cada atributo 6..18 y suma ≤ 70. Validar en `connect_new_user`: cada valor 6..18 y suma = 70 (o dados en servidor) | servidor |
| 5 | P1 | El formulario de creación muestra modificadores de raza que no son los de `Balance.dat` | Sacar `MOD_RAZA` de `pantallas.rs:22-29` de los valores reales (o mandarlos el servidor) | cliente |
| 6 | P1 | Sin descripción de objetos ni requisitos | Generar un índice cliente desde `obj.dat` (nombre, tipo, golpe, defensa min/max, clases prohibidas, razas, facción, nivel mínimo, `Desc`) como el `localindex.dat` de AO20, y mostrar el tooltip como `frmMain.frm:3394-3430` de AO20; escribir `Desc=` para los objetos | cliente + datos |
| 7 | P1 | Mapa del mundo sin criaturas, exp, oro ni drops | Al elegir un mapa leer el bloque NPC del `.csm`, contar por `NpcNumber` y mostrar nombre, HP, exp **real** (`GiveEXP × 200`), oro **real** (`GiveGLD × 40`) y drops con **9 %** cada uno (ver 4(e)); necesita un índice de NPCs en el cliente (mismo generador del #6) | cliente + datos |
| 8 | P1 | Casi ningún bicho dropea: sólo 12 NPC no comerciantes tienen `ObjN` en `datos-editados/Dat/NPCs.dat` (lobo, gallo, oso, tortuga, arquero pirata, golems, Rey Dragón…) | ✅ **Hecho (D-080)**: `ObjN=idx-cant-prob` (`drop_probabilidad_por_objeto`) y drops en 119 NPC de `datos-editados/Dat/NPCs.dat`. Cargar drops en los NPC hostiles; si se quiere control de probabilidad, agregar un campo (p. ej. `Obj1=idx-cant-prob` o el `DropN` de AO 0.13/AO20) y leer `ProbTirar` del archivo en vez del 9 fijo (`MODULO_NPCs.bas:803`, `npc.rs:251`) | servidor + datos |
| 9 | P1 | Runa siempre a Nix, nunca se consume, error 13 al final (`InvUsuario.bas:799-827`) | Mandar al `Hogar` del personaje, quitar el `If muerto` roto; decidir si se consume (AO20 sí, con cooldown 45 s y barra de progreso cancelable). Mantener: no usable muerto (como AO) | servidor + datos |
| 10 | P1 | `otRuna = 38` y `otMapas = 38` comparten número (`Declares.bas`, enum `eOBJType`) | ✅ **Hecho (D-081)**: `OT_MAPAS = 37` en Rust; 854 y 606 son runas, sin cambio de datos. Dar otro número a uno de los dos y corregir `obj.dat` (854 y 606 usan 38) | servidor + datos |
| 11 | P1 | Distribución de vida con varianza alta y `DistribucionSemienteraVida(1)` en el caso entero (`Modulo_UsUaRiOs.bas:445`); caso especial del mago (`:436-443`) | ✅ **Hecho (D-082)**: `distribucion_vida_013` + `datos-editados/Dat/Balance.dat` 10/20/40/20/10 y 10/40/40/10 (ModVida del mago sigue en 7). Aplicar la corrección de 0.13 (usar `DistribucionEnteraVida(1)`, sacar el caso del mago) y pasar `[DISTRIBUCION]` a 10/20/40/20/10 y 10/40/40/10 | servidor + datos |
| 12 | P2 | Pociones 8 y 9 (Portal, Anti-Estupidez) no hacen nada | ✅ **Hecho (D-083)**: 9 cura la estupidez (`pocion_anti_estupidez`); 8 (Portal) sin efecto, nadie la vende. Implementar o quitar de la venta | servidor + datos |
| 13 | P2 | Hotkeys 1-0 y macro de fabricación con cantidad (AO20) | Barra de atajos y "fabricar N" en herrería/carpintería | cliente (+ servidor si se valida) |
| 14 | P2 | Opciones en una sola lista | Solapas Jugabilidad / Audio / Video como AO20; habilitar cambio de contraseña | cliente + servidor |
| 15 | P2 | Pociones de atributo sin tope 2× del valor original (0.13 lo tiene) | ✅ Hecho (D-084) y **apagado el 28/12 (D-573)**: el dueño eligió 35 para todas las razas, como el CoverAO original. Vuelve con `tope_atributo_doble`. Agregar `UserAtributosBackUP` y tope | servidor |
| 16 | P2 | Oro > 100.001 va directo a `UserList(UserIndex)` aunque `UserIndex = 0` (`MODULO_NPCs.bas:709-710`) | ✅ **Hecho (D-085)**: `oro_npc_sin_usuario_al_piso`. Tirar al piso si no hay usuario | servidor |
| 17 | P2 | Facciones sin tope de reenlistadas ni control de matados al ingresar | ✅ **Hecho (D-086)**: `facciones_013` (reenlistadas ≤ 4, 200 = definitiva; sin muertes de la propia facción en Armada/Milicia). Copiar los chequeos de 0.13 si se quiere | servidor |

---

## 4. Respuestas directas

### (a) ¿Por qué el mago tiene 34 de vida a nivel 19? ¿Cómo se arregla?

Cuentas con el código actual:

- Vida inicial: `15 + RandomNumber(1, Con \ 3)` (`TCP.bas:369-372`).
- Por nivel: `Promedio = 7 − (21 − Con) × 0,5` para el mago (`Modulo_UsUaRiOs.bas:412`, `Balance.dat:181`).
- Con el reparto de 40 puntos que arranca en 6 (`pantallas.rs:35,50`), un mago pone todo en Inteligencia y
  deja **Constitución 6** (Elfo: +0 ⇒ 6; Gnomo: −1 ⇒ 5).
- Con Con 6: inicial = 15 + `RandomNumber(1, 2)` = 16 o 17. `Promedio = 7 − 15 × 0,5 = −0,5` (semientero) ⇒ por
  nivel sale +1, 0, −1 o −2 (25 % c/u, `Balance.dat:197-202`). En el VB6 puro el mago **pierde** en promedio
  0,5 de vida por nivel (a nivel 19 andaría por 7, y puede quedar negativa).
- El Rust tiene el piso `vida_minima_por_nivel = 1` (`server.toml:27`, `niveles.rs:207-212`) y la reparación
  `15 + (nivel−1)` al entrar (`tcp.rs:322-345`). Con Promedio −0,5 los cuatro resultados quedan en 1 ⇒ **+1
  exacto por nivel** ⇒ 16 + 18 = **34** (o 35). Es exactamente el número que vio el dueño: el mago vive del piso.

Vida esperada a nivel 19 de un mago según la Constitución final (fórmula VB6, sin piso):

| Con | Promedio/nivel | Vida a nv 19 aprox. |
|---|---|---|
| 6 | −0,5 | 7 (con piso: 34) |
| 10 | 1,5 | 44 |
| 14 | 3,5 | 80 |
| 18 | 5,5 | 117 |
| 20 | 6,5 | 135 |
| AO Libre (Con 21, ModVida 7,5) | 7,5 | ≈ 154 |

En AO de referencia nunca pasa porque la Constitución sale de dados 18-20 + raza (`ao-server/Server.ini:21-22`) y
el mago tiene `ModVida 7,5`: un mago de nivel 19 anda por 140-155 de vida.

**Arreglo recomendado, coherente con AO:**
1. Que la Constitución no pueda quedar baja. Opción A (la de AO): tirar los atributos en el servidor (paquete
   `ThrowDices`, rango configurable 18-20 como AO Libre) y sacar el reparto. Opción B (mantener el reparto de
   CoverAO): validar en el servidor (6..18, suma 70) y usar para la vida `max(Con, 18)` o subir la base de los
   atributos para que dejar Con baja no sea lo óptimo. A es la que replica AO; B conserva la identidad de CoverAO.
2. `Balance.dat`: Mago 7,5 como 0.13 y distribuciones 10/20/40/20/10 – 10/40/40/10; corregir
   `DistribucionSemienteraVida(1)` → `DistribucionEnteraVida(1)` y sacar el caso especial del mago.
3. Personajes existentes: recalcular una vez `MaxHP = 15 + Con\3/2 + (nivel−1) × Promedio(clase, Con nueva)`
   (reemplazando `reparar_vida_maxima`, que hoy sólo garantiza +1 por nivel), y dejar `vida_minima_por_nivel`
   como red de seguridad.

### (b) ¿Se puede usar la runa estando muerto?

En CoverAO **no**: la runa se activa por `EquipItem` y el handler corta a los muertos (`Protocol.bas:2904-2908`,
`protocol.rs:828-836`; el cliente Rust tampoco lo manda, `clasica.rs:308-310`). En los AO de referencia **tampoco**:
AO20 usa la runa vivo y en zona segura; el muerto vuelve con **`/HOGAR`** (sólo muerto, con demora). AO Libre ni
tiene runa, sólo `/HOGAR` para muertos (`ao-server/Codigo/Protocol.bas:1552-1582`). Lo que hay que arreglar en
CoverAO es `/HOGAR`, que existe pero manda al usuario 1 al mapa "UserIndex" (`Protocol.bas:4843`) — P0 #1. Con eso
el muerto tiene su forma de volver, como en todo AO.

### (c) Poción violeta de curar veneno

En CoverAO la `TipoPocion=5` ("Poción Violeta", objs 166 y 890) **saca la parálisis** y sólo se puede tomar
paralizado (`InvUsuario.bas:1136-1146`); el código "Remover Parálisis" (`TipoPocion 7`) es inalcanzable
(`:1152-1154`) y el obj 893 "Remover Parálisis" también tiene `TipoPocion=5`. En AO (0.11 → 0.13) la violeta es
`otCuraVeneno`: si estás envenenado te cura, y se consume igual (`ao-server/Codigo/InvUsuario.bas:1897-1902`).
Arreglo: P0 #3.

### (d) ¿De dónde salen las descripciones de objetos?

- AO Libre: del paquete `ChangeInventorySlot` (nombre + números), sin texto.
- AO20: de un archivo **del cliente**, `Recursos/init/<idioma>_localindex.dat`, generado a partir de `obj.dat` y
  `npcs.dat` del servidor con la herramienta `argentum20-creador-indices`; el cliente lo lee en `CargarIndicesOBJ`
  (`Recursos.bas:1252-1390`) y el tooltip lo arma con `Name`, `MinHit/MaxHit`, `MinDef/MaxDef` y `Texto`
  (`frmMain.frm:3394-3430`). El servidor sólo manda `ObjIndex`.
- CoverAO: sólo el paquete (`ao-protocol/src/server.rs:227-241`), sin texto; y `obj.dat` casi no tiene `Desc=`.
  Propuesta: un paso de build (o un comando del servidor) que exporte desde `Servidor/Dat/obj.dat` +
  `datos-editados/` un `objetos.toml`/`.json` para el cliente, con nombre, tipo, golpe, defensa min/max, requisitos
  (`ClaseProhibida`, razas, `Real`/`Caos`, `MinELV`, `Newbie`) y descripción; y redactar las `Desc=`.
  Alternativa sin archivo: ampliar `ChangeInventorySlot`, pero rompe compatibilidad con el `.exe` viejo.

### (e) Drops y porcentajes en `NPCs.dat` de CoverAO

**Formato:** `NROITEMS=n` y `ObjK=ObjIndex-Cantidad` (ej. lobo `datos-editados/Dat/NPCs.dat:4369` y siguientes:
"Piel de Lobo x1"). No hay campo de probabilidad.

**Carga:** `OpenNPC` lee cada `ObjK` y le pone **`ProbTirar = 9`** fijo (`Servidor/Codigo/MODULO_NPCs.bas:797-806`;
Rust `ao-game/src/npc.rs:251`).

**Tirada al morir:** `MuereNpc` → si no es mascota (`MaestroUser = 0`) llama `NPCTirarOro` y `NPC_TIRAR_ITEMS`
(`MODULO_NPCs.bas:157-163`). `NPC_TIRAR_ITEMS` recorre las casillas y, **por cada objeto independientemente**, tira
`RandomNumber(1,100) <= 9` y si sale suelta **la cantidad completa** al piso
(`Servidor/Codigo/Modulo_InventANDobj.bas:62-78`; Rust `inv.rs:1807-1815`).

Entonces, para el mapa del mundo:
- **Cada objeto: 9 % exacto** (9 de 100), independiente de los demás. Con n objetos, la chance de que caiga al
  menos uno es `1 − 0,91ⁿ` (2 objetos 17,2 %, 5 objetos 37,6 %).
- **Oro: siempre**, `GiveGLD × 40` (`MODULO_NPCs.bas:776`; `npc.rs:232`) en pilas de 10.000
  (`MODULO_NPCs.bas:691-709`). Si `GiveGLD × 40 > 100.001` no cae: se suma directo al que lo mató (`:709-710`).
- **Experiencia real:** `GiveEXP × 200` (`MODULO_NPCs.bas:774`), repartida según daño (`ExpCount`).
- Ojo: `NPC_TIRAR_ITEMS` corre para cualquier NPC con inventario, incluidos comerciantes si se los mata.

**Referencias para comparar:**
- AO Libre 0.13: `DropK=ObjIndex-Cantidad` (hasta 5) y **cae uno solo**: tira 1..100; ≤ 90 hay drop; entre 11 y
  90 cae `Drop1`; ≤ 10 pasa a `Drop2` y con 10 % por paso sigue a `Drop3..5`
  (`ao-server/Codigo/Modulo_InventANDobj.bas:121-160`, carga `MODULO_NPCs.bas:1195-1204`). Probabilidades:
  Drop1 80 %, Drop2 9 %, Drop3 0,9 %, Drop4 0,09 %, Drop5 0,01 %, nada 10 %.
- AO20: `DropCount` + `DropK=obj-denominador-min-max`, porcentaje mostrado `100/denominador`
  (`Recursos/Dat/npcs.dat:865-866`, `frmMapaGrande.frm:1215-1225`).

Si CoverAO quiere porcentajes distintos por objeto, lo más simple es aceptar un tercer campo opcional
`ObjK=idx-cant-prob` (prob en %; si falta, 9) y usar ese mismo dato en el cliente.
