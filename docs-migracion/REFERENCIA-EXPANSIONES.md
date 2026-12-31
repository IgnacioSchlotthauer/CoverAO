# Referencia: "CoverAO Expansiones" v2.0.9 (cliente instalado)

Este documento resume qué hay en el cliente de **CoverAO Expansiones** v2.0.9 (parche del
13/11/2026), un fork más avanzado y en producción del mismo juego. Está instalado con Wine en
`/home/wtest3/pfx/drive_c/forkao` (sólo lectura). Su instalador es
`/tmp/claude-0/s/767515141981/scratchpad/fork/CoverAO_Setup.exe`. **Sólo tenemos el cliente:**
ni el servidor ni sus `.dat` de servidor (NPCs.dat, obj.dat, Hechizos.dat).

Los archivos desempaquetados están en `/tmp/claude-0/s/767515141981/scratchpad/forkx/`
(scratchpad, no es permanente). La herramienta para desempaquetar está en
`/tmp/claude-0/s/767515141981/scratchpad/caotool/extract.py`.

## 1. Inventario de la instalación

| Ruta (relativa a `forkao/`) | Contenido |
|---|---|
| `CoverAO.exe` (3,1 MB, VB6), `CoverAOLauncher.exe`, `zlib.dll`, `aamd532.dll`, `msvbvm60.dll` | Cliente, launcher y DLLs |
| `Sistema/` | OCX/DLL de VB6 y DirectX 8 (dx8vb, MSWINSCK, richtx32, ...) |
| `Documentos/Notas de version.txt` | Changelog (117 líneas, de v2.0.8 a v2.0.9 más un resumen acumulado del 28/10 al 04/11/2026) |
| `Documentos/Errores.log`, `update_debug.log`, `apply_patch.log` | Logs del updater (417 archivos cambiados en el último parche) |
| `Init/CovAoInit.ini` | Configuración del cliente: `[SERVER]` IP 146.181.59.75, puertos 7666 y 7668 (VPS), 7667 (test) |
| `Init/files_last.txt` | Manifiesto del updater: `archivo|md5|tamaño` (437 entradas) |
| `Init/Update.ini` | Versión del updater (2.0.27) |
| `Init/BodyOffsets.ind`, `Init/Mascotas.ind` | Índices nuevos: desplazamiento de cuerpos y mascotas/familiares |
| `Skins/*.ias` (19) | Skins de la interfaz |
| `Recursos/*.cao` | Archivos empaquetados: Graficos (2765 archivos), Init (33), Interface (368), Mapas (885), MP3, Sounds |
| `Init.cao` (raíz) y `Recursos/Init.cao.bak_pre674` | Versiones viejas de Init.cao (graficos.ind 430 KB contra 453 KB en el actual) |
| `Recursos/npcs_mapa.dat` | 1432 líneas `mapa;npc|nombre|cantidad|minhp|maxhp|exp|oro|?|drops` (drops `obj,cant,prob%` separados por `-`), en 326 mapas. Lo usa el panel "NPCs con foto y drops" del mapa del mundo |
| `Recursos/objs_info.dat` | 68 líneas `obj|nombre|descripción` |
| `Recursos/NPCs/npcN.jpg` (245) y `Recursos/npcN.jpg` | Retratos de NPC de 96x96 para ese panel |
| `Recursos/OBJs/objN.jpg` (68) | Imágenes de ítems |
| `Recursos/Wiki/wiki_*.jpg` (78) | Wiki de ayuda: imágenes de 1000 px de ancho y hasta 54000 px de alto, con tablas de precios y requisitos |
| `Recursos/casaN.jpg`, `bovedaclan.jpg`, `frmFamiliar.jpg`, ... | Fondos de formularios nuevos (casas, bóveda de clan, familiar) |

### 1.1 Formato `.cao` (decodificado)

Es el formato `Compresion.bas` de AO 0.11 (Juan Martín Sotuyo Dodero). Nuestro cliente VB6 lo
trae en `Cliente/Codigo/Modules/modCompression.bas`, pero acá cambiaron las claves:

* `FILEHEADER` (6 bytes): `lngFileSize` (Long) e `intNumFiles` (Integer), ofuscados.
* `INFOHEADER` (44 bytes) por archivo: `lngFileStart` XOR **0x42A06B**, `lngFileSize` XOR
  **0xB198**, `strFileName` (32 bytes, XOR alternado **0x0F / 0xDC** y relleno con espacios),
  `lngFileSizeUncompressed` XOR **563345**. `lngFileStart` empieza en 1 (`Get` de VB).
* Datos: `zlib compress()`, nivel 9, con el byte 0 XOR **0xDA**. El byte 2 (el primero del
  stream deflate) y el último byte del Adler-32 llevan un XOR que cambia en cada archivo. El
  extractor prueba los 256 valores del byte 2 y se queda con el que da el tamaño correcto y los
  tres primeros bytes del Adler-32 correctos.
* Las mismas claves sirven para Mapas, Init, Interface y Graficos (MP3 y Sounds no se probaron).

### 1.2 Lo que se extrajo

* **Mapas** (`forkx/Mapas/mapa1..885.csm`): el mismo formato `.csm` que `Servidor/Maps`; los
  mapas del cliente traen también los NPCs. Hay 873 mapas en común con `Servidor/Maps`:
  * 857 son **idénticos byte a byte**. Sólo cambian 20 (Rinkel), 117, 319, 355, 791, 827 y 864 a 873.
  * Cambian los NPCs sólo en 319, 355 y 864 a 873. **Ninguna ciudad principal tiene NPCs
    distintos a los originales**, así que Expansiones no sirve de referencia para agregar comerciantes.
  * Hay 12 mapas nuevos: 874 y 875 "LosMili", 876 a 880 "Clan Caos" y 881 a 885 "Clan Armada"
    (869 a 873 también son castillos de clan). Son los castillos y salas de clan.
* **Init**: `locale_npc_es.ind` (674 líneas, **una por número de NPC**: `nombre|título|desc|...|hp`),
  `locale_obj_es.ind` (1759 objetos, contra 1596 nuestros), `locale_spl_es.ind`,
  `locale_smg_es.ind`, `graficos.ind`, `personajes.ind` (573 cuerpos), `cabezas.ind`,
  `cascos.ind`, `armas.dat`, `escudos.dat`, `auras.ini` (58 auras), `particles.ini`,
  `mapa.ini` y `minimap.dat`. **No trae** `NPCs.dat` ni `obj.dat` de servidor, ni los
  inventarios de los comerciantes.
* **Graficos**: 2765 BMP/PNG. Los cuerpos que comparte con nuestro cliente se ven igual (por
  ejemplo, el cuerpo 450 es el hombre lobo en los dos).

## 2. Sistemas y características (changelog, wiki y datos)

Fuente: `Documentos/Notas de version.txt`, salvo que se cite otro archivo.

* **Sets de equipo (v2.0.9)**: 12 sets nuevos (Ligero, Gotmul, Gladiador, Cazador, Corsario,
  Asesino, Paladín, Druida, Clérigo, Mago, Nigromante y Profeta), cada uno con armadura, casco,
  escudo y arma. En Rinkel hay un vendedor por set, en una columna.
* **Monturas y wyverns (v2.0.8)**: 8 wyverns en el "Domador de Rinkel" (NPC 650). Cada montura
  tiene su velocidad (las normales de Tiama dan +20% y las del Shop, hasta +30%) y su propio
  ataque y defensa. Hay dragones altos y bajos según la raza. **El anti-speedhack del servidor
  tiene en cuenta la velocidad de la montura.**
* **Torneos y arenas**: duelo 1 vs 1 y arenas 2 vs 2 y 3 vs 3 (el 3 vs 3 arma los equipos con
  una cola), con opción anónima. Las muertes en la arena no restan nada.
* **Familiares**: una mascota por clase, que se invoca con un casteo de 3 s, sube de nivel con
  su EXP (hasta 550 HP al nivel 50) y tiene panel propio y canal MASCOTA. El veterinario la cura
  y la revive (`Init/Mascotas.ind`, `Recursos/frmFamiliar.jpg`).
* **Social**: `/EMPAREJAR` y `/COLA` (buscar grupo de ±10 niveles), `/CONSULTA` a los GMs,
  `/TOP oro|kills|pvp`, correo con adjuntos y bodega compartida por cuenta.
* **Interfaz**: bóveda con grilla gráfica, ventana de comercio rediseñada (los ítems que no se
  pueden usar aparecen en rojo, botón MAX), mapa del mundo con NPCs, fotos y drops
  (`npcs_mapa.dat`), perfiles de teclas (4), 58 auras, compañero de party en el minimapa, hasta
  2 clientes por PC y wiki desde el launcher.
* **Wiki** (`Recursos/Wiki`): páginas de clases, razas, facciones (sagrada, milicia, caos),
  oficios (minería, pesca, carpintería, sastrería, alquimia), equipo (armas convencionales,
  arcos y municiones, armaduras, cascos, escudos, túnicas, ítems mágicos y faccionarios),
  embarcaciones, equitación, pasajes, subastas, clanes, casamiento, quests, entrenamiento y Shop
  o donador. En las tablas, la columna "Precio" separa lo que se compra a NPCs (tiene precio) de
  lo que se fabrica ("Herrería" o "Carpintería").
  * `wiki_armasconvencionales.jpg`: se compran Horquilla, Espada Corta, Espada Larga, Mandoble,
    Sable, Espada Vikinga, Cimitarra, Katana, Kodachi, Spatha, Espada de Plata, Sica, Hacha
    Bárbara, Alabarda, Hacha de Dos Filos (+1), Hacha de Piedra (+1), Hacha Orca, Martillo de
    Piedra y Martillo de Guerra. Se fabrican Espada Corta +1, las armas de Lazurt, las
    Saramianas, Harbinger Kin, Mata Dragones y Hacha y Martillo de Plata o de Guerra +1.
  * `wiki_arcosmuniciones.jpg`: se compran Arco Simple, Arco Simple Reforzado, Arco Compuesto,
    Arco Eclipse (Druida, 1800), **Flecha Simple (40)** y **Flecha Paralizante (Criaturas)
    (10000)**. El resto se fabrica.
  * `wiki_ciudades.jpg`: capturas y minimapas de las ciudades. En Illiandor se ven guardias
    de la Milicia con cota de mallas gris y magos de túnica naranja.
* **NPCs por número**: los números de NPC menores a 500 son los mismos que los nuestros
  (`locale_npc_es.ind`). Los de 500 en adelante están renumerados, así que no se pueden comparar
  por número. **Expansiones arregló los guardias de las ciudades de facción.** Los números que
  los mapas originales ponen en esos puestos son guardias por clase:

  | NPC | Expansiones | Nuestro NPCs.dat |
  |---|---|---|
  | 91 | Cazador de la Milicia | Gran Águila |
  | 95 | Clérigo de la Milicia | Jabalí |
  | 96 | Bardo de la Milicia | Tigre |
  | 114 | Paladín de la Milicia | Carcelero |
  | 117 | Mago de la Milicia | Cazarecompensas |
  | 135 | Mago de la Milicia | Angel |
  | 136 | Asesino de la Milicia | **Árbol** (los "árboles que caminan" de Illiandor) |
  | 137 | Gladiador de la Milicia | Sirviente invisible (cuerpo de árbol) |
  | 74, 77 | Nigromante y Mago del Caos | Águila y Rata |
  | 75, 78, 88, 89 | Paladín, Asesino, Gladiador y Mercenario del Caos | Cuervo, Oso pardo, Ely y Fuego fatuo |

* **Balance de criaturas** (`npcs_mapa.dat` contra nuestro NPCs.dat, por nombre): de 84 nombres
  en común, 15 tienen igual HP, EXP y oro, y 69 difieren. Casi siempre difiere sólo el oro
  (Lobo 50 contra nuestro 3, Goblin 24 contra 35, Zombie 35 contra 45, ...). Algunas
  criaturas cambian más: Lord Zombie (HP 550 y EXP 700 contra 430 y 460), Jabalí Salvaje
  (1000 y 1600 contra 515 y 442) y Tortuga gigante (480 contra 315 de HP).

## 3. Comparación con nuestro servidor (por prioridad)

### Alta (errores que Expansiones ya arregló o que se ven en el juego)

1. **Guardias de facción con NPCs equivocados**: animales y árboles en Illiandor, Lindos,
   Suramei, Avanzada Republicana, Orac, Infierno y Kerthon. **Arreglado en esta tanda** (§4).
2. **El guardia de la Milicia (NPC 138) tenía el cuerpo 450, que es el hombre lobo.**
   **Arreglado.** El mismo cuerpo 450 lo usa el objeto 1593 "Túnica de Hechicero Miliciano de
   2ª Jerarquía (Bajos)": **un enano o gnomo que se la ponga se ve como hombre lobo.** Además,
   el objeto 1590 (Armadura de Guerrero Miliciano, ropaje 447) se ve como una túnica de demonio.
   Hay que elegir bien los ropajes de los ítems faccionarios de la Milicia (pendiente: no hay
   referencia en Expansiones para los cuerpos de los bajos).
3. **Anti-speedhack contra la velocidad de la montura**: Expansiones tuvo que corregir que
   pateaba a los jugadores montados. Hay que revisar cuando tengamos monturas más rápidas.
4. **NPCs que reaparecen encima de un jugador**: Expansiones no lo permite y avisa 2 s antes.
   Hay que revisar nuestro respawn.
5. **Daño mínimo 1 contra NPCs**, apuñalar fusionado con el golpe normal y maná inicial del
   paladín: conviene verificarlos contra nuestras fórmulas (`FORMULAS.md`).
6. **Ítems de donador** (Collar de Rykan): en Expansiones ya se puede tirar, vender, mandar por
   correo y cae al morir. Hay que revisar nuestras banderas de "no transferible".
7. **ESC no desconecta**: pide confirmación. Es del cliente.

### Media (sistemas que no tenemos)

8. **Flechas a la venta**: en nuestro juego ningún comerciante vende flechas (sólo se fabrican
   y las sueltan los bandidos). Además, los objetos 480, 1357 y 1085 tienen `Valor=0`.
   Expansiones vende "Flecha Simple" a 40 y "Flecha Paralizante" a 10000.
9. Arenas 2 vs 2 y 3 vs 3 con cola, sin castigo al morir. Tenemos torneos y retos
   (`ao-game/src/torneos.rs`, `sociales.rs`), pero no arenas por equipos.
10. Familiares por clase con niveles y EXP.
11. `/EMPAREJAR`, `/COLA` y `/TOP` (no existen en `ao-game/src/usercmds.rs`). `/CONSULTA`
    ya existe, pero allá es una pregunta a los GMs y acá es otra cosa (consultas populares).
12. Bodega compartida por cuenta. Monturas con velocidad, ataque y defensa propios. Wyverns.
13. Vendedores de sets en Rinkel y los 12 sets (los gráficos están en `forkx/Graficos`, pero
    no tenemos sus stats).
14. Castillos de clan (mapas 869 a 885). Los `.csm` están en `forkx/Mapas`, pero sin la lógica
    del servidor.

### Baja

15. Auras cosméticas (`auras.ini`, 58), perfiles de teclas, multi-cliente (2 por PC), wiki
    integrada y panel de NPCs con drops en el mapa del mundo (`npcs_mapa.dat` se puede generar
    desde nuestros datos).
16. Balance del oro de las criaturas (§2): es una decisión de diseño, no un error.

## 4. Cambios de datos hechos a partir de esta referencia (`datos-editados/`)

* `Dat/NPCs.dat`:
  * NPC 138 (Guardia de la Milicia): `Body` pasó de 450 (hombre lobo) a 281 (cota de mallas gris).
  * NPCs nuevos 177 a 179 y 181 a 184, guardias de la Milicia por clase (`NpcType=2`, como el
    138): Mago (cuerpo 217, túnica naranja de la Milicia), Clérigo (217), Bardo (419), Cazador
    (420), Paladín (160), Asesino (281) y Gladiador (420).
  * Inventarios completos de herreros de armas, herreros de armaduras y sastres (ver el informe).
* Mapas: los puestos de guardia de la Milicia y del Caos ahora usan guardias (63 en la Milicia
  y 12 en el Caos), en lugar de los NPCs 91, 95, 96, 114, 117, 135, 136, 137, 74, 75, 77, 78,
  88 y 89. Se agregaron comerciantes: todas las ciudades principales tienen ahora la escuela
  completa de magos, minero, vendedor de caballos, herrero de armaduras en Lindos y subastador
  en Nueva Esperanza.
* El Cazarecompensas (NPC 117, `/BUSCADOS`) sólo aparecía en el mundo porque ocupaba puestos de
  guardia de la Milicia. Ahora está puesto a propósito en Illiandor 194 (19,44), en la taberna,
  y en Rinkel 20 (73,33).
