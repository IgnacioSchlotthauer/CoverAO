# Inventario del mundo

Todos los mapas que carga el servidor (`NumMaps`), como quedan desplegados (Servidor/ con
datos-editados/ encima). Lo de abajo de la marca lo regenera
`python3 server-rs/tools/inventario_mundo.py --md` (y los datos para herramientas,
`MUNDO-INVENTARIO.json`/`.csv` y `MUNDO-SALIDAS.csv`); lo de arriba se escribe a mano. El plan
que sale de esto está en [PLAN-MUNDO.md](PLAN-MUNDO.md).

Cómo leer las tablas:

- **grilla**: casilla del mapa del mundo del cliente (`S` superficie columna,fila de 30 × 23; `I`
  inframundo de 8 × 8). Vacía: el mapa no está en el mapa del mundo (dungeons, interiores).
- **nivel típ/máx**: mediana y máximo del nivel estimado de sus criaturas hostiles, contando cada
  aparición. El nivel de una criatura sale de VidaMáx × GolpeMáx interpolado entre referencias
  (hormiga 1, goblin 6, zombie 10, ent 20, beholder 28, dragón rojo 38, demonio 45, hechicero de
  tierra 50; más de 50 = jefe de grupo). Es una guía para ordenar, no una fórmula del juego.
- **ciudad cercana (saltos)**: la ciudad (mapa de `CiudadesFaccion.dat` o zona CIUDAD) a menos
  salidas de distancia, contando mares.
- **acceso**: `pie` = se llega caminando desde el punto de alguna ciudad de `Ciudades.Dat`
  (por zonas caminables de cada mapa: las paredes y el agua cortan, las puertas se abren);
  `barca` = hace falta navegar o un pasaje de pirata; **no** = no hay forma de entrar.

Lo más importante (detalle y tareas en PLAN-MUNDO.md §1 y §7):

- El peligro no escala: campos de 2–8 en casi toda la superficie, dungeons de 23 a 55, casi nada
  de 10–20, inframundo 50–55 parejo.
- Peligro pegado a ciudades newbie: Catacumbas (23) a una salida de Nix y Ullathorpe; Arrecifes
  113 (28/40) al lado de Nueva Esperanza; Bosques de Banderbill 157 (25).
- Ciudades sin dungeons propios: Arghâl, Orac, Lindos, Rinkel, Nueva Esperanza; dungeons vacíos
  que se pueden usar: 204, 253, 256, 257, 410, 474–494, 747, 748, 752, Catacumbas 41/43/44.
- Mapas sin entrada: 206, 249, 253, 752, 825/826, 834–837 (más arenas y mapas de GM).
- 5 NPCs en el agua o la pared y 3 esquinas sin llegada: arreglados en D-381.

<!-- inventario:inicio -->
Generado por `server-rs/tools/inventario_mundo.py` sobre Servidor/ + datos-editados/ (`NumMaps=858`). Tipos: mar 476, campo 201, dungeon 72, inframundo 59, ciudad 36, arena 14. Alcanzables a pie desde alguna ciudad de hogar: 386; con barca y pasajes: 829.


### Ciudades

| mapa | nombre | grilla | facción | restr. | hostiles | nivel típ/máx | ciudad cercana (saltos) | acceso | salidas a | hogar / servicios |
|---|---|---|---|---|---|---|---|---|---|---|
| 1 | Ullathorpe | S10,14 | Real |  | 1 | 3/3 | 1 Ullathorpe (0) | pie | 5 8 11 40 37 2 | **hogar** banquero, Alquimista, Carpintero, Comidas, Hechizos Generales, Hechizos de Soporte, Herrero de Armaduras, Herrero de Armas de Ullathorpe, Minero, Sastre de Ulla |
| 20 | Rinkel | S15,15 | Neutral |  | 0 | — | 20 Rinkel (0) | pie | 16 98 101 457 37 99 | **hogar** banquero, Alquimista, Carpintero, Hechizos Generales, Hechizos de Bardo, Hechizos de Clérigo, Hechizos de Druida, Hechizos de Mago, Hechizos de Nigromante, Hech |
| 34 | Nix | S9,18 | Real |  | 0 | — | 34 Nix (0) | pie | 35 78 32 37 45 87 | **hogar** banquero, Alquimista, Carpintero, Comidas, Hechizos Generales, Hechizos de Soporte, Herrero de Armaduras de Nix, Herrero de Armas de Nix, Intendente Mayor de la |
| 58 | Barrios Bajos | S10,5 | Real |  | 4 | 3/3 | 58 Banderbill (0) | pie | 59 65 158 57 | guardia x2 |
| 59 | Banderbill Central | S10,4 | Real |  | 0 | — | 59 Banderbill (0) | pie | 60 254 457 37 58 | **hogar** Alquimista, Carpintero, Comidas, Hechizos Generales, Hechizos de Bardo, Hechizos de Clérigo, Hechizos de Druida, Hechizos de Mago, Hechizos de Nigromante, Hechi |
| 60 | Distrito Real | S10,3 | Real |  | 0 | — | 60 Banderbill (0) | pie | 61 255 364 59 60 | banquero x2, Hechizos de Soporte, guardia x16 |
| 61 | Puerto de Banderbill | S10,2 | Real |  | 0 | — | 61 Banderbill (0) | pie | 137 333 334 60 | Carpintero, Pescador, guardia x2, pirata/viajes |
| 62 | Lindos | S19,14 | Milicia |  | 4 | 3/3 | 62 Lindos (0) | pie | 104 106 64 17 37 63 | **hogar** Alquimista, Carpintero, Comidas, Hechizos Generales, Hechizos de Soporte, Herrero de Armaduras, Herrero de Armas de Lindos, Minero, Pescador, Sastre de Lindos,  |
| 63 | Abadía de Lindos | S19,15 | Milicia |  | 0 | — | 63 Lindos (0) | pie | 105 62 572 256 152 | Vendedor de Caballos, guardia x6, sacerdote |
| 64 | Lindos | S20,14 | Milicia |  | 0 | — | 64 Lindos (0) | pie | 62 548 163 64 572 | banquero x2, guardia x5, pirata/viajes, sacerdote |
| 65 | Terrenos de Banderbill | S9,5 | — |  | 8 | 3/5 | 65 Terrenos de Banderbill (0) | pie | 66 394 58 67 | Granjero |
| 99 | Puerto de Rinkel | S15,16 | Neutral |  | 0 | — | 99 Rinkel (0) | pie | 20 97 100 606 | Comidas, Tabernero, pirata/viajes |
| 100 | Puerto de Rinkel | S16,16 | Neutral |  | 0 | — | 100 Rinkel (0) | pie | 101 99 588 607 | Pescador |
| 101 | Rinkel | S16,15 | Neutral |  | 0 | — | 101 Rinkel (0) | pie | 17 20 102 100 |  |
| 112 | Nueva Esperanza | S20,20 | Neutral |  | 0 | — | 112 Nueva Esperanza (0) | pie | 111 653 197 113 | **hogar** banquero, Alquimista, Carpintero, Comidas, Hechizos Generales, Hechizos de Soporte, Herrero de Armaduras de Nueva Esperanza, Herrero de Armas de Nueva Esperanza |
| 150 | Puerto de Arghâl | S15,5 | Real |  | 1 | 5/5 | 150 Arghâl (0) | pie | 383 149 151 413 | guardia x2, pirata/viajes |
| 151 | Arghâl Central | S14,5 | Real |  | 0 | — | 151 Arghâl (0) | pie | 749 150 156 412 | **hogar** banquero, Alquimista, Carpintero, Hechizos Generales, Hechizos de Soporte, Herrero de Armaduras de Arghâl, Herrero de Armas de Arghâl, Minero, Sastre de Arghâl, |
| 156 | Arghâl Oeste | S13,5 | Real |  | 0 | — | 156 Arghâl (0) | pie | 161 157 151 411 | Comidas, Tabernero, guardia x3 |
| 179 | Puerto de Illiandor | S26,5 | Milicia |  | 0 | — | 179 Illiandor (0) | pie | 178 275 194 276 | guardia x3, pirata/viajes |
| 180 | Orac | S21,10 | Caos |  | 0 | — | 180 Orac (0) | pie | 110 468 181 204 258 504 | **hogar** banquero, Alquimista, Carpintero, Comidas, Hechizos Generales, Hechizos de Bardo, Hechizos de Clérigo, Hechizos de Druida, Hechizos de Mago, Hechizos de Nigroma |
| 181 | Puerto de Orac | S22,10 | Caos |  | 0 | — | 181 Orac (0) | pie | 180 467 182 503 752 | guardia caos x2, pirata/viajes |
| 183 | Puerto de Suramei | S25,14 | Milicia |  | 14 | 3/3 | 183 Suramei (0) | pie | 544 166 184 576 | Pescador, guardia x3, pirata/viajes |
| 184 | Suramei | S26,14 | Milicia |  | 0 | — | 184 Suramei (0) | pie | 183 185 259 | **hogar** banquero, Alquimista, Carpintero, Comidas, Hechizos Generales, Hechizos de Bardo, Hechizos de Clérigo, Hechizos de Druida, Hechizos de Mago, Hechizos de Nigroma |
| 185 | Suramei | S26,13 | Milicia |  | 0 | — | 185 Suramei (0) | pie | 186 544 261 449 457 37 184 | guardia x4 |
| 194 | Illiandor | S27,5 | Milicia |  | 0 | — | 194 Illiandor (0) | pie | 195 179 270 37 193 | **hogar** banquero, Alquimista, Carpintero, Comidas, Hechizos Generales, Hechizos de Soporte, Herrero de Armaduras de Illiandor, Herrero de Armas de Illiandor, Intendente |
| 218 | Tiama | S2,9 | Neutral |  | 0 | — | 218 Tiama (0) | pie | 222 219 220 217 | **hogar** banquero, Alquimista, Carpintero, Comidas, Hechizos Generales, Hechizos de Soporte, Herrero de Armaduras de Tiama, Herrero de Armas de Tiama, Minero, Sastre de  |
| 239 | Infierno | — | Caos |  | 0 | — | 239 Infierno (0) | pie | 838 180 | guardia caos x5 |
| 258 | Fuerte Orac | — | Caos |  | 0 | — | 258 Orac (0) | pie | 239 180 | guardia caos x4 |
| 364 | Banderbill | S9,3 | Real |  | 0 | — | 364 Banderbill (0) | pie | 333 60 365 844 66 | guardia x3 |
| 449 | 2do Piso Suramei | — | Milicia |  | 0 | — | 449 Suramei (0) | pie | 185 |  |
| 770 | Avanzada Imperial | I1,1 | Real |  | 0 | — | 770 Avanzada Imperial (0) | pie | 762 769 771 839 746 778 | **hogar** banquero x2, Alquimista, Carpintero, Comidas, Hechizos de Soporte, Herrero de Armaduras, Herrero de Armas, Sastre, Tabernero, Vendedor General, guardia x15, sac |
| 793 | Ruinas Caóticas | I0,4 | Caos |  | 0 | — | 793 Ruinas Caóticas (0) | pie | 785 794 838 801 | guardia caos x5 |
| 815 | Avanzada republicana | I6,6 | Milicia |  | 0 | — | 815 Avanzada Republicana (0) | pie | 807 814 816 839 746 823 | **hogar** banquero x2, Alquimista, Carpintero, Comidas, Hechizos de Soporte, Herrero de Armaduras, Herrero de Armas, Sastre, Tabernero, Vendedor General, guardia x18, sac |
| 838 | Fortaleza Kerthon | — | Caos |  | 0 | — | 838 Fortaleza Kerthon (0) | pie | 239 793 | guardia caos x7 |
| 844 | Banderbill (2do piso) | — | Real |  | 0 | — | 844 Banderbill (0) | pie | 364 |  |
| 846 | Barrios Bajos | — | — |  | 4 | 3/3 | 846 Barrios Bajos (0) | **no** | 59 65 158 57 | Hechizos de Soporte, guardia x2 |

### Dungeons

| mapa | nombre | grilla | facción | restr. | hostiles | nivel típ/máx | ciudad cercana (saltos) | acceso | salidas a | criaturas (cantidad, número, nivel estimado) |
|---|---|---|---|---|---|---|---|---|---|---|
| 33 | Minas Thyr | — | — |  | 12 | 8/8 | 34 Nix (4) | pie | 22 | 6x Goblin (505, nv 8); 4x Hormiga (535, nv 1); 2x Rata Gigante (536, nv 3) |
| 37 | Newbie Dungeon (Nivel 1) | — | Neutral | NEWBIE | 53 | 3/6 | 1 Ullathorpe (1) | pie | 208 34 20 59 1 185 194 62 | 19x Murciélago (500, nv 2); 9x Escorpión (529, nv 4); 7x Gallina Salvaje (594, nv 3); 6x Lobo (501, nv 6); 6x Serpiente (504, nv 3) … |
| 40 | Catacumbas | — | — |  | 9 | 14/15 | 1 Ullathorpe (1) | pie | 1 41 | 3x Orco (523, nv 15); 3x Esqueleto Guerrero (508, nv 12); 3x Zombie (502, nv 14) |
| 41 | Catacumbas | — | — |  | 5 | 18/18 | 1 Ullathorpe (2) | pie | 40 42 | 3x Lord Zombie (507, nv 18); 2x Orco (523, nv 15) |
| 42 | Catacumbas | — | — |  | 12 | 23/23 | 1 Ullathorpe (3) | pie | 41 43 | 11x Araña Gigante (510, nv 23); 1x Orco (523, nv 15) |
| 43 | Catacumbas | — | — |  | 10 | 23/23 | 34 Nix (3) | pie | 42 44 | 10x Araña Gigante (510, nv 23) |
| 44 | Catacumbas | — | — |  | 5 | 18/18 | 34 Nix (2) | pie | 43 45 | 3x Lord Zombie (507, nv 18); 2x Orco (523, nv 15) |
| 45 | Catacumbas | — | — |  | 10 | 14/15 | 34 Nix (1) | pie | 34 44 | 4x Orco (523, nv 15); 3x Esqueleto Guerrero (508, nv 12); 3x Zombie (502, nv 14) |
| 48 | Dungeon Dragon | — | — |  | 11 | 36/55 | 179 Illiandor (9) | barca | 143 | 5x Yuan Ti (604, nv 30); 5x Hombre Lagarto (606, nv 36); 1x Gran Dragón Verde (570, nv 55) |
| 49 | Intermundia | — | — |  | 0 | — |  (-1) | **no** | 34 184 194 1 180 62 112 20 … |  |
| 50 | Minas Dorck | — | — |  | 9 | 6/6 | 1 Ullathorpe (4) | pie | 38 51 | 5x Lobo (501, nv 6); 3x Rata Gigante (536, nv 3); 1x Hormiga (535, nv 1) |
| 51 | Minas Dorck | — | — |  | 7 | 8/8 | 1 Ullathorpe (5) | pie | 51 52 50 | 4x Goblin (505, nv 8); 3x Rata Gigante (536, nv 3) |
| 52 | Minas Dorck | — | — |  | 15 | 6/8 | 1 Ullathorpe (6) | pie | 51 | 5x Murciélago (500, nv 2); 4x Goblin (505, nv 8); 4x Lobo (501, nv 6); 1x Rata Gigante (536, nv 3); 1x Hormiga (535, nv 1) |
| 115 | Dungeon Marabel | — | — |  | 13 | 28/34 | 65 Terrenos de Banderbill (7) | pie | 116 | 5x Beholder (537, nv 28); 4x Ogro (541, nv 28); 3x Ogro Guerrero (574, nv 34); 1x Draco (509, nv 34) |
| 116 | Dungeon Marabel | — | — |  | 20 | 26/27 | 65 Terrenos de Banderbill (6) | pie | 115 76 | 9x Basilisco (573, nv 25); 6x Fango (571, nv 26); 5x Cíclope (584, nv 27) |
| 117 | Caverna del Pirata | — | — |  | 23 | 30/46 | 112 Nueva Esperanza (6) | barca | 127 117 | 6x Arquero Pirata (567, nv 42); 4x Guerrero Pirata (568, nv 46); 4x Araña Gigante (510, nv 23); 4x Mago protector (551, nv 28); 4x Liche (554, nv 30) … |
| 140 | Dungeon Veriil | — | — |  | 12 | 30/32 | 179 Illiandor (6) | barca | 141 139 | 8x Liche (554, nv 30); 3x Bruja (550, nv 32); 1x Beholder (537, nv 28) |
| 141 | Dungeon Veriil | — | — |  | 3 | 28/28 | 179 Illiandor (7) | barca | 142 143 141 140 | 3x Orco brujo (549, nv 28) |
| 142 | Dungeon Veriil | — | — |  | 6 | 30/35 | 179 Illiandor (8) | barca | 146 141 | 3x Orco brujo (549, nv 28); 2x Liche (554, nv 30); 1x Medusa (553, nv 35) |
| 143 | Dungeon Veriil | — | — |  | 0 | — | 179 Illiandor (8) | barca | 143 141 48 144 |  |
| 144 | Dungeon Veriil | — | — |  | 10 | 39/48 | 179 Illiandor (9) | barca | 143 144 145 | 7x Momia (576, nv 39); 2x Medusa (553, nv 35); 1x Golem de bronce (577, nv 48) |
| 145 | Dungeon Veriil | — | — |  | 9 | 44/62 | 179 Illiandor (10) | barca | 144 | 2x Golem de bronce (577, nv 48); 2x Medusa Matriarch (578, nv 44); 1x Medusa (553, nv 35); 1x Bruja (550, nv 32); 1x Golem de piedra (552, nv 57) … |
| 146 | Fuerte Veriil | — | — |  | 5 | 28/35 | 179 Illiandor (9) | barca | 142 | 2x Lord Orco (555, nv 27); 1x Mago protector (551, nv 28); 1x Medusa (553, nv 35); 1x Bruja (550, nv 32) |
| 204 | Segundo Piso | — | — |  | 0 | — | 180 Orac (1) | pie | 180 |  |
| 205 | Minas Thôrdore | — | — |  | 10 | 23/27 | 194 Illiandor (4) | pie | 203 | 9x Araña Gigante (510, nv 23); 1x Cíclope (584, nv 27) |
| 206 | Laberinto en el Océano | — | — |  | 0 | — | 151 Arghâl (6) | barca | 206 288 |  |
| 207 | Dungeon Gaugin | — | — |  | 12 | 27/27 | 179 Illiandor (3) | pie | 202 | 4x Araña Gigante (510, nv 23); 3x Aparición (586, nv 27); 3x Cíclope (584, nv 27); 2x Basilisco (573, nv 25) |
| 208 | Dungeon Newbie (Nivel 2) | — | Neutral | NEWBIE | 21 | 4/18 | 1 Ullathorpe (2) | pie | 37 | 8x Serpiente (565, nv 2); 7x Lobo (501, nv 6); 5x Escorpión (529, nv 4); 1x Señor de las sombras (534, nv 18) |
| 209 | Dungeon Zero | — | — |  | 7 | 44/48 | 112 Nueva Esperanza (6) | barca | 209 210 201 211 | 3x Medusa Matriarch (578, nv 44); 2x Momia (576, nv 39); 1x Cíclope (584, nv 27); 1x Golem de bronce (577, nv 48) |
| 210 | Dungeon Zero | — | — |  | 5 | 45/65 | 112 Nueva Esperanza (7) | barca | 209 | 2x Aparición (586, nv 27); 1x Demonio Abisal (572, nv 51); 1x Demonio (543, nv 45); 1x Golem infernal (581, nv 65) |
| 211 | Dungeon Zero | — | — |  | 11 | 60/70 | 112 Nueva Esperanza (7) | barca | 209 | 3x Saqueador de minas (561, nv 55); 2x Golem de oro (575, nv 62); 2x Medusa Matriarch (578, nv 44); 2x Golem infernal (581, nv 65); 1x Golem de plata (579, nv 60) … |
| 230 | Dungeon Cristal | — | — |  | 12 | 23/31 | 218 Tiama (5) | barca | 227 231 | 5x Chamán Ártico (603, nv 31); 5x Huargo de Nieve (605, nv 22); 2x Protector (589, nv 23) |
| 231 | Dungeon Cristal | — | — |  | 9 | 39/39 | 218 Tiama (6) | barca | 231 232 230 | 5x Crako (588, nv 39); 4x Chamán Ártico (603, nv 31) |
| 232 | Dungeon Cristal | — | — |  | 8 | 60/66 | 218 Tiama (7) | barca | 231 250 | 3x Protector (589, nv 23); 3x Golem de hielo (587, nv 66); 2x Yeti (585, nv 60) |
| 233 | Mina Kirle | — | — |  | 4 | 23/23 | 218 Tiama (3) | pie | 225 | 4x Protector (589, nv 23) |
| 249 | Instalaciones Secretas | — | — |  | 12 | 12/14 | 194 Illiandor (4) | pie | 249 268 | 5x Zombie (502, nv 14); 5x Esqueleto (503, nv 5); 2x Esqueleto Guerrero (508, nv 12) |
| 250 | Caverna del Dragón | — | — |  | 7 | 66/71 | 218 Tiama (8) | barca | 232 | 4x Golem de hielo (587, nv 66); 2x Chamán Ártico (603, nv 31); 1x Rey Dragón (590, nv 71) |
| 253 | Sotano | — | — |  | 0 | — |  (-1) | **no** | 35 |  |
| 256 | Sotano | — | — |  | 8 | 14/18 | 63 Lindos (1) | pie | 63 | 3x Esqueleto (503, nv 5); 3x Zombie (502, nv 14); 2x Lord Zombie (507, nv 18) |
| 257 | Cueva de ladrones | — | — |  | 10 | 17/17 | 65 Terrenos de Banderbill (3) | pie | 68 | 5x Duende (540, nv 13); 5x Bandido (530, nv 17) |
| 746 | Umbral Negro | — | — |  | 47 | 54/63 | 770 Avanzada Imperial (1) | pie | 770 815 | 16x Dark XoGo (559, nv 53); 15x Profeta Arcano (613, nv 54); 15x Dark MaRcHaO (558, nv 55); 1x Señor de la Oscuridad (626, nv 63) |
| 747 | Fuerte Central | — | — |  | 15 | 28/34 | 151 Arghâl (6) | barca | 494 | 6x Lord Orco (555, nv 27); 4x Ogro Guerrero (574, nv 34); 3x Orco brujo (549, nv 28); 2x Draco (509, nv 34) |
| 748 | Fuerte Krip-Bhûrz | — | — |  | 35 | 47/51 | 99 Rinkel (6) | barca | 213 | 16x Brasa Viva (642, nv 47); 14x Demonio (543, nv 45); 5x Demonio Abisal (572, nv 51) |
| 752 | Mazmorra | — | — |  | 18 | 35/38 | 181 Orac (1) | pie | 181 | 6x Ogro Guerrero (574, nv 34); 4x Medusa (553, nv 35); 4x Gladiador (593, nv 35); 2x Dragon Rojo (527, nv 38); 1x Dragon Rojo (520, nv 35) … |
| 753 | Cueva orca | — | — |  | 25 | 15/28 | 34 Nix (3) | pie | 36 | 13x Orco (523, nv 15); 6x Orco brujo (549, nv 28); 5x Lord Orco (555, nv 27); 1x Jefe Orco (524, nv 27) |
| 754 | Dungeon Fârzhé (Subsuelo) | — | — |  | 8 | 32/34 | 100 Rinkel (5) | barca | 755 | 3x Basilisco (573, nv 25); 3x Ogro Guerrero (574, nv 34); 2x Bruja (550, nv 32) |
| 755 | Dungeon Fârzhé (1er Piso) | — | — |  | 18 | 30/36 | 100 Rinkel (4) | barca | 754 756 650 | 4x Mago protector (551, nv 28); 4x Yuan Ti (604, nv 30); 3x Aparición (586, nv 27); 3x Bruja (550, nv 32); 2x Medusa (553, nv 35) … |
| 756 | Dungeon Fârzhé (Entre Piso) | — | — |  | 9 | 40/45 | 100 Rinkel (4) | barca | 760 755 757 650 | 4x Hombre lobo (616, nv 40); 3x Bruja (550, nv 32); 2x Demonio (543, nv 45) |
| 757 | Dungeon Fârzhé (2do Piso) | — | — |  | 7 | 40/45 | 100 Rinkel (4) | barca | 756 650 | 3x Hombre lobo (616, nv 40); 2x Demonio (543, nv 45); 1x Bruja (550, nv 32); 1x Medusa Matriarch (578, nv 44) |
| 758 | Dungeon Krôwh | — | — |  | 19 | 27/34 | 63 Lindos (6) | barca | 758 759 612 | 6x Orco brujo (549, nv 28); 6x Lord Orco (555, nv 27); 4x Aparición (586, nv 27); 3x Ogro Guerrero (574, nv 34) |
| 759 | Dungeon Krôwh | — | — |  | 11 | 28/35 | 63 Lindos (7) | barca | 758 759 | 4x Orco brujo (549, nv 28); 3x Aparición (586, nv 27); 2x Cíclope (584, nv 27); 1x Gladiador (593, nv 35); 1x Medusa (553, nv 35) |
| 760 | Dungeon Fârzhé (2do Piso) | — | — |  | 1 | 71/71 | 100 Rinkel (5) | barca | 756 | 1x Dragón Legendario (511, nv 71) |
| 789 | Templo Kalath | I4,3 | — |  | 4 | 55/56 | 100 Rinkel (4) | pie | 781 788 790 830 797 | 2x Profeta Arcano (613, nv 54); 1x Dark MaRcHaO (558, nv 55); 1x Guardian (615, nv 56) |
| 818 | Castillo Maldito | I1,7 | Milicia |  | 6 | 57/58 | 793 Ruinas Caóticas (4) | pie | 810 817 819 827 | 2x Guardian (615, nv 56); 2x Dark Greco (591, nv 57); 2x Vampiro Trasformado (620, nv 58) |
| 825 | Panteón Superior | — | — |  | 23 | 58/59 | 770 Avanzada Imperial (6) | pie | 825 826 768 | 8x Dark Greco (591, nv 57); 8x Vampiro Trasformado (620, nv 58); 7x Golem protector del Aire (601, nv 59) |
| 826 | Panteón Inferior | — | — |  | 6 | 59/69 | 770 Avanzada Imperial (7) | pie | 825 | 2x Vampiro Trasformado (620, nv 58); 2x Golem protector del Aire (601, nv 59); 1x Rey Dragón (597, nv 69); 1x Golem protector del Fuego (600, nv 60) |
| 827 | Antesala | — | — |  | 17 | 58/59 | 793 Ruinas Caóticas (5) | pie | 829 828 818 | 6x Dark Greco (591, nv 57); 6x Vampiro Trasformado (620, nv 58); 5x Golem protector del Aire (601, nv 59) |
| 828 | Salón Principal | — | — |  | 9 | 60/62 | 793 Ruinas Caóticas (6) | pie | 827 | 3x Golem protector del Aire (601, nv 59); 3x Golem protector del Fuego (600, nv 60); 2x Castigador (617, nv 60); 1x Draco (547, nv 62) |
| 829 | Mazmorras | — | — |  | 22 | 59/60 | 793 Ruinas Caóticas (4) | pie | 827 810 | 8x Golem protector del Aire (601, nv 59); 7x Vampiro Trasformado (620, nv 58); 4x Castigador (617, nv 60); 3x Golem protector del Fuego (600, nv 60) |
| 830 | Atrio Arcano | — | — |  | 8 | 56/57 | 100 Rinkel (5) | pie | 831 789 | 3x Dark MaRcHaO (558, nv 55); 3x Guardian (615, nv 56); 2x Dark Greco (591, nv 57) |
| 831 | Senda Ilusioria | — | — |  | 13 | 57/58 | 100 Rinkel (6) | pie | 831 830 832 | 5x Guardian (615, nv 56); 4x Vampiro Trasformado (620, nv 58); 3x Dark Greco (591, nv 57); 1x Asolador de la Muerte (618, nv 57) |
| 832 | Salón Elemental | — | — |  | 14 | 58/59 | 100 Rinkel (7) | pie | 831 832 833 | 5x Dark Greco (591, nv 57); 5x Vampiro Trasformado (620, nv 58); 4x Golem protector del Aire (601, nv 59) |
| 833 | Santuario de Éter | — | — |  | 2 | 62/62 | 100 Rinkel (8) | pie | 832 | 1x Castigador (617, nv 60); 1x Gran Hechicero Garveloth (614, nv 62) |
| 839 | Ruinas del Destino | — | — |  | 0 | — | 770 Avanzada Imperial (1) | pie | 792 770 457 793 815 822 59 185 … |  |
| 849 | MAZMORRAS DE FÓLTHERG | — | — |  | 48 | 12/27 | 34 Nix (4) | pie | 28 | 14x Esqueleto Guerrero (508, nv 12); 13x Zombie (502, nv 14); 8x Esqueleto (503, nv 5); 5x Señor de las sombras (534, nv 18); 4x Lord Zombie (507, nv 18) … |
| 850 | Bosque Nÿmphaer | — | — |  | 54 | 20/27 | 185 Suramei (3) | pie | 281 | 13x Jabalí Salvaje (557, nv 20); 11x Araña Gigante (510, nv 23); 8x Duende (540, nv 13); 6x Bandido (530, nv 17); 5x Ent (592, nv 20) … |
| 853 | Cripta de los Olvidados | — | — |  | 29 | 37/39 | 1 Ullathorpe (5) | pie | 72 854 | 11x Esqueleto Guardián (627, nv 36); 9x Zombi Putrefacto (628, nv 37); 6x Fuego Fatuo (629, nv 38); 3x Momia (576, nv 39) |
| 854 | Cripta de los Olvidados (Osario) | — | — |  | 27 | 43/45 | 1 Ullathorpe (6) | pie | 853 855 | 10x Fantasma (630, nv 42); 9x Espectro Encadenado (631, nv 43); 5x Vampiresa (632, nv 45); 3x Momia (576, nv 39) |
| 855 | Cripta de los Olvidados (Trono) | — | — |  | 23 | 45/61 | 1 Ullathorpe (7) | pie | 854 | 9x Vampiresa (632, nv 45); 6x Espectro Encadenado (631, nv 43); 4x Fantasma (630, nv 42); 3x Golem de bronce (577, nv 48); 1x Conde Varkhul (633, nv 61) |
| 856 | Cavernas del Coloso | — | — |  | 29 | 38/39 | 185 Suramei (4) | pie | 280 857 | 10x Bestia de las Cavernas (634, nv 36); 8x Viuda Negra (635, nv 38); 7x Guardia Lagarto (636, nv 39); 4x Hombre Lagarto (606, nv 36) |
| 857 | Cavernas del Coloso (Nidos) | — | — |  | 26 | 43/44 | 185 Suramei (5) | pie | 856 858 | 9x Gusano Gigante (638, nv 43); 9x Ogro Cavernario (637, nv 41); 4x Medusa Matriarch (578, nv 44); 4x Guardia Lagarto (636, nv 39) |
| 858 | Cavernas del Coloso (Abismo) | — | — |  | 24 | 48/62 | 185 Suramei (6) | pie | 857 | 9x Desgarrador (639, nv 47); 7x Gigante Rompehuesos (640, nv 48); 4x Golem de bronce (577, nv 48); 3x Gusano Gigante (638, nv 43); 1x Coloso de Zafiro (641, nv 62) |

### Campos (superficie)

| mapa | nombre | grilla | facción | restr. | hostiles | nivel típ/máx | ciudad cercana (saltos) | acceso | salidas a | criaturas (cantidad, número, nivel estimado) |
|---|---|---|---|---|---|---|---|---|---|---|
| 2 | Sendero del Sur | S10,15 | — |  | 22 | 3/6 | 1 Ullathorpe (1) | pie | 39 1 14 3 | 15x Serpiente (504, nv 3); 5x Murciélago (500, nv 2); 2x Lobo (501, nv 6) |
| 3 | Sendero del Sur | S10,16 | — |  | 34 | 6/17 | 1 Ullathorpe (2) | pie | 2 36 25 4 | 17x Serpiente (504, nv 3); 12x Lobo (501, nv 6); 3x Goblin (505, nv 8); 2x Bandido (530, nv 17) |
| 4 | Sendero del Sur | S10,17 | — |  | 34 | 5/18 | 34 Nix (2) | pie | 3 35 22 32 | 22x Esqueleto (503, nv 5); 9x Zombie (502, nv 14); 3x Señor de las sombras (534, nv 18) |
| 5 | Sendero del Norte | S10,13 | — |  | 10 | 3/3 | 1 Ullathorpe (1) | pie | 6 74 555 1 | 5x Murciélago (500, nv 2); 5x Serpiente (504, nv 3) |
| 6 | Sendero del Norte | S10,12 | — |  | 10 | 8/8 | 1 Ullathorpe (2) | pie | 7 73 530 5 | 10x Goblin (505, nv 8) |
| 7 | Sendero del Norte | S10,11 | — |  | 3 | 6/6 | 1 Ullathorpe (3) | pie | 53 72 513 6 | 3x Lobo (501, nv 6) |
| 8 | Bosques Sagrados | S9,14 | — |  | 13 | 6/6 | 1 Ullathorpe (1) | pie | 74 9 1 39 | 13x Lobo (501, nv 6) |
| 9 | Bosques Sagrados | S8,14 | — |  | 24 | 6/6 | 1 Ullathorpe (2) | pie | 10 75 8 38 | 15x Lobo (501, nv 6); 9x Serpiente (504, nv 3) |
| 10 | Bosques Sagrados | S7,14 | — |  | 21 | 6/27 | 1 Ullathorpe (3) | pie | 234 556 9 242 | 13x Lobo (501, nv 6); 6x Esqueleto (503, nv 5); 2x Aparición (586, nv 27) |
| 11 | Campos Abiertos | S11,14 | — |  | 20 | 3/3 | 1 Ullathorpe (1) | pie | 1 555 12 14 | 10x Murciélago (500, nv 2); 10x Serpiente (504, nv 3) |
| 12 | Campos Abiertos | S12,14 | — |  | 30 | 5/8 | 1 Ullathorpe (2) | pie | 11 554 13 18 | 10x Esqueleto (503, nv 5); 10x Goblin (505, nv 8); 10x Serpiente (504, nv 3) |
| 13 | Campos Abiertos | S13,14 | — |  | 27 | 14/18 | 1 Ullathorpe (3) | pie | 12 553 15 19 | 12x Zombie (502, nv 14); 12x Esqueleto (503, nv 5); 3x Lord Zombie (507, nv 18) |
| 14 | Campos Abiertos | S11,15 | — |  | 12 | 6/14 | 1 Ullathorpe (2) | pie | 11 2 18 25 | 10x Lobo (501, nv 6); 2x Zombie (502, nv 14) |
| 15 | Desierto Rinkel | S14,14 | — |  | 28 | 4/23 | 20 Rinkel (2) | pie | 552 13 16 98 | 19x Escorpión (529, nv 4); 5x Araña Gigante (510, nv 23); 4x Serpiente (504, nv 3) |
| 16 | Desierto Rinkel | S15,14 | — |  | 46 | 4/23 | 20 Rinkel (1) | pie | 15 21 17 20 | 28x Escorpión (529, nv 4); 12x Serpiente (504, nv 3); 6x Araña Gigante (510, nv 23) |
| 17 | Desierto Rinkel | S16,14 | — |  | 45 | 4/23 | 62 Lindos (1) | pie | 551 16 103 101 62 | 30x Escorpión (529, nv 4); 10x Serpiente (504, nv 3); 5x Araña Gigante (510, nv 23) |
| 18 | Campos Abiertos | S12,15 | — |  | 24 | 14/14 | 1 Ullathorpe (3) | pie | 14 12 19 26 | 12x Zombie (502, nv 14); 12x Lobo (501, nv 6) |
| 19 | Campos Abiertos | S13,15 | — |  | 21 | 6/6 | 20 Rinkel (2) | pie | 18 13 98 27 | 21x Lobo (501, nv 6) |
| 21 | Desierto Rinkel | S15,13 | — |  | 3 | 3/3 | 20 Rinkel (2) | pie | 534 552 551 16 | 3x Serpiente (504, nv 3) |
| 22 | Campos Abiertos | S11,17 | — |  | 17 | 6/6 | 34 Nix (3) | pie | 4 25 23 33 29 | 9x Lobo (501, nv 6); 5x Serpiente (504, nv 3); 3x Murciélago (500, nv 2) |
| 23 | Cascadas de Nix | S12,17 | — |  | 29 | 3/5 | 34 Nix (4) | pie | 22 26 24 28 | 15x Serpiente (504, nv 3); 10x Murciélago (500, nv 2); 3x Águila (532, nv 3); 1x Cuervo (533, nv 5) |
| 24 | Bosque Gran Aullido | S13,17 | — |  | 33 | 6/12 | 99 Rinkel (3) | pie | 23 27 96 94 | 31x Lobo (501, nv 6); 2x Esqueleto Guerrero (508, nv 12) |
| 25 | Campos Abiertos | S11,16 | — |  | 27 | 3/14 | 1 Ullathorpe (3) | pie | 3 14 26 22 | 10x Murciélago (500, nv 2); 9x Serpiente (504, nv 3); 4x Lobo (501, nv 6); 2x Esqueleto (503, nv 5); 2x Zombie (502, nv 14) |
| 26 | Arroyo de Nix | S12,16 | — |  | 30 | 3/6 | 99 Rinkel (3) | pie | 25 18 27 23 | 10x Serpiente (504, nv 3); 10x Murciélago (500, nv 2); 10x Lobo (501, nv 6) |
| 27 | Arroyo de Nix | S13,16 | — |  | 32 | 5/6 | 99 Rinkel (2) | pie | 19 26 97 24 | 15x Serpiente (504, nv 3); 15x Lobo (501, nv 6); 2x Cuervo (533, nv 5) |
| 28 | Cementerio de Nix | S12,18 | — |  | 24 | 5/14 | 34 Nix (3) | pie | 23 29 94 849 92 | 10x Esqueleto (503, nv 5); 9x Gallo Salvaje (506, nv 2); 5x Zombie (502, nv 14) |
| 29 | Bosques de Nix | S11,18 | — |  | 26 | 8/8 | 34 Nix (2) | pie | 22 28 32 30 | 15x Goblin (505, nv 8); 11x Gallo Salvaje (506, nv 2) |
| 30 | Bosques de Nix | S11,19 | — |  | 24 | 8/19 | 34 Nix (3) | pie | 29 31 92 90 | 12x Goblin (505, nv 8); 5x Tortuga Gigante (539, nv 19); 3x Gallo Salvaje (506, nv 2); 2x Lobo (501, nv 6); 2x Duende (540, nv 13) |
| 31 | Bosques de Nix | S10,19 | — |  | 27 | 2/6 | 34 Nix (2) | pie | 32 87 30 89 | 15x Gallo Salvaje (506, nv 2); 10x Serpiente (504, nv 3); 2x Lobo (501, nv 6) |
| 32 | Bosques de Nix | S10,18 | — |  | 18 | 2/6 | 34 Nix (1) | pie | 34 4 29 32 31 | 5x Gallo Salvaje (506, nv 2); 5x Serpiente (504, nv 3); 5x Murciélago (500, nv 2); 3x Lobo (501, nv 6) |
| 35 | Colinas de Nix | S9,17 | — |  | 29 | 2/3 | 34 Nix (1) | pie | 36 80 4 34 35 | 14x Murciélago (500, nv 2); 13x Serpiente (504, nv 3); 2x Gallo Salvaje (506, nv 2) |
| 36 | Campamento Orco | S9,16 | — |  | 15 | 15/15 | 34 Nix (2) | pie | 46 39 3 753 35 | 10x Orco (523, nv 15); 5x Lobo (501, nv 6) |
| 38 | Bosque Dorck | S8,15 | — |  | 53 | 5/23 | 1 Ullathorpe (3) | pie | 9 39 242 50 46 | 25x Gallo Salvaje (506, nv 2); 12x Orco (523, nv 15); 7x Jabalí Salvaje (557, nv 20); 5x Araña Gigante (510, nv 23); 2x Duende (540, nv 13) … |
| 39 | Bosque Dorck | S9,15 | — |  | 30 | 3/15 | 1 Ullathorpe (2) | pie | 8 2 38 36 | 8x Gallo Salvaje (506, nv 2); 7x Orco (523, nv 15); 5x Lobo (501, nv 6); 5x Murciélago (500, nv 2); 5x Serpiente (504, nv 3) |
| 46 | Bosques de Nix | S8,16 | — |  | 46 | 2/26 | 34 Nix (3) | pie | 38 241 36 80 | 30x Gallo Salvaje (506, nv 2); 6x Jabalí Salvaje (557, nv 20); 5x Orco (523, nv 15); 3x Fango (571, nv 26); 2x Escorpión (529, nv 4) |
| 47 | Isla Beleta | S19,0 | — |  | 0 | — | 112 Nueva Esperanza (4) | barca | 728 293 294 150 128 |  |
| 53 | Sendero del Norte | S10,10 | — |  | 16 | 6/6 | 1 Ullathorpe (4) | pie | 54 71 491 7 | 10x Lobo (501, nv 6); 3x Serpiente (504, nv 3); 3x Gallo Salvaje (506, nv 2) |
| 54 | Sendero del Norte | S10,9 | — |  | 28 | 6/22 | 58 Banderbill (4) | pie | 55 70 477 53 | 12x Lobo (501, nv 6); 6x Bandido (530, nv 17); 3x Goblin (505, nv 8); 3x Serpiente (504, nv 3); 3x Asesino (531, nv 22) … |
| 55 | Sendero del Norte | S10,8 | — |  | 17 | 6/23 | 58 Banderbill (3) | pie | 56 69 450 54 | 12x Lobo (501, nv 6); 2x Araña Gigante (510, nv 23); 2x Goblin (505, nv 8); 1x Bandido (530, nv 17) |
| 56 | Sendero del Norte | S10,7 | — |  | 24 | 6/8 | 58 Banderbill (2) | pie | 57 68 436 55 | 12x Lobo (501, nv 6); 5x Goblin (505, nv 8); 3x Murciélago (500, nv 2); 2x Serpiente (504, nv 3); 2x Gallo Salvaje (506, nv 2) |
| 57 | Sendero del Norte | S10,6 | — |  | 25 | 8/22 | 58 Banderbill (1) | pie | 58 67 409 56 | 8x Asesino (531, nv 22); 6x Goblin (505, nv 8); 6x Lobo (501, nv 6); 5x Gallo Salvaje (506, nv 2) |
| 66 | Cárcel del Imperio | S9,4 | — |  | 0 | — | 65 Terrenos de Banderbill (1) | pie | 364 382 66 65 |  |
| 67 | Bosque Desconocido | S9,6 | — |  | 11 | 13/24 | 65 Terrenos de Banderbill (1) | pie | 65 408 57 68 | 5x Lobo (501, nv 6); 5x Duende (540, nv 13); 1x Oso Pardo (538, nv 24) |
| 68 | Sendero del Norte | S9,7 | — |  | 12 | 13/13 | 65 Terrenos de Banderbill (2) | pie | 67 437 56 257 69 | 6x Duende (540, nv 13); 5x Lobo (501, nv 6); 1x Rata Gigante (536, nv 3) |
| 69 | Bosque Desconocido | S9,8 | — |  | 14 | 15/23 | 65 Terrenos de Banderbill (3) | pie | 68 55 448 70 | 5x Gallo Salvaje (506, nv 2); 5x Orco (523, nv 15); 4x Araña Gigante (510, nv 23) |
| 70 | Bosque Desconocido | S9,9 | — |  | 60 | 8/23 | 65 Terrenos de Banderbill (4) | pie | 69 76 54 71 | 45x Goblin (505, nv 8); 12x Serpiente (504, nv 3); 3x Araña Gigante (510, nv 23) |
| 71 | Sendero del Norte | S9,10 | — |  | 22 | 19/24 | 1 Ullathorpe (5) | pie | 70 490 53 72 | 7x Tortuga Gigante (539, nv 19); 3x Lobo (501, nv 6); 3x Rata Gigante (536, nv 3); 3x Goblin (505, nv 8); 3x Oso Pardo (538, nv 24) … |
| 72 | Bosque Desconocido | S9,11 | — |  | 23 | 19/20 | 1 Ullathorpe (4) | pie | 71 514 7 73 853 | 9x Jabalí Salvaje (557, nv 20); 6x Tortuga Gigante (539, nv 19); 6x Duende (540, nv 13); 2x Rata Gigante (536, nv 3) |
| 73 | Sendero del Norte | S9,12 | — |  | 19 | 15/19 | 1 Ullathorpe (3) | pie | 72 529 6 74 | 7x Tortuga Gigante (539, nv 19); 4x Orco (523, nv 15); 4x Murciélago (500, nv 2); 3x Lobo (501, nv 6); 1x Cuervo (533, nv 5) |
| 74 | Bosque Desconocido | S9,13 | — |  | 24 | 13/13 | 1 Ullathorpe (2) | pie | 73 75 5 8 | 12x Duende (540, nv 13); 11x Lobo (501, nv 6); 1x Rata Gigante (536, nv 3) |
| 75 | Sendero del Norte | S8,13 | — |  | 19 | 19/24 | 1 Ullathorpe (3) | pie | 529 74 556 9 | 14x Tortuga Gigante (539, nv 19); 4x Oso Pardo (538, nv 24); 1x Cuervo (533, nv 5) |
| 76 | Tundra Marabel | S8,9 | — |  | 4 | 26/26 | 65 Terrenos de Banderbill (5) | pie | 448 478 70 116 490 | 2x Basilisco (573, nv 25); 2x Fango (571, nv 26) |
| 80 | Costas de Nix | S8,17 | — |  | 15 | 2/2 | 34 Nix (2) | pie | 240 46 35 78 | 15x Gallo Salvaje (506, nv 2) |
| 87 | Costas de Nix | S9,19 | — |  | 5 | 2/2 | 34 Nix (1) | pie | 34 31 79 88 | 5x Gallo Salvaje (506, nv 2) |
| 88 | Costas de Nix | S9,20 | — |  | 13 | 2/3 | 34 Nix (2) | pie | 87 89 670 690 | 5x Gallo Salvaje (506, nv 2); 4x Serpiente (504, nv 3); 4x Murciélago (500, nv 2) |
| 89 | Costas de Otoren | S10,20 | — |  | 15 | 3/3 | 34 Nix (3) | pie | 88 31 90 691 | 10x Serpiente (504, nv 3); 5x Gallo Salvaje (506, nv 2) |
| 90 | Costas de Otoren | S11,20 | — |  | 8 | 8/13 | 34 Nix (4) | pie | 89 30 91 692 | 6x Goblin (505, nv 8); 2x Duende (540, nv 13) |
| 91 | Costas de Otoren | S12,20 | — |  | 7 | 8/19 | 34 Nix (5) | pie | 92 90 671 693 | 5x Goblin (505, nv 8); 2x Tortuga Gigante (539, nv 19) |
| 92 | Costas de Otoren | S12,19 | — |  | 10 | 8/8 | 34 Nix (4) | pie | 28 93 30 91 | 5x Esqueleto (503, nv 5); 5x Goblin (505, nv 8) |
| 94 | Costas de Otoren | S13,18 | — |  | 11 | 2/5 | 34 Nix (4) | pie | 24 95 28 93 | 6x Murciélago (500, nv 2); 5x Esqueleto (503, nv 5) |
| 96 | Costas de Otoren | S14,17 | — |  | 11 | 6/6 | 99 Rinkel (2) | pie | 97 24 606 95 | 11x Lobo (501, nv 6) |
| 97 | Costas de Otoren | S14,16 | — |  | 13 | 3/6 | 99 Rinkel (1) | pie | 98 27 99 96 | 8x Serpiente (504, nv 3); 5x Lobo (501, nv 6) |
| 98 | Río Otoren | S14,15 | — |  | 0 | — | 20 Rinkel (1) | pie | 15 19 20 97 |  |
| 110 | Costas de Orac | S20,10 | — |  | 0 | — | 180 Orac (1) | pie | 109 469 180 505 |  |
| 111 | Puerto Nueva Esperanza | S19,20 | — |  | 0 | — | 112 Nueva Esperanza (1) | pie | 155 676 112 114 |  |
| 113 | Arrecifes Nueva Esperanza | S20,21 | — |  | 10 | 15/18 | 112 Nueva Esperanza (1) | pie | 112 114 700 729 | 6x Orco (523, nv 15); 4x Lord Zombie (507, nv 18) |
| 114 | Arrecifes Nueva Esperanza | S19,21 | — |  | 24 | 4/4 | 112 Nueva Esperanza (2) | pie | 111 113 699 728 | 13x Escorpión (529, nv 4); 11x Águila (532, nv 3) |
| 118 | Mapa de La Gloria | — | — |  | 0 | — |  (-1) | **no** | 119 12 |  |
| 119 | Mapa de La Gloria | — | — |  | 0 | — |  (-1) | **no** | 118 |  |
| 127 | Islas Perdidas | S19,2 | — |  | 17 | 19/46 | 112 Nueva Esperanza (5) | barca | 128 341 342 117 126 | 9x Tortuga Gigante (539, nv 19); 5x Arquero Pirata (567, nv 42); 3x Guerrero Pirata (568, nv 46) |
| 157 | Bosques de Banderbill | S12,5 | — |  | 4 | 6/12 | 156 Arghâl (1) | pie | 160 158 156 410 | 2x Serpiente (504, nv 3); 1x Lobo (501, nv 6); 1x Esqueleto Guerrero (508, nv 12) |
| 158 | Bosques de Banderbill | S11,5 | — |  | 30 | 6/6 | 58 Banderbill (1) | pie | 159 157 58 409 | 30x Lobo (501, nv 6) |
| 159 | Bosques de Banderbill | S11,4 | — |  | 15 | 6/27 | 58 Banderbill (2) | pie | 363 160 158 | 8x Lobo (501, nv 6); 6x Araña Gigante (510, nv 23); 1x Aparición (586, nv 27) |
| 160 | Lago de Banderbill | S12,4 | — |  | 13 | 6/26 | 156 Arghâl (2) | pie | 362 159 161 157 | 9x Lobo (501, nv 6); 2x Basilisco (573, nv 25); 2x Fango (571, nv 26) |
| 161 | Bosques de Banderbill | S13,4 | — |  | 16 | 6/27 | 156 Arghâl (1) | pie | 160 361 749 156 | 7x Lobo (501, nv 6); 4x Serpiente (504, nv 3); 3x Fango (571, nv 26); 2x Aparición (586, nv 27) |
| 186 | Lago de Suramei | S26,12 | — |  | 28 | 6/20 | 185 Suramei (1) | pie | 281 187 283 185 | 15x Lobo (501, nv 6); 9x Serpiente (504, nv 3); 4x Ent (592, nv 20) |
| 187 | Sendero del Este | S27,12 | — |  | 20 | 6/35 | 185 Suramei (2) | pie | 188 186 263 261 | 13x Lobo (501, nv 6); 5x Serpiente (504, nv 3); 2x Gladiador (593, nv 35) |
| 188 | Sendero del Este | S27,11 | — |  | 20 | 6/8 | 185 Suramei (3) | pie | 189 281 264 187 | 13x Lobo (501, nv 6); 7x Goblin (505, nv 8) |
| 189 | Bosque Muerto | S27,10 | — |  | 19 | 6/26 | 185 Suramei (4) | pie | 190 280 265 188 | 12x Lobo (501, nv 6); 5x Araña Gigante (510, nv 23); 2x Fango (571, nv 26) |
| 190 | Fuerte Republicano | S27,9 | — |  | 0 | — | 194 Illiandor (4) | pie | 191 279 266 189 |  |
| 191 | Sendero del Este | S27,8 | — |  | 25 | 6/8 | 194 Illiandor (3) | pie | 192 278 267 190 | 13x Lobo (501, nv 6); 12x Goblin (505, nv 8) |
| 192 | Sendero del Este | S27,7 | — |  | 13 | 6/6 | 194 Illiandor (2) | pie | 193 277 268 191 | 13x Lobo (501, nv 6) |
| 193 | Sendero del Este | S27,6 | — |  | 16 | 6/24 | 194 Illiandor (1) | pie | 194 276 269 192 | 13x Lobo (501, nv 6); 3x Oso Pardo (538, nv 24) |
| 195 | Bosques Illiandor | S27,4 | — |  | 13 | 6/6 | 194 Illiandor (1) | pie | 196 275 271 194 | 13x Lobo (501, nv 6) |
| 196 | Bosques Illiandor | S27,3 | — |  | 13 | 6/6 | 194 Illiandor (2) | pie | 202 273 203 195 | 13x Lobo (501, nv 6) |
| 202 | Bosques Illiandor | S26,3 | — |  | 19 | 6/26 | 179 Illiandor (2) | pie | 274 196 350 207 275 | 13x Lobo (501, nv 6); 3x Basilisco (573, nv 25); 2x Esqueleto Guerrero (508, nv 12); 1x Fango (571, nv 26) |
| 203 | Bosques Illiandor | S28,3 | — |  | 24 | 6/24 | 194 Illiandor (3) | pie | 196 272 349 205 271 | 13x Lobo (501, nv 6); 10x Serpiente (504, nv 3); 1x Oso Pardo (538, nv 24) |
| 219 | Alrededores de Tiama | S1,9 | — |  | 4 | 14/14 | 218 Tiama (1) | pie | 221 482 218 484 | 4x Lobo Invernal (580, nv 14) |
| 220 | Alrededores de Tiama | S3,9 | — |  | 0 | — | 218 Tiama (1) | pie | 223 218 481 485 |  |
| 221 | Alrededores de Tiama | S1,8 | — |  | 2 | 14/14 | 218 Tiama (2) | pie | 224 222 443 219 | 2x Lobo Invernal (580, nv 14) |
| 222 | Tundra Tiama | S2,8 | — |  | 10 | 14/22 | 218 Tiama (1) | pie | 221 225 223 218 | 7x Lobo Invernal (580, nv 14); 3x Huargo de Nieve (605, nv 22) |
| 223 | Alrededores de Tiama | S3,8 | — |  | 2 | 14/14 | 218 Tiama (2) | pie | 226 222 444 220 | 2x Lobo Invernal (580, nv 14) |
| 224 | Tundra Tiama | S1,7 | — |  | 7 | 14/22 | 218 Tiama (3) | pie | 227 225 442 221 | 4x Lobo Invernal (580, nv 14); 3x Huargo de Nieve (605, nv 22) |
| 225 | Tundra Tiama | S2,7 | — |  | 7 | 14/22 | 218 Tiama (2) | pie | 224 228 226 233 222 | 4x Lobo Invernal (580, nv 14); 3x Huargo de Nieve (605, nv 22) |
| 226 | Bosque Helado | S3,7 | — |  | 12 | 14/14 | 218 Tiama (3) | pie | 229 225 441 223 | 12x Lobo Invernal (580, nv 14) |
| 227 | Tundra Tiama | S1,6 | — |  | 12 | 22/22 | 218 Tiama (4) | pie | 401 228 403 230 224 | 8x Huargo de Nieve (605, nv 22); 4x Lobo Invernal (580, nv 14) |
| 228 | Alrededores de Tiama | S2,6 | — |  | 3 | 14/14 | 218 Tiama (3) | pie | 227 400 229 225 | 3x Lobo Invernal (580, nv 14) |
| 229 | Ruinas Heladas | S3,6 | — |  | 0 | — | 218 Tiama (4) | pie | 228 399 404 226 |  |
| 234 | Costas Occidentales | S6,14 | — |  | 21 | 6/13 | 99 Rinkel (2) | pie | 235 557 10 243 | 8x Lobo (501, nv 6); 8x Duende (540, nv 13); 5x Gallo Salvaje (506, nv 2) |
| 240 | Costas de Nix | S7,17 | — |  | 12 | 2/15 | 34 Nix (3) | pie | 241 80 605 626 | 7x Gallo Salvaje (506, nv 2); 3x Serpiente (504, nv 3); 2x Orco (523, nv 15) |
| 241 | Costas de Nix | S7,16 | — |  | 11 | 4/4 | 63 Lindos (3) | pie | 242 587 46 240 | 6x Escorpión (529, nv 4); 5x Gallo Salvaje (506, nv 2) |
| 242 | Costas de Dorck | S7,15 | — |  | 11 | 2/13 | 63 Lindos (2) | pie | 10 243 38 241 | 6x Gallo Salvaje (506, nv 2); 3x Goblin (505, nv 8); 2x Duende (540, nv 13) |
| 245 | Mapa Desconocido | — | — |  | 0 | — |  (-1) | **no** |  |  |
| 246 | Mapa Desconocido | — | — |  | 0 | — |  (-1) | **no** |  |  |
| 248 | Jardín Secreto | — | — |  | 30 | 42/42 |  (-1) | **no** | 290 248 815 770 410 1 34 59 … | 19x Arquero Pirata (567, nv 42); 11x Mago protector (551, nv 28) |
| 254 | Banderbill central | — | — |  | 0 | — | 59 Banderbill (1) | pie | 59 |  |
| 255 | Distrito Real | — | — |  | 0 | — | 60 Banderbill (1) | pie | 60 |  |
| 259 | Bosque de Suramei | S27,14 | — |  | 17 | 14/18 | 184 Suramei (1) | pie | 261 184 260 578 | 14x Zombie (502, nv 14); 3x Lord Zombie (507, nv 18) |
| 260 | Bosque de Suramei | S28,14 | — |  | 18 | 14/18 | 184 Suramei (2) | pie | 262 259 565 579 | 6x Lord Zombie (507, nv 18); 5x Zombie (502, nv 14); 4x Esqueleto Guerrero (508, nv 12); 3x Esqueleto (503, nv 5) |
| 261 | Bosque de Suramei | S27,13 | — |  | 28 | 5/12 | 185 Suramei (1) | pie | 187 185 262 259 | 17x Esqueleto (503, nv 5); 8x Serpiente (504, nv 3); 3x Esqueleto Guerrero (508, nv 12) |
| 262 | Bosque de Suramei | S28,13 | — |  | 23 | 12/14 | 185 Suramei (2) | pie | 263 261 543 260 | 13x Esqueleto Guerrero (508, nv 12); 10x Zombie (502, nv 14) |
| 263 | Bosque de Suramei | S28,12 | — |  | 37 | 3/18 | 185 Suramei (3) | pie | 264 187 542 262 | 15x Hormiga (535, nv 1); 10x Rata Gigante (536, nv 3); 7x Serpiente (504, nv 3); 5x Señor de las sombras (534, nv 18) |
| 264 | Bosque de Suramei | S28,11 | — |  | 11 | 8/24 | 185 Suramei (4) | pie | 265 188 501 263 | 5x Lobo (501, nv 6); 4x Goblin (505, nv 8); 2x Oso Pardo (538, nv 24) |
| 265 | Sendero del este | S28,10 | — |  | 23 | 4/18 | 185 Suramei (5) | pie | 266 189 500 264 | 10x Gallo Salvaje (506, nv 2); 10x Escorpión (529, nv 4); 3x Señor de las sombras (534, nv 18) |
| 266 | Bosques de Illiandor | S28,9 | — |  | 13 | 4/24 | 218 Tiama (4) | pie | 267 190 464 265 | 5x Hormiga (535, nv 1); 5x Escorpión (529, nv 4); 3x Oso Pardo (538, nv 24) |
| 267 | Bosques de Illiandor | S28,8 | — |  | 18 | 3/3 | 194 Illiandor (4) | pie | 268 191 463 266 | 5x Serpiente (504, nv 3); 5x Rata Gigante (536, nv 3); 4x Hormiga (535, nv 1); 4x Murciélago (500, nv 2) |
| 268 | Bosques de Illiandor | S28,7 | — |  | 13 | 17/22 | 194 Illiandor (3) | pie | 269 192 423 267 249 | 7x Bandido (530, nv 17); 6x Asesino (531, nv 22) |
| 269 | Bosques de Illiandor | S28,6 | — |  | 13 | 6/24 | 194 Illiandor (2) | pie | 270 193 422 268 | 10x Lobo (501, nv 6); 3x Oso Pardo (538, nv 24) |
| 270 | Bosques Illiandor | S28,5 | — |  | 0 | — | 194 Illiandor (1) | pie | 271 194 744 269 |  |
| 271 | Bosques Illiandor | S28,4 | — |  | 30 | 2/2 | 194 Illiandor (2) | pie | 203 195 393 270 | 15x Hormiga (535, nv 1); 15x Gallo Salvaje (506, nv 2) |
| 272 | Bosques Illiandor | S28,2 | — |  | 5 | 18/18 | 194 Illiandor (4) | pie | 305 273 348 203 | 3x Señor de las sombras (534, nv 18); 2x Esqueleto Guerrero (508, nv 12) |
| 273 | Bosques Illiandor | S27,2 | — |  | 17 | 2/23 | 194 Illiandor (3) | pie | 306 274 272 196 | 10x Murciélago (500, nv 2); 5x Lobo (501, nv 6); 2x Araña Gigante (510, nv 23) |
| 274 | Bosques Illiandor | S26,2 | — |  | 22 | 3/26 | 179 Illiandor (3) | pie | 307 347 273 202 | 15x Serpiente (504, nv 3); 4x Basilisco (573, nv 25); 3x Fango (571, nv 26) |
| 275 | Bosques Illiandor | S26,4 | — |  | 25 | 3/5 | 179 Illiandor (1) | pie | 202 392 195 179 | 15x Águila (532, nv 3); 10x Cuervo (533, nv 5) |
| 276 | Sendero del este | S26,6 | — |  | 25 | 5/5 | 179 Illiandor (1) | pie | 179 421 193 277 | 15x Cuervo (533, nv 5); 10x Águila (532, nv 3) |
| 277 | Sendero del este | S26,7 | — |  | 23 | 6/20 | 179 Illiandor (2) | pie | 276 424 192 278 | 9x Águila (532, nv 3); 6x Tortuga Gigante (539, nv 19); 5x Lobo (501, nv 6); 3x Ent (592, nv 20) |
| 278 | Sendero del este | S26,8 | — |  | 14 | 20/24 | 179 Illiandor (3) | pie | 277 462 191 279 | 6x Ent (592, nv 20); 5x Tortuga Gigante (539, nv 19); 3x Oso Pardo (538, nv 24) |
| 279 | Sendero del este | S26,9 | — |  | 31 | 19/20 | 179 Illiandor (4) | pie | 278 465 190 280 | 8x Ent (592, nv 20); 8x Tortuga Gigante (539, nv 19); 8x Serpiente (504, nv 3); 7x Escorpión (529, nv 4) |
| 280 | Sendero del este | S26,10 | — |  | 26 | 20/20 | 185 Suramei (3) | pie | 279 499 189 281 856 | 10x Jabalí Salvaje (557, nv 20); 5x Cuervo (533, nv 5); 5x Águila (532, nv 3); 4x Ent (592, nv 20); 2x Tortuga Gigante (539, nv 19) |
| 281 | Bosque de Suramei | S26,11 | — |  | 7 | 23/23 | 185 Suramei (2) | pie | 280 282 188 850 186 | 4x Araña Gigante (510, nv 23); 3x Ent (592, nv 20) |
| 282 | Bosque de Suramei | S25,11 | — |  | 11 | 5/20 | 183 Suramei (3) | pie | 499 169 281 283 | 5x Cuervo (533, nv 5); 5x Águila (532, nv 3); 1x Ent (592, nv 20) |
| 283 | Bosque de Suramei | S25,12 | — |  | 7 | 20/20 | 183 Suramei (2) | pie | 282 168 186 544 | 5x Ent (592, nv 20); 2x Lobo (501, nv 6) |
| 290 | Mapa Desconocido | — | — |  | 0 | — |  (-1) | **no** | 248 |  |
| 306 | Costas de Illiandor | S27,1 | — |  | 0 | — | 194 Illiandor (4) | pie | 301 307 305 273 |  |
| 326 | Archipiélago Helado | S2,2 | — |  | 2 | 22/22 | 61 Banderbill (7) | barca | 321 325 327 371 | 2x Huargo de Nieve (605, nv 22) |
| 347 | Costas de Illiandor | S25,2 | — |  | 0 | — | 179 Illiandor (4) | pie | 308 346 274 350 |  |
| 348 | Costas del Este | S29,2 | — |  | 0 | — | 194 Illiandor (5) | pie | 304 272 324 349 |  |
| 349 | Costas del Este | S29,3 | — |  | 0 | — | 194 Illiandor (4) | pie | 348 203 373 393 |  |
| 350 | Costas de Illiandor | S25,3 | — |  | 0 | — | 179 Illiandor (3) | pie | 347 351 202 392 |  |
| 355 | Isla Olvidada | S20,3 | — |  | 13 | 40/50 | 112 Nueva Esperanza (7) | barca | 126 | 12x Hombre lobo (616, nv 40); 1x Hechicero de Fuego (512, nv 50) |
| 361 | Costas de Banderbill | S13,3 | — |  | 15 | 3/6 | 156 Arghâl (2) | pie | 336 362 360 161 | 9x Serpiente (504, nv 3); 4x Águila (532, nv 3); 2x Lobo (501, nv 6) |
| 362 | Costas de Banderbill | S12,3 | — |  | 13 | 2/6 | 61 Banderbill (3) | pie | 335 363 361 160 | 8x Murciélago (500, nv 2); 3x Gallo Salvaje (506, nv 2); 2x Lobo (501, nv 6) |
| 363 | Costas de Banderbill | S11,3 | — |  | 15 | 3/6 | 61 Banderbill (2) | pie | 334 362 159 | 9x Serpiente (504, nv 3); 6x Lobo (501, nv 6) |
| 365 | Costas de Banderbill | S8,3 | — |  | 10 | 3/3 | 364 Banderbill (1) | pie | 332 366 364 382 | 10x Águila (532, nv 3) |
| 382 | Costas de Banderbill | S8,4 | — |  | 12 | 3/5 | 65 Terrenos de Banderbill (2) | pie | 365 381 66 394 | 5x Murciélago (500, nv 2); 4x Serpiente (504, nv 3); 3x Cuervo (533, nv 5) |
| 392 | Costas de Illiandor | S25,4 | — |  | 0 | — | 179 Illiandor (2) | pie | 350 391 275 178 |  |
| 393 | Costas del Este | S29,4 | — |  | 0 | — | 194 Illiandor (3) | pie | 349 271 374 744 |  |
| 394 | Costas Occidentales | S8,5 | — |  | 13 | 3/6 | 65 Terrenos de Banderbill (1) | pie | 382 395 65 408 | 6x Murciélago (500, nv 2); 5x Serpiente (504, nv 3); 2x Lobo (501, nv 6) |
| 408 | Costas Occidentales | S8,6 | — |  | 9 | 6/13 | 65 Terrenos de Banderbill (2) | pie | 394 407 67 437 | 4x Lobo (501, nv 6); 3x Murciélago (500, nv 2); 2x Duende (540, nv 13) |
| 409 | Costas de Banderbill | S11,6 | — |  | 9 | 2/8 | 58 Banderbill (2) | pie | 158 57 410 436 | 6x Gallo Salvaje (506, nv 2); 3x Goblin (505, nv 8) |
| 410 | Fuerte Valanyar | S12,6 | — |  | 15 | 14/15 | 156 Arghâl (2) | pie | 157 409 411 435 | 6x Orco (523, nv 15); 5x Orco (522, nv 14); 4x Esqueleto Guerrero (508, nv 12) |
| 421 | Costas del Oeste | S25,6 | — |  | 0 | — | 179 Illiandor (2) | pie | 178 174 276 424 |  |
| 422 | Costas del Este | S29,6 | — |  | 0 | — | 194 Illiandor (3) | pie | 744 269 403 423 |  |
| 423 | Costas del Este | S29,7 | — |  | 0 | — | 194 Illiandor (4) | pie | 422 268 442 463 |  |
| 424 | Costas del Oeste | S25,7 | — |  | 0 | — | 179 Illiandor (3) | pie | 421 173 277 462 |  |
| 436 | Costas Orientales | S11,7 | — |  | 9 | 8/17 | 58 Banderbill (3) | pie | 409 56 435 450 | 4x Lobo (501, nv 6); 3x Goblin (505, nv 8); 2x Bandido (530, nv 17) |
| 447 | Costas Occidentales | S7,8 | — |  | 11 | 3/5 | 65 Terrenos de Banderbill (5) | pie | 438 446 448 478 | 6x Águila (532, nv 3); 5x Cuervo (533, nv 5) |
| 448 | Costas Occidentales | S8,8 | — |  | 7 | 2/3 | 65 Terrenos de Banderbill (4) | pie | 437 447 69 76 | 5x Gallo Salvaje (506, nv 2); 2x Serpiente (504, nv 3) |
| 450 | Costas Orientales | S11,8 | — |  | 11 | 6/8 | 58 Banderbill (4) | pie | 436 55 451 477 | 6x Lobo (501, nv 6); 5x Goblin (505, nv 8) |
| 457 | Isla Shilian | S18,8 | — |  | 0 | — | 20 Rinkel (1) | pie | 429 456 121 839 470 20 |  |
| 462 | Costas del Oeste | S25,8 | — |  | 0 | — | 179 Illiandor (4) | pie | 424 172 278 465 |  |
| 464 | Costas del Este | S29,9 | — |  | 0 | — | 218 Tiama (3) | pie | 463 266 482 500 |  |
| 465 | Costas del Oeste | S25,9 | — |  | 0 | — | 181 Orac (4) | pie | 462 171 279 499 |  |
| 474 | Fuerte Arandae | S14,9 | — |  | 0 | — | 151 Arghâl (4) | barca | 453 475 473 494 |  |
| 475 | Fuerte Arandae | S13,9 | — |  | 0 | — | 156 Arghâl (4) | barca | 452 476 474 493 |  |
| 477 | Costas Orientales | S11,9 | — |  | 10 | 3/17 | 58 Banderbill (5) | pie | 450 54 476 491 | 6x Serpiente (504, nv 3); 3x Lobo (501, nv 6); 1x Bandido (530, nv 17) |
| 478 | Costas Occidentales | S7,9 | — |  | 13 | 3/5 | 218 Tiama (5) | pie | 447 479 76 489 | 6x Serpiente (504, nv 3); 4x Cuervo (533, nv 5); 3x Águila (532, nv 3) |
| 490 | Costas Occidentales | S8,10 | — |  | 11 | 6/8 | 1 Ullathorpe (6) | pie | 76 489 71 514 | 6x Lobo (501, nv 6); 5x Goblin (505, nv 8) |
| 491 | Costas Orientales | S11,10 | — |  | 9 | 3/6 | 1 Ullathorpe (5) | pie | 477 53 492 513 | 3x Gallo Salvaje (506, nv 2); 3x Serpiente (504, nv 3); 3x Lobo (501, nv 6) |
| 493 | Fuerte Arandae | S13,10 | — |  | 0 | — | 156 Arghâl (5) | barca | 475 492 494 511 |  |
| 494 | Fuerte Arandae | S14,10 | — |  | 0 | — | 151 Arghâl (5) | barca | 474 493 495 747 510 |  |
| 499 | Costas de Suramei | S25,10 | — |  | 0 | — | 181 Orac (3) | pie | 465 170 280 282 |  |
| 500 | Costas del Este | S29,10 | — |  | 0 | — | 218 Tiama (4) | pie | 464 265 521 501 |  |
| 501 | Costas de Suramei | S29,11 | — |  | 0 | — | 185 Suramei (5) | pie | 500 264 521 542 |  |
| 504 | Costas de Orac | S21,11 | — |  | 0 | — | 180 Orac (1) | pie | 180 505 503 539 |  |
| 513 | Costas Orientales | S11,11 | — |  | 3 | 6/6 | 1 Ullathorpe (4) | pie | 491 7 512 530 | 3x Lobo (501, nv 6) |
| 528 | Costas Occidentales | S7,12 | — |  | 11 | 3/19 | 1 Ullathorpe (5) | pie | 515 527 529 556 | 5x Murciélago (500, nv 2); 3x Cuervo (533, nv 5); 2x Águila (532, nv 3); 1x Tortuga Gigante (539, nv 19) |
| 529 | Costas Occidentales | S8,12 | — |  | 10 | 2/5 | 1 Ullathorpe (4) | pie | 514 528 73 75 | 7x Murciélago (500, nv 2); 3x Cuervo (533, nv 5) |
| 530 | Costas Orientales | S11,12 | — |  | 3 | 8/8 | 1 Ullathorpe (3) | pie | 513 6 531 555 | 3x Goblin (505, nv 8) |
| 544 | Costas de Suramei | S25,13 | — |  | 0 | — | 183 Suramei (1) | pie | 283 167 185 183 |  |
| 551 | Desierto Rinkel | S16,13 | — |  | 25 | 4/4 | 62 Lindos (2) | pie | 535 21 550 17 | 15x Escorpión (529, nv 4); 10x Serpiente (504, nv 3) |
| 552 | Costas Orientales | S14,13 | — |  | 0 | — | 20 Rinkel (3) | pie | 533 553 21 15 |  |
| 553 | Costas Orientales | S13,13 | — |  | 10 | 5/14 | 1 Ullathorpe (4) | pie | 532 554 552 13 | 5x Esqueleto (503, nv 5); 3x Zombie (502, nv 14); 2x Serpiente (504, nv 3) |
| 554 | Costas Orientales | S12,13 | — |  | 11 | 3/8 | 1 Ullathorpe (3) | pie | 531 555 553 12 | 6x Serpiente (504, nv 3); 5x Goblin (505, nv 8) |
| 555 | Costas Orientales | S11,13 | — |  | 13 | 3/3 | 1 Ullathorpe (2) | pie | 530 5 554 11 | 7x Serpiente (504, nv 3); 6x Murciélago (500, nv 2) |
| 556 | Costas Sagradas | S7,13 | — |  | 9 | 2/19 | 1 Ullathorpe (4) | pie | 528 557 75 10 | 6x Gallo Salvaje (506, nv 2); 3x Tortuga Gigante (539, nv 19) |
| 557 | Costas Occidentales | S6,13 | — |  | 9 | 6/6 | 99 Rinkel (3) | pie | 527 558 556 234 | 6x Lobo (501, nv 6); 3x Esqueleto (503, nv 5) |
| 565 | Alrededores de Suramei | S29,14 | — |  | 0 | — | 184 Suramei (3) | pie | 543 260 563 580 |  |
| 576 | Costas de Suramei | S25,15 | — |  | 0 | — | 183 Suramei (1) | pie | 183 81 577 594 |  |
| 577 | Costas de Suramei | S26,15 | — |  | 0 | — | 183 Suramei (2) | pie | 576 578 595 |  |
| 578 | Costas de Suramei | S27,15 | — |  | 0 | — | 184 Suramei (2) | pie | 259 577 579 596 |  |
| 579 | Costas de Suramei | S28,15 | — |  | 0 | — | 184 Suramei (3) | pie | 260 578 580 597 |  |
| 580 | Alrededores de Suramei | S29,15 | — |  | 0 | — | 184 Suramei (4) | barca | 565 579 566 598 |  |
| 612 | Archipiélago Krôwh | S22,17 | — |  | 14 | 19/42 | 63 Lindos (5) | barca | 592 611 613 758 633 | 6x Arquero Pirata (567, nv 42); 5x Águila (532, nv 3); 3x Tortuga Gigante (539, nv 19) |
| 650 | Latifundio Abandonado | S16,19 | — |  | 25 | 42/46 | 100 Rinkel (3) | barca | 628 649 651 789 757 756 755 674 | 10x Arquero Pirata (567, nv 42); 5x Águila (532, nv 3); 5x Tortuga Gigante (539, nv 19); 5x Guerrero Pirata (568, nv 46) |
| 682 | Isla Terpsicore | S1,21 | — |  | 0 | — | 34 Nix (10) | barca | 78 663 681 683 710 87 |  |
| 692 | Costas de Otoren | S11,21 | — |  | 0 | — | 34 Nix (5) | pie | 90 78 691 693 720 87 |  |
| 693 | Costas de Otoren | S12,21 | — |  | 0 | — | 34 Nix (6) | pie | 91 78 692 694 721 87 |  |
| 744 | Costas del Este | S29,5 | — |  | 0 | — | 194 Illiandor (2) | pie | 393 270 402 422 |  |
| 847 | Isla Escondida | — | — |  | 0 | — |  (-1) | **no** |  |  |
| 851 | Zona de Inicio | — | — |  | 0 | — |  (-1) | **no** | 1 |  |

### Inframundo

| mapa | nombre | grilla | facción | restr. | hostiles | nivel típ/máx | ciudad cercana (saltos) | acceso | salidas a | criaturas (cantidad, número, nivel estimado) |
|---|---|---|---|---|---|---|---|---|---|---|
| 761 | Llanura Silenciosa | I0,0 | — |  | 17 | 51/52 | 770 Avanzada Imperial (2) | pie | 762 769 | 6x Demonio Ryghar (596, nv 51); 5x Asolador de la Muerte (619, nv 52); 2x Hechicero de Agua (610, nv 50); 2x Hechicero de Viento (611, nv 50); 2x Hechicero de Tierra (612, nv 50) |
| 762 | Arroyo Interior | I1,0 | — |  | 23 | 50/51 | 770 Avanzada Imperial (1) | pie | 761 763 770 | 7x Demonio Ryghar (596, nv 51); 6x Hechicero de Agua (610, nv 50); 5x Hechicero de Viento (611, nv 50); 5x Hechicero de Tierra (612, nv 50) |
| 763 | Pasaje Sinuoso | I2,0 | — |  | 8 | 51/52 | 770 Avanzada Imperial (2) | pie | 762 764 771 | 3x Demonio Ryghar (596, nv 51); 2x Asolador de la Muerte (619, nv 52); 1x Hechicero de Agua (610, nv 50); 1x Hechicero de Viento (611, nv 50); 1x Hechicero de Tierra (612, nv 50) |
| 764 | Cumbre del vendaval | I3,0 | — |  | 22 | 53/54 | 770 Avanzada Imperial (3) | pie | 763 765 772 | 8x Asolador de la Muerte (619, nv 52); 7x Dark XoGo (559, nv 53); 7x Profeta Arcano (613, nv 54) |
| 765 | Manantial Lúgubre | I4,0 | — |  | 12 | 55/56 | 770 Avanzada Imperial (4) | pie | 764 766 773 | 4x Profeta Arcano (613, nv 54); 4x Dark MaRcHaO (558, nv 55); 4x Guardian (615, nv 56) |
| 766 | Ciénaga de Eishnër | I5,0 | — |  | 15 | 56/57 | 770 Avanzada Imperial (5) | pie | 765 767 774 | 5x Dark MaRcHaO (558, nv 55); 5x Guardian (615, nv 56); 5x Dark Greco (591, nv 57) |
| 767 | Ciénaga de Eishnër | I6,0 | — |  | 22 | 57/58 | 770 Avanzada Imperial (6) | pie | 766 768 775 | 8x Guardian (615, nv 56); 7x Dark Greco (591, nv 57); 7x Vampiro Trasformado (620, nv 58) |
| 768 | Cementerio Abandonado | I7,0 | — |  | 14 | 56/57 | 770 Avanzada Imperial (5) | pie | 767 825 776 | 5x Dark MaRcHaO (558, nv 55); 5x Guardian (615, nv 56); 4x Dark Greco (591, nv 57) |
| 769 | Arroyo Interior | I0,1 | — |  | 12 | 50/51 | 770 Avanzada Imperial (1) | pie | 761 770 777 | 4x Demonio Ryghar (596, nv 51); 3x Hechicero de Agua (610, nv 50); 3x Hechicero de Viento (611, nv 50); 2x Hechicero de Tierra (612, nv 50) |
| 771 | Lagunas Solitarias | I2,1 | — |  | 14 | 50/51 | 770 Avanzada Imperial (1) | pie | 763 770 772 779 | 4x Hechicero de Agua (610, nv 50); 4x Demonio Ryghar (596, nv 51); 3x Hechicero de Viento (611, nv 50); 3x Hechicero de Tierra (612, nv 50) |
| 772 | Montes del Silencio | I3,1 | — |  | 20 | 51/52 | 770 Avanzada Imperial (2) | pie | 764 771 773 780 | 7x Demonio Ryghar (596, nv 51); 6x Asolador de la Muerte (619, nv 52); 3x Hechicero de Agua (610, nv 50); 2x Hechicero de Viento (611, nv 50); 2x Hechicero de Tierra (612, nv 50) |
| 773 | Montes del Silencio | I4,1 | — |  | 18 | 53/54 | 770 Avanzada Imperial (3) | pie | 765 772 774 781 | 6x Asolador de la Muerte (619, nv 52); 6x Dark XoGo (559, nv 53); 6x Profeta Arcano (613, nv 54) |
| 774 | Ciénaga de Eishnër | I5,1 | — |  | 19 | 55/56 | 770 Avanzada Imperial (4) | pie | 766 773 775 782 | 7x Profeta Arcano (613, nv 54); 6x Dark MaRcHaO (558, nv 55); 6x Guardian (615, nv 56) |
| 775 | Ciénaga de Eishnër | I6,1 | — |  | 13 | 56/57 | 770 Avanzada Imperial (5) | pie | 767 774 776 783 | 5x Dark MaRcHaO (558, nv 55); 4x Guardian (615, nv 56); 4x Dark Greco (591, nv 57) |
| 776 | Ciénaga de Eishnër | I7,1 | — |  | 18 | 55/56 | 770 Avanzada Imperial (4) | pie | 768 775 784 | 6x Profeta Arcano (613, nv 54); 6x Dark MaRcHaO (558, nv 55); 6x Guardian (615, nv 56) |
| 777 | Laguna Oculta | I0,2 | — |  | 23 | 51/52 | 770 Avanzada Imperial (2) | pie | 769 778 785 | 8x Demonio Ryghar (596, nv 51); 7x Asolador de la Muerte (619, nv 52); 3x Hechicero de Agua (610, nv 50); 3x Hechicero de Viento (611, nv 50); 2x Hechicero de Tierra (612, nv 50) |
| 778 | Valle del Sur | I1,2 | — |  | 21 | 50/51 | 770 Avanzada Imperial (1) | pie | 770 777 779 786 | 7x Demonio Ryghar (596, nv 51); 5x Hechicero de Agua (610, nv 50); 5x Hechicero de Viento (611, nv 50); 4x Hechicero de Tierra (612, nv 50) |
| 779 | Valle del Sur | I2,2 | — |  | 26 | 51/52 | 770 Avanzada Imperial (2) | pie | 771 778 780 787 | 9x Demonio Ryghar (596, nv 51); 8x Asolador de la Muerte (619, nv 52); 3x Hechicero de Agua (610, nv 50); 3x Hechicero de Viento (611, nv 50); 3x Hechicero de Tierra (612, nv 50) |
| 780 | Cuenca Sigilosa | I3,2 | — |  | 22 | 53/54 | 770 Avanzada Imperial (3) | pie | 772 779 781 788 | 8x Asolador de la Muerte (619, nv 52); 7x Dark XoGo (559, nv 53); 7x Profeta Arcano (613, nv 54) |
| 781 | Estanque Secreto | I4,2 | — |  | 16 | 55/56 | 770 Avanzada Imperial (4) | pie | 773 780 782 789 | 6x Profeta Arcano (613, nv 54); 5x Dark MaRcHaO (558, nv 55); 5x Guardian (615, nv 56) |
| 782 | Montes del Silencio | I5,2 | — |  | 20 | 56/57 | 770 Avanzada Imperial (5) | pie | 774 781 783 790 | 7x Dark MaRcHaO (558, nv 55); 7x Guardian (615, nv 56); 6x Dark Greco (591, nv 57) |
| 783 | Ciénaga de Eishnër | I6,2 | — |  | 22 | 55/56 | 770 Avanzada Imperial (4) | pie | 775 782 784 791 | 8x Profeta Arcano (613, nv 54); 7x Dark MaRcHaO (558, nv 55); 7x Guardian (615, nv 56) |
| 784 | Ciénaga de Eishnër | I7,2 | — |  | 13 | 53/54 | 770 Avanzada Imperial (3) | pie | 776 783 792 | 5x Asolador de la Muerte (619, nv 52); 4x Dark XoGo (559, nv 53); 4x Profeta Arcano (613, nv 54) |
| 785 | Orillas del Río Daglor | I0,3 | — |  | 22 | 50/51 | 793 Ruinas Caóticas (1) | pie | 777 786 793 | 7x Demonio Ryghar (596, nv 51); 5x Hechicero de Agua (610, nv 50); 5x Hechicero de Viento (611, nv 50); 5x Hechicero de Tierra (612, nv 50) |
| 786 | Puente Frisgur | I1,3 | — |  | 13 | 51/52 | 770 Avanzada Imperial (2) | pie | 778 785 787 794 | 4x Demonio Ryghar (596, nv 51); 4x Asolador de la Muerte (619, nv 52); 2x Hechicero de Agua (610, nv 50); 2x Hechicero de Viento (611, nv 50); 1x Hechicero de Tierra (612, nv 50) |
| 787 | Orillas del Río Daglor | I2,3 | — |  | 30 | 53/54 | 770 Avanzada Imperial (3) | pie | 779 786 788 795 | 10x Asolador de la Muerte (619, nv 52); 10x Dark XoGo (559, nv 53); 10x Profeta Arcano (613, nv 54) |
| 788 | Sendas Ígneas | I3,3 | — |  | 3 | 55/56 | 770 Avanzada Imperial (4) | pie | 780 787 789 796 | 1x Profeta Arcano (613, nv 54); 1x Dark MaRcHaO (558, nv 55); 1x Guardian (615, nv 56) |
| 790 | Sendas Ígneas | I5,3 | — |  | 3 | 55/56 | 770 Avanzada Imperial (4) | pie | 782 789 791 798 | 1x Profeta Arcano (613, nv 54); 1x Dark MaRcHaO (558, nv 55); 1x Guardian (615, nv 56) |
| 791 | Puente Rismont | I6,3 | — |  | 17 | 53/54 | 770 Avanzada Imperial (3) | pie | 783 790 792 799 | 6x Asolador de la Muerte (619, nv 52); 6x Dark XoGo (559, nv 53); 5x Profeta Arcano (613, nv 54) |
| 792 | Desembocadura Tétrica | I7,3 | — |  | 13 | 51/52 | 770 Avanzada Imperial (2) | pie | 784 791 800 | 4x Demonio Ryghar (596, nv 51); 4x Asolador de la Muerte (619, nv 52); 2x Hechicero de Agua (610, nv 50); 2x Hechicero de Viento (611, nv 50); 1x Hechicero de Tierra (612, nv 50) |
| 794 | Puente Frisgur | I1,4 | — |  | 11 | 50/51 | 793 Ruinas Caóticas (1) | pie | 786 793 795 802 | 3x Hechicero de Agua (610, nv 50); 3x Hechicero de Viento (611, nv 50); 3x Demonio Ryghar (596, nv 51); 2x Hechicero de Tierra (612, nv 50) |
| 795 | Rio Daglor | I2,4 | — |  | 15 | 51/52 | 793 Ruinas Caóticas (2) | pie | 787 794 796 803 | 5x Demonio Ryghar (596, nv 51); 5x Asolador de la Muerte (619, nv 52); 2x Hechicero de Agua (610, nv 50); 2x Hechicero de Viento (611, nv 50); 1x Hechicero de Tierra (612, nv 50) |
| 796 | Rio Daglor | I3,4 | — |  | 17 | 53/54 | 793 Ruinas Caóticas (3) | pie | 788 795 797 804 | 6x Asolador de la Muerte (619, nv 52); 6x Dark XoGo (559, nv 53); 5x Profeta Arcano (613, nv 54) |
| 797 | Rio Daglor | I4,4 | — |  | 18 | 55/56 | 793 Ruinas Caóticas (4) | pie | 789 796 798 805 | 6x Profeta Arcano (613, nv 54); 6x Dark MaRcHaO (558, nv 55); 6x Guardian (615, nv 56) |
| 798 | Rio Daglor | I5,4 | — |  | 16 | 53/54 | 815 Avanzada Republicana (3) | pie | 790 797 799 806 | 6x Asolador de la Muerte (619, nv 52); 5x Dark XoGo (559, nv 53); 5x Profeta Arcano (613, nv 54) |
| 799 | Puente Rismont | I6,4 | — |  | 22 | 51/52 | 815 Avanzada Republicana (2) | pie | 791 798 800 807 | 7x Demonio Ryghar (596, nv 51); 7x Asolador de la Muerte (619, nv 52); 3x Hechicero de Agua (610, nv 50); 3x Hechicero de Viento (611, nv 50); 2x Hechicero de Tierra (612, nv 50) |
| 800 | Desembocadura Tétrica | I7,4 | — |  | 13 | 53/54 | 770 Avanzada Imperial (3) | pie | 792 799 808 | 5x Asolador de la Muerte (619, nv 52); 4x Dark XoGo (559, nv 53); 4x Profeta Arcano (613, nv 54) |
| 801 | Bosque de la desolación | I0,5 | — |  | 22 | 50/51 | 793 Ruinas Caóticas (1) | pie | 793 802 809 | 7x Demonio Ryghar (596, nv 51); 5x Hechicero de Agua (610, nv 50); 5x Hechicero de Viento (611, nv 50); 5x Hechicero de Tierra (612, nv 50) |
| 802 | Riveras meridionales | I1,5 | — |  | 12 | 51/52 | 793 Ruinas Caóticas (2) | pie | 794 801 803 810 | 4x Demonio Ryghar (596, nv 51); 4x Asolador de la Muerte (619, nv 52); 2x Hechicero de Agua (610, nv 50); 1x Hechicero de Viento (611, nv 50); 1x Hechicero de Tierra (612, nv 50) |
| 803 | Riveras meridionales | I2,5 | — |  | 14 | 53/54 | 793 Ruinas Caóticas (3) | pie | 795 802 804 811 | 5x Asolador de la Muerte (619, nv 52); 5x Dark XoGo (559, nv 53); 4x Profeta Arcano (613, nv 54) |
| 804 | Bosque mortecino | I3,5 | — |  | 18 | 55/56 | 793 Ruinas Caóticas (4) | pie | 796 803 805 812 | 6x Profeta Arcano (613, nv 54); 6x Dark MaRcHaO (558, nv 55); 6x Guardian (615, nv 56) |
| 805 | Bosque mortecino | I4,5 | — |  | 16 | 53/54 | 815 Avanzada Republicana (3) | pie | 797 804 806 813 | 6x Asolador de la Muerte (619, nv 52); 5x Dark XoGo (559, nv 53); 5x Profeta Arcano (613, nv 54) |
| 806 | Cordillera del Norte | I5,5 | Milicia |  | 16 | 51/52 | 815 Avanzada Republicana (2) | pie | 798 805 807 814 | 5x Demonio Ryghar (596, nv 51); 5x Asolador de la Muerte (619, nv 52); 2x Hechicero de Agua (610, nv 50); 2x Hechicero de Viento (611, nv 50); 2x Hechicero de Tierra (612, nv 50) |
| 807 | Torrente Sombrío | I6,5 | Milicia |  | 11 | 50/51 | 815 Avanzada Republicana (1) | pie | 799 806 808 815 | 3x Hechicero de Agua (610, nv 50); 3x Hechicero de Viento (611, nv 50); 3x Demonio Ryghar (596, nv 51); 2x Hechicero de Tierra (612, nv 50) |
| 808 | Torrente Sombrío | I7,5 | Milicia |  | 23 | 51/52 | 815 Avanzada Republicana (2) | pie | 800 807 816 | 8x Demonio Ryghar (596, nv 51); 7x Asolador de la Muerte (619, nv 52); 3x Hechicero de Agua (610, nv 50); 3x Hechicero de Viento (611, nv 50); 2x Hechicero de Tierra (612, nv 50) |
| 809 | Bosque de la desolación | I0,6 | Milicia |  | 35 | 51/52 | 793 Ruinas Caóticas (2) | pie | 801 810 817 | 12x Demonio Ryghar (596, nv 51); 11x Asolador de la Muerte (619, nv 52); 4x Hechicero de Agua (610, nv 50); 4x Hechicero de Viento (611, nv 50); 4x Hechicero de Tierra (612, nv 50) |
| 810 | Jardín Místico | I1,6 | Milicia |  | 11 | 53/54 | 793 Ruinas Caóticas (3) | pie | 802 809 811 829 818 | 4x Asolador de la Muerte (619, nv 52); 4x Dark XoGo (559, nv 53); 3x Profeta Arcano (613, nv 54) |
| 811 | Albariza sórdida | I2,6 | Milicia |  | 15 | 55/56 | 793 Ruinas Caóticas (4) | pie | 803 810 812 819 | 5x Profeta Arcano (613, nv 54); 5x Dark MaRcHaO (558, nv 55); 5x Guardian (615, nv 56) |
| 812 | Lago lóbrego | I3,6 | Milicia |  | 24 | 53/54 | 815 Avanzada Republicana (3) | pie | 804 811 813 820 | 8x Asolador de la Muerte (619, nv 52); 8x Dark XoGo (559, nv 53); 8x Profeta Arcano (613, nv 54) |
| 813 | Lago lóbrego | I4,6 | Milicia |  | 20 | 51/52 | 815 Avanzada Republicana (2) | pie | 805 812 814 821 | 7x Demonio Ryghar (596, nv 51); 6x Asolador de la Muerte (619, nv 52); 3x Hechicero de Agua (610, nv 50); 2x Hechicero de Viento (611, nv 50); 2x Hechicero de Tierra (612, nv 50) |
| 814 | Torrente Sombrío | I5,6 | Milicia |  | 14 | 50/51 | 815 Avanzada Republicana (1) | pie | 806 813 815 822 | 4x Hechicero de Agua (610, nv 50); 4x Demonio Ryghar (596, nv 51); 3x Hechicero de Viento (611, nv 50); 3x Hechicero de Tierra (612, nv 50) |
| 816 | Monte del Este | I7,6 | Milicia |  | 14 | 50/51 | 815 Avanzada Republicana (1) | pie | 808 815 824 | 4x Hechicero de Agua (610, nv 50); 4x Demonio Ryghar (596, nv 51); 3x Hechicero de Viento (611, nv 50); 3x Hechicero de Tierra (612, nv 50) |
| 817 | Bosque de la desolación | I0,7 | Milicia |  | 26 | 53/54 | 793 Ruinas Caóticas (3) | pie | 809 818 | 9x Asolador de la Muerte (619, nv 52); 9x Dark XoGo (559, nv 53); 8x Profeta Arcano (613, nv 54) |
| 819 | Albuferas Tétricas | I2,7 | Milicia |  | 13 | 56/57 | 770 Avanzada Imperial (5) | pie | 811 818 820 | 5x Dark MaRcHaO (558, nv 55); 4x Guardian (615, nv 56); 4x Dark Greco (591, nv 57) |
| 820 | Lago lóbrego | I3,7 | Milicia |  | 17 | 55/56 | 770 Avanzada Imperial (4) | pie | 812 819 821 | 6x Profeta Arcano (613, nv 54); 6x Dark MaRcHaO (558, nv 55); 5x Guardian (615, nv 56) |
| 821 | Lago lóbrego | I4,7 | Milicia |  | 30 | 53/54 | 770 Avanzada Imperial (3) | pie | 813 820 822 | 10x Asolador de la Muerte (619, nv 52); 10x Dark XoGo (559, nv 53); 10x Profeta Arcano (613, nv 54) |
| 822 | Torrente Sombrío | I5,7 | Milicia |  | 13 | 51/52 | 770 Avanzada Imperial (2) | pie | 814 821 823 | 4x Demonio Ryghar (596, nv 51); 4x Asolador de la Muerte (619, nv 52); 2x Hechicero de Agua (610, nv 50); 2x Hechicero de Viento (611, nv 50); 1x Hechicero de Tierra (612, nv 50) |
| 823 | Torrente Sombrío | I6,7 | Milicia |  | 30 | 50/51 | 815 Avanzada Republicana (1) | pie | 815 822 824 | 10x Demonio Ryghar (596, nv 51); 7x Hechicero de Agua (610, nv 50); 7x Hechicero de Viento (611, nv 50); 6x Hechicero de Tierra (612, nv 50) |
| 824 | Alberca olvidada | I7,7 | Milicia |  | 26 | 51/52 | 815 Avanzada Republicana (2) | pie | 816 823 | 9x Demonio Ryghar (596, nv 51); 8x Asolador de la Muerte (619, nv 52); 3x Hechicero de Agua (610, nv 50); 3x Hechicero de Viento (611, nv 50); 3x Hechicero de Tierra (612, nv 50) |

### Arenas y mapas de eventos

| mapa | nombre | grilla | facción | restr. | hostiles | nivel típ/máx | ciudad cercana (saltos) | acceso | salidas a | criaturas (cantidad, número, nivel estimado) |
|---|---|---|---|---|---|---|---|---|---|---|
| 237 | Arena | — | — |  | 14 | 35/44 |  (-1) | **no** |  | 5x Medusa (553, nv 35); 3x Bruja (550, nv 32); 3x Medusa Matriarch (578, nv 44); 2x Orco brujo (549, nv 28); 1x Mago protector (551, nv 28) |
| 238 | Arena | — | — |  | 0 | — |  (-1) | **no** | 248 |  |
| 247 | Arena | — | — |  | 0 | — |  (-1) | **no** | 247 49 1 151 34 |  |
| 251 | Mapa de trivias | — | — |  | 0 | — |  (-1) | **no** | 151 1 34 251 59 |  |
| 745 | Arena del Caos | — | — |  | 0 | — |  (-1) | **no** |  |  |
| 750 | Arena | — | — |  | 0 | — |  (-1) | **no** | 34 |  |
| 751 | Arena | — | — |  | 0 | — |  (-1) | **no** |  |  |
| 840 | Arena | — | — |  | 0 | — |  (-1) | **no** |  |  |
| 841 | Arena | — | — |  | 0 | — |  (-1) | **no** |  |  |
| 842 | Arena | — | — |  | 0 | — |  (-1) | **no** |  |  |
| 843 | Arena | — | — |  | 0 | — |  (-1) | **no** |  |  |
| 845 | Arena | — | — |  | 0 | — |  (-1) | **no** | 247 49 1 151 34 |  |
| 848 | Captura Bleytta | — | — |  | 0 | — |  (-1) | **no** |  |  |
| 852 | Arena | — | — |  | 0 | — |  (-1) | **no** |  |  |

### Mar (476 mapas)

Sólo se navegan. Con criaturas o NPCs: 93 Costas de Otoren (10 hostiles, nivel 2), 95 Costas de Otoren (10 hostiles, nivel 6), 126 Islas Perdidas (15 hostiles, nivel 19), 128 Océano Abierto (6 hostiles, nivel 42), 139 Isla Rakj (3 hostiles, nivel 41), 201 Tundra Zero (4 hostiles, nivel 63), 217 Costas de Tiama (0 hostiles, nivel 0), 243 Costas Occidentales (7 hostiles, nivel 5), 320 Archipiélago Helado (3 hostiles, nivel 14), 321 Archipiélago Helado (3 hostiles, nivel 14), 322 Archipiélago Helado (3 hostiles, nivel 22), 325 Archipiélago Helado (5 hostiles, nivel 14), 327 Archipiélago Helado (3 hostiles, nivel 14), 371 Archipiélago Helado (1 hostiles, nivel 22), 437 Océano Abierto (9 hostiles, nivel 3), 489 Costas Occidentales (14 hostiles, nivel 5), 704 Océano Abierto (0 hostiles, nivel 0).


### Diagnóstico automático

**Salidas rotas** (casilla de origen pisable; la llegada no existe, no tiene casilla legal a 12 o deja a más de 2 casillas):

- 248 Jardín Secreto → 410: bloqueada: te deja en — 2 casilla(s), p. ej. (30,63)
- 248 Jardín Secreto → 181: sin casilla legal a 12 de distancia: no te mueve — 1 casilla(s), p. ej. (31,68)

**NPCs mal puestos:**


**Sin acceso desde ninguna ciudad (ni con barca):**

- 49 Intermundia (dungeon; entra desde 247 248 845)
- 118 Mapa de La Gloria (campo; entra desde 119)
- 119 Mapa de La Gloria (campo; entra desde 118)
- 237 Arena (arena; entra desde ningún mapa)
- 238 Arena (arena; entra desde 248)
- 245 Mapa Desconocido (campo; entra desde ningún mapa)
- 246 Mapa Desconocido (campo; entra desde ningún mapa)
- 247 Arena (arena; entra desde 247 248 845)
- 248 Jardín Secreto (campo; entra desde 238 248 290)
- 251 Mapa de trivias (arena; entra desde 251)
- 253 Sotano (dungeon; entra desde ningún mapa)
- 290 Mapa Desconocido (campo; entra desde 248)
- 745 Arena del Caos (arena; entra desde ningún mapa)
- 750 Arena (arena; entra desde ningún mapa)
- 751 Arena (arena; entra desde ningún mapa)
- 840 Arena (arena; entra desde ningún mapa)
- 841 Arena (arena; entra desde ningún mapa)
- 842 Arena (arena; entra desde ningún mapa)
- 843 Arena (arena; entra desde ningún mapa)
- 845 Arena (arena; entra desde ningún mapa)
- 846 Barrios Bajos (ciudad; entra desde ningún mapa)
- 847 Isla Escondida (campo; entra desde ningún mapa)
- 848 Captura Bleytta (arena; entra desde ningún mapa)
- 851 Zona de Inicio (campo; entra desde ningún mapa)
- 852 Arena (arena; entra desde ningún mapa)

**Sólo con barca o pasaje** (no se llega caminando):

47 Isla Beleta, 48 Dungeon Dragon, 117 Caverna del Pirata, 127 Islas Perdidas, 140 Dungeon Veriil, 141 Dungeon Veriil, 142 Dungeon Veriil, 143 Dungeon Veriil, 144 Dungeon Veriil, 145 Dungeon Veriil, 146 Fuerte Veriil, 206 Laberinto en el Océano, 209 Dungeon Zero, 210 Dungeon Zero, 211 Dungeon Zero, 230 Dungeon Cristal, 231 Dungeon Cristal, 232 Dungeon Cristal, 250 Caverna del Dragón, 326 Archipiélago Helado, 355 Isla Olvidada, 474 Fuerte Arandae, 475 Fuerte Arandae, 493 Fuerte Arandae, 494 Fuerte Arandae, 580 Alrededores de Suramei, 612 Archipiélago Krôwh, 650 Latifundio Abandonado, 682 Isla Terpsicore, 747 Fuerte Central, 748 Fuerte Krip-Bhûrz, 754 Dungeon Fârzhé (Subsuelo), 755 Dungeon Fârzhé (1er Piso), 756 Dungeon Fârzhé (Entre Piso), 757 Dungeon Fârzhé (2do Piso), 758 Dungeon Krôwh, 759 Dungeon Krôwh, 760 Dungeon Fârzhé (2do Piso)


**Salidas de un solo sentido** (A → B sin ninguna salida B → A; sin mares):

- 47 Isla Beleta → 150 Puerto de Arghâl (1 casillas (52-52,70-70), llega (36,29))
- 49 Intermundia → 34 Nix (1 casillas (23-23,10-10), llega (30,71))
- 49 Intermundia → 184 Suramei (1 casillas (61-61,17-17), llega (49,57))
- 49 Intermundia → 194 Illiandor (1 casillas (78-78,17-17), llega (52,53))
- 49 Intermundia → 1 Ullathorpe (1 casillas (41-41,18-18), llega (51,54))
- 49 Intermundia → 180 Orac (1 casillas (85-85,44-44), llega (46,69))
- 49 Intermundia → 62 Lindos (1 casillas (21-21,49-49), llega (70,39))
- 49 Intermundia → 112 Nueva Esperanza (1 casillas (90-90,60-60), llega (31,58))
- 49 Intermundia → 20 Rinkel (1 casillas (79-79,84-84), llega (66,54))
- 49 Intermundia → 59 Banderbill Central (1 casillas (20-20,85-85), llega (42,41))
- 49 Intermundia → 151 Arghâl Central (1 casillas (39-39,87-87), llega (34,75))
- 49 Intermundia → 218 Tiama (1 casillas (56-56,88-88), llega (62,41))
- 59 Banderbill Central → 457 Isla Shilian (1 casillas (46-46,41-41), llega (20,53))
- 118 Mapa de La Gloria → 12 Campos Abiertos (82 casillas (10-91,94-94), llega (10,8))
- 185 Suramei → 457 Isla Shilian (1 casillas (46-46,72-72), llega (80,58))
- 239 Infierno → 180 Orac (1 casillas (50-50,29-29), llega (46,69))
- 247 Arena → 49 Intermundia (2 casillas (34-67,61-61), llega (50,50))
- 247 Arena → 1 Ullathorpe (1 casillas (91-91,87-87), llega (49,47))
- 247 Arena → 151 Arghâl Central (1 casillas (83-83,90-90), llega (39,52))
- 247 Arena → 34 Nix (1 casillas (88-88,90-90), llega (48,51))
- 248 Jardín Secreto → 815 Avanzada republicana (1 casillas (64-64,59-59), llega (50,50))
- 248 Jardín Secreto → 770 Avanzada Imperial (1 casillas (72-72,59-59), llega (50,50))
- 248 Jardín Secreto → 410 Fuerte Valanyar (2 casillas (30-31,63-63), llega (50,50))
- 248 Jardín Secreto → 1 Ullathorpe (2 casillas (35-36,63-63), llega (50,50))
- 248 Jardín Secreto → 34 Nix (2 casillas (40-41,63-63), llega (50,50))
- 248 Jardín Secreto → 59 Banderbill Central (2 casillas (45-46,63-63), llega (50,50))
- 248 Jardín Secreto → 184 Suramei (2 casillas (53-54,63-63), llega (50,50))
- 248 Jardín Secreto → 194 Illiandor (2 casillas (57-58,63-63), llega (50,50))
- 248 Jardín Secreto → 62 Lindos (2 casillas (61-62,63-63), llega (50,50))
- 248 Jardín Secreto → 190 Fuerte Republicano (2 casillas (66-67,63-63), llega (50,50))
- 248 Jardín Secreto → 218 Tiama (2 casillas (73-74,64-64), llega (50,50))
- 248 Jardín Secreto → 180 Orac (1 casillas (30-30,68-68), llega (50,50))
- 248 Jardín Secreto → 181 Puerto de Orac (1 casillas (31-31,68-68), llega (50,50))
- 248 Jardín Secreto → 151 Arghâl Central (2 casillas (35-36,68-68), llega (50,50))
- 248 Jardín Secreto → 748 Fuerte Krip-Bhûrz (2 casillas (33-34,71-71), llega (53,23))
- 248 Jardín Secreto → 20 Rinkel (2 casillas (64-65,71-71), llega (50,50))
- 248 Jardín Secreto → 112 Nueva Esperanza (1 casillas (73-73,71-71), llega (50,50))
- 248 Jardín Secreto → 49 Intermundia (2 casillas (30-31,75-75), llega (50,50))
- 248 Jardín Secreto → 37 Newbie Dungeon (Nivel 1) (2 casillas (36-37,75-75), llega (78,82))
- 248 Jardín Secreto → 475 Fuerte Arandae (2 casillas (33-34,78-78), llega (50,50))
- 248 Jardín Secreto → 39 Bosque Dorck (1 casillas (73-73,78-78), llega (50,50))
- 248 Jardín Secreto → 202 Bosques Illiandor (4 casillas (72-74,82-83), llega (56,43))
- 248 Jardín Secreto → 247 Arena (3 casillas (28-32,85-85), llega (21,35))
- 248 Jardín Secreto → 203 Bosques Illiandor (1 casillas (70-70,88-88), llega (50,50))
- 248 Jardín Secreto → 38 Bosque Dorck (1 casillas (74-74,88-88), llega (71,79))
- 248 Jardín Secreto → 66 Cárcel del Imperio (2 casillas (29-30,90-90), llega (77,44))
- 248 Jardín Secreto → 47 Isla Beleta (2 casillas (35-36,90-90), llega (53,59))
- 248 Jardín Secreto → 127 Islas Perdidas (1 casillas (42-42,90-90), llega (61,82))
- 248 Jardín Secreto → 227 Tundra Tiama (2 casillas (49-50,90-90), llega (32,20))
- 248 Jardín Secreto → 76 Tundra Marabel (4 casillas (64-66,90-91), llega (46,51))
- 248 Jardín Secreto → 650 Latifundio Abandonado (2 casillas (57-58,91-91), llega (50,42))
- 248 Jardín Secreto → 225 Tundra Tiama (1 casillas (70-70,92-92), llega (51,55))
- 248 Jardín Secreto → 22 Campos Abiertos (1 casillas (74-74,92-92), llega (52,67))
- 251 Mapa de trivias → 151 Arghâl Central (1 casillas (74-74,26-26), llega (50,50))
- 251 Mapa de trivias → 1 Ullathorpe (1 casillas (62-62,50-50), llega (50,50))
- 251 Mapa de trivias → 34 Nix (1 casillas (71-71,50-50), llega (50,50))
- 251 Mapa de trivias → 59 Banderbill Central (1 casillas (67-67,57-57), llega (50,50))
- 253 Sotano → 35 Colinas de Nix (1 casillas (14-14,74-74), llega (14,75))
- 258 Fuerte Orac → 239 Infierno (1 casillas (50-50,20-20), llega (48,65))
- 650 Latifundio Abandonado → 789 Templo Kalath (2 casillas (50-51,36-36), llega (50,58))
- 682 Isla Terpsicore → 87 Costas de Nix (1 casillas (92-92,94-94), llega (10,93))
- 692 Costas de Otoren → 87 Costas de Nix (1 casillas (92-92,94-94), llega (10,93))
- 693 Costas de Otoren → 87 Costas de Nix (1 casillas (92-92,94-94), llega (10,93))
- 750 Arena → 34 Nix (1 casillas (72-72,11-11), llega (44,88))
- 839 Ruinas del Destino → 792 Desembocadura Tétrica (1 casillas (87-87,14-14), llega (70,50))
- 839 Ruinas del Destino → 793 Ruinas Caóticas (1 casillas (14-14,51-51), llega (40,30))
- 839 Ruinas del Destino → 822 Torrente Sombrío (1 casillas (84-84,79-79), llega (55,70))
- 839 Ruinas del Destino → 59 Banderbill Central (1 casillas (45-45,47-47), llega (46,42))
- 839 Ruinas del Destino → 185 Suramei (1 casillas (56-56,47-47), llega (46,73))
- 839 Ruinas del Destino → 20 Rinkel (1 casillas (45-45,56-56), llega (65,52))
- 845 Arena → 247 Arena (9 casillas (18-82,13-92), llega (17,25))
- 845 Arena → 49 Intermundia (2 casillas (34-67,61-61), llega (50,50))
- 845 Arena → 1 Ullathorpe (1 casillas (91-91,87-87), llega (49,47))
- 845 Arena → 151 Arghâl Central (1 casillas (83-83,90-90), llega (39,52))
- 845 Arena → 34 Nix (1 casillas (88-88,90-90), llega (48,51))
- 846 Barrios Bajos → 59 Banderbill Central (5 casillas (41-45,7-7), llega (41,93))
- 846 Barrios Bajos → 65 Terrenos de Banderbill (80 casillas (9-9,14-93), llega (91,14))
- 846 Barrios Bajos → 158 Bosques de Banderbill (80 casillas (92-92,14-93), llega (10,14))
- 846 Barrios Bajos → 57 Sendero del Norte (84 casillas (9-92,94-94), llega (9,8))
- 851 Zona de Inicio → 1 Ullathorpe (4 casillas (30-74,15-38), llega (50,50))

**Mapas repetidos** (mismo piso y mismo nombre; sin mares):

- Arena: 247, 845
- Dungeon Fârzhé (2do Piso): 757, 760
- Arena: 840, 841, 842, 843, 852

**Copias sin entrada de mapas de ciudad** (mismo nombre, sin ninguna salida que lleve):

- 245 Mapa Desconocido (copia de 246, 290)
- 246 Mapa Desconocido (copia de 245, 290)
- 846 Barrios Bajos (copia de 58)
- 847 Isla Escondida
- 851 Zona de Inicio

**Sin nombre:** 

<!-- inventario:fin -->
