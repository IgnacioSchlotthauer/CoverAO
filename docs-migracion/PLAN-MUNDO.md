# Plan del mundo: un mapa con sentido

Pedido del dueño del juego: que el mundo tenga una lógica. Ciudades newbie con sus dungeons de
progreso cerca, cada ciudad con su escalera de dungeons por nivel, los dungeons más peligrosos
entre las ciudades neutrales, ciudades unidas por dungeons, nada suelto. **Sin cambiar el estilo
ni los gráficos**: se reusan los mapas, las salidas y los NPCs que ya existen (se re-apuntan
salidas y se mueven tipos de NPC de un mapa a otro; no se inventan criaturas ni se dibujan mapas).

Base: [MUNDO-INVENTARIO.md](MUNDO-INVENTARIO.md) (todos los mapas, peligro, salidas y diagnóstico;
lo regenera `server-rs/tools/inventario_mundo.py --md`). "Nivel" de una criatura = nivel de
personaje que la caza cómodo, estimado de VidaMáx × GolpeMáx (ver el inventario).

## 1. Cómo está hoy (resumen del diagnóstico)

- **851 mapas**: 476 de mar, 201 campos, 66 dungeons, 59 de inframundo, 36 mapas de ciudad (13
  ciudades de hogar) y 13 de arenas/eventos. La superficie es una grilla de 30 × 23 y el inframundo
  de 8 × 8 (`Cliente/Init/mapsworlddata.ini`).
- **El peligro no tiene escalera.** Casi todos los campos de la superficie son de nivel 2–8; los
  dungeons saltan de 23 a 55. Entre 10 y 20 casi no hay dungeons (Mazmorras de Fóltherg, Minas
  Thyr y la Cueva orca, todos alrededor de Nix). Todo el inframundo es 50–55 parejo (pasó a
  50–60 por zonas: M-42, D-450).
- **Saltos adentro de un mismo dungeon**: Golem de piedra (57) en el primer piso de Veriil con
  Duendes (13); Golem infernal (65) y de oro (62) en Fârzhé; Golem de hielo (66) en el primer piso
  de Cristal y en Mina Kirle; Saqueador (55) y Golems (60–62) en Minas Thôrdore con Arañas (23);
  Señor de las sombras (18) en el Newbie Dungeon 2.
- **Peligro pegado a ciudades newbie**: Catacumbas (Arañas Gigantes 23) a una salida de Nix y de
  Ullathorpe; Campamento Orco (15–27) a dos de Nix; Arrecifes de Nueva Esperanza 113 (Lord Orco,
  Liches 27–40) a una de Nueva Esperanza; Bosques de Banderbill 157 (Basiliscos 25) a dos de
  Banderbill y Arghâl; una Tortuga Gigante (19) adentro del Puerto de Banderbill 61; los
  alrededores de Tiama ya son 14–22.
- **Ciudades sin dungeons propios**: Arghâl (los fuertes 410, 474–494 y 747 están vacíos), Orac
  (Segundo Piso 204 vacío, Mazmorra 752 sin entrada), Lindos (Sótano 256 vacío; Krôwh sólo en
  barco), Rinkel y Nueva Esperanza (sólo dungeons de 25+ en barco), Banderbill (Marabel recién a
  6–7 mapas). Ullathorpe sólo tiene Minas Dorck (nivel 1–3).
- **Mapas sueltos**: Instalaciones Secretas 249, Sótano 253, Mazmorra 752, Panteón 825/826,
  Laberinto en el Océano 206 y el mar del inframundo 834–837 no tienen entrada. 846 (Barrios
  Bajos) y 845 (Arena) son copias sin uso; 760 es otra versión de 757 (Fârzhé 2do piso).
- **Salidas**: 3 esquinas que no llevaban a ningún lado (arregladas, D-381); quedan la isla 355
  (sin agua dibujada: los barcos no entran), el mar 834–837, esquinas de mares que apuntan a la
  esquina de enfrente, y entradas que caen contra una pared (Avanzada Imperial desde el Valle del
  Sur, Templo Kalath, Tundra Tiama 225 → 226). Salidas de un solo sentido: Rinkel, Banderbill y
  Suramei → Isla Shilian 457 (la puerta del inframundo) sin vuelta caminando; Lindos → Desierto
  Rinkel 17; varias esquinas sueltas.
- **NPCs mal puestos**: 5 (vendedor de caballos de Nueva Esperanza en el agua, escorpiones en el
  agua, una serpiente en la pared...): arreglados (D-381). El mapa 851 (sin uso) tiene NPCs que
  no existen.
- **Sólo 37 y 208** (Newbie Dungeon) están restringidos a newbies; es el centro newbie, con
  salida a 8 ciudades.

## 2. Regiones y papel de cada ciudad

| región | ciudades | papel | niveles de la zona |
|---|---|---|---|
| **Valle de Nix** (suroeste) | Nix 34, Ullathorpe 1 | capital newbie de la Sagrada Orden (nacen los ciudadanos); Ullathorpe, la segunda | 1–30 |
| **Norte Imperial** | Banderbill 58–61/364, Arghâl 150/151/156 | capital y puerto de la Sagrada Orden | 10–40 |
| **Desierto central** | Rinkel 20/99–101 (neutral) | nacen los renegados; puerto de todas las rutas | 1–30 (y la puerta al inframundo) |
| **Costa Este** | Lindos 62–64, Suramei 183–185 | ciudades de la Milicia | 10–35 |
| **Reino Republicano** (noreste) | Illiandor 179/194 | capital de la Milicia (nacen los republicanos) | 1–40 |
| **Islas del Sur** | Nueva Esperanza 112 (neutral) | ciudad neutral de mitad de juego; puerta a los peligrosos del sur | 20–50 |
| **Islas Heladas** (oeste) | Tiama 218 (neutral) | ciudad neutral de alto nivel | 15–50+ |
| **Isla de Orac** | Orac 180/181/258 | capital del Caos (no hay newbies: arranca en 20) | 20–50 |
| **Inframundo** | Avanzada Imperial 770, Avanzada Republicana 815, Ruinas Caóticas 793, Ruinas del Destino 839 (neutral) | fin de juego por facción | 40–50+ |

Newbie: Nix, Illiandor y Rinkel (donde nace cada alineación, D-106) y Ullathorpe. Alrededor de
ellas, hasta dos mapas, nada de más de nivel 10. Neutrales: Rinkel, Nueva Esperanza, Tiama y las
Ruinas del Destino. Entre ellas van los dungeons más peligrosos (§4).

## 3. Escalera de cada ciudad

Mapas existentes, con las salidas y los NPCs a acomodar (tareas en §7). "Hoy" = nivel típico/
máximo del inventario.

| ciudad | 1–10 | 10–20 | 20–30 | 30–40 | 40–50 |
|---|---|---|---|---|---|
| **Nix** | Newbie Dungeon 37/208 (hoy 3/18); Colinas, Bosques y Costas de Nix (2–8); Minas Thyr 33 sin las arañas (hoy 8/23) | Mazmorras de Fóltherg 849 (Cementerio de Nix, hoy 5/18); Cueva orca 753, entrada (Campamento Orco) | Catacumbas, pisos del medio 42–43 (hacia Ullathorpe); fondo de la Cueva orca | Marabel (pasaje a Banderbill) | inframundo |
| **Ullathorpe** | Minas Dorck 50–52 subidas a 3–8 (hoy 1–3); Sendero del Sur | Catacumbas 40–41 (punta de Ullathorpe); Bosque Desconocido 72–75 (13–19) | Catacumbas del medio | Marabel | inframundo |
| **Banderbill** | Bosques de Banderbill 158/159/161, Terrenos 65 (3–6) | Cueva de ladrones 257 (Sendero del Norte 68; hoy vacía) | Dungeon Marabel 116 (25–27) | Dungeon Marabel 115 (28–34) | inframundo por la Isla Shilian |
| **Arghâl** | Bosques de Banderbill 160/161 (6) | Fuerte Valanyar 410 (vacío) | Fuertes Arandae 474/475/493/494 (vacíos, en barco) | Fuerte Central 747 (vacío, desde 494); Veriil 140–142 por barco | inframundo |
| **Rinkel** | Desierto Rinkel 15–17/551 (4); Newbie Dungeon | Campos Abiertos 13/18 (14; el Sótano 253 es zona segura, M-21) | Fârzhé Subsuelo 754 (Latifundio 650, barco) | Fârzhé 1er Piso 755 | Fârzhé Entre Piso/2do Piso (§4) |
| **Lindos** | Desierto Rinkel 17 (4) | Sótano 256 (Abadía 63; hoy vacío) | Laberinto en el Océano 206 (desde el Sótano; hoy sin entrada) | Dungeon Krôwh 758/759 (Archipiélago Krôwh 612, 27–35) | inframundo |
| **Suramei** | Bosques de Suramei 261/263, Lago 186 (3–6) | Bosques de Suramei 259/260/262 (12–18) | Bosque Nÿmphaer 850 (hoy 17/27, sin serpientes de nivel 3) ; Senderos del este 280/283 (20) | Dungeon Gaugin 207 (Illiandor) | inframundo por la Isla Shilian |
| **Illiandor** | Bosques Illiandor 195/270/271/275 (0–6); Newbie Dungeon | Instalaciones Secretas 249 con entrada en Bosques de Illiandor 268 (hoy sin entrada); Bosques 268/272 (17–18) | Dungeon Gaugin 207 (27); Minas Thôrdore 205 sin los golems (hoy 39/62) | Veriil 140–146 (Isla Rakj, barco) | Dungeon Dragon 48 (Veriil) |
| **Nueva Esperanza** | Arrecifes 114 (4) | Arrecifes 113 bajados a 15–20 (hoy 28/40) | Caverna del Pirata 117 (Islas Perdidas, barco) | Fârzhé (§4) | Dungeon Zero 209–211 (§4) |
| **Tiama** | Alrededores 220 (0) | Alrededores y Tundra 219–228 (14–22) | Mina Kirle 233 sin los Golems de hielo | Dungeon Cristal 230–232; Fuerte Krip-Bhûrz 748 (vacío, Estrecho Glaciar 213) | Caverna del Dragón 250 (Rey Dragón: jefe de grupo) |
| **Orac** | — (no hay newbies del Caos) | — | — (el Segundo Piso 204 es dentro de la ciudad, M-24) | Mazmorra 752 con entrada en el Puerto de Orac 181 | Fuerte Orac 258 → Infierno 239 → Kerthon 838 → Ruinas Caóticas |
| **Avanzadas** (inframundo) | — | — | — | alrededores de cada Avanzada 50–51, más lejos 53–57 (M-42: el dueño eligió 50–60, no 40–45) | Umbral Negro 746 (54), Castillo Maldito 818/827–829 (57–60), Atrio Arcano 830–833 (56–60), Panteón 825/826 (58–59) |

Regla para acomodar un dungeon: entrada al nivel bajo del tramo, fondo al alto; el jefe (un NPC
de 10+ niveles más que el tramo) sólo en el último piso, solo. Las criaturas que sobran se mueven
al dungeon del tramo que les corresponde (no se borran tipos de NPC).

## 4. Los peligrosos, entre neutrales

- **Fârzhé** (Latifundio Abandonado 650, S16,19): está entre Rinkel (S15,15) y Nueva Esperanza
  (S20,20). Se queda como dungeon de guerra 30–50: Subsuelo 754 y 1er Piso 755 30–35, Entre Piso
  756 y 2do Piso 757 40–45, 760 (la otra versión del 2do piso) sólo con el Dragón Legendario (75).
- **Dungeon Zero** (Tundra Zero 201, S25,20, al este de Nueva Esperanza): 44–82, el más difícil de
  la superficie; se deja así, con la Tundra Zero (Grandes Dragones Azules) como aviso.
- **Caverna del Dragón 250** (Tiama, por Dungeon Cristal): el Rey Dragón (jefe de grupo).
- **Ruinas del Destino 839** (inframundo, neutral, con sacerdote y banqueros): su red (Templo
  Kalath 789, Atrio Arcano 830 → Senda Ilusoria 831 → Salón Elemental 832 → Santuario de Éter
  833, Castillo Maldito 818 → Antesala 827 → Salón Principal 828 / Mazmorras 829, Panteón
  825/826) es el fin de juego (50–60+).

## 5. Conexiones

- **Dungeons que unen ciudades**: Catacumbas 40–45 (Ullathorpe ↔ Nix, ya existe; pasa a 10–20 en
  las puntas y 20–30 en el medio); Umbral Negro 746 (Avanzada Imperial ↔ Avanzada Republicana ↔ Ruinas Caóticas, ya
  existe); Orac → Fuerte Orac → Infierno → Fortaleza Kerthon → Ruinas Caóticas (ya existe);
  Sótano de Lindos 256 ↔ Laberinto en el Océano 206 (hoy el Laberinto sólo sale; tarea M-14).
- **Mar**: los 10 piratas venden pasajes entre Nix, Rinkel, Banderbill, Arghâl, Nueva Esperanza,
  Tiama, Illiandor, Lindos, Suramei y Orac (todos con todos, precio por distancia; D-451). Las islas de dungeons (Isla Rakj 139, Islas Perdidas 127, Archipiélago
  Krôwh 612, Latifundio 650, Tundra Zero 201) se alcanzan navegando.
- **Inframundo**: Rinkel, Banderbill y Suramei → Isla Shilian 457 → Ruinas del Destino 839 →
  Avanzada Imperial / Avanzada Republicana / Ruinas Caóticas. Hoy no se vuelve a pie de la Isla
  Shilian (M-10).

## 6. Runa de hogar (hecho, D-380)

La runa (vivo, desde zona segura) deja **en el medio de la ciudad de hogar** y no en el punto de
`Ciudades.Dat` (en Nix es 40, 87, abajo de todo). `[compat] runa_centro_ciudad` (sí en
`server.toml`): se recorren caminando las casillas unidas al punto de la ciudad (pasando por las
puertas; nunca del otro lado de una muralla, en una isla o en una casa cerrada) y se elige la
libre, en tierra, sin salida y al aire libre (sin techo, `Trigger` 1 o ≥ 20, ni zona de pelea)
más cercana a `CentroX`/`CentroY` de la ciudad en `Ciudades.Dat` o, si no los tiene, a (50, 50).
Si está ocupada, la de al lado (los que llegan juntos no se apilan). Muerto sigue llevando al
sacerdote (D-071). Centros que salen hoy (sin `CentroX/Y`):

| ciudad | punto de Ciudades.Dat | la runa deja en |
|---|---|---|
| Nix 34 | 40, 87 | 50, 50 |
| Ullathorpe 1 | 58, 45 | 50, 47 |
| Banderbill 59 | 50, 50 | 50, 50 |
| Lindos 62 | 72, 41 | 49, 50 |
| Arghâl 151 | 52, 75 | 50, 41 |
| Suramei 184 | 63, 35 | 50, 49 |
| Illiandor 194 | 61, 69 | 49, 51 |
| Rinkel 20 | 52, 49 | 50, 58 |
| Nueva Esperanza 112 | 27, 60 | 50, 48 |
| Tiama 218 | 33, 71 | 50, 50 |
| Orac 180 | 23, 69 | 59, 50 |
| Avanzada Imperial 770 | 47, 73 | 50, 48 |
| Avanzada Republicana 815 | 78, 26 | 50, 50 |

Para mover el centro de una ciudad (p. ej. a la plaza) se agregan `CentroX=` y `CentroY=` a su
sección de `datos-editados/Dat/Ciudades.Dat`; el VB6 no los lee.

## 7. Tareas, mapa por mapa

Cada tarea es chica: se hace, se corre `python3 server-rs/tools/inventario_mundo.py --md`,
`python3 server-rs/tools/revisar_datos.py` y `cargo test -p ao-server --test mundo`, y se prueba en
el juego. Al terminar una tarea que figura en una lista `PENDIENTES_*` de
`crates/ao-server/tests/mundo.rs`, se saca de la lista (el test avisa si quedó vieja).

Cómo editar: mover o cambiar el número de un NPC y el destino de una salida se puede hacer en el
lugar (mismo tamaño del `.csm`); agregar NPCs o salidas con el editor de mapas
(`server-rs/deploy/EDITOR-MAPAS.md`). El mapa va a `datos-editados/Maps/mapaN.csm` (copia del de
`Servidor/Maps` si todavía no está). No se tocan capas ni gráficos: así el parche del cliente lo
manda sin cambiarle el aspecto (ver `ao-publicar mapas_cliente.rs`).

### Hecho

- [x] **M-01** Runa al medio de la ciudad (D-380). *Hecho:* `ciudades::runa_lleva_al_medio_de_la_ciudad`.
- [x] **M-02** NPCs mal puestos: Vendedor de Caballos de Nueva Esperanza 112 (31,51) en el agua →
  (29,51); Escorpiones del Desierto Rinkel 17 (90,13) y (92,51) en el agua → (89,13) y (89,51);
  Serpiente del Sendero del Sur 3 (9,37) en la pared → (10,37); Gallo Salvaje de Costas de Dorck
  242 (39,88) en el agua → (39,89) (D-381). *Hecho:* `mundo::arreglos_d381`; el inventario no
  lista NPCs mal puestos salvo el 851 (sin uso).
- [x] **M-03** Esquinas que no dejaban en ningún lado: Suramei 184 (9,7) → 183 (91,8); Bosques
  Sagrados 10 (9,7) → 234 (91,8) y (9,94) → 234 (91,93) (D-381). *Hecho:* `mundo::arreglos_d381`.
- [x] **M-04** Inventario (`MUNDO-INVENTARIO.*`) y test del grafo (`tests/mundo.rs`): toda salida
  pisable deja en una casilla legal y todo dungeon se alcanza desde una ciudad (con listas de
  pendientes).

### Fase 1 — salidas (riesgo bajo, primero)

- [x] **M-05** Avanzada Imperial: las salidas del Valle del Sur 778 (y 7) que caían contra la
  muralla de 770 ahora dejan en la abertura más cercana de la muralla (x 10–13, 26–31, 47–50,
  71–74, 89–91 en y 93) o justo adentro (y 90–91) (D-400). *Hecho:* el inventario no lista
  778 → 770 en "Salidas rotas"; `mundo::arreglos_d400_salidas`.
- [x] **M-06** Templo Kalath 788/789/790: ya no caen contra pared (lo arregló otra tanda de mapas
  antes de D-400; el fijador no encontró ninguna). *Hecho:* ídem.
- [x] **M-07** Tundra Tiama 225 → 226 (56 casillas): llegan en la orilla de 226 del lado de la
  vuelta (x 19 / y 65–71). 229 → 226 ya estaba bien. *Hecho:* ídem.
- [x] **M-08** Entradas que te corrían 1–2 casillas (Rinkel 101 → 20, Nueva Esperanza 112 → 111,
  Terrenos 65 → 58, Arroyo de Nix 26 → 27, Archipiélago Krôwh 612 → 592, Costas de Nix 79 → 78)
  apuntan a la casilla libre más cercana del mismo borde. *Hecho:* ídem, y ninguna salida pisable
  (fuera de los mapas de GM) te corre más de 2 casillas (`arreglos_d400_salidas`).
- [x] **M-09** Esquinas sueltas (32, 80, 158, 220): llevan adonde lleva la casilla de borde vecina;
  Desierto Rinkel 17 (83,14) vuelve a Lindos 62 (42,74). *Hecho:* en "Salidas de un solo
  sentido" sólo quedan mapas de GM/eventos (247, 248, 118) y las que son a propósito: Isla Beleta
  47 → Puerto de Arghâl (vuelta de la isla), Banderbill 59 y Suramei 185 → Isla Shilian (se vuelve
  por Rinkel, M-10) e Infierno 239 → Orac (salida del Infierno).
- [x] **M-10** Isla Shilian 457: (50–51,53), al pie del portal a las Ruinas del Destino, vuelve a
  Rinkel 20 (65,52). *Hecho:* `arreglos_d400_salidas`.
- [x] **M-12** Mapa 355 → **Isla Olvidada**: sin agua dibujada y con el borde bloqueado no se puede
  llegar navegando, así que se quitaron las salidas de los mares 126/342/354/387 hacia ella (ahora
  esos bordes son costa cerrada) y se entra por un portal en el islote del este de las Islas
  Perdidas 126 (90,56) → 355 (48,73); se sale por el pasillo del sur 355 (48,78) → 126 (89,56).
  Mantiene sus Hombres lobo (40). *Hecho:* fuera de las listas de pendientes.
- [x] **M-13** Mar del inframundo 834–837: no tiene ni una casilla de tierra y sus vecinos
  830–833/838/839 no tienen agua, así que no hay forma legal de entrar ni salir navegando. Se le
  quitaron las salidas a esos dungeons (nunca funcionaban); queda como mar sin uso (M-61).
  *Hecho:* fuera de `PENDIENTES_MAPAS_SIN_LLEGADA`.
- [x] **M-14** Laberinto en el Océano 206: es un laberinto **navegando**, así que la entrada es
  desde el mar 288 (53,85) → 206 (14,88) (al lado de la barca tirada) y no desde el Sótano 256 (de
  tierra). Las salidas estaban en casillas decoradas (no agua) que un barco no puede pisar; se
  pusieron en el agua al lado (33,87), (34,88), (53,50), (54,49), (55,50) y (73,29) → mar 288
  (53,89), y la trampa (61,46) te devuelve al principio. *Hecho:* fuera de
  `PENDIENTES_DUNGEONS_AISLADOS` y de `PENDIENTES_MAPAS_SIN_LLEGADA`.
- [x] **M-15** Esquinas de mares (469, 514, 581, 597, 598, 618, 633, 692, 693, 749; 437 ya andaba):
  misma corrección que M-03 (llevan adonde lleva la casilla de borde vecina). *Hecho:* fuera de la
  lista.

### Fase 2 — escaleras por ciudad (mover NPCs, un mapa por vez)

- [x] **M-20** Illiandor 10–20: Instalaciones Secretas 249 con entrada en Bosques de Illiandor 268
  (50,50) → 249 (18,72) y vuelta 249 (16,72) → 268 (50,51); el Beholder (28) se fue a Veriil 140
  y las 2 Arañas Gigantes a las Catacumbas 42 (D-401). *Hecho:* 249 alcanzable, 12/14.
- [x] **M-21** *Cambiado:* el Sótano 253 es un cuarto de 14×11 todo zona segura (trigger 4): no
  sirve de dungeon y queda sin uso (M-61). Rinkel 10–20 son los Campos Abiertos 13/18 (14; con los
  3 Lord Zombies que había en el Desierto Rinkel 21). El Desierto 21 (a 2 mapas de Rinkel) quedó
  con Serpientes (3): sus Arañas Gigantes fueron a las Catacumbas 43.
- [x] **M-22** Orac 30–40: Mazmorra 752 con entrada en el Puerto de Orac 181 (17,63) → 752 (61,83)
  y vuelta 752 (61,84) → 181 (17,64); 6 Ogros Guerreros, 4 Medusas, 4 Gladiadores y 4 Ogros.
  *Hecho:* 752 alcanzable, 34/35.
- [x] **M-23** Panteón 825/826: el mausoleo del Cementerio Abandonado 768 (50,51–52), que apuntaba
  a sí mismo, lleva al Panteón Superior 825 (50,61). En 826 salieron los Quark y las Serpientes
  (había más en el inframundo) y las 4 Arañas Gigantes (al Cementerio); entraron 3 Hombres lobo del
  825. *Hecho:* alcanzable, 825 50/55, 826 50/50.
- [x] **M-24** *Descartada:* el Segundo Piso 204 es el piso alto de las casas de Orac (se sube desde
  la ciudad): poblarlo pone criaturas dentro de la ciudad (contra M-40). Orac queda con la Mazmorra
  752 (30–40) y el camino Fuerte Orac → Infierno.
- [x] **M-25** Catacumbas (Ullathorpe 1 – 40 – 41 – 42 – 43 – 44 – 45 – Nix 34): puntas 40/45 con
  Orcos, Zombies y Esqueletos Guerreros (14/15); 41/44 con Lord Zombies y Orcos (18); medio 42/43
  con 10 Arañas Gigantes cada uno (23). *Hecho:* 45 y 40 14/15, 42 y 43 23.
- [x] **M-26** Minas Thyr 33: las 3 Arañas Gigantes a las Catacumbas 43. *Hecho:* 33 8/8.
- [x] **M-27** Minas Dorck 50–52: 8 Goblins de Minas Thyr (51, 52) y Lobos (50, 52). *Hecho:* 6/6,
  8/8, 6/8.
- [x] **M-28** Cueva orca 753: Orcos de la entrada para adentro, después Lord Orco, Orco brujo y el
  Jefe Orco del Campamento al fondo. *Hecho:* nivel típico 15.
- [x] **M-29** Cueva de ladrones 257: 5 Bandidos y los 5 Duendes que estaban en Veriil 140. *Hecho:*
  17/17.
- [x] **M-30** Arghâl: Fuerte Valanyar 410 10–20 (Orcos y Esqueletos Guerreros, 14/15); Fuerte
  Central 747 30–40 (Ogros Guerreros, Dracos, y los Lord Orcos/Orcos brujos de los Arrecifes,
  28/34). *Cambiado:* los Fuertes Arandae 474/475/493/494 no se poblaron: 475 es el mercado con
  todos los vendedores y 474 es zona de pelea (trigger 6); Arghâl 20–30 queda en Krôwh/Marabel.
- [x] **M-31** Sótano de Lindos 256 10–20: Esqueletos, Zombies y Lord Zombies (14/18). El Laberinto
  206 no se puebla: se recorre navegando y ninguna criatura terrestre puede estar en el agua.
- [x] **M-32** Bosque Nÿmphaer 850: sin las 15 Serpientes (a los Bosques de Suramei 261/263); las
  criaturas ordenadas de la entrada (Bandidos) al fondo (Cíclopes, Apariciones); recibió los
  Jabalíes del Campamento Orco y las Arañas del Bosque Dorck. *Hecho:* 20/27.
- [x] **M-33** Minas Thôrdore 205: Saqueadores, Golems de plata y oro y Momia a Veriil 144/145.
  *Hecho:* 23/27.
- [x] **M-34** Mina Kirle 233: los 3 Golems de hielo a la Caverna del Dragón 250. *Hecho:* 23/23.
- [x] **M-35** Dungeon Cristal: Golem de hielo sólo en 232 (los de 230, 231 y el del Bosque
  Helado 226). *Hecho:* 230 23/31, 231 39/39, 232 60/66.
- [x] **M-36** Veriil: Golem de piedra sólo en 144/145; los Duendes de 140 a la Cueva de ladrones.
  *Hecho:* 140 30/32, 141 28/28.
- [x] **M-37** Fârzhé: Subsuelo 754 32/34 (Saqueadores a Dungeon Zero 211, Arañas a Thôrdore),
  1er Piso 755 30/36, Entre Piso 756 y 2do Piso 757 40/45 (Golems infernales y de oro a 211,
  Liches a Veriil 140, Hombres lobo y Demonios), 760 sólo el Dragón Legendario (los Orcos al Fuerte
  Valanyar).
- [x] **M-39** Arrecifes 113: Lord Orcos y Orcos brujos al Fuerte Central 747 y a Krôwh 758, Magos
  protectores y Liches a la Caverna del Pirata 117, Leviatanes al mar de las Islas Perdidas 126; en
  su lugar Orcos y Lord Zombies. *Hecho:* 113 15/18.
- [x] **M-40** Tortuga Gigante del Puerto de Banderbill 61 a las Islas Perdidas 127; Basiliscos y
  Fango de los Bosques de Banderbill 157 al Marabel 116; Campamento Orco 36 sólo Orcos y Lobos
  (Jefe Orco a la Cueva orca, Jabalíes al Nÿmphaer); Lobos de Terrenos de Banderbill 65 a 158;
  Lord Zombies del Desierto Rinkel 21 a los Campos Abiertos 13; Arañas y Jabalíes del Bosque Dorck
  39 al Nÿmphaer y al Bosque Desconocido 72; Osos del 74 al 75. *Hecho:* ninguna ciudad con
  hostiles de nivel > 5, ningún campo a 1 mapa de Nix/Illiandor/Rinkel/Ullathorpe con nivel típico
  > 10; a 2 mapas quedan a propósito el Campamento Orco 36 (15, entrada de la Cueva orca, tramo
  10–20 de Nix) y el Bosque Desconocido 74 (13, tramo 10–20 de Ullathorpe).
- [x] **M-41** Tiama: Alrededores 219/221/223/228 sólo Lobos Invernales (14); los Huargos (22) a la
  Tundra 222/224/225 (14/22).
- [x] **M-42** *Decidido por el dueño (18/12): inframundo de 50 a 60* (con niveles 51–60, P-78).
  Hecho en D-450, cambiando en el lugar el número de cada criatura (mismas casillas) y ajustando
  los tipos en `NPCs.dat` a una escalera de un tipo por nivel: 50 Hechiceros de Agua/Viento/
  Tierra, 51 Demonio Ryghar, 52 Asolador de la Muerte (619), 53 Dark XoGo, 54 Profeta Arcano, 55
  Dark MaRcHaO, 56 Guardian, 57 Dark Greco, 58 Vampiro Trasformado, 59 Golem protector del Aire,
  60 Golem protector del Fuego y Castigador (y un Asolador 618 de 57 en 831). Cada mapa mezcla su nivel con el de arriba y el de
  abajo. Campos por pasos hasta la ciudad más cercana (Avanzadas, Ruinas Caóticas): 1 → 50, 2 →
  51, 3 → 53, 4 → 55, 5 → 56, 6 → 57; Umbral Negro 746 54. Dungeons piso a piso: Panteón 768 56
  → 825 58 → 826 59 con un **Rey Dragón** (jefe de grupo, 87); Castillo Maldito 818 57 → Antesala 827 58 → Mazmorras 829 59 → Salón
  Principal 828 60 con el **Draco** (jefe, 63; antes en 829 y de un golpe de hasta 5000); Atrio
  Arcano (Templo Kalath 789 55) 830 56 → Senda Ilusoria 831 57 → Salón Elemental 832 58 →
  Santuario de Éter 833 60 con **Garveloth** (jefe, 61). Los otros Rey Dragón salieron de los campos;
  también los Hombres lobo, Arañas, Águilas, Quarks, Serpientes y los bichos de superficie de los
  dungeons; los Dragones Rojos 520/527 fueron a la Mazmorra de Orac 752. Test: `mundo::inframundo_50_a_60_por_zona`.

### Fase 3 — conexiones

- [x] **M-50** Un cartel en cada entrada a un dungeon (y en los portales a la Isla Shilian, a las
  Ruinas del Destino y al Newbie Dungeon) con el nombre y el nivel recomendado (D-462, objetos
  1938–1961, `tools/carteles_entradas.py`). *Hecho:* `mundo::las_entradas_a_dungeons_tienen_cartel_con_nivel`.
- [x] **M-52** Pirata en el Puerto de Orac 181 (36,44), con pasajes a los otros 9 puertos y de
  ellos a Orac; cartel "Puerto de X" que se lee al lado de cada pirata (D-451; sacados en D-662).
- [x] **M-54** Ruinas del Destino 839: alrededor del portal a la Isla Shilian, (45,47) → Banderbill
  59 (46,42), (56,47) → Suramei 185 (46,73) y (45,56) → Rinkel 20 (65,52) (D-402).

### Fase 4 — limpieza

- [x] **M-60** Nombres: 355 "Isla Olvidada" (M-12), 847 "Isla Escondida" (mapa de agua sin
  salidas); en 851 se borraron las 12 apariciones de NPCs 31–33 que no existen (D-402).
- [x] **M-61** Sin uso, anotados (no se borran mapas: `NumMaps` y el cliente los esperan): 846
  Barrios Bajos, 845 Arena, 760 (sólo el Dragón Legendario), 253 Sótano (zona segura), 834–837
  (mar del inframundo sin entrada posible), 847 Isla Escondida, 851 Zona de Inicio.

## 8. Orden sugerido

1. Fase 1 entera (salidas): no cambia el juego para nadie, sólo saca trabas.
2. M-40 y M-26/M-25/M-27/M-28 (alrededor de las ciudades newbie): es lo que más se nota al
   empezar.
3. Un tramo 10–20 por ciudad (M-20, M-21, M-29, M-30, M-31, M-39).
4. Los saltos adentro de los dungeons (M-33 a M-37).
5. Orac (M-22, M-24), inframundo (M-23, M-42), conexiones y limpieza.
