# Dungeons por nivel (P-130, D-526)

Qué dungeon le toca a cada nivel, por dónde se entra y qué jefe tiene. "Nivel" es el de las criaturas de ese piso
(`nivel_tipico` de `MUNDO-INVENTARIO.csv`); en la entrada de cada uno hay un cartel que lo dice.

| Nivel | A pie | En barco | Jefe |
|---|---|---|---|
| 1 a 8 | Newbie Dungeon (37, 208), Minas Dorck (50–52), Minas Thyr (33) | | Rata Madre (52) |
| 12 a 18 | Instalaciones Secretas (249), Mazmorras de Fóltherg (849), Catacumbas (40, 41, 44, 45), Sótano de la Abadía (256), Cueva orca (753), Cueva de ladrones (257) | | |
| 20 a 28 | Bosque Nÿmphaer (850), Catacumbas del medio (42, 43), Minas Thôrdore (205), Mina Kirle (233), Marabel (116, 115), Gaugin (207) | Cristal 1 (230), Krôwh (758, 759) | Bruja de Huesos (850), Tejedora (205) |
| 28 a 35 | Mazmorra de Orac (752), Marabel 2 (115) | Veriil (140–142, 146), Fuerte Central (747), Fârzhé (754, 755) | Centurión Maldito (752) |
| 36 a 40 | **Cripta de los Olvidados 1 (853)**, **Cavernas del Coloso 1 (856)** | Dungeon Dragon (48), Cristal 2 (231), Veriil 4 (144) | Gran Dragón Verde (48) |
| 40 a 45 | **Cripta 2 y 3 (854, 855)**, **Cavernas 2 (857)** | Caverna del Pirata (117), Fârzhé (756, 757), Veriil 5 (145), Zero (209, 210) | **Conde Varkhul (855)** |
| 45 a 50 | **Cavernas 3 (858)** | **Fuerte Krip-Bhûrz (748)**, Cristal 3 (232) | **Coloso de Zafiro (858)**, Heraldo de la Ceniza (748) |
| 50 a 60 | Umbral Negro (746) y el inframundo (761–833) | Zero 3 (211), Caverna del Dragón (250), torre de Fârzhé (760) | ver `JEFES.md` |

En negrita, lo nuevo. Antes, a pie, no había nada entre la Mazmorra de Orac (35) y el inframundo (50).

## Los nuevos

- **Cripta de los Olvidados.** Un mausoleo en el Bosque Desconocido (72; 74, 27), a cinco mapas de Ullathorpe. Tres pisos
  de muertos vivos: esqueletos, zombis y fuegos fatuos; el osario con fantasmas, espectros y vampiresas; y el trono del
  Conde Varkhul.
- **Cavernas del Coloso.** Una boca de roca en el Sendero del Este (280; 22, 60), a cuatro mapas de Suramei. Dos pisos de
  cuevas con vetas para los mineros (bestias, arañas, lagartos; ogros y gusanos) y un abismo de puentes con el Coloso de
  Zafiro en la isla del fondo.
- **Fuerte Krip-Bhûrz (748).** Estaba construido y vacío. Se entra por el Estrecho Glaciar (213), en barco: demonios.
- 16 criaturas nuevas (627 a 642) con cuerpos que el juego ya tenía. Tiran equipo de nivel 33 a 46 que hasta ahora
  ninguna criatura soltaba, y los dos jefes, el equipo Abisal.

## Escalones corregidos

- **Mazmorras de Fóltherg**: mezclaba cuervos y murciélagos de nivel 2 y 5 con cíclopes de 27. Queda de 12 a 18.
- **Veriil, el fondo**: al cruzar una puerta se pasaba de criaturas de 35 a otras de 57. El 144 queda en 39 y el 145 en 44,
  con los dos golems que cuidan el oro.
- **Cristal, el fondo** (D-538): del 231, de nivel 39, se pasaba a yetis de 60 y golems de 66. El 232 tiene ahora 9 Yetis
  Jóvenes (47) y 6 Golems de Escarcha (50); los grandes están un piso más abajo, en la Caverna del Dragón. Lo arma
  `tools/cristal_fondo.py`.
- **Pisos que mezclaban criaturas de 15 a 40 niveles de diferencia** (D-533): Caverna del Pirata, de 39 a 46; los tres de Zero, de
  39 a 48, de 43 a 51 y de 51 a 65; la Caverna del Dragón, de 60 a 66; Fârzhé 756 y 757, de 40 a 45, y las
  brujas de Veriil 5.

Rata Madre, Bruja de Huesos, Tejedora, Centurión y Heraldo son del 26/12 y llaman criaturas en la pelea: ver `JEFES.md`
(`server-rs/tools/jefes_nuevos.py`).

Lo demás sale de `server-rs/tools/dungeons_nuevos.py`: planos, criaturas y retoques. Se puede correr de nuevo.
