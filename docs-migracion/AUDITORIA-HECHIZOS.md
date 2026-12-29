# Auditoría de hechizos (PLAN-COMBATE 2.2, D-360)

Pedido del dueño del juego (16/12/2026): "no entiendo cómo, habiendo mandado a revisar todos los
hechizos, el Proyectil Mágico cueste 0 de maná. Revisá todo". Se revisaron **los 128 lugares de
`Hechizos.dat`** (109 hechizos con sección; 102–120 no tenían sección y eran lugares libres; desde D-426 el 102 es la Invisibilidad arcana de los magos), uno
por uno, sobre `datos-editados/Dat/Hechizos.dat` (que pisa al de `Servidor/`).

Junto con esta auditoría se armó el plan de hechizos por clase y nivel
([PLAN-HECHIZOS.md](PLAN-HECHIZOS.md)); algunos cambios de maná de la escalera de daño salen de
ese plan y están marcados así.

> **D-432**: se sumaron los hechizos 103–120 y 129–152 (escalones de caza por clase, dos
> generales para después del 40 y uno de pelea por clase) con sus pergaminos 1719–1760; los
> cubren los tests nuevos de `auditoria_hechizos.rs` y `mejora_hechizos.rs`. Ver
> [PLAN-PROGRESION-LENTA.md](PLAN-PROGRESION-LENTA.md).

## Qué se miró en cada hechizo

- `ManaRequerido`, `StaRequerido`, `MinSkill`; pares mínimo/máximo (`MinHP/MaxHP`, maná, energía,
  hambre, sed, agilidad, fuerza, carisma, defensa); `Tipo` y `Target` coherentes; banderas
  (`SubeHP`, `Paraliza`, `Invoca`...); `WAV`, `FXgrh`/`Particle`, `PalabrasMagicas`; `Nombre` y
  `Desc` (que la descripción diga los números que el dato hace).
- Pergamino (`obj.dat`, `ObjType=24`, `HechizoIndex`): si existe, quién lo vende (NPCs.dat) y qué
  clases lo pueden usar (`CP`, leído como V0.9, `clases_prohibidas_v09`).
- Comparación con **CoverAO V0.9** (`Dat/hechizos.dat` del fuente, misma numeración en 1–98) y con
  **CoverAO Expansiones** (cliente: `Init/locale_spl_es.ind` trae, por hechizo, nombre,
  descripción, target, maná, energía y skill del servidor en producción). Expansiones no trae el
  daño (sólo lo que dice la descripción, que en V0.9 tampoco coincide con su dato: p. ej. Proyectil
  Mágico "2 a 7" con dato 10–15).
- Qué NPC tira cada hechizo (`LanzaSpells`/`SpN` de NPCs.dat).

## Regla que se siguió

1. **Maná, energía y skill**: donde V0.9 y Expansiones **coinciden entre sí** y nuestro dato no,
   se toma el de ellos (los dos son el mismo juego más adelante; nuestro `Servidor/` es otra rama).
   Las dos excepciones donde no coinciden (Lamento de la Banshee 1900 en Expansiones y en el
   nuestro / 3020 en V0.9; Intimidar al espíritu skill 35 en V0.9 y en el nuestro / 80 en
   Expansiones) se dejan como están.
2. **Daño y curación**: se dejan salvo que sean un error (mínimo = máximo donde V0.9 tiene rango) o
   rompan la curva (más daño o curación que hechizos de más skill y maná); ahí se usa el valor de
   V0.9 o, si el de V0.9 queda fuera de nuestra curva, uno entre los vecinos (se explica).
3. **Escalera de daño general** (los pergaminos de *Hechizos Generales*): el plan pide que cada
   escalón haga más daño, rinda más por punto de maná y alcance para 8 lanzamientos con el maná del
   nivel en que se compra. Esos maná salen del plan, no de V0.9.
4. **No se sube el 1 vs 1 del Mago**: ningún cambio sube el daño por lanzamiento que el Mago puede
   tirar contra un usuario en cada tramo; el escalón de nivel 30 (Ráfaga ígnea) pasa a ser sólo
   contra criaturas.

## Lo que estaba mal (y se corrigió)

| # | hechizo | antes | después | por qué |
|---|---|---|---|---|
| 2 | Proyectil mágico | maná **0**, skill 0, 10–30 | maná 6, skill 3, 2–7 | Costaba 0 y hacía más daño que Saeta ígnea (7–14, 20 de maná) y Proyectil eléctrico (14–22). V0.9/Expansiones: 12 de maná, skill 5, y su descripción dice 2–7 (el dato de V0.9, 10–15, también rompe la curva). Maná 6 = 8 lanzamientos con los 50 de un Clérigo/Druida/Bardo de nivel 1; skill 3 = tope de skill de nivel 1 (`LevelSkill`). Desc "Causa Un Daño Inmenso a la Criatura." → "Causa 2 a 7 puntos de daño a la víctima." |
| 6 | Saeta ígnea | 20 | 13 | Escalón de nivel 5 del plan (rinde 0,81 de daño por maná contra 0,75 del Proyectil). Pergamino 197 con `MinELV=5`. |
| 7 | Proyectil eléctrico | 35 | 21 | Escalón de nivel 9 (0,86). Pergamino 204 `MinELV=9`. |
| 92 | Misil mágico | 40 / energía 20 | 33 / 15 | Escalón de nivel 12 (0,91); con 20 de energía no se recuperaba entre lanzamientos a ese nivel. Pergamino 1169 `MinELV=12`. |
| 93 | Descarga eléctrica | 200 / skill 65 / energía 60 | 45 / 50 / 25 | Escalón de nivel 20 (1,0). Hasta acá no había nada entre skill 30 y 65 (niveles 12 a 26). El daño por lanzamiento (35–55) es el mismo de Corriente eléctrica, que es lo que el Mago ya tira desde nivel 30: no sube su 1 vs 1 en los niveles de la matriz. Pergamino 1170 `MinELV=20`. |
| 94 | Ráfaga ígnea | 700 / skill 100 / energía 150 / 55–55 / usuarios y NPC | 60 / 75 / 35 / 55–65 / **sólo criaturas** | Escalón de nivel 30, el hechizo de caza. 55–55 era un rango roto (V0.9: 55–65; skill 75 y energía 95 en V0.9 y Expansiones). `Target=2` para que el más eficiente no sirva contra usuarios (no sube el 1 vs 1 del Mago). Desc nueva. Pergamino 1178 `MinELV=30`. |
| 11 | Resucitar | 420 | 800 | V0.9 y Expansiones. |
| 22 | Desencantar | 1250, sin `WAV` | 900, `WAV=59` | V0.9 y Expansiones (no sonaba). |
| 32 | Sanar | energía 150 | 270 | V0.9 y Expansiones. |
| 62 | Detectar invisibilidad | 950 / 250 / **sin MinSkill** | 1800 / 300 / 95 | Se lanzaba con skill 0. V0.9 y Expansiones. Palabras mágicas de V0.9 ("Fant Visiblî"). |
| 99 | Remover Invisibilidad (Mago) | **sin MinSkill** | skill 95 | Mismo efecto que el 62; se deja más barato (950) como versión de clase del Mago. Palabras del 62. |
| 14 | Invisibilidad | sin palabras mágicas | "Invisibilidad" | V0.9. |
| 69 | Descarga flamígera | 1150 | 950 | V0.9 y Expansiones. Desc decía 80–120: ahora 50–90 (el dato). |
| 71 | Pregonar la palabra de Dios | 1400 / 150 / 80, **cura 150–200 en área** | 1000 / 350 / 70, cura 40–55 | Curaba en un diámetro de 5 el doble que Sanar a una persona (60–100 por 750). Curación de V0.9; maná, energía y skill de V0.9 y Expansiones. Desc 75–125 → 40–55. |
| 72 | Golpe certero | 1160 / 200 | 880 / 300 | Era una copia exacta de Poder divino (mismos números y palabras). V0.9 y Expansiones. |
| 73 | Poder divino | 1160 / 200 | 460 / 80 | Ídem. |
| 75 | Círculo curativo | 300 | 350 | V0.9 y Expansiones. |
| 76 | Semillas de fuego | 100–130 | 70–90 | Era el hechizo de más daño del juego con skill 85, más que Implosión (90) y Juicio final (90–95), que piden 100. V0.9 dice 60–70, pero toda la curva de V0.9 es ~20 % más baja que la nuestra: 70–90 la deja entre Apocalipsis (80–85, skill 80) e Implosión. Desc 85–120 → 70–90. |
| 77 | Rayo solar | 1350 | 700 | V0.9 y Expansiones (daño 50–100, como dice su descripción en Expansiones). |
| 84 | Lamento de las almas | 1250 / 100 / 85, Desc "Hechizo deshabilitado temporalmente." | 950 / 180 / 100 | V0.9 y Expansiones. Se vende (Bardo, NPC 157) y funciona: la Desc decía que no. Desc "Causa 50 a 90 puntos de daño a la víctima." |
| 86 | Asistencia divina | 500 | 880 | V0.9 y Expansiones. |
| 88 | Fuente de vida | 500 | 560 | V0.9 y Expansiones. Desc 75–100 → 70–90 (el dato). |
| 89 | Honor del Paladín | cura 100–140 | 40–60 | Curaba más que Sanar (60–100 por 750) por 500 de maná, además de subir fuerza y agilidad. V0.9. |
| 91 | Arma mágica | 500 | 9999 | Deshabilitado como en V0.9: `CreaTipo` no está implementado y el hechizo no hace nada; su Desc ya decía "deshabilitado" y su pergamino (1107) no se vende. |
| 51 | HechizoNPCC | sin `Target` | 3 | Hechizo de NPC (fuegos fatuos); el lanzamiento de NPC no mira el target, se completa por coherencia. |
| 25, 34, 52, 63, 87 | Apocalipsis, Implosión, Juicio final, Lamento de la Banshee, Castigo Divino | Desc con otros números | Desc con los del dato | Decían 50–90, 120–150, 150–180, 90–145 y 75–100 (los de otra versión); el daño real es 80–85, 90, 90–95, 75–90 y 50–70. |

## Revisado y se deja como está (con razón)

| # | hechizo | dato | por qué no se cambia |
|---|---|---|---|
| 8 / 97 | Bomba mágica | 8: 5–5 en área (pergamino 205); 97: 10–30, sin pergamino | Ya visto en D-263: V0.9 también hace 5 en el 8; el 97 es un duplicado sin pergamino ni NPC que lo use. |
| 23 | Corriente eléctrica | 20–70 (V0.9 20–55) | Es lo que dice la Desc en V0.9 y Expansiones; es el hechizo del Mago en el 1 vs 1 y no se toca (pedido del dueño). |
| 25 | Apocalipsis | 80–85 (V0.9 60–75) | Ya corregido el orden en D-343; dentro de la curva (área, skill 80, 950). |
| 34 / 52 | Implosión 90, Juicio final 90–95 | V0.9 70–80 y 85–100 | Tope de la curva, dentro de rango. |
| 54 | Resurrección (Clérigo) | 840 / 200 / 100 | V0.9 y Expansiones: 300 / 100 / 75, más barato que Resucitar (800) pese a resucitar con maná y energía llenos. Se deja más caro que Resucitar (mejor efecto, más costo). |
| 63 | Lamento de la Banshee | 1900, 75–90 | Expansiones 1900 (V0.9 3020): las fuentes no coinciden. |
| 67 | Curar heridas críticas (Clérigo) | 120 de maná, cura 30–60 | V0.9 y Expansiones: 620. Con 620 una curación de 30–60 rendiría la sexta parte que Curar heridas graves (40 por 15–25); la curación de Expansiones coincide con la nuestra. Es la curación de todos los días del Clérigo y el plan pide que no lo deje sin maná. |
| 70 | Aura sagrada | 720 / 250 / 85 | En V0.9 es otro efecto (`Tipo=10`, crea defensa); en el nuestro es fuerza y agilidad +12–16 como Inspiración (720/250/85). Se deja igual a Inspiración. |
| 82 | Intimidar al espíritu | skill 35 | Expansiones 80, V0.9 35. |
| 56 | Incinerar (Mago) | 15–20 a usuarios, 920 | En V0.9 quema por turnos (`Incinera=1`, no portado); acá es daño directo. Sin cambios hasta portar la quemadura. |
| 58 | Maldición | 1800, 33–45 | Igual a V0.9. |
| 90 | Prevención del mal | 9999, sin efectos | Deshabilitado (Desc lo dice; el pergamino 1106 no se vende). |
| 100, 101, 122–124 | Llamarada, Tempestad, Desolución, Azote Lóbrego, Azote | 700 de maná, sin pergamino | 100 y 101 son de NPC (Hechiceros de Fuego y Agua, D-263); 121–124 quedaron de eventos, sin pergamino ni NPC. |
| 125–128 | Hechizos de la guardia | 700, sin pergamino | Sólo los tiran los guardias (D-290). |
| 59, 61 | Llamado al familiar, Señal a tu mascota | 0 de maná | Gratis a propósito (V0.9 y Expansiones también 0; D-350). |
| 36, 37, 51, 98 | Hechizos de NPC | sin maná | Sólo NPCs; sin pergamino. |

Lista de los que pueden costar 0 (la usa el test): 36, 37, 51, 98 (sólo NPC), 59 y 61 (familiar).
Ningún otro hechizo que dañe, cure, cambie estados o invoque cuesta 0.

## Pergaminos

- Todos los pergaminos (`ObjType=24`) apuntan a un hechizo existente y con nombre.
- Duplicado: Semillas de Fuego tiene dos pergaminos, 677 (de la sección de Rinkel, `Crucial`,
  1 600 000 de oro, no se vende) y 1110 (Druida, NPC 104). Se deja.
- Sin pergamino a la venta: 59/61 (familiar, se dan solos), 1106 Prevención del mal y 1107 Arma
  mágica (deshabilitados), los de NPC y eventos.
- Vendedores: Hechizos Generales (NPC 51) y de Soporte (NPC 46) en todas las ciudades; de clase:
  Mago 47, Paladín 156, Clérigo 154, Druida 104, Bardo 157, Nigromante 61.
- `MinELV` nuevo en los pergaminos de la escalera: 197 (5), 204 (9), 1169 (12), 1170 (20),
  1178 (30).

## Visual y sonido

Sin `FXgrh` ni `Particle` (sólo suenan): 10, 11, 12, 16–21, 30, 31, 54, 78, 79, 95, 96. Es igual en
V0.9 (los buffs y las invocaciones no tienen efecto en V0.9 tampoco) y no se tocó. Sin sonido sólo
estaba Desencantar (arreglado). Sin palabras mágicas: las metamorfosis (como V0.9), los de NPC y
eventos, y 14/62/99 (arreglados).

Desde D-597 el cliente nuevo le da un efecto propio a casi todos, también a estos (`ao-client/assets/conjuros.txt`). El `.exe` viejo sigue como
dice arriba.

## Pruebas

`server-rs/crates/ao-server/tests/auditoria_hechizos.rs`:
- `ningun_hechizo_util_cuesta_cero`: ninguno que dañe, cure, cambie estados o invoque cuesta 0,
  salvo la lista de arriba; los de NPC de la lista no tienen pergamino.
- `minimos_no_mayores_que_maximos`: todos los pares mínimo/máximo.
- `pergaminos_apuntan_a_hechizos_existentes`: cada pergamino a un hechizo con nombre; todo hechizo
  que se vende tiene skill, maná, `Tipo` y `Target`; todo hechizo con nombre tiene `Target`.
- `escalera_de_dano_sube`: Proyectil mágico < Saeta ígnea < Proyectil eléctrico < Misil mágico <
  Descarga eléctrica < Ráfaga ígnea en skill, daño y maná, y cada uno rinde igual o más por maná.
- `plan_de_caza_alcanza_ocho_lanzamientos`: ver PLAN-HECHIZOS.md.

## Tabla completa

Negrita: valor cambiado (antes → después). "niv N" = `MinELV` del pergamino. Clases: las que pueden
usar el pergamino.

| # | hechizo | tipo | target | maná | energía | skill | daño/cura | pergamino: vendedor | clases |
|---|---|---|---|---|---|---|---|---|---|
| 1 | Curar veneno | estado | 1 | 10 | 1 | 8 |   | 200: Soporte | todas |
| 2 | Proyectil magico | HP/atrib | 3 | **0 → 6** | 2 | **0 → 3** | daño **10 → 2**–**30 → 7** | 199: Generales | todas |
| 3 | Curar heridas leves | HP/atrib | 3 | 10 | 3 | 10 | cura 1–5 | 201: Soporte | todas |
| 4 | Envenenar | estado | 3 | 20 | 4 | 20 |   | 202: Generales | todas |
| 5 | Curar heridas graves | HP/atrib | 3 | 40 | 5 | 35 | cura 15–25 | 203: Soporte | todas |
| 6 | Saeta ígnea | HP/atrib | 3 | **20 → 13** | 5 | 12 | daño 7–14 | 197 niv 5: Generales | todas |
| 7 | Proyectil eléctrico | HP/atrib | 3 | **35 → 21** | 7 | 22 | daño 14–22 | 204 niv 9: Generales | todas |
| 8 | Bomba mágica | HP/atrib | 3 | 50 | 20 | 38 | daño 5–5 | 205: Generales | todas |
| 9 | Paralizar | estado | 3 | 350 | 90 | 60 |   | 206: Soporte | todas |
| 10 | Remover paralisis | estado | 3 | 300 | 80 | 45 |   | 207: Soporte | todas |
| 11 | Resucitar | estado | 1 | **420 → 800** | 100 | 75 |   | 319: Soporte | todas |
| 12 | Grito de Igôr | HP/atrib | 1 | 360 | 40 | 55 |   | 363: Soporte | todas |
| 13 | Furia de Uhkrul | HP/atrib | 1 | 720 | 250 | 85 |   | 364: Soporte | todas |
| 14 | Invisibilidad | estado | 1 | 560 | 60 | 87 |   | 318: Soporte | todas |
| 15 | Tormenta de fuego | HP/atrib | 3 | 250 | 60 | 75 | daño 15–50 | 361: Generales | todas |
| 16 | Llamado musical | invoca | 4 | 460 | 35 | 50 |   | 394: Soporte | todas |
| 17 | Llamado a la naturaleza | invoca | 4 | 250 | 40 | 30 |   | 395: Soporte | todas |
| 18 | Celeridad | HP/atrib | 1 | 60 | 20 | 23 |   | 396: Soporte | todas |
| 19 | Torpeza | HP/atrib | 1 | 40 | 10 | 30 |   | 397: Generales | todas |
| 20 | Fuerza | HP/atrib | 1 | 75 | 25 | 35 |   | 470: Soporte | todas |
| 21 | Debilidad | HP/atrib | 1 | 50 | 15 | 35 |   | 471: Generales | todas |
| 22 | Desencantar | estado | 1 | **1250 → 900** | 180 | 100 |   | 589: Druida | Drui |
| 23 | Corriente eléctrica | HP/atrib | 3 | 300 | 70 | 75 | daño 20–70 | 531: Generales | todas |
| 24 | Inmovilizar | estado | 3 | 250 | 60 | 55 |   | 530: Soporte | todas |
| 25 | Apocalipsis | HP/atrib | 3 | 950 | 120 | 80 | daño 80–85 | 532: Mago/Nigromante | Mago,Nigr |
| 26 | Invocar elemental de fuego | invoca | 4 | 740 | 100 | 100 |   | 536: Soporte | todas |
| 27 | Invocar elemental de agua | invoca | 4 | 780 | 110 | 90 |   | 537: Soporte | todas |
| 28 | Invocar elemental de tierra | invoca | 4 | 800 | 100 | 100 |   | 538: Soporte | todas |
| 29 | Implorar ayuda | invoca | 4 | 2000 | 240 | 100 |   | 539: Mago/Nigromante | Mago,Nigr |
| 30 | Ceguera | estado | 1 | 300 | 60 | 50 |   | 541: Generales | todas |
| 31 | Estupidez | estado | 1 | 520 | 76 | 30 |   | 542: Generales | todas |
| 32 | Sanar | HP/atrib | 1 | 750 | **150 → 270** | 80 | cura 60–100 | 566: Clérigo | Cler |
| 33 | Desatar la ira | HP/atrib | 1 | 1440 | 250 | 90 |   | 567: Generales | todas |
| 34 | Implosión | HP/atrib | 3 | 1400 | 120 | 100 | daño 90–90 | 568: Mago/Nigromante | Cler,Mago,Bard,Drui,Nigr |
| 35 | Lluvia de Mosquitos | estado | 1 | 2600 | 300 | 100 |   | 570: Mago/Nigromante | Mago,Nigr |
| 36 | Hechizo de NPC | HP/atrib | 3 | — | — | — | daño 30–50 | sin pergamino (NPC: Draco, Dragón Legendario, Elemental de fuego, Gran Dragón Ne) |  |
| 37 | HechizoNPCB | HP/atrib | 3 | — | — | — | daño 90–120 | sin pergamino (NPC: Arquero Pirata, Torre Imperial) |  |
| 38 | Metamorfosis: Gólem | estado | 1 | 1000 | 200 | 100 |   | 587: Druida | Drui |
| 39 | Metamorfosis: Dragón | estado | 1 | 1300 | 250 | 100 |   | 588: Druida | Drui |
| 40 | Metamorfosis: Lobo | estado | 1 | 100 | 20 | 15 |   | 580: Druida | Drui |
| 41 | Metamorfosis: Ogro | estado | 1 | 600 | 40 | 70 |   | 585: Druida | Drui |
| 42 | Metamorfosis: Jabalí | estado | 1 | 100 | 30 | 15 |   | 591: Druida | Drui |
| 43 | Metamorfosis: Árbol | estado | 1 | 900 | 100 | 90 |   | 586: Druida | Drui |
| 44 | Metamorfosis: Oso Pardo | estado | 1 | 200 | 40 | 20 |   | 581: Druida | Drui |
| 45 | Metamorfosis: Tortuga | estado | 1 | 200 | 40 | 30 |   | 582: Druida | Drui |
| 46 | Metamorfosis: Araña | estado | 1 | 300 | 60 | 50 |   | 583: Druida | Drui |
| 47 | Metamorfosis: Demonio | estado | 1 | 600 | 70 | 70 |   | 584: Druida | Drui |
| 48 | Metamorfosis: Serpiente | estado | 1 | 50 | 10 | 5 |   | 579: Druida | Drui |
| 49 | Metamorfosis: Murciélago | estado | 1 | 50 | 10 | 5 |   | 578: Druida | Drui |
| 50 | Metamorfosis: Tigre | estado | 1 | 100 | 30 | 15 |   | 590: Druida | Drui |
| 51 | HechizoNPCC | HP/atrib | **— → 3** | — | — | — | daño 60–100 | sin pergamino (NPC: Alma de Morgolock, Fuego Fatuo, Fuego fatuo) |  |
| 52 | Juicio final | HP/atrib | 3 | 1800 | 250 | 100 | daño 90–95 | 647: Mago/Nigromante | Mago,Nigr |
| 53 | Portal planar | portal | 4 | 2300 | 300 | 100 |   | 665: Mago/Nigromante | Mago,Nigr |
| 54 | Resurrección | estado | 1 | 840 | 200 | 100 |   | 757: Clérigo | Cler |
| 55 | Materializar: Comida | materializa | 4 | 500 | 120 | 90 |   | 758: Mago | Mago |
| 56 | Incinerar | HP/atrib | 1 | 920 | 100 | 90 | daño 15–20 | 759: Mago | Mago |
| 57 | Tormenta ácida | HP/atrib | 3 | 400 | 100 | 80 | daño 20–70 | 760: Generales | todas |
| 58 | Maldición | HP/atrib | 3 | 1800 | 10 | 55 | daño 33–45 | 761: Generales | todas |
| 59 | Llamado al familiar | familiar | 4 | 0 | 0 | 0 |   | sin pergamino |  |
| 60 | Materializar: Bebida | materializa | 4 | 500 | 120 | 90 |   | 871: Mago | Mago |
| 61 | Señal a tu mascota | familiar | 4 | 0 | 0 | 0 |   | sin pergamino (NPC: Dark Greco) |  |
| 62 | Detectar invisibilidad | estado | 4 | **950 → 1800** | **250 → 300** | **— → 95** |   | 1153: Soporte | todas |
| 63 | Lamento de la Banshee | HP/atrib | 3 | 1900 | 300 | 100 | daño 75–90 | 1151: Mago | Mago |
| 64 | Veneno crítico | estado | 3 | 250 | 90 | 60 |   | 1152: Generales | todas |
| 65 | Tornado | estado | 4 | 1400 | 300 | 100 |   | 1150: Druida | Drui |
| 66 | Terror 'Rey Dragón | combinado | 1 | 1440 | 100 | 90 |   | sin pergamino (NPC: Rey Dragón) |  |
| 67 | Curar heridas críticas | HP/atrib | 3 | 120 | 80 | 65 | cura 30–60 | 1117: Clérigo | Cler |
| 68 | Palabra sagrada | estado | 3 | 900 | 80 | 62 |   | 1113: Clérigo | Cler |
| 69 | Descarga flamígera | HP/atrib | 3 | **1150 → 950** | 75 | 90 | daño 50–90 | 1114: Clérigo | Cler |
| 70 | Aura sagrada | HP/atrib | 1 | 720 | 250 | 85 |   | 1115: Clérigo | Cler |
| 71 | Pregonar la palabra de Dios | HP/atrib | 1 | **1400 → 1000** | **150 → 350** | **80 → 70** | cura **150 → 40**–**200 → 55** | 1116: Clérigo | Cler |
| 72 | Golpe certero | HP/atrib | 1 | **1160 → 880** | **200 → 300** | 90 | cura 15–15 | 1171: Clérigo | Cler |
| 73 | Poder divino | HP/atrib | 1 | **1160 → 460** | **200 → 80** | 90 | cura 15–15 | 1118: Clérigo | Cler |
| 74 | Animar a la naturaleza | invoca | 4 | 1000 | — | 70 |   | 1108: Druida | Drui |
| 75 | Círculo curativo | HP/atrib | 1 | **300 → 350** | 90 | 45 | cura 25–35 | 1109: Druida | Drui |
| 76 | Semillas de fuego | HP/atrib | 3 | 1250 | 100 | 85 | daño **100 → 70**–**130 → 90** | 677: no se vende; 1110: Druida | Drui |
| 77 | Rayo solar | HP/atrib | 3 | **1350 → 700** | 125 | 100 | daño 50–100 | 1111: Druida | Drui |
| 78 | Terremoto | HP/atrib | 4 | 1180 | 200 | 95 | daño 50–75 | 1112: Druida | Drui |
| 79 | Resucitar familiar o mascota | estado | 1 | 600 | 120 | 70 |   | 1168: Druida | Drui |
| 80 | Sirviente invisible | invoca | 4 | 250 | 250 | 82 |   | 1119: Bardo | Bard |
| 81 | Mirada penetrante | estado | 3 | 200 | 120 | 45 |   | 1120: Bardo | Bard |
| 82 | Intimidar al espíritu | HP/atrib | 1 | 75 | 25 | 35 |   | 1121: Bardo | Bard |
| 83 | Cobijo seguro de Leomundo | HP/atrib | 1 | 360 | 40 | 55 |   | 1122: Bardo | Bard |
| 84 | Lamento de las almas | HP/atrib | 3 | **1250 → 950** | **100 → 180** | **85 → 100** | daño 50–90 | 1123: Bardo | Bard |
| 85 | Inspiracion | HP/atrib | 1 | 720 | 250 | 85 |   | 1124: Bardo | Bard |
| 86 | Asistencia divina | invoca | 4 | **500 → 880** | 250 | 75 |   | 1102: Paladín | Pala |
| 87 | Castigo Divino | HP/atrib | 3 | 570 | 300 | 80 | daño 50–70 | 1103: Paladín | Pala |
| 88 | Fuente de vida | HP/atrib | 3 | **500 → 560** | 150 | 60 | cura 70–90 | 1104: Paladín | Pala |
| 89 | Honor del Paladín | HP/atrib | 1 | 500 | 300 | 100 | cura **100 → 40**–**140 → 60** | 1105: Paladín | Pala |
| 90 | Prevención del mal | estado | 1 | 9999 | 200 | 50 |   | 1106: no se vende | Pala |
| 91 | Arma mágica | HP/atrib | 1 | **500 → 9999** | 200 | 87 |   | 1107: no se vende | Pala |
| 92 | Misil mágico | HP/atrib | 3 | **40 → 33** | **20 → 15** | 30 | daño 25–35 | 1169 niv 12: Generales | todas |
| 93 | Descarga eléctrica | HP/atrib | 3 | **200 → 45** | **60 → 25** | **65 → 50** | daño 35–55 | 1170 niv 20: Generales | todas |
| 94 | Ráfaga ígnea | HP/atrib | **3 → 2** | **700 → 60** | **150 → 35** | **100 → 75** | daño 55–**55 → 65** | 1178 niv 30: Generales | todas |
| 95 | Invocar esqueletos | invoca | 4 | 150 | 20 | 20 |   | 1173: Nigromante | Nigr |
| 96 | Invocar zombies | invoca | 4 | 250 | 40 | 30 |   | 1172: Nigromante | Nigr |
| 97 | Bomba mágica | HP/atrib | 4 | 50 | 20 | 38 | daño 10–30 | sin pergamino |  |
| 98 | Hechizo de la vaca loca | HP/atrib | 3 | — | — | — | daño 80–110 | sin pergamino |  |
| 99 | Remover Invisibilidad | estado | 4 | 950 | 250 | **— → 95** |   | 1282: Mago | Mago |
| 100 | Llamarada | HP/atrib | 3 | 700 | 150 | 100 | daño 100–100 | sin pergamino (NPC: Hechicero de Fuego) |  |
| 101 | Tempestad | HP/atrib | 3 | 700 | 150 | 100 | daño 100–100 | sin pergamino (NPC: Hechicero de Agua) |  |
| 102 | *(sin sección: lugar libre)* | | | | | | | | | |
| 103 | *(sin sección: lugar libre)* | | | | | | | | | |
| 104 | *(sin sección: lugar libre)* | | | | | | | | | |
| 105 | *(sin sección: lugar libre)* | | | | | | | | | |
| 106 | *(sin sección: lugar libre)* | | | | | | | | | |
| 107 | *(sin sección: lugar libre)* | | | | | | | | | |
| 108 | *(sin sección: lugar libre)* | | | | | | | | | |
| 109 | *(sin sección: lugar libre)* | | | | | | | | | |
| 110 | *(sin sección: lugar libre)* | | | | | | | | | |
| 111 | *(sin sección: lugar libre)* | | | | | | | | | |
| 112 | *(sin sección: lugar libre)* | | | | | | | | | |
| 113 | *(sin sección: lugar libre)* | | | | | | | | | |
| 114 | *(sin sección: lugar libre)* | | | | | | | | | |
| 115 | *(sin sección: lugar libre)* | | | | | | | | | |
| 116 | *(sin sección: lugar libre)* | | | | | | | | | |
| 117 | *(sin sección: lugar libre)* | | | | | | | | | |
| 118 | *(sin sección: lugar libre)* | | | | | | | | | |
| 119 | *(sin sección: lugar libre)* | | | | | | | | | |
| 120 | *(sin sección: lugar libre)* | | | | | | | | | |
| 121 | Campeon De Eventos | HP/atrib | 1 | 720 | 250 | 85 |   | sin pergamino |  |
| 122 | Desolucion | HP/atrib | 3 | 700 | 150 | 100 | daño 100–100 | sin pergamino |  |
| 123 | Azote Lóbrego | HP/atrib | 3 | 700 | 150 | 100 | daño 100–100 | sin pergamino |  |
| 124 | Azote | HP/atrib | 3 | 700 | 150 | 100 | daño 105–120 | sin pergamino |  |
| 125 | Castigo de la Guardia | HP/atrib | 3 | 700 | 150 | 100 | daño 55–70 | sin pergamino (NPC: Clérigo de la Milicia, Clérigo de la Sagrada Orden, Clérigo ) |  |
| 126 | Flecha de la Guardia | HP/atrib | 3 | 700 | 150 | 100 | daño 45–60 | sin pergamino (NPC: Cazador de la Milicia, Cazador de la Sagrada Orden, Cazador ) |  |
| 127 | Descarga de la Guardia | HP/atrib | 3 | 700 | 150 | 100 | daño 65–80 | sin pergamino (NPC: Mago de la Milicia, Mago de la Sagrada Orden, Mago del Caos) |  |
| 128 | Ira de la Naturaleza | HP/atrib | 3 | 700 | 150 | 100 | daño 60–75 | sin pergamino (NPC: Druida de la Milicia, Druida de la Sagrada Orden, Druida del) |  |
