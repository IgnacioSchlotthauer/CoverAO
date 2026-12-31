# Plan de hechizos por clase y nivel (PLAN-COMBATE 2.2, D-360)

Pedido del dueño del juego (16/12/2026): que cada tantos niveles haya que comprar un hechizo nuevo
que pegue más y rinda mejor; separar los hechizos para pelear contra usuarios (PvP: mucho daño,
pueden vaciar el maná) de los de cazar criaturas (PvE: rinden, no dejan sin maná ni energía);
el costo de maná pensado según el maná de cada clase. No se sube el 1 vs 1 del Mago.

Los cambios de datos de este plan están en [AUDITORIA-HECHIZOS.md](AUDITORIA-HECHIZOS.md)
(`datos-editados/Dat/Hechizos.dat` y `MinELV` de 5 pergaminos en `obj.dat`). La tabla de abajo
está hecha para unirla con [PLAN-EQUIPAMIENTO.md](PLAN-EQUIPAMIENTO.md): una fila por clase y
tramo de nivel.

> **D-432 (progresión lenta)**: entre el 12 y el 40 había sólo 4 mejoras de hechizo de caza.
> Ahora cada clase con maná tiene un escalón de caza cada 3–5 niveles de 1 a 50 (hechizos de clase
> a los 16, 24, 27, 34 y 38; Paladín y Asesino a los 16, 25, 35 y 40; generales a los 43 y 47),
> uno de pelea por clase (25–34) y la clave nueva `Reemplaza=` para que el escalón nuevo ocupe el
> lugar del viejo. Tablas y reglas en [PLAN-PROGRESION-LENTA.md](PLAN-PROGRESION-LENTA.md); las
> tablas por clase de abajo son las de antes de D-432 (las vigentes están en
> [PROGRESION-CLASES.md](PROGRESION-CLASES.md)).

> **D-615 (29/12/2026)**: los hechizos de caza desde el 16 gastan mucho más maná, según la reserva de cada
> clase (el Mago, de 50 a 450). Los costos de las tablas de abajo son los de antes; los vigentes están en
> [PLAN-PROGRESION-LENTA.md](PLAN-PROGRESION-LENTA.md).

## Números de base (del servidor)

- **Maná máximo** (Inteligencia 18; humano): al crear, Mago `3 × Int` = 54, Clérigo, Druida,
  Bardo, Asesino y Nigromante 50, Paladín 0 (`ConnectNewUser`, tcp.rs). Por nivel
  (`aumentos_clase`, Modulo_UsUaRiOs.bas:448-523): Mago `2,7 × Int` = 49, Nigromante 2,4 × Int =
  43, Druida 2,2 × Int = 40, Clérigo y Bardo 2 × Int = 36, Paladín Int = 18, Asesino 0,95 × Int = 17.
  Guerrero, Cazador, Gladiador, Mercenario, Ladrón y los trabajadores no ganan maná: **no lanzan
  hechizos** (el Cazador tampoco). Desde D-627 usan habilidades, que no piden maná.
- **Skill de Magia**: el tope por nivel (`LevelSkill`) es 3 en nivel 1, 13 en 5, 23 en 9, 30 en 12,
  50 en 20, 75 en 30, 87 en 35 y 100 desde 40. El plan supone el skill en el tope.
- **Daño**: el del hechizo más `3 × nivel` % contra criaturas (−20 % sin arma, −10 % con arma sin
  bonus de báculo) y `2 × nivel` % contra usuarios, antes de la defensa mágica
  (`dano_mas_nivel`, modHechizos.bas:1131/1471). La tabla muestra contra criaturas sin arma.
- **Recuperar maná**: meditando, 20 % del máximo cada 540 ms después de empezar
  (`DoMeditar`, `PorcentajeRecuperoMana=20` de Balance.dat): de vacío a lleno en ~3 s. La columna
  "recupera 8" es el tiempo de meditación para recuperar lo que gastan 8 lanzamientos. Un golpe de
  criatura puede cortar la meditación.
- **Energía**: sin descansar, `RandomNumber(1, 5 % del máximo)` cada 440 ms (`RecStamina`,
  `StaminaIntervaloSinDescansar=10`); energía máxima 40 al crear (la tirada más baja) + 15 por
  nivel (14 el Mago). Los hechizos de caza piden a lo sumo lo que se recupera entre dos
  lanzamientos (1,4 s, `IntervaloLanzaHechizo`): se puede cazar sin cansarse.

## Los dos roles

- **Para cazar (PvE)**: la escalera de *Hechizos Generales* (NPC 51, en todas las ciudades). Cada
  escalón pide más skill, hace más daño, cuesta más y rinde más por punto de maná; alcanza para 8 o
  más lanzamientos con el maná lleno al nivel en que se compra (lo prueba un test), y el pergamino
  pide ese nivel (`MinELV`):

  | nivel | hechizo | pergamino | skill | maná | energía | daño | daño/maná | precio |
  |---|---|---|---|---|---|---|---|---|
  | 1 | Proyectil mágico (2) | 199 (el Mago nace con él) | 3 | 6 | 2 | 2–7 | 0,75 | 0 |
  | 5 | Saeta ígnea (6) | 197 | 12 | 13 | 5 | 7–14 | 0,81 | 2 300 |
  | 9 | Proyectil eléctrico (7) | 204 | 22 | 21 | 7 | 14–22 | 0,86 | 3 200 |
  | 12 | Misil mágico (92) | 1169 | 30 | 33 | 15 | 25–35 | 0,91 | 5 000 |
  | 20 | Descarga eléctrica (93) | 1170 | 50 | 45 | 25 | 35–55 | 1,00 | 500 000 |
  | 30 | Ráfaga ígnea (94), **sólo criaturas** | 1178 | 75 | 60 | 35 | 55–65 | 1,00 | 950 000 |

  Las clases con poco maná (Paladín, Asesino) entran a cada escalón unos niveles después (ver la
  tabla). Para grupos de criaturas: Tormenta de fuego (área, skill 75, 250), Corriente eléctrica
  (área, 75, 300) y Tormenta ácida (área y veneno, 80, 400), en el mismo vendedor.
- **Para pelear (PvP)**: hasta nivel 29 los mismos de la escalera (Ráfaga ígnea no sirve contra
  usuarios); desde 30 Corriente eléctrica y los de clase, que pegan más por lanzamiento y vacían el
  maná en 1–4 lanzamientos: Apocalipsis (skill 80, Mago y Nigromante), Semillas de fuego (85,
  Druida), Lamento de las almas (100, Bardo), Castigo Divino (80, Paladín), Descarga flamígera (90,
  Clérigo), Implosión (100, Clérigo, Mago, Bardo, Druida, Nigromante), Juicio final (100, Mago y
  Nigromante), Rayo solar (100, Druida; ciega). Los de control (Paralizar 60, Inmovilizar 55,
  Ceguera, Estupidez, Mirada penetrante del Bardo, Palabra sagrada del Clérigo) están en Soporte y
  en los de clase; no hacen daño y no entran en la tabla.
- **Por qué Ráfaga ígnea es sólo contra criaturas**: es la más eficiente; si sirviera contra
  usuarios, el Mago de nivel 30 pegaría 55–65 por 60 de maná en vez de 20–70 por 300 (subiría su
  1 vs 1). Contra usuarios el daño por lanzamiento de la escalera nunca pasa el de Corriente
  eléctrica (lo que el Mago ya tiraba en la matriz).

## Por clase

Niveles de compra reales (D-390): el primer nivel en que la clase tiene el skill de Magia, el
nivel del pergamino y el maná para al menos un lanzamiento, según el servidor
([PROGRESION-CLASES.md](PROGRESION-CLASES.md), generada de los datos).

- **Mago** (más maná): escalera completa desde nivel 1; 9 lanzamientos de caza en nivel 1 y 17–40 desde nivel 5. PvP: Corriente
  eléctrica (30), Apocalipsis (32, skill 80), Juicio final e Implosión (40). Exclusivos: Lamento de la Banshee
  (40), Incinerar (36), Remover invisibilidad (38), materializar. Lluvia de mosquitos y Portal
  planar desde 43 (2100 de maná, D-390).
- **Nigromante**: como el Mago con algo menos de maná (8 en nivel 1, 15–35 después). PvP: Corriente (30),
  Apocalipsis (32), Implosión (40) y Juicio final (42, por maná); invoca esqueletos (8) y zombies
  (12). Lluvia de mosquitos y Portal planar a 49.
- **Druida**: escalera completa (8 en nivel 1, 14–33 después). PvP: Corriente (30), Semillas de fuego (34,
  Hechizos de Druida, D-390), Implosión (40); Rayo solar y Terremoto (38) como alternativas.
  Metamorfosis y curación en área.
- **Clérigo** y **Bardo** (36 de maná por nivel): escalera completa (8 en nivel 1, 13–30 después). PvP: Corriente (30),
  Implosión (40, en su vendedor de clase desde D-390); el Clérigo además Descarga flamígera (36), el
  Bardo Lamento de las almas (40).
- **Paladín** (Int de maná por nivel, empieza en 50 desde D-618): Proyectil y Curar veneno en nivel 1,
  y cada escalón 2–4 niveles después que los demás (Saeta 7, Proyectil eléctrico 11, Misil 16,
  Descarga 21, Ráfaga 30). PvP: Castigo Divino desde 33 (Fuente de Vida también 33, Asistencia
  Divina 50). Con Inteligencia 10 el maná es poco más de la mitad: un escalón más abajo.
- **Asesino** (17 por nivel): escalera con 8–14 lanzamientos; Saeta desde 5, Proyectil
  eléctrico de 9, Misil desde 14, Descarga 20. PvP: Corriente eléctrica desde 30 (1–2 lanzamientos).
- **Hechizos que ninguna clase podía pagar** (D-390): Lluvia de mosquitos (2600 → 2100 de maná) y
  Portal planar (2300 → 2100) bajan para que el Mago los use desde 43 y el Nigromante a 49 (maná
  máximo del Nigromante a 50 con Int 18: 2157). Desatar la ira, Maldición y Detectar invisibilidad
  dejan de permitir Paladín y Asesino (maná máximo a 50: 882 y 883, contra 1440–1800 de esos
  hechizos): ahora son sólo de las clases de maná. Prevención del mal y Arma mágica están
  deshabilitados en `Hechizos.dat` desde V0.9 ("Hechizo deshabilitado temporalmente", 9999 de maná; Arma mágica usa `CreaTipo`, que no está programado): no se venden.
- **Guerrero, Cazador, Gladiador, Mercenario y Ladrón**: sin maná; habilidades desde el 16 (D-627).
- **Trabajadores**: sin maná, sin hechizos.

## Tabla por clase y nivel

Una fila por clase y tramo (niveles 1, 5, 9, 12, 15 y cada 5 hasta 50). "lanzamientos" =
maná máximo / maná del hechizo. Daño "vs criatura" y "vs usuario" = promedio con el bonus de
nivel (criatura sin arma). PvP = el de más daño por lanzamiento que la clase puede tener a ese
nivel (sin contar el de caza). Inteligencia 18.

| clase | nivel | maná máx | skill magia | energía máx | PvE (criaturas) | maná | daño base | daño vs criatura | lanzamientos | recupera 8 (s) | energía/lanz. | PvP (usuarios) | maná | daño base | daño vs usuario | lanzamientos |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Mago | 1 | 54 | 3 | 40 | Proyectil magico (2) | 6 | 2–7 | 4 | 9 | 2.7 | 2 | Proyectil magico (2) | 6 | 2–7 | 5 | 9 |
| Mago | 5 | 250 | 13 | 96 | Saeta ígnea (6) | 13 | 7–14 | 10 | 19 | 1.6 | 5 | Saeta ígnea (6) | 13 | 7–14 | 12 | 19 |
| Mago | 9 | 446 | 23 | 152 | Proyectil eléctrico (7) | 21 | 14–22 | 18 | 21 | 1.1 | 7 | Proyectil eléctrico (7) | 21 | 14–22 | 21 | 21 |
| Mago | 12 | 593 | 30 | 194 | Misil mágico (92) | 33 | 25–35 | 33 | 17 | 1.6 | 15 | Misil mágico (92) | 33 | 25–35 | 37 | 17 |
| Mago | 15 | 740 | 37 | 236 | Misil mágico (92) | 33 | 25–35 | 35 | 22 | 1.1 | 15 | Misil mágico (92) | 33 | 25–35 | 39 | 22 |
| Mago | 20 | 985 | 50 | 306 | Descarga eléctrica (93) | 45 | 35–55 | 58 | 21 | 1.1 | 25 | Descarga eléctrica (93) | 45 | 35–55 | 63 | 21 |
| Mago | 25 | 1230 | 63 | 376 | Descarga eléctrica (93) | 45 | 35–55 | 63 | 27 | 1.1 | 25 | Descarga eléctrica (93) | 45 | 35–55 | 68 | 27 |
| Mago | 30 | 1475 | 75 | 446 | Ráfaga ígnea (94) | 60 | 55–65 | 91 | 24 | 1.1 | 35 | Corriente eléctrica (23) (área) | 300 | 20–70 | 72 | 4 |
| Mago | 35 | 1720 | 87 | 516 | Ráfaga ígnea (94) | 60 | 55–65 | 98 | 28 | 1.1 | 35 | Apocalipsis (25) (área) | 950 | 80–85 | 140 | 1 |
| Mago | 40 | 1965 | 100 | 586 | Ráfaga ígnea (94) | 60 | 55–65 | 106 | 32 | 1.1 | 35 | Juicio final (52) | 1800 | 90–95 | 166 | 1 |
| Mago | 45 | 2210 | 100 | 656 | Ráfaga ígnea (94) | 60 | 55–65 | 113 | 36 | 1.1 | 35 | Juicio final (52) | 1800 | 90–95 | 176 | 1 |
| Mago | 50 | 2455 | 100 | 726 | Ráfaga ígnea (94) | 60 | 55–65 | 120 | 40 | 0.5 | 35 | Juicio final (52) | 1800 | 90–95 | 185 | 1 |
| Clérigo | 1 | 50 | 3 | 40 | Proyectil magico (2) | 6 | 2–7 | 4 | 8 | 2.7 | 2 | Proyectil magico (2) | 6 | 2–7 | 5 | 8 |
| Clérigo | 5 | 194 | 13 | 100 | Saeta ígnea (6) | 13 | 7–14 | 10 | 14 | 1.6 | 5 | Saeta ígnea (6) | 13 | 7–14 | 12 | 14 |
| Clérigo | 9 | 338 | 23 | 160 | Proyectil eléctrico (7) | 21 | 14–22 | 18 | 16 | 1.6 | 7 | Proyectil eléctrico (7) | 21 | 14–22 | 21 | 16 |
| Clérigo | 12 | 446 | 30 | 205 | Misil mágico (92) | 33 | 25–35 | 33 | 13 | 1.6 | 15 | Misil mágico (92) | 33 | 25–35 | 37 | 13 |
| Clérigo | 15 | 554 | 37 | 250 | Misil mágico (92) | 33 | 25–35 | 35 | 16 | 1.6 | 15 | Misil mágico (92) | 33 | 25–35 | 39 | 16 |
| Clérigo | 20 | 734 | 50 | 325 | Descarga eléctrica (93) | 45 | 35–55 | 58 | 16 | 1.6 | 25 | Descarga eléctrica (93) | 45 | 35–55 | 63 | 16 |
| Clérigo | 25 | 914 | 63 | 400 | Descarga eléctrica (93) | 45 | 35–55 | 63 | 20 | 1.1 | 25 | Descarga eléctrica (93) | 45 | 35–55 | 68 | 20 |
| Clérigo | 30 | 1094 | 75 | 475 | Ráfaga ígnea (94) | 60 | 55–65 | 91 | 18 | 1.6 | 35 | Corriente eléctrica (23) (área) | 300 | 20–70 | 72 | 3 |
| Clérigo | 35 | 1274 | 87 | 550 | Ráfaga ígnea (94) | 60 | 55–65 | 98 | 21 | 1.1 | 35 | Corriente eléctrica (23) (área) | 300 | 20–70 | 76 | 4 |
| Clérigo | 40 | 1454 | 100 | 625 | Ráfaga ígnea (94) | 60 | 55–65 | 106 | 24 | 1.1 | 35 | Implosión (34) | 1400 | 90–90 | 162 | 1 |
| Clérigo | 45 | 1634 | 100 | 700 | Ráfaga ígnea (94) | 60 | 55–65 | 113 | 27 | 1.1 | 35 | Implosión (34) | 1400 | 90–90 | 171 | 1 |
| Clérigo | 50 | 1814 | 100 | 775 | Ráfaga ígnea (94) | 60 | 55–65 | 120 | 30 | 1.1 | 35 | Implosión (34) | 1400 | 90–90 | 180 | 1 |
| Druida | 1 | 50 | 3 | 40 | Proyectil magico (2) | 6 | 2–7 | 4 | 8 | 2.7 | 2 | Proyectil magico (2) | 6 | 2–7 | 5 | 8 |
| Druida | 5 | 210 | 13 | 100 | Saeta ígnea (6) | 13 | 7–14 | 10 | 16 | 1.6 | 5 | Saeta ígnea (6) | 13 | 7–14 | 12 | 16 |
| Druida | 9 | 370 | 23 | 160 | Proyectil eléctrico (7) | 21 | 14–22 | 18 | 17 | 1.6 | 7 | Proyectil eléctrico (7) | 21 | 14–22 | 21 | 17 |
| Druida | 12 | 490 | 30 | 205 | Misil mágico (92) | 33 | 25–35 | 33 | 14 | 1.6 | 15 | Misil mágico (92) | 33 | 25–35 | 37 | 14 |
| Druida | 15 | 610 | 37 | 250 | Misil mágico (92) | 33 | 25–35 | 35 | 18 | 1.6 | 15 | Misil mágico (92) | 33 | 25–35 | 39 | 18 |
| Druida | 20 | 810 | 50 | 325 | Descarga eléctrica (93) | 45 | 35–55 | 58 | 18 | 1.6 | 25 | Descarga eléctrica (93) | 45 | 35–55 | 63 | 18 |
| Druida | 25 | 1010 | 63 | 400 | Descarga eléctrica (93) | 45 | 35–55 | 63 | 22 | 1.1 | 25 | Descarga eléctrica (93) | 45 | 35–55 | 68 | 22 |
| Druida | 30 | 1210 | 75 | 475 | Ráfaga ígnea (94) | 60 | 55–65 | 91 | 20 | 1.1 | 35 | Corriente eléctrica (23) (área) | 300 | 20–70 | 72 | 4 |
| Druida | 35 | 1410 | 87 | 550 | Ráfaga ígnea (94) | 60 | 55–65 | 98 | 23 | 1.1 | 35 | Semillas de fuego (76) | 1250 | 70–90 | 136 | 1 |
| Druida | 40 | 1610 | 100 | 625 | Ráfaga ígnea (94) | 60 | 55–65 | 106 | 26 | 1.1 | 35 | Implosión (34) | 1400 | 90–90 | 162 | 1 |
| Druida | 45 | 1810 | 100 | 700 | Ráfaga ígnea (94) | 60 | 55–65 | 113 | 30 | 1.1 | 35 | Implosión (34) | 1400 | 90–90 | 171 | 1 |
| Druida | 50 | 2010 | 100 | 775 | Ráfaga ígnea (94) | 60 | 55–65 | 120 | 33 | 1.1 | 35 | Implosión (34) | 1400 | 90–90 | 180 | 1 |
| Bardo | 1 | 50 | 3 | 40 | Proyectil magico (2) | 6 | 2–7 | 4 | 8 | 2.7 | 2 | Proyectil magico (2) | 6 | 2–7 | 5 | 8 |
| Bardo | 5 | 194 | 13 | 100 | Saeta ígnea (6) | 13 | 7–14 | 10 | 14 | 1.6 | 5 | Saeta ígnea (6) | 13 | 7–14 | 12 | 14 |
| Bardo | 9 | 338 | 23 | 160 | Proyectil eléctrico (7) | 21 | 14–22 | 18 | 16 | 1.6 | 7 | Proyectil eléctrico (7) | 21 | 14–22 | 21 | 16 |
| Bardo | 12 | 446 | 30 | 205 | Misil mágico (92) | 33 | 25–35 | 33 | 13 | 1.6 | 15 | Misil mágico (92) | 33 | 25–35 | 37 | 13 |
| Bardo | 15 | 554 | 37 | 250 | Misil mágico (92) | 33 | 25–35 | 35 | 16 | 1.6 | 15 | Misil mágico (92) | 33 | 25–35 | 39 | 16 |
| Bardo | 20 | 734 | 50 | 325 | Descarga eléctrica (93) | 45 | 35–55 | 58 | 16 | 1.6 | 25 | Descarga eléctrica (93) | 45 | 35–55 | 63 | 16 |
| Bardo | 25 | 914 | 63 | 400 | Descarga eléctrica (93) | 45 | 35–55 | 63 | 20 | 1.1 | 25 | Descarga eléctrica (93) | 45 | 35–55 | 68 | 20 |
| Bardo | 30 | 1094 | 75 | 475 | Ráfaga ígnea (94) | 60 | 55–65 | 91 | 18 | 1.6 | 35 | Corriente eléctrica (23) (área) | 300 | 20–70 | 72 | 3 |
| Bardo | 35 | 1274 | 87 | 550 | Ráfaga ígnea (94) | 60 | 55–65 | 98 | 21 | 1.1 | 35 | Corriente eléctrica (23) (área) | 300 | 20–70 | 76 | 4 |
| Bardo | 40 | 1454 | 100 | 625 | Ráfaga ígnea (94) | 60 | 55–65 | 106 | 24 | 1.1 | 35 | Implosión (34) | 1400 | 90–90 | 162 | 1 |
| Bardo | 45 | 1634 | 100 | 700 | Ráfaga ígnea (94) | 60 | 55–65 | 113 | 27 | 1.1 | 35 | Implosión (34) | 1400 | 90–90 | 171 | 1 |
| Bardo | 50 | 1814 | 100 | 775 | Ráfaga ígnea (94) | 60 | 55–65 | 120 | 30 | 1.1 | 35 | Implosión (34) | 1400 | 90–90 | 180 | 1 |
| Nigromante | 1 | 50 | 3 | 40 | Proyectil magico (2) | 6 | 2–7 | 4 | 8 | 2.7 | 2 | Proyectil magico (2) | 6 | 2–7 | 5 | 8 |
| Nigromante | 5 | 222 | 13 | 100 | Saeta ígnea (6) | 13 | 7–14 | 10 | 17 | 1.6 | 5 | Saeta ígnea (6) | 13 | 7–14 | 12 | 17 |
| Nigromante | 9 | 394 | 23 | 160 | Proyectil eléctrico (7) | 21 | 14–22 | 18 | 18 | 1.6 | 7 | Proyectil eléctrico (7) | 21 | 14–22 | 21 | 18 |
| Nigromante | 12 | 523 | 30 | 205 | Misil mágico (92) | 33 | 25–35 | 33 | 15 | 1.6 | 15 | Misil mágico (92) | 33 | 25–35 | 37 | 15 |
| Nigromante | 15 | 652 | 37 | 250 | Misil mágico (92) | 33 | 25–35 | 35 | 19 | 1.6 | 15 | Misil mágico (92) | 33 | 25–35 | 39 | 19 |
| Nigromante | 20 | 867 | 50 | 325 | Descarga eléctrica (93) | 45 | 35–55 | 58 | 19 | 1.6 | 25 | Descarga eléctrica (93) | 45 | 35–55 | 63 | 19 |
| Nigromante | 25 | 1082 | 63 | 400 | Descarga eléctrica (93) | 45 | 35–55 | 63 | 24 | 1.1 | 25 | Descarga eléctrica (93) | 45 | 35–55 | 68 | 24 |
| Nigromante | 30 | 1297 | 75 | 475 | Ráfaga ígnea (94) | 60 | 55–65 | 91 | 21 | 1.1 | 35 | Corriente eléctrica (23) (área) | 300 | 20–70 | 72 | 4 |
| Nigromante | 35 | 1512 | 87 | 550 | Ráfaga ígnea (94) | 60 | 55–65 | 98 | 25 | 1.1 | 35 | Apocalipsis (25) (área) | 950 | 80–85 | 140 | 1 |
| Nigromante | 40 | 1727 | 100 | 625 | Ráfaga ígnea (94) | 60 | 55–65 | 106 | 28 | 1.1 | 35 | Implosión (34) | 1400 | 90–90 | 162 | 1 |
| Nigromante | 45 | 1942 | 100 | 700 | Ráfaga ígnea (94) | 60 | 55–65 | 113 | 32 | 1.1 | 35 | Juicio final (52) | 1800 | 90–95 | 176 | 1 |
| Nigromante | 50 | 2157 | 100 | 775 | Ráfaga ígnea (94) | 60 | 55–65 | 120 | 35 | 1.1 | 35 | Juicio final (52) | 1800 | 90–95 | 185 | 1 |
| Paladín | 1 | 0 | 3 | 40 | — | | | | | | | — | | | | |
| Paladín | 5 | 72 | 13 | 100 | Proyectil magico (2) | 6 | 2–7 | 4 | 12 | 2.2 | 2 | Saeta ígnea (6) | 13 | 7–14 | 12 | 5 |
| Paladín | 9 | 144 | 23 | 160 | Saeta ígnea (6) | 13 | 7–14 | 11 | 11 | 2.2 | 5 | Proyectil eléctrico (7) | 21 | 14–22 | 21 | 6 |
| Paladín | 12 | 198 | 30 | 205 | Proyectil eléctrico (7) | 21 | 14–22 | 20 | 9 | 2.7 | 7 | Misil mágico (92) | 33 | 25–35 | 37 | 6 |
| Paladín | 15 | 252 | 37 | 250 | Proyectil eléctrico (7) | 21 | 14–22 | 21 | 12 | 2.2 | 7 | Misil mágico (92) | 33 | 25–35 | 39 | 7 |
| Paladín | 20 | 342 | 50 | 325 | Misil mágico (92) | 33 | 25–35 | 38 | 10 | 2.2 | 15 | Descarga eléctrica (93) | 45 | 35–55 | 63 | 7 |
| Paladín | 25 | 432 | 63 | 400 | Descarga eléctrica (93) | 45 | 35–55 | 63 | 9 | 2.7 | 25 | Descarga eléctrica (93) | 45 | 35–55 | 68 | 9 |
| Paladín | 30 | 522 | 75 | 475 | Ráfaga ígnea (94) | 60 | 55–65 | 91 | 8 | 2.7 | 35 | Corriente eléctrica (23) (área) | 300 | 20–70 | 72 | 1 |
| Paladín | 35 | 612 | 87 | 550 | Ráfaga ígnea (94) | 60 | 55–65 | 98 | 10 | 2.2 | 35 | Castigo Divino (87) | 570 | 50–70 | 102 | 1 |
| Paladín | 40 | 702 | 100 | 625 | Ráfaga ígnea (94) | 60 | 55–65 | 106 | 11 | 2.2 | 35 | Castigo Divino (87) | 570 | 50–70 | 108 | 1 |
| Paladín | 45 | 792 | 100 | 700 | Ráfaga ígnea (94) | 60 | 55–65 | 113 | 13 | 2.2 | 35 | Castigo Divino (87) | 570 | 50–70 | 114 | 1 |
| Paladín | 50 | 882 | 100 | 775 | Ráfaga ígnea (94) | 60 | 55–65 | 120 | 14 | 1.6 | 35 | Castigo Divino (87) | 570 | 50–70 | 120 | 1 |
| Asesino | 1 | 50 | 3 | 40 | Proyectil magico (2) | 6 | 2–7 | 4 | 8 | 2.7 | 2 | Proyectil magico (2) | 6 | 2–7 | 5 | 8 |
| Asesino | 5 | 118 | 13 | 100 | Saeta ígnea (6) | 13 | 7–14 | 10 | 9 | 2.7 | 5 | Saeta ígnea (6) | 13 | 7–14 | 12 | 9 |
| Asesino | 9 | 186 | 23 | 160 | Proyectil eléctrico (7) | 21 | 14–22 | 18 | 8 | 2.7 | 7 | Proyectil eléctrico (7) | 21 | 14–22 | 21 | 8 |
| Asesino | 12 | 237 | 30 | 205 | Proyectil eléctrico (7) | 21 | 14–22 | 20 | 11 | 2.2 | 7 | Misil mágico (92) | 33 | 25–35 | 37 | 7 |
| Asesino | 15 | 288 | 37 | 250 | Misil mágico (92) | 33 | 25–35 | 35 | 8 | 2.7 | 15 | Misil mágico (92) | 33 | 25–35 | 39 | 8 |
| Asesino | 20 | 373 | 50 | 325 | Descarga eléctrica (93) | 45 | 35–55 | 58 | 8 | 2.7 | 25 | Descarga eléctrica (93) | 45 | 35–55 | 63 | 8 |
| Asesino | 25 | 458 | 63 | 400 | Descarga eléctrica (93) | 45 | 35–55 | 63 | 10 | 2.2 | 25 | Descarga eléctrica (93) | 45 | 35–55 | 68 | 10 |
| Asesino | 30 | 543 | 75 | 475 | Ráfaga ígnea (94) | 60 | 55–65 | 91 | 9 | 2.7 | 35 | Corriente eléctrica (23) (área) | 300 | 20–70 | 72 | 1 |
| Asesino | 35 | 628 | 87 | 550 | Ráfaga ígnea (94) | 60 | 55–65 | 98 | 10 | 2.2 | 35 | Corriente eléctrica (23) (área) | 300 | 20–70 | 76 | 2 |
| Asesino | 40 | 713 | 100 | 625 | Ráfaga ígnea (94) | 60 | 55–65 | 106 | 11 | 2.2 | 35 | Corriente eléctrica (23) (área) | 300 | 20–70 | 81 | 2 |
| Asesino | 45 | 798 | 100 | 700 | Ráfaga ígnea (94) | 60 | 55–65 | 113 | 13 | 2.2 | 35 | Corriente eléctrica (23) (área) | 300 | 20–70 | 86 | 2 |
| Asesino | 50 | 883 | 100 | 775 | Ráfaga ígnea (94) | 60 | 55–65 | 120 | 14 | 1.6 | 35 | Corriente eléctrica (23) (área) | 300 | 20–70 | 90 | 2 |

## Pruebas

`server-rs/crates/ao-server/tests/auditoria_hechizos.rs`:
- `plan_de_caza_alcanza_ocho_lanzamientos`: para las 83 filas con hechizo de caza de la tabla, el
  pergamino se vende en Hechizos Generales (NPC 51), la clase lo puede usar, su `MinELV` no pasa
  del nivel, el skill del nivel alcanza, hay 8 o más lanzamientos con el maná del nivel (calculado
  con `aumentos_clase`, Int 18) y la energía que pide se recupera entre dos lanzamientos; cada
  clase con maná tiene un tramo cada 5 niveles o menos hasta 50.
- `escalera_de_dano_sube`: cada escalón sube skill, daño y maná y rinde igual o más.
