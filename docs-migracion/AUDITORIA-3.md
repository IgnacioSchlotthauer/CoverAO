# Auditoría 3 — Lo que todavía falta o anda mal (12/12/2026)

Objetivo: una lista que el equipo pueda corregir sin que el dueño pruebe todo. Cada fila se
verificó en el código o en los datos (con scripts sobre `Servidor/` + `datos-editados/`, que es
lo que se despliega). No se repite lo que ya resolvieron `REFERENCIA-AO.md`, `REFERENCIA-IMPERIUM.md`,
`AUDITORIA-1/2.md` ni las decisiones D-001..D-122 / C-001..C-003 de `MIGRATION_LOG.md`.

**En curso en paralelo (no duplicar):** D-108 (Caña de Pesca 881), D-109 (yacimientos `ObjType=20`),
D-110 (avisos de trabajo), D-111 (`recetas_validas`: las listas del herrero y del carpintero sólo
muestran lo construible), D-120..D-122 (guardias defensores). Están en el árbol de trabajo sin commit.

Convenciones: **S** servidor (`server-rs/crates/ao-game`, con opción `[compat]` como las D-0xx),
**C** cliente nuevo (`ao-client`), **D** datos (`datos-editados/`). Esfuerzo: S (< medio día),
M (1-2 días), L (más). "V0.9" = `ref2/sf_coverao/x` (servidor CoverAO V0.9), cuyos `obj.dat`,
`Hechizos.dat` y mapas son **los mismos** que usa este repo (comparado: `mapa47.csm` idéntico,
`obj.dat` con la misma numeración).

**Repaso del 24/12/2026:** las 24 filas están hechas salvo la 19 (armas de dos manos: decisión del
dueño, P-99 de `PEDIDOS.md`) y la 24 (música: P-100). La 14 se cerró en D-461. De la sección 1 sólo
quedan las casas en venta y lo que `PLANES.md` marca como abierto.

## 0. Hallazgo de fondo

El código del VB6 de este repo es de una versión de Argentum anterior a sus datos: los `.dat` y
mapas son los de CoverAO V0.9. Todo lo que el VB6 tiene "cableado" con números de objeto, de tipo
o de clase apunta a otra cosa en `obj.dat`. Ya aparecieron casos (D-081 `otMapas`, D-096 Timbero,
D-104 piratas, D-108 caña, D-109 yacimientos); esta auditoría encontró el resto (filas 2, 3, 5, 6,
9, 13, 14, 15). Conviene revisar cualquier constante nueva contra `obj.dat`/`NPCs.dat` antes de
confiar en ella.

## 1. Pendientes de las listas anteriores (siguen abiertos)

| Lista | # | Qué sigue pendiente |
|---|---|---|
| REFERENCIA-IMPERIUM §6 | 21 | ~~Correo~~: hecho en D-177 / C-040 (`/CORREO` en el banco, porque no hay buzones en los mapas; bandeja, cartas con objeto y oro, aviso al entrar) |
| | 22, 29, 31, 38 | ~~Subastas, `/RETAR`, `/TRANSFERIR`, `/GLOBAL` y `/FMSG`~~: hechos en D-175..D-179 / C-041 |
| | 36, 37, 47 | ~~Casamiento, amigos, borrar personaje y recuperar cuenta~~: hechos en D-205..D-210 / C-060..C-064 (`SIN_SERVIDOR` ya no existe) |
| | 25, 26 | Alquimia y sastrería sin oficio (skills 24/25 sin uso, 9 pociones y 21 objetos con `SkSastreria` inalcanzables). V0.9 trae `ObjDruida.dat` y `ObjSastre.dat` con índices válidos para este `obj.dat` |
| | 27 | Objetos de alto nivel inalcanzables: se resuelve en gran parte con la fila 2 de esta auditoría (armaduras de dragón, placas, escudos y cascos tienen `SkHerreria`) |
| | 34, 39 | ~~Quests y torneos~~: hechos en D-190..D-198 / C-050, C-051 (`Dat/Quests.dat` con 12 misiones, ventana de misiones; torneo 1 contra 1 en la sala de duelos, por GM o automático) |
| | 35, 40, 41, 42 | Familiares, buscados, casas, velocidad de monturas |
| | 43 | Cascos y escudos en la herrería (V0.9: `CascosHerrero.dat`, `EscudosHerrero.dat`) |
| | 50, 51 | Hechizos sin pergamino (97, 98, 100, 101, 121-124) y NPC sin colocar; sin el Entrenador 60 colocado `/ENTRENAR` no sirve |
| | 6 (parte) | `PuedeAyudar` (no curar ni ayudar al bando enemigo) |
| | 5 / hogar | El `.exe` viejo sigue mandando siempre Nix como hogar (D-106) |
| PLANES.md | 15, 16, 33, 44, 45, 46, 48, 49, 50 | Publicar desde el editor, editor de `.chr`, test de humo diario, backup de personajes, panel de estado, `/RELOAD*` desde el editor, límite de SSH por IP, `EDITAR.md`, `RESUMEN.md`/`PLAN.md` |

REFERENCIA-AO §3: no queda nada abierto (los #1-#17 están hechos en D-07x..D-090 y C-001).

De la tabla de abajo: `EfectoMagico`/`CuantoAumento`/`QueSkill` (fila 10) hechos en D-251 y el hechizo 53 "Portal planar" (fila 15) en D-250. El resto de la fila 15 (82, 83, nombre del 6 y de los pergaminos 1121 y 1282) en D-261/D-262.

## 2. Tabla priorizada

| # | Prio | Área | Qué falta / qué falla | Evidencia | Propuesta concreta | Esf. | Dónde |
|---|---|---|---|---|---|---|---|
| 1 | **P0** | Hechizos / datos | El pergamino **"Ceguera"** (obj 541, 200.000 de oro) enseña el hechizo 30 **"Te Violo"**: 10.000 de daño a usuarios y NPC, cuesta **1 de maná**. Mata de un golpe a cualquier jugador o jefe. Además "Estupidez" (542) enseña el 31 "Curación" (cura 1.000 y además vuelve estúpido, `Estupidez=1`). Se vende en el MagoLindos (NPC 61), colocado en los mapas 20, 59, 62, 184, 475 y 865 | `Servidor/Dat/Hechizos.dat:790-810` (30) y `:818-836` (31); `obj.dat [OBJ541]`/`[OBJ542]` (línea 19121); `datos-editados/Dat/NPCs.dat:1483` (`Obj9=541`) y `:1494` (`Obj20=542`). V0.9 tiene el mismo error en su `hechizos.dat:791` | (a) Ya: sacar `Obj9=541` y `Obj20=542` del NPC 61. (b) Copiar `Hechizos.dat` a `datos-editados/Dat/` y redefinir el 30 como "Ceguera" (`Tipo=2`, `Ceguera=1`, `Target=3`) y el 31 como "Estupidez" (`Tipo=2`, `Estupidez=1`, `Target=3`), con maná y skill razonables. (c) Si alguien ya lo aprendió: al conectar, quitar el 30 de `UserHechizos` (opción `[compat]`, con log) o revisarlo con `/SLOT`/`/STAT` | S | D (+S para limpiar) |
| 2 | **P0** | Herrería / carpintería | Las listas de fabricación son de otra versión: `ArmasHerrero.dat` tiene 27 entradas: 6 son la Espada Mata Dragones repetida, 17 apuntan a objetos sin `SkHerreria` ("Puerta abierta", "Casco Caótico", Espada Larga…) y sólo quedan 3 herramientas (piquete, serrucho, hacha; el martillo tiene skill 0); `ArmadurasHerrero.dat` tiene **una sola** armadura (Placas +2); `ObjCarpintero.dat` tiene 18 de 31 inválidas (12 sin `SkCarpinteria`: puertas, escaleras, "Fuerza", 208 inexistente; y 6 Espadas Mata Dragones). El herrero no puede fabricar ninguna arma ni armadura útil. D-111 sólo oculta las inválidas | `Servidor/Dat/ArmasHerrero.dat`, `ArmadurasHerrero.dat`, `ObjCarpintero.dat`; `oficios.rs:455` (`write_blacksmith`), `trabajo.rs:299` (`write_carpenter_objects`). En `obj.dat` hay 25 armas/herramientas, 31 armaduras, 10 escudos y 6 cascos con `SkHerreria`, y 23 objetos con `SkCarpinteria` | Crear `datos-editados/Dat/ArmasHerrero.dat`, `ArmadurasHerrero.dat` y `ObjCarpintero.dat` a partir de `obj.dat` (todo objeto con `SkHerreria` de tipo arma/herramienta, armadura sin `SubTipo`, y todo `SkCarpinteria`), ordenados por skill. Base lista: los de V0.9 (`x/Servidor/Dat/`, 16 armas, 30 armaduras y 21 de carpintería, todos válidos acá) más las herramientas (Daga, Olla, Tijeras, Hacha, Piquete, Serrucho, Martillo). Escudos y cascos con #43 de REFERENCIA-IMPERIUM. Test: cada índice existe y tiene skill | S | D |
| 3 | **P1** | Hechizos / clases | **Bardos y druidas no pueden resucitar a nadie**: el VB6 exige el "Laúd Mágico" (696) o la "Flauta Mágica" (208) equipados, pero en este `obj.dat` el 696 es una puerta y el 208 no existe. Siempre responde "Necesitas un instrumento mágico para devolver la vida". Por lo mismo nunca se aplican el descuento de maná de invocación del druida con flauta, ni el `SUPERANILLO` (700, también una puerta) que rechaza la parálisis | `consts.rs:14-19`; `hechizos.rs:1039-1048`, `:410`, `:559`, `:248`, `:936`; `Declares.bas:163-165`. V0.9 no pide instrumento (`modHechizos.bas:1015-1040`) | Opción `[compat] resucitar_sin_instrumento` (por defecto sí) que saque el chequeo, como V0.9. Si se quiere conservar la idea, apuntar las constantes a objetos reales (Laúd 469 / Flauta 540, tipo 26) y darles `Anillo`/equipable. Test: bardo con Resucitar revive | S | S |
| 4 | **P1** | Hechizos | 18 hechizos que **se venden** no hacen nada, porque `spells.rs` no lee sus claves: Metamorfosis 38-50 (13 pergaminos en el NPC 104), Desencantar 22, Resurrección 54 (usa `Resucita=1`, sólo se lee `Revivir`), Resucitar familiar 79, Prevención del mal 90 (sin efecto alguno), Arma mágica 91 (su `Desc` dice "deshabilitado"). Sin `b = True` no se cobra maná ni sale mensaje: el jugador no entiende qué pasa | `ao-data/src/spells.rs:200-250` (claves leídas); `Hechizos.dat:594` (22), `:991-1245` (38-50), `:1345` (54), `:1991` (79), `:2258` (90), `:2287` (91); vendedores en la salida del script (`a3/h.py`) | Corto (S, datos): `Resucita=1` → `Revivir=1` en el 54; sacar de la venta 22, 38-50, 79, 90 y 91 hasta implementarlos. Completo (M, servidor): leer `Metamorfosis/Body/Head/ExtraHit/ExtraDef/Asusta` y portar `DoMetamorfosis` de InmortalAO (`modHechizos.bas:1661-1677`, contador y vuelta al cuerpo), `Desencantar` (`INM modHechizos.bas:1438`), `ResucitaFamiliar` (V0.9 `modHechizos.bas:1101`) | S / M | D / S |
| 5 | **P1** | Hechizos | Los hechizos de área (8 y 97 Bomba mágica, 15 Tormenta de fuego, 23 Corriente eléctrica, 25 Apocalipsis, 57 Tormenta ácida, 63 Lamento de la Banshee, 65 Tornado, 75 Círculo curativo, 78 Terremoto) pegan a **un solo** objetivo; 71 "Pregonar la palabra de Dios" dice "cura en un diámetro de 5 tiles" y cura a uno. `Sanacion=1` (32, 71: "remueve todos los efectos negativos") tampoco se lee | `Hechizos.dat:211`, `:410`, `:617`, `:676`, `:1426`, `:1569`, `:1629`, `:1783`, `:1891`, `:1966`; claves `HechizoDeArea`/`AreaEfecto`/`Sanacion` ausentes en `spells.rs` | Portar el área de V0.9 (`modHechizos.bas:437-470`: 3×3 alrededor de la baldosa, cura con `PuedeAyudar`, daña a todos salvo al lanzador, también NPC) como opción `[compat] hechizos_de_area`; `Sanacion` = quitar veneno, parálisis, ceguera y estupidez. Mientras tanto, corregir los `Desc` | M | S |
| 6 | **P1** | Objetos / clases | Las clases prohibidas de 86 objetos usan nombres de V0.9: `CP=CAZARECOMPENSAS` (67 objetos) y `CP=DRAKKAR` (64). Acá esas clases se llaman Gladiador (8) y Mercenario (17), así que `clase_to_enum` devuelve 0 y **gladiadores y mercenarios pueden usar todo** (báculos, túnicas, armaduras de otras clases) | `obj.dat` (`CPn=`); `ao-data/src/objs.rs:298-311`; `consts.rs:295` (`clase_to_enum`); V0.9 `Declares.bas:132` (`Gladiador = 8 'Cazarecompensas`) y `:141` (`Mercenario = 17 'Drakkar`) | En `clase_to_enum` aceptar los alias "CAZARECOMPENSAS" → Gladiador y "DRAKKAR" → Mercenario (opción `[compat] alias_clases_v09`), o reemplazarlos en un `obj.dat` de `datos-editados`. Corregir también `CP1=9` y `CP=Paladin` sueltos. Test: un mercenario no puede equipar la Túnica de Mago | S | S o D |
| 7 | **P1** | NPC / sacerdotes | Los "Demonio" 543, "Demonio Abisal" 572 y "Demonio Ryghar" 596 tienen `NpcType=9`, que el código trata como **Resucitador newbie**: clic sobre el demonio + `/CURAR` (a 10 baldosas o menos) **cura la vida completa** en plena pelea; un newbie muerto que lo cliquea resucita | `datos-editados/Dat/NPCs.dat` (`NpcType=9` en esos tres); `ao-data/src/consts.rs:117`; `usercmds.rs:465-491` (`handle_heal` no mira si es newbie); `acciones.rs:170-196` | Datos: `NpcType=0` en los tres (en V0.9 el 9 no existe, `Declares.bas:389-405`). Servidor (defensa): `handle_heal`/`accion_npc` sólo con `Hostile=0`. Test: `/CURAR` con un demonio seleccionado no cura | S | D (+S) |
| 8 | **P1** | Chat | Susurrar a un NPC (`\Banquero hola`) **desconecta al jugador**: el cliente busca el nombre entre todos los personajes visibles (también NPC, que llegan con nombre) y el servidor hace `UserList(0)` ⇒ error 9 ⇒ `CloseSocket` (igual que el VB6) | `comandos.rs:694-711`; `protocol.rs:427-430`; `npc.rs:348` (el NPC se crea con nombre); `AUDITORIA-2.md` fila 5 | Servidor (lo seguro): opción `[compat] susurro_sin_destino` que con target 0 responda "Usuario inexistente." en vez de cortar. Cliente (opcional): no mandar el susurro si el destino es un NPC, si se puede distinguir (hoy `mundo.personajes` no guarda si es NPC) | S | C + S |
| 9 | **P1** | Skills | Seis skills **no sirven para nada** y los jugadores gastan puntos en ellas: Armas Arrojadizas (5), Resistencia Mágica (9), Música (13), Botánica (21), Alquimia (24), Sastrería (25). Ninguna se usa ni sube | `grep skill::` en `ao-game/src` (0 usos de ARROJADIZAS, RESISTENCIA, MUSICA, BOTANICA, ALQUIMIA, SASTRERIA); `Declares.bas:401-428`. V0.9 usa Resistencia en el daño mágico y la sube (`modHechizos.bas:1522`) | (a) Resistencia: que suba al recibir hechizos y reduzca el daño mágico, como V0.9 (`modHechizos.bas:1500-1522`), junto con la fila 10. (b) Arrojadizas: usarla para armas con `Proyectil=1` sin munición (Daga Arrojadiza 576). (c) Alquimia/Sastrería: REFERENCIA-IMPERIUM #25/#26. (d) Mientras tanto: avisar en la ventana de skills "(sin uso por ahora)" para Música y Botánica | M | S + C |
| 10 | **P1** | Objetos | `ResistenciaMagica` (13 objetos "(RM +5/+10/+15/+20)": túnicas, gorros, escudo de reflexión, armaduras de cuero endurecido y placas dorada, Unicornio), `EfectoMagico`/`CuantoAumento` (32 anillos, pendientes, botas y báculos) y `QueSkill` (9 anillos "+N a un skill") **no se leen**: el nombre promete un efecto que no existe. Con la fila 2 varios se vuelven fabricables | `obj.dat` (claves `RESISTENCIAMAGICA`, `EFECTOMAGICO`, `QUESKILL`); `ao-data/src/objs.rs` (sólo `DefensaMagicaMin/Max`); V0.9 `modHechizos.bas:1500-1520` | Leer `ResistenciaMagica` y restarla del daño mágico de usuarios y NPC (como V0.9, sumando armadura, casco, escudo, anillo y montura). `EfectoMagico`/`QueSkill` como bonus al equipar (tabla de V0.9). Mientras tanto, el tooltip del cliente no debería mostrar "RM" | M | S |
| 11 | **P1** | Ciudades / datos | Faltan **yunque y fragua** en Rinkel (20, hogar de los renegados), Arghâl Central (151) y Avanzada Imperial (770): un herrero de esas ciudades no puede fundir ni fabricar. Están en 1, 34, 59, 62, 112, 180, 184, 194, 218 y 815 | Objetos 384/385 en el piso (script `a3/d.py`); `ORDEN-CIUDADES-log.json` no los menciona | Ponerlos con el editor de mapas (`ao-editor`) al lado del herrero de cada ciudad, en `datos-editados/Maps/mapa20.csm`, `mapa151.csm`, `mapa770.csm` | S | D |
| 12 | **P1** | Comercio | Un solo **Vendedor de Caballos** (NPC 147) en todo el mundo, en Tiama (218): las monturas (11 objetos, sistema D-107) son casi inalcanzables para imperiales y republicanos | `NPCs.dat:64`; ubicación por script | Colocar el 147 en Nix (34), Banderbill (59), Suramei (184), Illiandor (194) y Rinkel (20), cerca de la salida de la ciudad | S | D |
| 13 | P2 | Objetos | El Vendedor General (NPC 80, 15 ciudades) vende objetos que no hacen nada: "Mapa" (650, `ObjType=36` = pasaje: al usarlo pide cliquear un pirata y dice "El pasaje lleva hacia un mapa que ya no esta disponible") y "Anillo de las Penumbras" (1330, `ObjType=47`: no se puede equipar ni usar; su comentario dice "Habilita Juicio Final y Lamento de la Banshee", pero ningún hechizo tiene `NeedAnillo`). El "Anillo Espectral" (1329, `AnilloPower=1`) tampoco hace nada | `NPCs.dat:47`, `:53`; `obj.dat [OBJ650]` (l. 726), `[OBJ1330]` (l. 14892); `OT_ANILLOS` no aparece en ningún archivo de `ao-game` (ni al equipar ni al usar, `inv.rs:1801`) | Sacar 650 y 1330 de la venta (o: 650 con `ObjType=37` y que al usarlo el cliente abra el mapa del mundo; 1330 como anillo 18 con `NeedAnillo` en 52 y 63) | S | D |
| 14 | P2 | Objetos | Tipos sin efecto al usar: Pozos (40: "Pozo Mágico" de maná y "Pozo de Agua", en los mapas 16, 109, 158, 186, 410, 847, 848), Libros (12: "Atlas Argentum", "Libro Antiguo" en el piso de 1, 112, 117, 194, 251), Esposas (41), Raíz (42), sacos de oro (39), tipo 51 ("Pocion revividora" 1463, "Regalo" 73) | `inv.rs:1801` (`_ => {}`); `acciones.rs:81` (sin caso para pozos); V0.9 `Acciones.bas:385` y `:438-470` (`AccionParaPozos`) | Portar `AccionParaPozos` (doble clic a ≤ 3: llena maná o sed, sonido de beber); libros: mostrar `Texto` en consola; sacos: sumar `CuantoAgrega` de oro. Los demás, sólo si se reparten | S | S |
| 15 | P2 | Hechizos / datos | **Hecho en D-250, D-261 y D-262.** Otros desajustes de `Hechizos.dat`: 82 "Intimidar al espíritu" y 83 "Cobijo seguro de Leomundo" (`SubeTipo`/`MinDef` no se leen: el 83 sólo da +15 de Fuerza); 53 "Portal planar" invoca al jefe "Hechicero de Viento" (611, 28.000 de vida) sin `Cant` (no aparece nada pero cobra maná); 6 se llama "Hame Hame Jhaa" (en V0.9 "Saeta Ígnea"); pergaminos con otro nombre: 1121 "Intimidar el Espíritu", 1282 "Adivinación" → "Remover Invisibilidad" | `Hechizos.dat:2051`, `:2079`, `:1319`; `obj.dat [OBJ1121]`, `[OBJ1282]` | Datos: 53 fuera de la venta o con `Teleport`; renombrar 6; alinear nombres de pergamino y hechizo. Servidor (M): `SubeTipo` = defensa temporal | S | D |
| 16 | P2 | NPC / datos | El Hechicero de Tierra (612, colocado en 10 mapas) tiene `Sp1=102`, hechizo inexistente (sección vacía: pierde el turno); el Rey Dragón 597 tira `Obj1=1182`, objeto inexistente; el NPC 42 (Comidas Newbie) tiene `NROITEMS=10` y 11 objetos (no vende el último) | `NPCs.dat:7290`, `:6979`, `:277` | Corregir los tres en `datos-editados/Dat/NPCs.dat`; agregar al validador del editor de datos (`ao-dateditor validar.rs`) "hechizo inexistente", "objeto inexistente" y "NROITEMS ≠ ObjN" | S | D |
| 17 | P2 | Cárcel | El Carcelero (NPC 114) dice "escribe /CUANTO para saber el precio" de la fianza: el comando no existe. Además tiene `NpcType=8` (guardia del Caos): en Lindos (64) y Suramei (184), ciudades de la Milicia, corre `GuardiasAI` como guardia del Caos | `NPCs.dat:4136-4138`; `ai_npc.rs:316`; `comandos.rs` (sin `CUANTO`) | Cambiar el `Desc` y poner `NpcType=0`; si se quiere fianza, `/FIANZA` que cobre según `counters.pena` | S | D |
| 18 | P2 | Creación | Todos los personajes nuevos reciben "Martillo de Piedra (Newbies)" sea cual sea la clase; existen y nadie entrega Daga (Newbies) 460, Arco Simple 1355 + Flechas 1357, Báculo 1356, Nudillos 1354, ni las ropas Bajo/Tribal (466, 1087) que da V0.9 a enanos, gnomos y orcos | `tcp.rs:669-690`; V0.9 `TCP.bas:2221-2252` (`OBJNacimiento` por clase) | Tabla por clase y raza en `connect_new_user` (opción `[compat] items_nacimiento_por_clase`), o un `NACIMIENTO.ini` como V0.9 | S | S |
| 19 | P2 | Objetos | `DosManos=1` (lanzas, arcos, Espada Mata Dragones, Escudo de Madera) no se lee: se puede usar arco con escudo | `obj.dat` (13 objetos); `objs.rs` sin la clave | Leerla y no dejar equipar escudo con arma de dos manos (y viceversa), como V0.9 | S | S |
| 20 | P2 | Herrería | La Espada Mata Dragones (402, única que daña a los jefes `NpcType=6` como el Rey Dragón de 900.000 de vida) se fabrica con **Herrería 12** y 570 lingotes de hierro (igual en V0.9) | `obj.dat [OBJ402]` `SkHerreria=12`; `combate.rs:292-300` | Decisión del dueño: subir `SkHerreria` a 100 y agregar lingotes de oro, o dejarla como está | S | D |
| 21 | P2 | Cliente / textos | **Hecho en C-025.** La creación de personaje muestra "Nigromonte" (sic), "Clerigo", "Ladron", "Paladin" | `ao-client/src/app.rs:24-42` (`CLASES`), usado en `pantallas.rs:688`, `:758` | "Nigromante", "Clérigo", "Ladrón", "Paladín" (sólo texto; el índice no cambia) | S | C |
| 22 | P2 | Cliente / ventanas | **Hecho en C-023.** Escape no cierra la ventana de fundar clan, la solicitud de ingreso, la pregunta ni la confirmación | `ventanas.rs:215-244` (lista de ventanas que cierra; faltan `fundar`, `solicitud_clan`, `pregunta`, `confirmar`) | Agregarlas al bloque de Escape | S | C |
| 23 | P2 | Cliente / opciones | **En parte (C-021, C-064):** "Nombre en el mapa" y "Efecto de navegación" hechos en las dos interfaces; la solapa *Cuenta* y los botones de información de la interfaz nueva hechos en C-064; faltan el volumen de sonidos ambientales y el MIDI. La ventana de Opciones de la interfaz nueva no tiene la solapa *Cuenta* (cambiar contraseña), ni "Mapa del juego", "Mensajes predefinidos" y "Ver un consejo", que sí están en la clásica. Del `frmOpciones` viejo faltan en las dos: volumen de sonidos ambientales, "Efecto de navegación", "Nombre en el mapa" y el reproductor de MIDI | `ventanas.rs:1022` (solapas Video/Sonido/Teclas/Juego/Servidor); `clasica_ventanas.rs:865`, `:905`; `Cliente/Codigo/Forms/frmOpciones.frm:81`, `:181`, `:255` | Reusar las funciones de `clasica_ventanas.rs` en `v_opciones`; "Nombre en el mapa" = mostrar el nombre del mapa arriba al entrar | S | C |
| 24 | P2 | Cliente / sonido | No hay música: el cliente nuevo busca `Musica/<n>.ogg|wav` y el repo no trae ni MIDI ni MP3 (tampoco el cliente V0.9) | `sonido.rs:156-166`; `Cliente/Recursos/` sólo tiene `WAV` | Convertir los MIDI originales a OGG y publicarlos con `ao-publicar`, o sintetizar MIDI (crate `rustysynth` + un SoundFont libre) | M | C + datos |

## 3. Qué se verificó y cómo

- **Paquetes cliente → servidor:** los 248 IDs tienen handler (`AUDITORIA-2`, test
  `auditoria_paquetes.rs`). Se buscaron `todo!`, `unimplemented!` y "no portado" en `ao-game`,
  `ao-server` y `ao-protocol`: sólo quedan la IA pretoriana (D-028, los NPC 900-904 no existen) y
  estadísticas en disco (D-026). El cliente nuevo construye los 248 paquetes salvo `UseSpellMacro`
  (antimacro del VB6) y `Beta` (quitado en C-003), y atiende los 116 paquetes del servidor.
- **Comandos:** los 168 `/COMANDO` de `Cliente/Codigo/Modules/ProtocolCmdParse.bas` existen en
  `comandos.rs` (salvo `/BETA`, a propósito). V0.9 procesa los comandos en el servidor con paquetes
  propios; sus sistemas faltantes son los de la sección 1. Textos de NPC, `Help.dat`, `Motd.ini` y
  `ayuda.rs`: el único comando nombrado que no existe es `/CUANTO` (fila 17).
- **Ventanas:** los 47 `.frm` del cliente VB6 tienen equivalente (tabla de `REFERENCIA-IMPERIUM §4`
  + C-003). De V0.9 faltan las de los sistemas de la sección 1 (`frmAlquimia`, `frmSastre`,
  ~~`frmcorreo` con servidor, `frmBorrarPersonaje`, `frmRecuperarCuenta`~~ (C-040, C-062, C-063), `frmShop`/`frmSkins`).
- **Hechizos:** cada hechizo de `Hechizos.dat` cruzado con las claves que lee `spells.rs` y con
  quién vende su pergamino (filas 1, 4, 5, 15). Los de NPC (`Sp*`) con hechizos existentes (fila 16).
- **Objetos:** cada `ObjType` de `obj.dat` cruzado con `use_inv_item`/`equipar` (filas 13, 14) y
  cada clave de `obj.dat` con las que lee `objs.rs` (filas 6, 10, 19). Constantes de objeto del
  código contra `obj.dat` (filas 3, 20; las de barcos `I_BARCA…` son cuerpos, no objetos).
- **Mapas:** los 873 cargan; con entrada y sin salida sólo 861 y 868 (el servidor no los carga,
  D-105). La cárcel (`Prision` 47, 50, 30) es una zona cerrada de 1.630 baldosas sin salidas dentro
  de Isla Beleta: está bien.
- **No verificado jugando:** nada de esto se probó con un cliente real; los scripts que generaron
  los conteos están en `scratchpad/a3/` (`d.py` índice de NPC colocados, ventas, drops y piso;
  `h.py` hechizos y pergaminos; `mp.py` salidas de mapas; `bfs.py` zonas cerradas).

## 4. Lo que conviene hacer primero

1. **Fila 1** — sacar "Ceguera"/"Estupidez" del MagoLindos y arreglar los hechizos 30/31 (hoy cualquiera con 200.000 de oro mata de un hechizo).
2. **Fila 2** — listas de herrería y carpintería generadas desde `obj.dat` (con D-111 ya en curso, es sólo datos).
3. **Fila 7** — demonios con `NpcType=9`: `/CURAR` gratis en las peleas de jefe.
4. **Fila 6** — alias `CAZARECOMPENSAS`/`DRAKKAR`: gladiadores y mercenarios usan todo.
5. **Fila 3** — bardos y druidas pueden resucitar.
6. **Fila 4 (parte corta)** — `Revivir=1` en Resurrección y retirar de la venta los 17 pergaminos sin efecto.
7. **Fila 8** — susurrar a un NPC no debe desconectar.
8. **Fila 11** — yunque y fragua en Rinkel, Arghâl y Avanzada Imperial.
9. **Fila 12** — Vendedor de Caballos en las capitales de cada facción.
10. **Fila 13** — sacar "Mapa" y "Anillo de las Penumbras" de la venta.
11. **Fila 16** — tres errores de `NPCs.dat` y las validaciones nuevas en el editor de datos.
12. **Fila 5** — hechizos de área y `Sanacion` (clérigos y druidas lo notan enseguida).
13. **Fila 10** — `ResistenciaMagica` (necesaria apenas la fila 2 haga fabricables los objetos RM).
14. **Fila 9** — decidir qué hacer con las seis skills sin uso (al menos avisarlo en la ventana).
15. **Filas 21 y 22** — textos de clases y Escape en las ventanas que faltan (minutos cada uno).

Después: alquimia y sastrería (REFERENCIA-IMPERIUM #25/#26, los `.dat` de V0.9 sirven tal cual),
cascos y escudos en la herrería (#43), y los sistemas grandes de la sección 1.
