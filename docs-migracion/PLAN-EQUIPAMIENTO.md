# Plan de equipamiento por clase y nivel (PLAN-COMBATE 2.5, D-370 y D-371)

Pedido del dueño del juego (16/12/2026): "La ropa tiene que ser más adecuada, armá un plan
equilibrado para determinar qué equipaciones usa cada clase a medida que pasan los niveles".
Después fijó las reglas de la curva (D-371):

- **La tienda se usa de 1 a 40.** Lo mejor de la tienda se desbloquea a **nivel 40** y desde ahí
  es el equipo "normal".
- **Desde 30–40 ya se usa lo "Sacro"**: así se le dice al equipo que arman las profesiones
  (herrería, carpintería, sastrería). El **sacro barato** es apenas mejor que lo mejor de la
  tienda, y los tramos siguientes van subiendo hasta **lo mejor de lo mejor a nivel 50**.
- Faltan diseños: lo que no tiene gráfico no se inventa; va al apéndice C ("Diseños faltantes")
  para dibujarlo más adelante.

Más adelante se agregan sets para pelear contra criaturas (PvE) y objetos de premio: este plan no
los usa (candidatos en el apéndice B). El plan de hechizos está en `PLAN-HECHIZOS.md`.

Todo lo de abajo sale de `datos-editados/Dat/obj.dat` y `NPCs.dat` tal como quedaron. Las tablas
"cada 5 niveles" y "nivel a nivel" se generan con las mismas reglas que usa el juego para equipar
(`ClasePuedeUsarItem` con `clases_prohibidas_v09`, `CheckRazaUsaRopa`, `MinELV`), entre lo que
vende algún comerciante de una ciudad (`tienda`) y lo que está en `ArmadurasHerrero.dat`,
`ArmasHerrero.dat`, `ObjCarpintero.dat` u `ObjSastre.dat` (`crafteo`, es decir Sacro). No cuentan
los objetos de facción, de newbie, de un solo sexo ni los de GM. Test:
`server-rs/crates/ao-server/tests/equipamiento.rs`.

## Tramos: tienda y Sacro

"Sacro" es el nombre del tramo, no del objeto: en `obj.dat` no hay ningún objeto llamado "Sacro" o
"Sacra" (sólo el Pendiente del Sacrificio). Se dejaron los nombres que ya tienen gráfico.
Renombrarlos (por ejemplo "Armadura de Placas Completa +1" → "Armadura de Placas Sacra I") es
sólo cambiar `Name=` y queda a decisión del dueño. Defensa = promedio mín–máx del cuerpo (altos).

| tramo | nivel | pesadas (Gue/Pal/Gla/Caz/Mer; Cle) | livianas (Ase/Lad) | túnicas (Mag/Cle/Bar/Dru/Nig) | casco / gorro | escudo | skill | pieles / lingotes |
|---|---|---|---|---|---|---|---|---|
| Tienda inicial | 1–19 | Cuero 10 → Cuero Endurecido 15 (6) → Cota de Mallas 17,5 (8) → Armadura de Cazador 22,5 (10) → Cota +1 25 (15) | Cuero → Cota → Cota +1 (Ladrón también Cazador) | Aprendiz 7,5 (1) → Mago 10 (6) → Monje 13 (8) → Ceremonial 20 (10) → Penumbras 27,5 (18) | Campeón 7,5 (6) → Almete 12,5 (12) → Celada 17,5 (18); gorros 3,5 (6) → 6,5 (12) → 9,5 (15) | Hierro 7 (6), Imperial 12 (15) | — | precio |
| Tienda media | 20–39 | Placas Completa 36,5 (20) → Coraza Clerical 35 (30, Cle/Gue/Gla/Pal) → Placas Azul 37,5 (33) | — (hueco, apéndice C) | Infernal/Celestial 27,5 (22) → Clérigo/Nigromante/Arcana 32,5 (30, una ciudad cada una) | Celada Bárbara 22,5 (26, Tiama); gorros 12,5 (20) → 15,5 (28) | — | — | precio |
| **Tienda máxima** | **40** | **Placas Roja 39,5** | **Armadura de Asesino 37** (ahora Ase+Lad) | **Túnica de Druida 33,5** (todas las clases de túnica) | **Yelmo 27,5; Gorro de Hechicería (Maestro) 18,5** | **Escudo de Plata +2 14** (Banderbill, Orac, Suramei, Rinkel, Ullathorpe, Lindos) | — | 35.000–60.000 |
| **Sacro I (barato)** | 30–36 | Placas Completa +1 42 (30) → +2 46,5 (34); Bruñida (Bajos) 42,5 (30) | Armadura de Pieles 40 (30) | Absorción Mágica RM +15 35,5 (30) | Pretoriano 30 (30), Dorado 37,5 (36); Gorro Ancestral 20,5 (30) | León 15 (30), León +1 16 (34) | 75–90 | 600/250/40 pieles |
| **Sacro II** | 38–42 | Murex 48,5 (38) → Dragón Rojo 50 (40) → Verde 51,5 (41) → Bandas Ocre / Mithril 52 (42) | — (hueco, apéndice C) | Absorción Mágica RM +5 40 (40) | Nórdico 39,5 (40), Legendario 40 (42); Gorro Ígneo 22,5 (40) | Mediano 18 (38), Dual 20 (42) | 80–87 | 1200/600/500 pieles |
| **Sacro III** | 44–46 | Dragón Azul 52,5 (44) → Escarlata/Esmeraldas 53,5 (44) → Negro 54 (45) → Blanco 55 (46); Clérigo: Placas Dorada RM +10 48 (45) | Cuero Endurecido RM +10 44 (45) | Nigromante: Armadura de Nigromante 46 (45); resto: hueco (apéndice C) | Bifurcado 42,5 (45); Gorro Arcano 25 (45) | Torre 22 (44) | 90–100 | — |
| **Sacro IV (máximo)** | 50 | **Armadura Legendaria 57** | hueco (apéndice C) | **Túnica Dorada 44** | **Casco Vikingo 47,5** (Gue/Gla/Mer/Pal/Caz/Cle/Ase, D-390); gorro: hueco | **Torre +1 23** (ídem + Her) | 100 | 1500/800/600 pieles |

Facciones (D-390, regla del dueño): **mejores que la tienda y peores que el Sacro III**, a la
altura del Sacro II. La 1.ª jerarquía (pesadas 47, livianas 41, túnicas 37,5) queda entre el Sacro I
y el II y pide **nivel 40**; la 2.ª (50 / 43 / 40) iguala al Sacro II y pide **nivel 43** (D-410,
regla del dueño: la armadura de facción se consigue después del nivel 40; antes 35 y 40). Se reparten
por tipo de ropa (pesada, liviana o túnica), no por clase: ninguna clase de túnica recibe una
armadura pesada ni al revés. Su ventaja es que no se caen al morir.

## Decisiones

1. **Tramos** (regla del dueño, D-371): tienda de 1 a 40 con lo mejor de tienda a nivel 40
   (Placas Roja, Armadura de Asesino, Túnica de Druida, Yelmo, Gorro de Hechicería 17–20, Escudo
   de Plata +2, Sica 17–23). Sacro I desde 30, apenas mejor que esa tienda (+6 % pesadas y túnicas,
   +8 % livianas, +9 % casco, +7 % escudo; test: entre +0 y +20 %). Sacro II 38–42, Sacro III
   44–46, Sacro IV a 50 = el máximo de cada clase (test). Entre 30 y 39 lo fabricado ya supera a la
   tienda que se puede usar (test).
2. **Arquetipos**:
   - *Pesadas* (Guerrero, Paladín, Gladiador, Mercenario, Cazador): ver la tabla de tramos. El
     Clérigo usa las placas de tienda y las +1/+2 y termina en la Placas Dorada RM +10 (45).
   - *Livianas* (Asesino, Ladrón): cuero, Cota de Mallas (+1 a 15), Armadura de Cazador (Ladrón),
     Armadura de Asesino (tienda máxima, 40, ahora también Ladrón), Armadura de Pieles (Sacro I),
     Cuero Endurecido RM +10 (Sacro III, también Bardo). El Bardo además viste túnicas.
   - *Túnicas* (Mago, Clérigo, Bardo, Druida, Nigromante, Sastre): ver la tabla. El Mago sólo tiene
     túnicas (la defensa física más baja); el Druida suma la Armadura de Pieles (40 a nivel 30, por
     eso su Sacro I es +19 % sobre la tienda), el Nigromante su Armadura de Nigromante (45), el
     Clérigo las placas, el Bardo el cuero RM +10. La Coraza Clerical deja de ser para Nigromante.
   - *Trabajadores*: cuero, Armadura de Cazador, el Herrero también placas; el Sastre túnicas.
3. **Trajes y vestidos** (Traje Estival, de Novio, de Duque, Conde, Marqués, Estivalis, vestidos
   de Novia, Princesa, Duquesa, Yamilet, Insinuante, Doncella, Indumentaria de Minero, de
   Tabernero, Arlequín, Campesino, Burguesa, Vestido Élfico, Legionaria, Ostentación) y las
   vestimentas especiales de GM (Parlamento, Doncella de Banderbill): **cosméticos**, defensa
   tope 6 y sin nivel (siguen sin requisitos, como en V0.9). Así ninguno le gana a la Armadura de
   Cuero (10) ni a la Túnica de Aprendiz (5–10). El Vestido de Bruja (y Drow) pasa a ser una
   túnica de mujer: nivel 15 y sólo clases de túnica, con su defensa 20–30.
4. **Objetos sin fuente** (no se venden ni se fabrican: de GM, quests o eventos) que no tenían
   nivel: Casco Imperial/Caótico (25), Casco de Cruzado/Infernal (30), Yelmos de la
   Resurrección/Destrucción (35), Gorros de Hechicero Imperial/Caótico RM +5 (30). Se deja su
   defensa (son premios) y se les pone un nivel.
5. **Facciones**: ver arriba, bajo la tabla de tramos.
6. **Razas bajas**: toda armadura alta con versión "(Bajos)" tiene la misma defensa, nivel y clases
   (test). La Túnica Reforzada (Bajos/Bajas) baja a la altura de la de Monje (def. 10–16, nivel 8)
   para que los magos gnomos y enanos tengan túnica antes del 15. Huecos (no hay cuerpo corto en
   el cliente, van al apéndice C): túnica para bajos antes del 8, Cota de Mallas +1, Placas Azul y
   Roja (los bajos pesados se quedan en la Placas Completa hasta el Sacro I), RM +5, Cuero
   Endurecido RM +10 y Placas Completa +1 (la Armadura Bruñida (Bajos) hace de +1).
7. **Precios** de tienda en escalera: Cuero 3.000, Cuero Endurecido 5.000, Cota 12.000, Cazador
   18.000, Cota +1 22.500, Túnica de Druida 30.000, Coraza 32.000, Yelmo 35.000, Placas Completa
   40.000, Azul 50.000, Asesino 55.000, Roja 60.000 (alto, bajos y mujer igual).
8. **Tiendas**: cada sastre de ciudad vende una túnica por tramo para altos (Aprendiz, Monje,
   Ceremonial, Penumbras, Druida) y bajos (Reforzada/Reforzada Bajas, Aventurero, Druida (Bajos))
   y cuatro gorros (Aprendiz 6 y 15, Hechicería 20 y 40), más ropa común; los herreros de
   armaduras venden el resto (ver "Cambios en vendedores"). Test: en cada una de las 11 ciudades,
   cada clase tiene ropa para comprar a nivel 1, 10 y 20 (bajos: 10 y 20).
9. **Armas**: tienda hasta 40 también (Espada de Plata 35, Sica 40, Hacha de Piedra +1 30); Sacro
   desde 30 (Hacha de Plata 30, Espada de Lazurt 30, Daga Ígnea 30) hasta Harbinger Kin, Daga
   Infernal (14–19) y Arco Caza Demonios a 45. Arcos: Compuesto 6, Ballesta 10, Reforzado 15,
   Élfico 25 (antes pedía 1). El Gladiador puede usar las hachas de Plata y Saramiana. Armas de
   tope: Harbinger Kin (Guerrero), Espada Saramiana / Lazurt +1 (Paladín, Mercenario, Clérigo),
   Hacha Saramiana (Gladiador), Arco Caza Demonios (Cazador), Daga Infernal (Asesino, Ladrón,
   Bardo), Báculo del Deseo / de Hechicero DM +10 (Mago, Druida, Nigromante). El Bardo y el Druida
   suman el Laúd y la Flauta (instrumentos, carpintería, D-342).

## Curva de defensa del cuerpo (promedio mín–máx, altos)

Lo mejor que puede vestir cada clase a ese nivel (tienda o Sacro), con la subida respecto de la
columna anterior; "tienda 39 → 40" es lo mejor de tienda antes y después del desbloqueo, "sacro
30" lo mejor fabricado a nivel 30. De 30 a 50 las pesadas suben +6–15 % por tramo; abajo los
saltos son mayores porque se parte de la ropa de nivel 1 (10). Asesino y Ladrón quedan en 25 de
15 a 29 y el Druida, Mago y Bardo planos de 30 a 39: son los huecos de diseño del apéndice C.

| clase | 1 | 10 | 20 | 30 | 35 | 40 | 45 | 50 | tienda 39 → 40 | sacro 30 |
|---|---|---|---|---|---|---|---|---|---|---|
| Mago | 7.5 | 20 (+167 %) | 27.5 (+38 %) | 35.5 (+29 %) | 35.5 (+0 %) | 40 (+13 %) | 40 (+0 %) | 44 (+10 %) | 32.5 → 33.5 | 35.5 |
| Clérigo | 10 | 20 (+100 %) | 36.5 (+82 %) | 42 (+15 %) | 46.5 (+11 %) | 46.5 (+0 %) | 48 (+3 %) | 48 (+0 %) | 37.5 → 39.5 | 42 |
| Bardo | 10 | 20 (+100 %) | 27.5 (+38 %) | 35.5 (+29 %) | 35.5 (+0 %) | 40 (+13 %) | 44 (+10 %) | 44 (+0 %) | 32.5 → 33.5 | 35.5 |
| Druida | 10 | 20 (+100 %) | 27.5 (+38 %) | 40 (+45 %) | 40 (+0 %) | 40 (+0 %) | 40 (+0 %) | 44 (+10 %) | 32.5 → 33.5 | 40 |
| Nigromante | 10 | 20 (+100 %) | 27.5 (+38 %) | 35.5 (+29 %) | 35.5 (+0 %) | 40 (+13 %) | 46 (+15 %) | 46 (+0 %) | 32.5 → 33.5 | 35.5 |
| Asesino | 10 | 17.5 (+75 %) | 25 (+43 %) | 40 (+60 %) | 40 (+0 %) | 40 (+0 %) | 44 (+10 %) | 44 (+0 %) | 25 → 37 | 40 |
| Ladrón | 10 | 22.5 (+125 %) | 25 (+11 %) | 40 (+60 %) | 40 (+0 %) | 40 (+0 %) | 44 (+10 %) | 44 (+0 %) | 25 → 37 | 40 |
| Guerrero | 10 | 22.5 (+125 %) | 36.5 (+62 %) | 42 (+15 %) | 46.5 (+11 %) | 50 (+8 %) | 54 (+8 %) | 57 (+6 %) | 37.5 → 39.5 | 42 |
| Paladín | 10 | 17.5 (+75 %) | 36.5 (+109 %) | 42 (+15 %) | 46.5 (+11 %) | 50 (+8 %) | 54 (+8 %) | 57 (+6 %) | 37.5 → 39.5 | 42 |
| Gladiador | 10 | 22.5 (+125 %) | 36.5 (+62 %) | 42 (+15 %) | 46.5 (+11 %) | 50 (+8 %) | 54 (+8 %) | 57 (+6 %) | 37.5 → 39.5 | 42 |
| Cazador | 10 | 22.5 (+125 %) | 36.5 (+62 %) | 42 (+15 %) | 46.5 (+11 %) | 50 (+8 %) | 54 (+8 %) | 57 (+6 %) | 37.5 → 39.5 | 42 |
| Mercenario | 10 | 22.5 (+125 %) | 36.5 (+62 %) | 42 (+15 %) | 46.5 (+11 %) | 50 (+8 %) | 54 (+8 %) | 57 (+6 %) | 37.5 → 39.5 | 42 |
| Pescador | 10 | 22.5 (+125 %) | 22.5 (+0 %) | 22.5 (+0 %) | 31 (+38 %) | 31 (+0 %) | 31 (+0 %) | 31 (+0 %) | 22.5 → 22.5 | 0 |
| Herrero | 10 | 22.5 (+125 %) | 36.5 (+62 %) | 42 (+15 %) | 46.5 (+11 %) | 46.5 (+0 %) | 46.5 (+0 %) | 46.5 (+0 %) | 37.5 → 39.5 | 42 |
| Leñador | 10 | 22.5 (+125 %) | 22.5 (+0 %) | 22.5 (+0 %) | 31 (+38 %) | 31 (+0 %) | 31 (+0 %) | 31 (+0 %) | 22.5 → 22.5 | 0 |
| Minero | 10 | 22.5 (+125 %) | 22.5 (+0 %) | 22.5 (+0 %) | 31 (+38 %) | 31 (+0 %) | 31 (+0 %) | 31 (+0 %) | 22.5 → 22.5 | 0 |
| Carpintero | 10 | 22.5 (+125 %) | 22.5 (+0 %) | 22.5 (+0 %) | 31 (+38 %) | 31 (+0 %) | 31 (+0 %) | 31 (+0 %) | 22.5 → 22.5 | 0 |
| Sastre | 7.5 | 20 (+167 %) | 27.5 (+38 %) | 35.5 (+29 %) | 35.5 (+0 %) | 40 (+13 %) | 40 (+0 %) | 44 (+10 %) | 32.5 → 33.5 | 35.5 |

## Tabla por clase y nivel (cada 5 niveles)

Formato fijo para leer con programas: una fila por clase y nivel; `obj` entre paréntesis con el
nivel mínimo; def/daño = mínimo-máximo (RM = resistencia mágica); fuente `tienda` (lo vende un
comerciante de ciudad) o `crafteo` (herrería, carpintería o sastrería). "cuerpo bajos" es la
versión para Enano y Gnomo. Las armaduras de facción van aparte (abajo). Al nivel 50 está el
equipo máximo de cada clase.

| clase | nivel | cuerpo | def | fuente | cuerpo bajos | def | cabeza | def | fuente | escudo | def | fuente | arma | daño | fuente |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Mago | 1 | Túnica de Aprendiz (238, niv 1) | 5-10 | tienda | Traje de Novio (Bajos) (236, niv 0) | 6-6 | — |  |  | — |  |  | Espada Corta (164, niv 0) | 1-6 | tienda |
| Mago | 5 | Túnica de Aprendiz (238, niv 1) | 5-10 | tienda | Traje de Novio (Bajos) (236, niv 0) | 6-6 | — |  |  | — |  |  | Daga +2 (365, niv 4) | 3-5 | tienda |
| Mago | 10 | Túnica Ceremonial (239, niv 10) | 15-25 | tienda | Túnica Reforzada (Bajos) (525, niv 8) | 10-16 | Gorro de Aprendiz de Mago (1236, niv 6) | 2-5 | tienda | — |  |  | Báculo Arcano (400, niv 8) | 10-16 | tienda |
| Mago | 15 | Túnica Ceremonial (239, niv 10) | 15-25 | tienda | Túnica del Aventurero (Bajos) (1226, niv 15) | 25-28 | Gorro de Aprendiz de Mago (1237, niv 15) | 8-11 | tienda | — |  |  | Báculo Arcano (400, niv 8) | 10-16 | tienda |
| Mago | 20 | Túnica de las Penumbras (528, niv 18) | 25-30 | tienda | Túnica del Aventurero (Bajos) (1226, niv 15) | 25-28 | Gorro de Hechicería (1239, niv 20) | 11-14 | tienda | — |  |  | Báculo Arcano (400, niv 8) | 10-16 | tienda |
| Mago | 25 | Túnica Infernal (45, niv 22) | 25-30 | tienda | Túnica Celestial (Bajos) (1363, niv 22) | 25-30 | Gorro de Hechicería (1239, niv 20) | 11-14 | tienda | — |  |  | Báculo de Aquâlin (1248, niv 24) | 16-17 | tienda |
| Mago | 30 | Túnica de Absorción Mágica (RM +15) (1090, niv 30) | 34-37 RM15 | crafteo | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Gorro Ancestral (1202, niv 30) | 19-22 | crafteo | — |  |  | Báculo de Larzüll (1252, niv 28) | 17-20 | crafteo |
| Mago | 35 | Túnica de Absorción Mágica (RM +15) (1090, niv 30) | 34-37 RM15 | crafteo | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Gorro Ancestral (1202, niv 30) | 19-22 | crafteo | — |  |  | Baculo Del Deseo (710, niv 35) | 6-12 | crafteo |
| Mago | 40 | Túnica de Absorción Mágica (RM +5) (1091, niv 40) | 38-42 RM5 | crafteo | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Gorro Ígneo (1203, niv 40) | 21-24 | crafteo | — |  |  | Baculo Del Deseo (710, niv 35) | 6-12 | crafteo |
| Mago | 45 | Túnica de Absorción Mágica (RM +5) (1091, niv 40) | 38-42 RM5 | crafteo | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Gorro Arcano (1206, niv 45) | 25-25 | crafteo | — |  |  | Baculo Del Deseo (710, niv 35) | 6-12 | crafteo |
| Mago | 50 | Túnica Dorada (519, niv 50) | 42-46 | crafteo | Túnica Dorada (Bajos) (518, niv 50) | 42-46 | Gorro Arcano (1206, niv 45) | 25-25 | crafteo | — |  |  | Baculo Del Deseo (710, niv 35) | 6-12 | crafteo |
| Clérigo | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda | Espada Larga (2, niv 0) | 4-8 | tienda |
| Clérigo | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Espada Larga (2, niv 0) | 4-8 | tienda |
| Clérigo | 10 | Túnica Ceremonial (239, niv 10) | 15-25 | tienda | Cota de Mallas (Bajos) (1022, niv 8) | 15-20 | Casco de Campeón (132, niv 6) | 5-10 | tienda | Escudo de Hierro (128, niv 6) | 7-7 | tienda | Martillo de Piedra (401, niv 10) | 7-14 | tienda |
| Clérigo | 15 | Cota de Mallas +1 (1271, niv 15) | 25-25 | tienda | Túnica del Aventurero (Bajos) (1226, niv 15) | 25-28 | Almete de Hierro (131, niv 12) | 10-15 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Spatha (569, niv 15) | 16-19 | tienda |
| Clérigo | 20 | Armadura de Placas Completa (195, niv 20) | 35-38 | tienda | Armadura de Placas Completa (Bajos) (243, niv 20) | 35-38 | Celada (405, niv 18) | 15-20 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Spatha (569, niv 15) | 16-19 | tienda |
| Clérigo | 25 | Armadura de Placas Completa (195, niv 20) | 35-38 | tienda | Armadura de Placas Completa (Bajos) (243, niv 20) | 35-38 | Celada (405, niv 18) | 15-20 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Spatha (569, niv 15) | 16-19 | tienda |
| Clérigo | 30 | Armadura de Placas Completa +1 (390, niv 30) | 40-44 | crafteo | Armadura de Placas Completa +1 (Bajos) (392, niv 30) | 40-44 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo | Escudo de León (658, niv 30) | 15-15 | crafteo | Martillo de Guerra +1 (1148, niv 30) | 20-20 | crafteo |
| Clérigo | 35 | Armadura de Placas Completa +2 (391, niv 34) | 45-48 | crafteo | Armadura de Placas Completa +2 (Bajos) (393, niv 34) | 45-48 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo |
| Clérigo | 40 | Armadura de Placas Completa +2 (391, niv 34) | 45-48 | crafteo | Armadura de Placas Completa +2 (Bajos) (393, niv 34) | 45-48 | Casco Dorado (661, niv 36) | 35-40 | crafteo | Escudo Mediano (1268, niv 38) | 18-18 | crafteo | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo |
| Clérigo | 45 | Armadura de Placas Dorada (RM +10) (1093, niv 45) | 46-50 RM10 | crafteo | Armadura de Placas Dorada (RM +10) (Bajos) (1101, niv 45) | 46-50 RM10 | Casco Bifurcado (1078, niv 45) | 40-45 | crafteo | Escudo Dual (1267, niv 42) | 20-20 | crafteo | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo |
| Clérigo | 50 | Armadura de Placas Dorada (RM +10) (1093, niv 45) | 46-50 RM10 | crafteo | Armadura de Placas Dorada (RM +10) (Bajos) (1101, niv 45) | 46-50 RM10 | Casco Vikingo (1079, niv 50) | 45-50 | crafteo | Escudo de Torre +1 (1002, niv 50) | 23-23 | crafteo | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo |
| Bardo | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda | Espada Corta (164, niv 0) | 1-6 | tienda |
| Bardo | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Daga +2 (365, niv 4) | 3-5 | tienda |
| Bardo | 10 | Túnica Ceremonial (239, niv 10) | 15-25 | tienda | Túnica Reforzada (Bajos) (525, niv 8) | 10-16 | Gorro de Aprendiz de Mago (1236, niv 6) | 2-5 | tienda | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Daga +3 (366, niv 6) | 4-6 | tienda |
| Bardo | 15 | Túnica Ceremonial (239, niv 10) | 15-25 | tienda | Túnica del Aventurero (Bajos) (1226, niv 15) | 25-28 | Gorro de Aprendiz de Mago (1237, niv 15) | 8-11 | tienda | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Espada Corta +1 (743, niv 15) | 6-9 | crafteo |
| Bardo | 20 | Túnica de las Penumbras (528, niv 18) | 25-30 | tienda | Túnica del Aventurero (Bajos) (1226, niv 15) | 25-28 | Gorro de Hechicería (1239, niv 20) | 11-14 | tienda | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Daga de Plata (559, niv 18) | 7-9 | crafteo |
| Bardo | 25 | Túnica Infernal (45, niv 22) | 25-30 | tienda | Túnica Celestial (Bajos) (1363, niv 22) | 25-30 | Gorro de Hechicería (1239, niv 20) | 11-14 | tienda | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga de Plata (559, niv 18) | 7-9 | crafteo |
| Bardo | 30 | Túnica de Absorción Mágica (RM +15) (1090, niv 30) | 34-37 RM15 | crafteo | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Gorro Ancestral (1202, niv 30) | 19-22 | crafteo | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Ígnea (1261, niv 30) | 12-17 | crafteo |
| Bardo | 35 | Túnica de Absorción Mágica (RM +15) (1090, niv 30) | 34-37 RM15 | crafteo | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Gorro Ancestral (1202, niv 30) | 19-22 | crafteo | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Ígnea (1261, niv 30) | 12-17 | crafteo |
| Bardo | 40 | Túnica de Absorción Mágica (RM +5) (1091, niv 40) | 38-42 RM5 | crafteo | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Gorro Ígneo (1203, niv 40) | 21-24 | crafteo | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Ígnea (1261, niv 30) | 12-17 | crafteo |
| Bardo | 45 | Armadura de Cuero Endurecido (RM +10) (1139, niv 45) | 42-46 RM10 | crafteo | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Gorro Arcano (1206, niv 45) | 25-25 | crafteo | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Infernal (740, niv 45) | 14-19 | crafteo |
| Bardo | 50 | Armadura de Cuero Endurecido (RM +10) (1139, niv 45) | 42-46 RM10 | crafteo | Túnica Dorada (Bajos) (518, niv 50) | 42-46 | Gorro Arcano (1206, niv 45) | 25-25 | crafteo | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Infernal (740, niv 45) | 14-19 | crafteo |
| Druida | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda | Arco Simple Reforzado (1001, niv 0) | 7-10 | tienda |
| Druida | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Arco Simple Reforzado (1001, niv 0) | 7-10 | tienda |
| Druida | 10 | Túnica Ceremonial (239, niv 10) | 15-25 | tienda | Túnica Reforzada (Bajos) (525, niv 8) | 10-16 | Gorro de Aprendiz de Mago (1236, niv 6) | 2-5 | tienda | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Báculo Arcano (400, niv 8) | 10-16 | tienda |
| Druida | 15 | Túnica Ceremonial (239, niv 10) | 15-25 | tienda | Túnica del Aventurero (Bajos) (1226, niv 15) | 25-28 | Gorro de Aprendiz de Mago (1237, niv 15) | 8-11 | tienda | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Báculo Arcano (400, niv 8) | 10-16 | tienda |
| Druida | 20 | Túnica de las Penumbras (528, niv 18) | 25-30 | tienda | Túnica del Aventurero (Bajos) (1226, niv 15) | 25-28 | Gorro de Hechicería (1239, niv 20) | 11-14 | tienda | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Báculo Arcano (400, niv 8) | 10-16 | tienda |
| Druida | 25 | Túnica Infernal (45, niv 22) | 25-30 | tienda | Túnica Celestial (Bajos) (1363, niv 22) | 25-30 | Gorro de Hechicería (1239, niv 20) | 11-14 | tienda | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Báculo de Aquâlin (1248, niv 24) | 16-17 | tienda |
| Druida | 30 | Armadura de Pieles (872, niv 30) | 40-40 | crafteo | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | Gorro Ancestral (1202, niv 30) | 19-22 | crafteo | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Báculo de Larzüll (1252, niv 28) | 17-20 | crafteo |
| Druida | 35 | Armadura de Pieles (872, niv 30) | 40-40 | crafteo | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | Gorro Ancestral (1202, niv 30) | 19-22 | crafteo | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Baculo Del Deseo (710, niv 35) | 6-12 | crafteo |
| Druida | 40 | Túnica de Absorción Mágica (RM +5) (1091, niv 40) | 38-42 RM5 | crafteo | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | Gorro Ígneo (1203, niv 40) | 21-24 | crafteo | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Baculo Del Deseo (710, niv 35) | 6-12 | crafteo |
| Druida | 45 | Túnica de Absorción Mágica (RM +5) (1091, niv 40) | 38-42 RM5 | crafteo | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | Gorro Arcano (1206, niv 45) | 25-25 | crafteo | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Baculo Del Deseo (710, niv 35) | 6-12 | crafteo |
| Druida | 50 | Túnica Dorada (519, niv 50) | 42-46 | crafteo | Túnica Dorada (Bajos) (518, niv 50) | 42-46 | Gorro Arcano (1206, niv 45) | 25-25 | crafteo | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Baculo Del Deseo (710, niv 35) | 6-12 | crafteo |
| Nigromante | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda | Arco Simple Reforzado (1001, niv 0) | 7-10 | tienda |
| Nigromante | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Arco Simple Reforzado (1001, niv 0) | 7-10 | tienda |
| Nigromante | 10 | Túnica Ceremonial (239, niv 10) | 15-25 | tienda | Cota de Mallas (Bajos) (1022, niv 8) | 15-20 | Casco de Campeón (132, niv 6) | 5-10 | tienda | Escudo de Hierro (128, niv 6) | 7-7 | tienda | Báculo Arcano (400, niv 8) | 10-16 | tienda |
| Nigromante | 15 | Cota de Mallas +1 (1271, niv 15) | 25-25 | tienda | Túnica del Aventurero (Bajos) (1226, niv 15) | 25-28 | Almete de Hierro (131, niv 12) | 10-15 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Báculo Arcano (400, niv 8) | 10-16 | tienda |
| Nigromante | 20 | Túnica de las Penumbras (528, niv 18) | 25-30 | tienda | Túnica del Aventurero (Bajos) (1226, niv 15) | 25-28 | Celada (405, niv 18) | 15-20 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Báculo Arcano (400, niv 8) | 10-16 | tienda |
| Nigromante | 25 | Túnica Infernal (45, niv 22) | 25-30 | tienda | Túnica Celestial (Bajos) (1363, niv 22) | 25-30 | Celada (405, niv 18) | 15-20 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Báculo de Aquâlin (1248, niv 24) | 16-17 | tienda |
| Nigromante | 30 | Túnica de Absorción Mágica (RM +15) (1090, niv 30) | 34-37 RM15 | crafteo | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo | Escudo de León (658, niv 30) | 15-15 | crafteo | Báculo de Larzüll (1252, niv 28) | 17-20 | crafteo |
| Nigromante | 35 | Túnica de Absorción Mágica (RM +15) (1090, niv 30) | 34-37 RM15 | crafteo | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo | Baculo Del Deseo (710, niv 35) | 6-12 | crafteo |
| Nigromante | 40 | Túnica de Absorción Mágica (RM +5) (1091, niv 40) | 38-42 RM5 | crafteo | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Casco Dorado (661, niv 36) | 35-40 | crafteo | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo | Baculo Del Deseo (710, niv 35) | 6-12 | crafteo |
| Nigromante | 45 | Armadura de Nigromante (903, niv 45) | 44-48 | crafteo | Armadura de Nigromante (Bajos) (1017, niv 45) | 44-48 | Casco Dorado (661, niv 36) | 35-40 | crafteo | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo | Baculo Del Deseo (710, niv 35) | 6-12 | crafteo |
| Nigromante | 50 | Armadura de Nigromante (903, niv 45) | 44-48 | crafteo | Armadura de Nigromante (Bajos) (1017, niv 45) | 44-48 | Casco Dorado (661, niv 36) | 35-40 | crafteo | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo | Baculo Del Deseo (710, niv 35) | 6-12 | crafteo |
| Asesino | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda | Espada Corta (164, niv 0) | 1-6 | tienda |
| Asesino | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Daga +2 (365, niv 4) | 3-5 | tienda |
| Asesino | 10 | Cota de Mallas (359, niv 8) | 15-20 | tienda | Cota de Mallas (Bajos) (1022, niv 8) | 15-20 | Casco de Campeón (132, niv 6) | 5-10 | tienda | Escudo de Hierro (128, niv 6) | 7-7 | tienda | Daga +3 (366, niv 6) | 4-6 | tienda |
| Asesino | 15 | Cota de Mallas +1 (1271, niv 15) | 25-25 | tienda | Cota de Mallas (Bajos) (1022, niv 8) | 15-20 | Almete de Hierro (131, niv 12) | 10-15 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Espada Corta +1 (743, niv 15) | 6-9 | crafteo |
| Asesino | 20 | Cota de Mallas +1 (1271, niv 15) | 25-25 | tienda | Cota de Mallas (Bajos) (1022, niv 8) | 15-20 | Celada (405, niv 18) | 15-20 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Daga de Plata (559, niv 18) | 7-9 | crafteo |
| Asesino | 25 | Cota de Mallas +1 (1271, niv 15) | 25-25 | tienda | Cota de Mallas (Bajos) (1022, niv 8) | 15-20 | Celada (405, niv 18) | 15-20 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Daga de Plata (559, niv 18) | 7-9 | crafteo |
| Asesino | 30 | Armadura de Pieles (872, niv 30) | 40-40 | crafteo | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo | Escudo de León (658, niv 30) | 15-15 | crafteo | Daga Ígnea (1261, niv 30) | 12-17 | crafteo |
| Asesino | 35 | Armadura de Pieles (872, niv 30) | 40-40 | crafteo | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo | Daga Ígnea (1261, niv 30) | 12-17 | crafteo |
| Asesino | 40 | Armadura de Pieles (872, niv 30) | 40-40 | crafteo | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | Casco Dorado (661, niv 36) | 35-40 | crafteo | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo | Daga Ígnea (1261, niv 30) | 12-17 | crafteo |
| Asesino | 45 | Armadura de Cuero Endurecido (RM +10) (1139, niv 45) | 42-46 RM10 | crafteo | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | Casco Legendario (1276, niv 42) | 40-40 | crafteo | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo | Daga Infernal (740, niv 45) | 14-19 | crafteo |
| Asesino | 50 | Armadura de Cuero Endurecido (RM +10) (1139, niv 45) | 42-46 RM10 | crafteo | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | Casco Vikingo (1079, niv 50) | 45-50 | crafteo | Escudo de Torre +1 (1002, niv 50) | 23-23 | crafteo | Daga Infernal (740, niv 45) | 14-19 | crafteo |
| Ladrón | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda | Espada Corta (164, niv 0) | 1-6 | tienda |
| Ladrón | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Daga +2 (365, niv 4) | 3-5 | tienda |
| Ladrón | 10 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Daga +3 (366, niv 6) | 4-6 | tienda |
| Ladrón | 15 | Cota de Mallas +1 (1271, niv 15) | 25-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Espada Corta +1 (743, niv 15) | 6-9 | crafteo |
| Ladrón | 20 | Cota de Mallas +1 (1271, niv 15) | 25-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Daga de Plata (559, niv 18) | 7-9 | crafteo |
| Ladrón | 25 | Cota de Mallas +1 (1271, niv 15) | 25-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga de Plata (559, niv 18) | 7-9 | crafteo |
| Ladrón | 30 | Armadura de Pieles (872, niv 30) | 40-40 | crafteo | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Ígnea (1261, niv 30) | 12-17 | crafteo |
| Ladrón | 35 | Armadura de Pieles (872, niv 30) | 40-40 | crafteo | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Ígnea (1261, niv 30) | 12-17 | crafteo |
| Ladrón | 40 | Armadura de Pieles (872, niv 30) | 40-40 | crafteo | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Ígnea (1261, niv 30) | 12-17 | crafteo |
| Ladrón | 45 | Armadura de Cuero Endurecido (RM +10) (1139, niv 45) | 42-46 RM10 | crafteo | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Infernal (740, niv 45) | 14-19 | crafteo |
| Ladrón | 50 | Armadura de Cuero Endurecido (RM +10) (1139, niv 45) | 42-46 RM10 | crafteo | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Infernal (740, niv 45) | 14-19 | crafteo |
| Guerrero | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda | Espada Larga (2, niv 0) | 4-8 | tienda |
| Guerrero | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Espada Larga (2, niv 0) | 4-8 | tienda |
| Guerrero | 10 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Casco de Campeón (132, niv 6) | 5-10 | tienda | Escudo de Hierro (128, niv 6) | 7-7 | tienda | Alabarda (126, niv 10) | 8-16 | tienda |
| Guerrero | 15 | Cota de Mallas +1 (1271, niv 15) | 25-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Almete de Hierro (131, niv 12) | 10-15 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Spatha (569, niv 15) | 16-19 | tienda |
| Guerrero | 20 | Armadura de Placas Completa (195, niv 20) | 35-38 | tienda | Armadura de Placas Completa (Bajos) (243, niv 20) | 35-38 | Celada (405, niv 18) | 15-20 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Spatha (569, niv 15) | 16-19 | tienda |
| Guerrero | 25 | Armadura de Placas Completa (195, niv 20) | 35-38 | tienda | Armadura de Placas Completa (Bajos) (243, niv 20) | 35-38 | Celada (405, niv 18) | 15-20 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Spatha (569, niv 15) | 16-19 | tienda |
| Guerrero | 30 | Armadura de Placas Completa +1 (390, niv 30) | 40-44 | crafteo | Armadura Bruñida (Bajos) (500, niv 30) | 40-45 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo | Escudo de León (658, niv 30) | 15-15 | crafteo | Hacha de Plata (1243, niv 30) | 18-23 | crafteo |
| Guerrero | 35 | Armadura de Placas Completa +2 (391, niv 34) | 45-48 | crafteo | Armadura de Placas Completa +2 (Bajos) (393, niv 34) | 45-48 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo |
| Guerrero | 40 | Armadura de Dragón Rojo (481, niv 40) | 50-50 | crafteo | Armadura de Dragón Rojo (Bajos) (483, niv 40) | 50-50 | Casco Dorado (661, niv 36) | 35-40 | crafteo | Escudo Mediano (1268, niv 38) | 18-18 | crafteo | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo |
| Guerrero | 45 | Armadura de Dragón Negro (1217, niv 45) | 50-58 | crafteo | Armadura de Dragón Negro (Bajos) (1218, niv 45) | 50-58 | Casco Bifurcado (1078, niv 45) | 40-45 | crafteo | Escudo de Torre (1003, niv 44) | 22-22 | crafteo | Harbinger Kin (668, niv 45) | 25-26 | crafteo |
| Guerrero | 50 | Armadura Legendaria (1211, niv 50) | 54-60 | crafteo | Armadura Legendaria (Bajos) (1212, niv 50) | 54-60 | Casco Vikingo (1079, niv 50) | 45-50 | crafteo | Escudo de Torre +1 (1002, niv 50) | 23-23 | crafteo | Harbinger Kin (668, niv 45) | 25-26 | crafteo |
| Paladín | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda | Espada Larga (2, niv 0) | 4-8 | tienda |
| Paladín | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Espada Larga (2, niv 0) | 4-8 | tienda |
| Paladín | 10 | Cota de Mallas (359, niv 8) | 15-20 | tienda | Cota de Mallas (Bajos) (1022, niv 8) | 15-20 | Casco de Campeón (132, niv 6) | 5-10 | tienda | Escudo de Hierro (128, niv 6) | 7-7 | tienda | Alabarda (126, niv 10) | 8-16 | tienda |
| Paladín | 15 | Cota de Mallas +1 (1271, niv 15) | 25-25 | tienda | Cota de Mallas (Bajos) (1022, niv 8) | 15-20 | Almete de Hierro (131, niv 12) | 10-15 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Spatha (569, niv 15) | 16-19 | tienda |
| Paladín | 20 | Armadura de Placas Completa (195, niv 20) | 35-38 | tienda | Armadura de Placas Completa (Bajos) (243, niv 20) | 35-38 | Celada (405, niv 18) | 15-20 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Spatha (569, niv 15) | 16-19 | tienda |
| Paladín | 25 | Armadura de Placas Completa (195, niv 20) | 35-38 | tienda | Armadura de Placas Completa (Bajos) (243, niv 20) | 35-38 | Celada (405, niv 18) | 15-20 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Spatha (569, niv 15) | 16-19 | tienda |
| Paladín | 30 | Armadura de Placas Completa +1 (390, niv 30) | 40-44 | crafteo | Armadura Bruñida (Bajos) (500, niv 30) | 40-45 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo | Escudo de León (658, niv 30) | 15-15 | crafteo | Hacha de Plata (1243, niv 30) | 18-23 | crafteo |
| Paladín | 35 | Armadura de Placas Completa +2 (391, niv 34) | 45-48 | crafteo | Armadura de Placas Completa +2 (Bajos) (393, niv 34) | 45-48 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo |
| Paladín | 40 | Armadura de Dragón Rojo (481, niv 40) | 50-50 | crafteo | Armadura de Dragón Rojo (Bajos) (483, niv 40) | 50-50 | Casco Dorado (661, niv 36) | 35-40 | crafteo | Escudo Mediano (1268, niv 38) | 18-18 | crafteo | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo |
| Paladín | 45 | Armadura de Dragón Negro (1217, niv 45) | 50-58 | crafteo | Armadura de Dragón Negro (Bajos) (1218, niv 45) | 50-58 | Casco Bifurcado (1078, niv 45) | 40-45 | crafteo | Escudo de Torre (1003, niv 44) | 22-22 | crafteo | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo |
| Paladín | 50 | Armadura Legendaria (1211, niv 50) | 54-60 | crafteo | Armadura Legendaria (Bajos) (1212, niv 50) | 54-60 | Casco Vikingo (1079, niv 50) | 45-50 | crafteo | Escudo de Torre +1 (1002, niv 50) | 23-23 | crafteo | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo |
| Gladiador | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda | Espada Larga (2, niv 0) | 4-8 | tienda |
| Gladiador | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Espada Larga (2, niv 0) | 4-8 | tienda |
| Gladiador | 10 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Casco de Campeón (132, niv 6) | 5-10 | tienda | Escudo de Hierro (128, niv 6) | 7-7 | tienda | Cimitarra (399, niv 9) | 6-14 | tienda |
| Gladiador | 15 | Cota de Mallas +1 (1271, niv 15) | 25-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Almete de Hierro (131, niv 12) | 10-15 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Hacha de Dos Filos (129, niv 12) | 8-20 | tienda |
| Gladiador | 20 | Armadura de Placas Completa (195, niv 20) | 35-38 | tienda | Armadura de Placas Completa (Bajos) (243, niv 20) | 35-38 | Celada (405, niv 18) | 15-20 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Hacha de Dos Filos +1 (1080, niv 16) | 11-21 | tienda |
| Gladiador | 25 | Armadura de Placas Completa (195, niv 20) | 35-38 | tienda | Armadura de Placas Completa (Bajos) (243, niv 20) | 35-38 | Celada (405, niv 18) | 15-20 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Hacha de Dos Filos +1 (1080, niv 16) | 11-21 | tienda |
| Gladiador | 30 | Armadura de Placas Completa +1 (390, niv 30) | 40-44 | crafteo | Armadura Bruñida (Bajos) (500, niv 30) | 40-45 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo | Escudo de León (658, niv 30) | 15-15 | crafteo | Hacha de Plata (1243, niv 30) | 18-23 | crafteo |
| Gladiador | 35 | Armadura de Placas Completa +2 (391, niv 34) | 45-48 | crafteo | Armadura de Placas Completa +2 (Bajos) (393, niv 34) | 45-48 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo | Hacha Saramiana (1244, niv 35) | 19-24 | crafteo |
| Gladiador | 40 | Armadura de Dragón Rojo (481, niv 40) | 50-50 | crafteo | Armadura de Dragón Rojo (Bajos) (483, niv 40) | 50-50 | Casco Dorado (661, niv 36) | 35-40 | crafteo | Escudo Mediano (1268, niv 38) | 18-18 | crafteo | Hacha Saramiana (1244, niv 35) | 19-24 | crafteo |
| Gladiador | 45 | Armadura de Dragón Negro (1217, niv 45) | 50-58 | crafteo | Armadura de Dragón Negro (Bajos) (1218, niv 45) | 50-58 | Casco Bifurcado (1078, niv 45) | 40-45 | crafteo | Escudo de Torre (1003, niv 44) | 22-22 | crafteo | Hacha Saramiana (1244, niv 35) | 19-24 | crafteo |
| Gladiador | 50 | Armadura Legendaria (1211, niv 50) | 54-60 | crafteo | Armadura Legendaria (Bajos) (1212, niv 50) | 54-60 | Casco Vikingo (1079, niv 50) | 45-50 | crafteo | Escudo de Torre +1 (1002, niv 50) | 23-23 | crafteo | Hacha Saramiana (1244, niv 35) | 19-24 | crafteo |
| Cazador | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda | Arco Simple Reforzado (1001, niv 0) | 7-10 | tienda |
| Cazador | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Arco Simple Reforzado (1001, niv 0) | 7-10 | tienda |
| Cazador | 10 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Casco de Campeón (132, niv 6) | 5-10 | tienda | Escudo de Hierro (128, niv 6) | 7-7 | tienda | Ballesta (749, niv 10) | 10-14 | tienda |
| Cazador | 15 | Cota de Mallas +1 (1271, niv 15) | 25-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Almete de Hierro (131, niv 12) | 10-15 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Arco de Cazador (478, niv 13) | 12-16 | crafteo |
| Cazador | 20 | Armadura de Placas Completa (195, niv 20) | 35-38 | tienda | Armadura de Placas Completa (Bajos) (243, niv 20) | 35-38 | Celada (405, niv 18) | 15-20 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Arco de Cazador (478, niv 13) | 12-16 | crafteo |
| Cazador | 25 | Armadura de Placas Completa (195, niv 20) | 35-38 | tienda | Armadura de Placas Completa (Bajos) (243, niv 20) | 35-38 | Celada (405, niv 18) | 15-20 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Arco Élfico (899, niv 25) | 14-19 | crafteo |
| Cazador | 30 | Armadura de Placas Completa +1 (390, niv 30) | 40-44 | crafteo | Armadura Bruñida (Bajos) (500, niv 30) | 40-45 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo | Escudo de León (658, niv 30) | 15-15 | crafteo | Arco Élfico (899, niv 25) | 14-19 | crafteo |
| Cazador | 35 | Armadura de Placas Completa +2 (391, niv 34) | 45-48 | crafteo | Armadura de Placas Completa +2 (Bajos) (393, niv 34) | 45-48 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo | Arco Élfico (899, niv 25) | 14-19 | crafteo |
| Cazador | 40 | Armadura de Dragón Rojo (481, niv 40) | 50-50 | crafteo | Armadura de Dragón Rojo (Bajos) (483, niv 40) | 50-50 | Casco Dorado (661, niv 36) | 35-40 | crafteo | Escudo Mediano (1268, niv 38) | 18-18 | crafteo | Arco Élfico (899, niv 25) | 14-19 | crafteo |
| Cazador | 45 | Armadura de Dragón Negro (1217, niv 45) | 50-58 | crafteo | Armadura de Dragón Negro (Bajos) (1218, niv 45) | 50-58 | Casco Bifurcado (1078, niv 45) | 40-45 | crafteo | Escudo Dual (1267, niv 42) | 20-20 | crafteo | Arco Caza Demonios (666, niv 45) | 20-60 | crafteo |
| Cazador | 50 | Armadura Legendaria (1211, niv 50) | 54-60 | crafteo | Armadura Legendaria (Bajos) (1212, niv 50) | 54-60 | Casco Vikingo (1079, niv 50) | 45-50 | crafteo | Escudo de Torre +1 (1002, niv 50) | 23-23 | crafteo | Arco Caza Demonios (666, niv 45) | 20-60 | crafteo |
| Mercenario | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda | Espada Larga (2, niv 0) | 4-8 | tienda |
| Mercenario | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Espada Larga (2, niv 0) | 4-8 | tienda |
| Mercenario | 10 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Casco de Campeón (132, niv 6) | 5-10 | tienda | Escudo de Hierro (128, niv 6) | 7-7 | tienda | Alabarda (126, niv 10) | 8-16 | tienda |
| Mercenario | 15 | Cota de Mallas +1 (1271, niv 15) | 25-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Almete de Hierro (131, niv 12) | 10-15 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Spatha (569, niv 15) | 16-19 | tienda |
| Mercenario | 20 | Armadura de Placas Completa (195, niv 20) | 35-38 | tienda | Armadura de Placas Completa (Bajos) (243, niv 20) | 35-38 | Celada (405, niv 18) | 15-20 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Spatha (569, niv 15) | 16-19 | tienda |
| Mercenario | 25 | Armadura de Placas Completa (195, niv 20) | 35-38 | tienda | Armadura de Placas Completa (Bajos) (243, niv 20) | 35-38 | Celada (405, niv 18) | 15-20 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Spatha (569, niv 15) | 16-19 | tienda |
| Mercenario | 30 | Armadura de Placas Completa +1 (390, niv 30) | 40-44 | crafteo | Armadura Bruñida (Bajos) (500, niv 30) | 40-45 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo | Escudo de León (658, niv 30) | 15-15 | crafteo | Hacha de Plata (1243, niv 30) | 18-23 | crafteo |
| Mercenario | 35 | Armadura de Placas Completa +2 (391, niv 34) | 45-48 | crafteo | Armadura de Placas Completa +2 (Bajos) (393, niv 34) | 45-48 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo | Hacha Saramiana (1244, niv 35) | 19-24 | crafteo |
| Mercenario | 40 | Armadura de Dragón Rojo (481, niv 40) | 50-50 | crafteo | Armadura de Dragón Rojo (Bajos) (483, niv 40) | 50-50 | Casco Dorado (661, niv 36) | 35-40 | crafteo | Escudo Mediano (1268, niv 38) | 18-18 | crafteo | Espada Saramiana (1257, niv 40) | 20-23 | crafteo |
| Mercenario | 45 | Armadura de Dragón Negro (1217, niv 45) | 50-58 | crafteo | Armadura de Dragón Negro (Bajos) (1218, niv 45) | 50-58 | Casco Bifurcado (1078, niv 45) | 40-45 | crafteo | Escudo de Torre (1003, niv 44) | 22-22 | crafteo | Espada Saramiana (1257, niv 40) | 20-23 | crafteo |
| Mercenario | 50 | Armadura Legendaria (1211, niv 50) | 54-60 | crafteo | Armadura Legendaria (Bajos) (1212, niv 50) | 54-60 | Casco Vikingo (1079, niv 50) | 45-50 | crafteo | Escudo de Torre +1 (1002, niv 50) | 23-23 | crafteo | Espada Saramiana (1257, niv 40) | 20-23 | crafteo |
| Pescador | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda | Espada Larga (2, niv 0) | 4-8 | tienda |
| Pescador | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Espada Larga (2, niv 0) | 4-8 | tienda |
| Pescador | 10 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Espada Larga (2, niv 0) | 4-8 | tienda |
| Pescador | 15 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Espada Corta +1 (743, niv 15) | 6-9 | crafteo |
| Pescador | 20 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Daga de Plata (559, niv 18) | 7-9 | crafteo |
| Pescador | 25 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga de Plata (559, niv 18) | 7-9 | crafteo |
| Pescador | 30 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Ígnea (1261, niv 30) | 12-17 | crafteo |
| Pescador | 35 | Pantalones Arabicos (182, niv 35) | 30-32 | crafteo | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Ígnea (1261, niv 30) | 12-17 | crafteo |
| Pescador | 40 | Pantalones Arabicos (182, niv 35) | 30-32 | crafteo | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Ígnea (1261, niv 30) | 12-17 | crafteo |
| Pescador | 45 | Pantalones Arabicos (182, niv 35) | 30-32 | crafteo | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Infernal (740, niv 45) | 14-19 | crafteo |
| Pescador | 50 | Pantalones Arabicos (182, niv 35) | 30-32 | crafteo | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Infernal (740, niv 45) | 14-19 | crafteo |
| Herrero | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda | Espada Larga (2, niv 0) | 4-8 | tienda |
| Herrero | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Espada Larga (2, niv 0) | 4-8 | tienda |
| Herrero | 10 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Casco de Campeón (132, niv 6) | 5-10 | tienda | Escudo de Hierro (128, niv 6) | 7-7 | tienda | Alabarda (126, niv 10) | 8-16 | tienda |
| Herrero | 15 | Cota de Mallas +1 (1271, niv 15) | 25-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Almete de Hierro (131, niv 12) | 10-15 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Spatha (569, niv 15) | 16-19 | tienda |
| Herrero | 20 | Armadura de Placas Completa (195, niv 20) | 35-38 | tienda | Armadura de Placas Completa (Bajos) (243, niv 20) | 35-38 | Celada (405, niv 18) | 15-20 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Spatha (569, niv 15) | 16-19 | tienda |
| Herrero | 25 | Armadura de Placas Completa (195, niv 20) | 35-38 | tienda | Armadura de Placas Completa (Bajos) (243, niv 20) | 35-38 | Celada (405, niv 18) | 15-20 | tienda | Escudo Imperial (133, niv 15) | 12-12 | tienda | Spatha (569, niv 15) | 16-19 | tienda |
| Herrero | 30 | Armadura de Placas Completa +1 (390, niv 30) | 40-44 | crafteo | Armadura de Placas Completa +1 (Bajos) (392, niv 30) | 40-44 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo | Escudo de León (658, niv 30) | 15-15 | crafteo | Hacha de Plata (1243, niv 30) | 18-23 | crafteo |
| Herrero | 35 | Armadura de Placas Completa +2 (391, niv 34) | 45-48 | crafteo | Armadura de Placas Completa +2 (Bajos) (393, niv 34) | 45-48 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo |
| Herrero | 40 | Armadura de Placas Completa +2 (391, niv 34) | 45-48 | crafteo | Armadura de Placas Completa +2 (Bajos) (393, niv 34) | 45-48 | Casco Dorado (661, niv 36) | 35-40 | crafteo | Escudo Mediano (1268, niv 38) | 18-18 | crafteo | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo |
| Herrero | 45 | Armadura de Placas Completa +2 (391, niv 34) | 45-48 | crafteo | Armadura de Placas Completa +2 (Bajos) (393, niv 34) | 45-48 | Casco Bifurcado (1078, niv 45) | 40-45 | crafteo | Escudo de Torre (1003, niv 44) | 22-22 | crafteo | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo |
| Herrero | 50 | Armadura de Placas Completa +2 (391, niv 34) | 45-48 | crafteo | Armadura de Placas Completa +2 (Bajos) (393, niv 34) | 45-48 | Casco Bifurcado (1078, niv 45) | 40-45 | crafteo | Escudo de Torre +1 (1002, niv 50) | 23-23 | crafteo | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo |
| Leñador | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda | Espada Larga (2, niv 0) | 4-8 | tienda |
| Leñador | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Espada Larga (2, niv 0) | 4-8 | tienda |
| Leñador | 10 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Hacha Bárbara (159, niv 10) | 7-15 | tienda |
| Leñador | 15 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Hacha de Dos Filos (129, niv 12) | 8-20 | tienda |
| Leñador | 20 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Hacha de Dos Filos (129, niv 12) | 8-20 | tienda |
| Leñador | 25 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Hacha de Dos Filos (129, niv 12) | 8-20 | tienda |
| Leñador | 30 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Ígnea (1261, niv 30) | 12-17 | crafteo |
| Leñador | 35 | Pantalones Arabicos (182, niv 35) | 30-32 | crafteo | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Ígnea (1261, niv 30) | 12-17 | crafteo |
| Leñador | 40 | Pantalones Arabicos (182, niv 35) | 30-32 | crafteo | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Ígnea (1261, niv 30) | 12-17 | crafteo |
| Leñador | 45 | Pantalones Arabicos (182, niv 35) | 30-32 | crafteo | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Infernal (740, niv 45) | 14-19 | crafteo |
| Leñador | 50 | Pantalones Arabicos (182, niv 35) | 30-32 | crafteo | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Infernal (740, niv 45) | 14-19 | crafteo |
| Minero | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda | Espada Larga (2, niv 0) | 4-8 | tienda |
| Minero | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Espada Larga (2, niv 0) | 4-8 | tienda |
| Minero | 10 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Hierro (128, niv 6) | 7-7 | tienda | Martillo de Piedra (401, niv 10) | 7-14 | tienda |
| Minero | 15 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Hierro (128, niv 6) | 7-7 | tienda | Hacha de Dos Filos (129, niv 12) | 8-20 | tienda |
| Minero | 20 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Hierro (128, niv 6) | 7-7 | tienda | Hacha de Dos Filos (129, niv 12) | 8-20 | tienda |
| Minero | 25 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Hierro (128, niv 6) | 7-7 | tienda | Hacha de Dos Filos (129, niv 12) | 8-20 | tienda |
| Minero | 30 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Hierro (128, niv 6) | 7-7 | tienda | Daga Ígnea (1261, niv 30) | 12-17 | crafteo |
| Minero | 35 | Pantalones Arabicos (182, niv 35) | 30-32 | crafteo | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Hierro (128, niv 6) | 7-7 | tienda | Daga Ígnea (1261, niv 30) | 12-17 | crafteo |
| Minero | 40 | Pantalones Arabicos (182, niv 35) | 30-32 | crafteo | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Hierro (128, niv 6) | 7-7 | tienda | Daga Ígnea (1261, niv 30) | 12-17 | crafteo |
| Minero | 45 | Pantalones Arabicos (182, niv 35) | 30-32 | crafteo | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Hierro (128, niv 6) | 7-7 | tienda | Daga Infernal (740, niv 45) | 14-19 | crafteo |
| Minero | 50 | Pantalones Arabicos (182, niv 35) | 30-32 | crafteo | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Hierro (128, niv 6) | 7-7 | tienda | Daga Infernal (740, niv 45) | 14-19 | crafteo |
| Carpintero | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda | Espada Larga (2, niv 0) | 4-8 | tienda |
| Carpintero | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Espada Larga (2, niv 0) | 4-8 | tienda |
| Carpintero | 10 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Hacha Bárbara (159, niv 10) | 7-15 | tienda |
| Carpintero | 15 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Hacha Bárbara (159, niv 10) | 7-15 | tienda |
| Carpintero | 20 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Hacha Bárbara (159, niv 10) | 7-15 | tienda |
| Carpintero | 25 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Hacha Bárbara (159, niv 10) | 7-15 | tienda |
| Carpintero | 30 | Armadura de Cazador (360, niv 10) | 20-25 | tienda | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Ígnea (1261, niv 30) | 12-17 | crafteo |
| Carpintero | 35 | Pantalones Arabicos (182, niv 35) | 30-32 | crafteo | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Ígnea (1261, niv 30) | 12-17 | crafteo |
| Carpintero | 40 | Pantalones Arabicos (182, niv 35) | 30-32 | crafteo | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Ígnea (1261, niv 30) | 12-17 | crafteo |
| Carpintero | 45 | Pantalones Arabicos (182, niv 35) | 30-32 | crafteo | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Infernal (740, niv 45) | 14-19 | crafteo |
| Carpintero | 50 | Pantalones Arabicos (182, niv 35) | 30-32 | crafteo | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Infernal (740, niv 45) | 14-19 | crafteo |
| Sastre | 1 | Túnica de Aprendiz (238, niv 1) | 5-10 | tienda | Traje de Novio (Bajos) (236, niv 0) | 6-6 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda | Espada Corta (164, niv 0) | 1-6 | tienda |
| Sastre | 5 | Túnica de Aprendiz (238, niv 1) | 5-10 | tienda | Traje de Novio (Bajos) (236, niv 0) | 6-6 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Daga +2 (365, niv 4) | 3-5 | tienda |
| Sastre | 10 | Túnica Ceremonial (239, niv 10) | 15-25 | tienda | Túnica Reforzada (Bajos) (525, niv 8) | 10-16 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Daga +3 (366, niv 6) | 4-6 | tienda |
| Sastre | 15 | Túnica Ceremonial (239, niv 10) | 15-25 | tienda | Túnica del Aventurero (Bajos) (1226, niv 15) | 25-28 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Espada Corta +1 (743, niv 15) | 6-9 | crafteo |
| Sastre | 20 | Túnica de las Penumbras (528, niv 18) | 25-30 | tienda | Túnica del Aventurero (Bajos) (1226, niv 15) | 25-28 | Celada (405, niv 18) | 15-20 | tienda | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo | Daga de Plata (559, niv 18) | 7-9 | crafteo |
| Sastre | 25 | Túnica Infernal (45, niv 22) | 25-30 | tienda | Túnica Celestial (Bajos) (1363, niv 22) | 25-30 | Celada (405, niv 18) | 15-20 | tienda | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga de Plata (559, niv 18) | 7-9 | crafteo |
| Sastre | 30 | Túnica de Absorción Mágica (RM +15) (1090, niv 30) | 34-37 RM15 | crafteo | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Celada (405, niv 18) | 15-20 | tienda | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Ígnea (1261, niv 30) | 12-17 | crafteo |
| Sastre | 35 | Túnica de Absorción Mágica (RM +15) (1090, niv 30) | 34-37 RM15 | crafteo | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Celada (405, niv 18) | 15-20 | tienda | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Ígnea (1261, niv 30) | 12-17 | crafteo |
| Sastre | 40 | Túnica de Absorción Mágica (RM +5) (1091, niv 40) | 38-42 RM5 | crafteo | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Celada (405, niv 18) | 15-20 | tienda | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Ígnea (1261, niv 30) | 12-17 | crafteo |
| Sastre | 45 | Túnica de Absorción Mágica (RM +5) (1091, niv 40) | 38-42 RM5 | crafteo | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Celada (405, niv 18) | 15-20 | tienda | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Infernal (740, niv 45) | 14-19 | crafteo |
| Sastre | 50 | Túnica Dorada (519, niv 50) | 42-46 | crafteo | Túnica Dorada (Bajos) (518, niv 50) | 42-46 | Celada (405, niv 18) | 15-20 | tienda | Escudo Arcano (1358, niv 25) | 7-7 | crafteo | Daga Infernal (740, niv 45) | 14-19 | crafteo |

### Armaduras de facción (aparte de la tabla, D-390, D-410)

| facción | rango | nivel | pesadas (Gue/Pal/Gla/Caz/Mer/Cle; Herrero) | livianas (Ase/Lad; Pes/Leñ/Min/Car) | túnicas (Mag/Cle/Bar/Dru/Nig; Sastre) | vende |
|---|---|---|---|---|---|---|
| Armada Real / Caos | 1.ª jerarquía | 40 | 45-49 | 39-43 | 35-40 | Intendente (621 Nix / 623 Orac) |
| Armada Real / Caos | 2.ª jerarquía | 43 | 48-52 | 41-45 | 38-42 | Intendente Mayor (622 / 624) |
| Milicia | 1.ª jerarquía | 40 | 45-49 (Vestimentas de Miliciano, 1588) | 39-43 (Armadura de Asesino Miliciano, 1599, nueva) | 35-40 (Túnica de Hechicero Miliciano, 1597, nueva) | Intendente de la Milicia (625 Illiandor) |
| Milicia | 2.ª jerarquía | 43 | 48-52 (1590) | 41-45 (1601, nueva) | 38-42 (Túnica de Hechicero Miliciano de 2ª, 1592) | ídem |

Referencias: Sacro I pesada 42–46,5, Sacro II 46,5–52 y Sacro III 52,5–55; livianas Pieles 40 (Sacro
I) y Cuero Endurecido RM +10 44 (Sacro III); túnicas Absorción RM +15 35,5 (Sacro I), RM +5 40 (Sacro
II), Dorada 44 (Sacro IV). Todas tienen versión para bajos y no se caen al morir.

- **Nivel y entrega** (D-410, regla del dueño: *la armadura de facción se suele sacar después del
  nivel 40, después de matar a cierta cantidad de personajes*). `MinELV` 40 la 1.ª jerarquía y 43
  la 2.ª (por debajo del Sacro III, 44). Con `[compat] corregir_facciones` no se entrega ni se
  vende una armadura que todavía no se puede vestir: el noble enlista igual que antes (Armada y
  Milicia nivel 25, Caos 40, con sus muertes), pero la ropa de 1.ª llega con `/RECOMPENSA` al
  nivel 40; la de 2.ª en el rango de siempre (6, la Milicia 4) y nivel 43. `/RECOMPENSA` entrega
  la que falta (no la repite si está en el inventario o el banco; el VB6 regalaba la de 2.ª en
  cada rango desde el 6) y avisa el nivel si todavía no llega. El intendente pide el nivel
  además del ejército y el rango.
- **Rangos y muertes: pendiente del plan del dueño.** *"Las jerarquías de facción van de acuerdo a
  cuántos mataron de otras facciones; todavía no lo planifiqué, lo dejamos para después."* Las
  muertes para enlistarse y las tablas de rango (`matadosArmada`/`matadosCaos`/`matadosMilicia`,
  `ao-game/src/facciones.rs`) siguen como estaban; D-410 sólo agrega el nivel.
- **Reparto** (`[compat] corregir_facciones`, `ao-game/src/facciones.rs`): cada clase recibe la de su
  clase en la Armada y el Caos (las 11 de `ropa_por_clase`); las que el VB6 no lista (Ladrón y
  trabajadores) reciben la de su tipo: la liviana del Asesino (Ladrón, Pescador, Leñador, Minero,
  Carpintero), la pesada del Mercenario (Herrero) o la túnica del Mago (Sastre). Antes el Ladrón
  recibía la pesada del Mercenario. En la Milicia, que tenía una sola armadura para todos (las
  Vestimentas de Miliciano), el ingreso y el rango 4 dan la de su tipo (`ropa_milicia_por_tipo`);
  el rango 4 ya no "baja" a quien tenía una mejor (antes daba 1590/1591 a todos). Las listas de
  clases (`CP`) de las 100 armaduras siguen el mismo reparto por tipo, así que el Intendente le
  vende a cada uno sólo las de su tipo (el Clérigo puede vestir pesada o túnica).
- **Colores** (sin gráficos nuevos): Armada Real / Sagrada Orden en azul, Caos en rojo y negro,
  Milicia en naranja. Se cambiaron los cuerpos que no seguían esa regla: Armada pesada de 2.ª
  (altos) 156 → 169 (placas azules), Túnica de Mago Imperial de 2.ª 163 → 407 (túnica azul), Caos
  pesada de 2.ª (altos) 232 → 322 (placas rojas), Caos pesada de 1.ª (bajos) 81 → 23, y en la
  Milicia los cuerpos de demonio y de hombre lobo (447, 448, 450) → 420/421 (cuero naranja) y 216
  (túnica naranja, bajos). Casco Imperial (659) con el casco azul y dorado (Anim 5).
- **Guardias de facción** (`NPCs.dat`) con el mismo juego de colores: Sagrada Orden / Armada
  cuerpo 169 o 164 (túnicas 407), casco 5 o gorro 31, escudo 23; Caos cuerpo 322, 155 o 165, casco
  6 o gorro 32, escudo 17; Milicia cuerpo 420 o 217, casco 12 o gorro 14, escudo 3.
- Lo que no tiene gráfico (apéndice C, C12–C15): placas naranjas para la Milicia, cuerpos propios
  de 2.ª jerarquía para la Milicia, armadura liviana de facción con diseño propio (hoy la del
  Asesino de cada facción) y la pesada de 2.ª de la Armada para bajos (323 es blanca y dorada).

## Progresión nivel a nivel

Para cada clase, el nivel en que cambia lo mejor que puede usar en cada lugar (los niveles que no
aparecen no cambian nada). "Cuerpo (bajos)" es la línea de Enano y Gnomo.

#### Mago

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Túnica de Aprendiz (238) | 5-10 | tienda |
| 1 | Arma | Espada Corta (164) | 1-6 | tienda |
| 1 | Cuerpo (bajos) | Traje de Novio (Bajos) (236) | 6-6 | tienda |
| 4 | Arma | Daga +2 (365) | 3-5 | tienda |
| 6 | Cuerpo | Túnica de Mago (196) | 8-12 | tienda |
| 6 | Cabeza | Gorro de Aprendiz de Mago (1236) | 2-5 | tienda |
| 6 | Arma | Daga +3 (366) | 4-6 | tienda |
| 8 | Cuerpo | Túnica de Monje (381) | 10-16 | tienda |
| 8 | Arma | Báculo Arcano (400) | 10-16 | tienda |
| 8 | Cuerpo (bajos) | Túnica Reforzada (Bajos) (525) | 10-16 | tienda |
| 10 | Cuerpo | Túnica Ceremonial (239) | 15-25 | tienda |
| 12 | Cabeza | Gorro de Aprendiz de Mago (1238) | 5-8 | tienda |
| 15 | Cabeza | Gorro de Aprendiz de Mago (1237) | 8-11 | tienda |
| 15 | Cuerpo (bajos) | Túnica del Aventurero (Bajos) (1226) | 25-28 | tienda |
| 18 | Cuerpo | Túnica de las Penumbras (528) | 25-30 | tienda |
| 20 | Cabeza | Gorro de Hechicería (1239) | 11-14 | tienda |
| 22 | Cuerpo | Túnica Infernal (45) | 25-30 | tienda |
| 22 | Cuerpo (bajos) | Túnica Celestial (Bajos) (1363) | 25-30 | tienda |
| 24 | Arma | Báculo de Aquâlin (1248) | 16-17 | tienda |
| 28 | Cabeza | Gorro de Hechicería (1240) | 14-17 | tienda |
| 28 | Arma | Báculo de Larzüll (1252) | 17-20 | crafteo |
| 30 | Cuerpo | Túnica de Absorción Mágica (RM +15) (1090) | 34-37 RM15 | crafteo |
| 30 | Cabeza | Gorro Ancestral (1202) | 19-22 | crafteo |
| 30 | Cuerpo (bajos) | Túnica de Absorción Mágica (RM +15) (Bajos) (1092) | 34-37 RM15 | crafteo |
| 35 | Arma | Baculo Del Deseo (710) | 6-12 | crafteo |
| 40 | Cuerpo | Túnica de Absorción Mágica (RM +5) (1091) | 38-42 RM5 | crafteo |
| 40 | Cabeza | Gorro Ígneo (1203) | 21-24 | crafteo |
| 45 | Cabeza | Gorro Arcano (1206) | 25-25 | crafteo |
| 50 | Cuerpo | Túnica Dorada (519) | 42-46 | crafteo |
| 50 | Cuerpo (bajos) | Túnica Dorada (Bajos) (518) | 42-46 | crafteo |

#### Clérigo

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda |
| 1 | Arma | Espada Larga (2) | 4-8 | tienda |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda |
| 6 | Cabeza | Casco de Campeón (132) | 5-10 | tienda |
| 6 | Escudo | Escudo de Hierro (128) | 7-7 | tienda |
| 8 | Cuerpo | Cota de Mallas (359) | 15-20 | tienda |
| 8 | Cuerpo (bajos) | Cota de Mallas (Bajos) (1022) | 15-20 | tienda |
| 10 | Cuerpo | Túnica Ceremonial (239) | 15-25 | tienda |
| 10 | Arma | Martillo de Piedra (401) | 7-14 | tienda |
| 12 | Cabeza | Almete de Hierro (131) | 10-15 | tienda |
| 15 | Cuerpo | Cota de Mallas +1 (1271) | 25-25 | tienda |
| 15 | Escudo | Escudo Imperial (133) | 12-12 | tienda |
| 15 | Arma | Spatha (569) | 16-19 | tienda |
| 15 | Cuerpo (bajos) | Túnica del Aventurero (Bajos) (1226) | 25-28 | tienda |
| 18 | Cuerpo | Túnica de las Penumbras (528) | 25-30 | tienda |
| 18 | Cabeza | Celada (405) | 15-20 | tienda |
| 20 | Cuerpo | Armadura de Placas Completa (195) | 35-38 | tienda |
| 20 | Cuerpo (bajos) | Armadura de Placas Completa (Bajos) (243) | 35-38 | tienda |
| 26 | Cabeza | Celada Bárbara (1277) | 20-25 | tienda |
| 30 | Cuerpo | Armadura de Placas Completa +1 (390) | 40-44 | crafteo |
| 30 | Cabeza | Casco Pretoriano (990) | 28-32 | crafteo |
| 30 | Escudo | Escudo de León (658) | 15-15 | crafteo |
| 30 | Arma | Martillo de Guerra +1 (1148) | 20-20 | crafteo |
| 30 | Cuerpo (bajos) | Armadura de Placas Completa +1 (Bajos) (392) | 40-44 | crafteo |
| 34 | Cuerpo | Armadura de Placas Completa +2 (391) | 45-48 | crafteo |
| 34 | Escudo | Escudo de León +1 (1100) | 16-16 | crafteo |
| 34 | Cuerpo (bajos) | Armadura de Placas Completa +2 (Bajos) (393) | 45-48 | crafteo |
| 35 | Arma | Espada de Lazurt +1 (747) | 19-25 | crafteo |
| 36 | Cabeza | Casco Dorado (661) | 35-40 | crafteo |
| 38 | Escudo | Escudo Mediano (1268) | 18-18 | crafteo |
| 42 | Cabeza | Casco Legendario (1276) | 40-40 | crafteo |
| 42 | Escudo | Escudo Dual (1267) | 20-20 | crafteo |
| 45 | Cuerpo | Armadura de Placas Dorada (RM +10) (1093) | 46-50 RM10 | crafteo |
| 45 | Cabeza | Casco Bifurcado (1078) | 40-45 | crafteo |
| 45 | Cuerpo (bajos) | Armadura de Placas Dorada (RM +10) (Bajos) (1101) | 46-50 RM10 | crafteo |

#### Bardo

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda |
| 1 | Arma | Espada Corta (164) | 1-6 | tienda |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo |
| 4 | Arma | Daga +2 (365) | 3-5 | tienda |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda |
| 6 | Cabeza | Gorro de Aprendiz de Mago (1236) | 2-5 | tienda |
| 6 | Arma | Daga +3 (366) | 4-6 | tienda |
| 8 | Cuerpo (bajos) | Túnica Reforzada (Bajos) (525) | 10-16 | tienda |
| 10 | Cuerpo | Túnica Ceremonial (239) | 15-25 | tienda |
| 12 | Cabeza | Gorro de Aprendiz de Mago (1238) | 5-8 | tienda |
| 12 | Arma | Daga +4 (367) | 5-7 | crafteo |
| 13 | Arma | Daga +5 (746) | 6-8 | crafteo |
| 15 | Cabeza | Gorro de Aprendiz de Mago (1237) | 8-11 | tienda |
| 15 | Arma | Espada Corta +1 (743) | 6-9 | crafteo |
| 15 | Cuerpo (bajos) | Túnica del Aventurero (Bajos) (1226) | 25-28 | tienda |
| 18 | Cuerpo | Túnica de las Penumbras (528) | 25-30 | tienda |
| 18 | Arma | Daga de Plata (559) | 7-9 | crafteo |
| 20 | Cabeza | Gorro de Hechicería (1239) | 11-14 | tienda |
| 22 | Cuerpo | Túnica Infernal (45) | 25-30 | tienda |
| 22 | Cuerpo (bajos) | Túnica Celestial (Bajos) (1363) | 25-30 | tienda |
| 25 | Escudo | Escudo Arcano (1358) | 7-7 | crafteo |
| 28 | Cabeza | Gorro de Hechicería (1240) | 14-17 | tienda |
| 30 | Cuerpo | Túnica de Absorción Mágica (RM +15) (1090) | 34-37 RM15 | crafteo |
| 30 | Cabeza | Gorro Ancestral (1202) | 19-22 | crafteo |
| 30 | Arma | Daga Ígnea (1261) | 12-17 | crafteo |
| 30 | Cuerpo (bajos) | Túnica de Absorción Mágica (RM +15) (Bajos) (1092) | 34-37 RM15 | crafteo |
| 40 | Cuerpo | Túnica de Absorción Mágica (RM +5) (1091) | 38-42 RM5 | crafteo |
| 40 | Cabeza | Gorro Ígneo (1203) | 21-24 | crafteo |
| 45 | Cuerpo | Armadura de Cuero Endurecido (RM +10) (1139) | 42-46 RM10 | crafteo |
| 45 | Cabeza | Gorro Arcano (1206) | 25-25 | crafteo |
| 45 | Arma | Daga Infernal (740) | 14-19 | crafteo |
| 50 | Cuerpo (bajos) | Túnica Dorada (Bajos) (518) | 42-46 | crafteo |

#### Druida

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda |
| 1 | Arma | Arco Simple Reforzado (1001) | 7-10 | tienda |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda |
| 6 | Cabeza | Gorro de Aprendiz de Mago (1236) | 2-5 | tienda |
| 6 | Arma | Arco Compuesto (479) | 9-12 | tienda |
| 8 | Arma | Báculo Arcano (400) | 10-16 | tienda |
| 8 | Cuerpo (bajos) | Túnica Reforzada (Bajos) (525) | 10-16 | tienda |
| 10 | Cuerpo | Túnica Ceremonial (239) | 15-25 | tienda |
| 12 | Cabeza | Gorro de Aprendiz de Mago (1238) | 5-8 | tienda |
| 15 | Cabeza | Gorro de Aprendiz de Mago (1237) | 8-11 | tienda |
| 15 | Cuerpo (bajos) | Túnica del Aventurero (Bajos) (1226) | 25-28 | tienda |
| 18 | Cuerpo | Túnica de las Penumbras (528) | 25-30 | tienda |
| 20 | Cabeza | Gorro de Hechicería (1239) | 11-14 | tienda |
| 22 | Cuerpo | Túnica Infernal (45) | 25-30 | tienda |
| 22 | Cuerpo (bajos) | Túnica Celestial (Bajos) (1363) | 25-30 | tienda |
| 24 | Arma | Báculo de Aquâlin (1248) | 16-17 | tienda |
| 25 | Escudo | Escudo Arcano (1358) | 7-7 | crafteo |
| 28 | Cabeza | Gorro de Hechicería (1240) | 14-17 | tienda |
| 28 | Arma | Báculo de Larzüll (1252) | 17-20 | crafteo |
| 30 | Cuerpo | Armadura de Pieles (872) | 40-40 | crafteo |
| 30 | Cabeza | Gorro Ancestral (1202) | 19-22 | crafteo |
| 30 | Cuerpo (bajos) | Armadura de Pieles (Bajos) (356) | 40-40 | crafteo |
| 35 | Arma | Baculo Del Deseo (710) | 6-12 | crafteo |
| 40 | Cuerpo | Túnica de Absorción Mágica (RM +5) (1091) | 38-42 RM5 | crafteo |
| 40 | Cabeza | Gorro Ígneo (1203) | 21-24 | crafteo |
| 45 | Cabeza | Gorro Arcano (1206) | 25-25 | crafteo |
| 50 | Cuerpo | Túnica Dorada (519) | 42-46 | crafteo |
| 50 | Cuerpo (bajos) | Túnica Dorada (Bajos) (518) | 42-46 | crafteo |

#### Nigromante

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda |
| 1 | Arma | Arco Simple Reforzado (1001) | 7-10 | tienda |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda |
| 6 | Cabeza | Casco de Campeón (132) | 5-10 | tienda |
| 6 | Escudo | Escudo de Hierro (128) | 7-7 | tienda |
| 6 | Arma | Arco Compuesto (479) | 9-12 | tienda |
| 8 | Cuerpo | Cota de Mallas (359) | 15-20 | tienda |
| 8 | Arma | Báculo Arcano (400) | 10-16 | tienda |
| 8 | Cuerpo (bajos) | Cota de Mallas (Bajos) (1022) | 15-20 | tienda |
| 10 | Cuerpo | Túnica Ceremonial (239) | 15-25 | tienda |
| 12 | Cabeza | Almete de Hierro (131) | 10-15 | tienda |
| 15 | Cuerpo | Cota de Mallas +1 (1271) | 25-25 | tienda |
| 15 | Escudo | Escudo Imperial (133) | 12-12 | tienda |
| 15 | Cuerpo (bajos) | Túnica del Aventurero (Bajos) (1226) | 25-28 | tienda |
| 18 | Cuerpo | Túnica de las Penumbras (528) | 25-30 | tienda |
| 18 | Cabeza | Celada (405) | 15-20 | tienda |
| 22 | Cuerpo | Túnica Infernal (45) | 25-30 | tienda |
| 22 | Cuerpo (bajos) | Túnica Celestial (Bajos) (1363) | 25-30 | tienda |
| 24 | Arma | Báculo de Aquâlin (1248) | 16-17 | tienda |
| 26 | Cabeza | Celada Bárbara (1277) | 20-25 | tienda |
| 28 | Arma | Báculo de Larzüll (1252) | 17-20 | crafteo |
| 30 | Cuerpo | Túnica de Absorción Mágica (RM +15) (1090) | 34-37 RM15 | crafteo |
| 30 | Cabeza | Casco Pretoriano (990) | 28-32 | crafteo |
| 30 | Escudo | Escudo de León (658) | 15-15 | crafteo |
| 30 | Cuerpo (bajos) | Túnica de Absorción Mágica (RM +15) (Bajos) (1092) | 34-37 RM15 | crafteo |
| 34 | Escudo | Escudo de León +1 (1100) | 16-16 | crafteo |
| 35 | Arma | Baculo Del Deseo (710) | 6-12 | crafteo |
| 36 | Cabeza | Casco Dorado (661) | 35-40 | crafteo |
| 40 | Cuerpo | Túnica de Absorción Mágica (RM +5) (1091) | 38-42 RM5 | crafteo |
| 45 | Cuerpo | Armadura de Nigromante (903) | 44-48 | crafteo |
| 45 | Cuerpo (bajos) | Armadura de Nigromante (Bajos) (1017) | 44-48 | crafteo |

#### Asesino

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda |
| 1 | Arma | Espada Corta (164) | 1-6 | tienda |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo |
| 4 | Arma | Daga +2 (365) | 3-5 | tienda |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda |
| 6 | Cabeza | Casco de Campeón (132) | 5-10 | tienda |
| 6 | Escudo | Escudo de Hierro (128) | 7-7 | tienda |
| 6 | Arma | Daga +3 (366) | 4-6 | tienda |
| 8 | Cuerpo | Cota de Mallas (359) | 15-20 | tienda |
| 8 | Cuerpo (bajos) | Cota de Mallas (Bajos) (1022) | 15-20 | tienda |
| 12 | Cabeza | Almete de Hierro (131) | 10-15 | tienda |
| 12 | Arma | Daga +4 (367) | 5-7 | crafteo |
| 13 | Arma | Daga +5 (746) | 6-8 | crafteo |
| 15 | Cuerpo | Cota de Mallas +1 (1271) | 25-25 | tienda |
| 15 | Escudo | Escudo Imperial (133) | 12-12 | tienda |
| 15 | Arma | Espada Corta +1 (743) | 6-9 | crafteo |
| 18 | Cabeza | Celada (405) | 15-20 | tienda |
| 18 | Arma | Daga de Plata (559) | 7-9 | crafteo |
| 26 | Cabeza | Celada Bárbara (1277) | 20-25 | tienda |
| 30 | Cuerpo | Armadura de Pieles (872) | 40-40 | crafteo |
| 30 | Cabeza | Casco Pretoriano (990) | 28-32 | crafteo |
| 30 | Escudo | Escudo de León (658) | 15-15 | crafteo |
| 30 | Arma | Daga Ígnea (1261) | 12-17 | crafteo |
| 30 | Cuerpo (bajos) | Armadura de Pieles (Bajos) (356) | 40-40 | crafteo |
| 34 | Escudo | Escudo de León +1 (1100) | 16-16 | crafteo |
| 36 | Cabeza | Casco Dorado (661) | 35-40 | crafteo |
| 42 | Cabeza | Casco Legendario (1276) | 40-40 | crafteo |
| 45 | Cuerpo | Armadura de Cuero Endurecido (RM +10) (1139) | 42-46 RM10 | crafteo |
| 45 | Arma | Daga Infernal (740) | 14-19 | crafteo |

#### Ladrón

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda |
| 1 | Arma | Espada Corta (164) | 1-6 | tienda |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo |
| 4 | Arma | Daga +2 (365) | 3-5 | tienda |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda |
| 6 | Arma | Daga +3 (366) | 4-6 | tienda |
| 8 | Cuerpo | Cota de Mallas (359) | 15-20 | tienda |
| 8 | Cuerpo (bajos) | Cota de Mallas (Bajos) (1022) | 15-20 | tienda |
| 10 | Cuerpo | Armadura de Cazador (360) | 20-25 | tienda |
| 10 | Cuerpo (bajos) | Armadura de Cazador (Bajos) (1005) | 20-25 | tienda |
| 12 | Arma | Daga +4 (367) | 5-7 | crafteo |
| 13 | Arma | Daga +5 (746) | 6-8 | crafteo |
| 15 | Cuerpo | Cota de Mallas +1 (1271) | 25-25 | tienda |
| 15 | Arma | Espada Corta +1 (743) | 6-9 | crafteo |
| 18 | Arma | Daga de Plata (559) | 7-9 | crafteo |
| 25 | Escudo | Escudo Arcano (1358) | 7-7 | crafteo |
| 30 | Cuerpo | Armadura de Pieles (872) | 40-40 | crafteo |
| 30 | Arma | Daga Ígnea (1261) | 12-17 | crafteo |
| 30 | Cuerpo (bajos) | Armadura de Pieles (Bajos) (356) | 40-40 | crafteo |
| 45 | Cuerpo | Armadura de Cuero Endurecido (RM +10) (1139) | 42-46 RM10 | crafteo |
| 45 | Arma | Daga Infernal (740) | 14-19 | crafteo |

#### Guerrero

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda |
| 1 | Arma | Espada Larga (2) | 4-8 | tienda |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda |
| 6 | Cabeza | Casco de Campeón (132) | 5-10 | tienda |
| 6 | Escudo | Escudo de Hierro (128) | 7-7 | tienda |
| 6 | Arma | Mandoble (19) | 4-10 | tienda |
| 8 | Cuerpo | Cota de Mallas (359) | 15-20 | tienda |
| 8 | Arma | Espada Vikinga (123) | 6-12 | tienda |
| 8 | Cuerpo (bajos) | Cota de Mallas (Bajos) (1022) | 15-20 | tienda |
| 9 | Arma | Cimitarra (399) | 6-14 | tienda |
| 10 | Cuerpo | Armadura de Cazador (360) | 20-25 | tienda |
| 10 | Arma | Alabarda (126) | 8-16 | tienda |
| 10 | Cuerpo (bajos) | Armadura de Cazador (Bajos) (1005) | 20-25 | tienda |
| 11 | Arma | Kodachi (748) | 10-14 | tienda |
| 12 | Cabeza | Almete de Hierro (131) | 10-15 | tienda |
| 12 | Arma | Katana (124) | 9-19 | tienda |
| 15 | Cuerpo | Cota de Mallas +1 (1271) | 25-25 | tienda |
| 15 | Escudo | Escudo Imperial (133) | 12-12 | tienda |
| 15 | Arma | Spatha (569) | 16-19 | tienda |
| 18 | Cabeza | Celada (405) | 15-20 | tienda |
| 20 | Cuerpo | Armadura de Placas Completa (195) | 35-38 | tienda |
| 20 | Cuerpo (bajos) | Armadura de Placas Completa (Bajos) (243) | 35-38 | tienda |
| 26 | Cabeza | Celada Bárbara (1277) | 20-25 | tienda |
| 28 | Arma | Hacha de Plata +1 (1245) | 18-20 | crafteo |
| 30 | Cuerpo | Armadura de Placas Completa +1 (390) | 40-44 | crafteo |
| 30 | Cabeza | Casco Pretoriano (990) | 28-32 | crafteo |
| 30 | Escudo | Escudo de León (658) | 15-15 | crafteo |
| 30 | Arma | Hacha de Plata (1243) | 18-23 | crafteo |
| 30 | Cuerpo (bajos) | Armadura Bruñida (Bajos) (500) | 40-45 | crafteo |
| 32 | Arma | Sica de Fuego (904) | 18-25 | crafteo |
| 34 | Cuerpo | Armadura de Placas Completa +2 (391) | 45-48 | crafteo |
| 34 | Escudo | Escudo de León +1 (1100) | 16-16 | crafteo |
| 34 | Cuerpo (bajos) | Armadura de Placas Completa +2 (Bajos) (393) | 45-48 | crafteo |
| 35 | Arma | Espada de Lazurt +1 (747) | 19-25 | crafteo |
| 36 | Cabeza | Casco Dorado (661) | 35-40 | crafteo |
| 38 | Escudo | Escudo Mediano (1268) | 18-18 | crafteo |
| 40 | Cuerpo | Armadura de Dragón Rojo (481) | 50-50 | crafteo |
| 40 | Cuerpo (bajos) | Armadura de Dragón Rojo (Bajos) (483) | 50-50 | crafteo |
| 41 | Cuerpo | Armadura de Dragón Verde (1214) | 50-53 | crafteo |
| 41 | Cuerpo (bajos) | Armadura de Dragón Verde (Bajos) (1215) | 50-53 | crafteo |
| 42 | Cuerpo | Cotas de Bandas Ocre (485) | 50-54 | crafteo |
| 42 | Cabeza | Casco Legendario (1276) | 40-40 | crafteo |
| 42 | Escudo | Escudo Dual (1267) | 20-20 | crafteo |
| 44 | Cuerpo | Armadura Escarlata (495) | 50-57 | crafteo |
| 44 | Escudo | Escudo de Torre (1003) | 22-22 | crafteo |
| 44 | Cuerpo (bajos) | Armadura de Esmeraldas (Bajos) (901) | 50-57 | crafteo |
| 45 | Cuerpo | Armadura de Dragón Negro (1217) | 50-58 | crafteo |
| 45 | Cabeza | Casco Bifurcado (1078) | 40-45 | crafteo |
| 45 | Arma | Harbinger Kin (668) | 25-26 | crafteo |
| 45 | Cuerpo (bajos) | Armadura de Dragón Negro (Bajos) (1218) | 50-58 | crafteo |
| 46 | Cuerpo | Armadura de Dragón Blanco (876) | 52-58 | crafteo |
| 46 | Cuerpo (bajos) | Armadura de Dragón Blanco (Bajos) (878) | 52-58 | crafteo |
| 50 | Cuerpo | Armadura Legendaria (1211) | 54-60 | crafteo |
| 50 | Cabeza | Casco Vikingo (1079) | 45-50 | crafteo |
| 50 | Escudo | Escudo de Torre +1 (1002) | 23-23 | crafteo |
| 50 | Cuerpo (bajos) | Armadura Legendaria (Bajos) (1212) | 54-60 | crafteo |

#### Paladín

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda |
| 1 | Arma | Espada Larga (2) | 4-8 | tienda |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda |
| 6 | Cabeza | Casco de Campeón (132) | 5-10 | tienda |
| 6 | Escudo | Escudo de Hierro (128) | 7-7 | tienda |
| 6 | Arma | Mandoble (19) | 4-10 | tienda |
| 8 | Cuerpo | Cota de Mallas (359) | 15-20 | tienda |
| 8 | Arma | Espada Vikinga (123) | 6-12 | tienda |
| 8 | Cuerpo (bajos) | Cota de Mallas (Bajos) (1022) | 15-20 | tienda |
| 9 | Arma | Cimitarra (399) | 6-14 | tienda |
| 10 | Arma | Alabarda (126) | 8-16 | tienda |
| 11 | Arma | Kodachi (748) | 10-14 | tienda |
| 12 | Cabeza | Almete de Hierro (131) | 10-15 | tienda |
| 12 | Arma | Katana (124) | 9-19 | tienda |
| 15 | Cuerpo | Cota de Mallas +1 (1271) | 25-25 | tienda |
| 15 | Escudo | Escudo Imperial (133) | 12-12 | tienda |
| 15 | Arma | Spatha (569) | 16-19 | tienda |
| 18 | Cabeza | Celada (405) | 15-20 | tienda |
| 20 | Cuerpo | Armadura de Placas Completa (195) | 35-38 | tienda |
| 20 | Cuerpo (bajos) | Armadura de Placas Completa (Bajos) (243) | 35-38 | tienda |
| 26 | Cabeza | Celada Bárbara (1277) | 20-25 | tienda |
| 28 | Arma | Hacha de Plata +1 (1245) | 18-20 | crafteo |
| 30 | Cuerpo | Armadura de Placas Completa +1 (390) | 40-44 | crafteo |
| 30 | Cabeza | Casco Pretoriano (990) | 28-32 | crafteo |
| 30 | Escudo | Escudo de León (658) | 15-15 | crafteo |
| 30 | Arma | Hacha de Plata (1243) | 18-23 | crafteo |
| 30 | Cuerpo (bajos) | Armadura Bruñida (Bajos) (500) | 40-45 | crafteo |
| 32 | Arma | Sica de Fuego (904) | 18-25 | crafteo |
| 34 | Cuerpo | Armadura de Placas Completa +2 (391) | 45-48 | crafteo |
| 34 | Escudo | Escudo de León +1 (1100) | 16-16 | crafteo |
| 34 | Cuerpo (bajos) | Armadura de Placas Completa +2 (Bajos) (393) | 45-48 | crafteo |
| 35 | Arma | Espada de Lazurt +1 (747) | 19-25 | crafteo |
| 36 | Cabeza | Casco Dorado (661) | 35-40 | crafteo |
| 38 | Escudo | Escudo Mediano (1268) | 18-18 | crafteo |
| 40 | Cuerpo | Armadura de Dragón Rojo (481) | 50-50 | crafteo |
| 40 | Cuerpo (bajos) | Armadura de Dragón Rojo (Bajos) (483) | 50-50 | crafteo |
| 41 | Cuerpo | Armadura de Dragón Verde (1214) | 50-53 | crafteo |
| 41 | Cuerpo (bajos) | Armadura de Dragón Verde (Bajos) (1215) | 50-53 | crafteo |
| 42 | Cuerpo | Cotas de Bandas Ocre (485) | 50-54 | crafteo |
| 42 | Cabeza | Casco Legendario (1276) | 40-40 | crafteo |
| 42 | Escudo | Escudo Dual (1267) | 20-20 | crafteo |
| 44 | Cuerpo | Armadura Escarlata (495) | 50-57 | crafteo |
| 44 | Escudo | Escudo de Torre (1003) | 22-22 | crafteo |
| 44 | Cuerpo (bajos) | Armadura de Esmeraldas (Bajos) (901) | 50-57 | crafteo |
| 45 | Cuerpo | Armadura de Dragón Negro (1217) | 50-58 | crafteo |
| 45 | Cabeza | Casco Bifurcado (1078) | 40-45 | crafteo |
| 45 | Cuerpo (bajos) | Armadura de Dragón Negro (Bajos) (1218) | 50-58 | crafteo |
| 46 | Cuerpo | Armadura de Dragón Blanco (876) | 52-58 | crafteo |
| 46 | Cuerpo (bajos) | Armadura de Dragón Blanco (Bajos) (878) | 52-58 | crafteo |
| 50 | Cuerpo | Armadura Legendaria (1211) | 54-60 | crafteo |
| 50 | Cuerpo (bajos) | Armadura Legendaria (Bajos) (1212) | 54-60 | crafteo |

#### Gladiador

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda |
| 1 | Arma | Espada Larga (2) | 4-8 | tienda |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda |
| 6 | Cabeza | Casco de Campeón (132) | 5-10 | tienda |
| 6 | Escudo | Escudo de Hierro (128) | 7-7 | tienda |
| 8 | Cuerpo | Cota de Mallas (359) | 15-20 | tienda |
| 8 | Cuerpo (bajos) | Cota de Mallas (Bajos) (1022) | 15-20 | tienda |
| 9 | Arma | Cimitarra (399) | 6-14 | tienda |
| 10 | Cuerpo | Armadura de Cazador (360) | 20-25 | tienda |
| 10 | Cuerpo (bajos) | Armadura de Cazador (Bajos) (1005) | 20-25 | tienda |
| 12 | Cabeza | Almete de Hierro (131) | 10-15 | tienda |
| 12 | Arma | Hacha de Dos Filos (129) | 8-20 | tienda |
| 15 | Cuerpo | Cota de Mallas +1 (1271) | 25-25 | tienda |
| 15 | Escudo | Escudo Imperial (133) | 12-12 | tienda |
| 16 | Arma | Hacha de Dos Filos +1 (1080) | 11-21 | tienda |
| 18 | Cabeza | Celada (405) | 15-20 | tienda |
| 20 | Cuerpo | Armadura de Placas Completa (195) | 35-38 | tienda |
| 20 | Cuerpo (bajos) | Armadura de Placas Completa (Bajos) (243) | 35-38 | tienda |
| 26 | Cabeza | Celada Bárbara (1277) | 20-25 | tienda |
| 30 | Cuerpo | Armadura de Placas Completa +1 (390) | 40-44 | crafteo |
| 30 | Cabeza | Casco Pretoriano (990) | 28-32 | crafteo |
| 30 | Escudo | Escudo de León (658) | 15-15 | crafteo |
| 30 | Arma | Hacha de Plata (1243) | 18-23 | crafteo |
| 30 | Cuerpo (bajos) | Armadura Bruñida (Bajos) (500) | 40-45 | crafteo |
| 34 | Cuerpo | Armadura de Placas Completa +2 (391) | 45-48 | crafteo |
| 34 | Escudo | Escudo de León +1 (1100) | 16-16 | crafteo |
| 34 | Cuerpo (bajos) | Armadura de Placas Completa +2 (Bajos) (393) | 45-48 | crafteo |
| 35 | Arma | Hacha Saramiana (1244) | 19-24 | crafteo |
| 36 | Cabeza | Casco Dorado (661) | 35-40 | crafteo |
| 38 | Escudo | Escudo Mediano (1268) | 18-18 | crafteo |
| 40 | Cuerpo | Armadura de Dragón Rojo (481) | 50-50 | crafteo |
| 40 | Cuerpo (bajos) | Armadura de Dragón Rojo (Bajos) (483) | 50-50 | crafteo |
| 41 | Cuerpo | Armadura de Dragón Verde (1214) | 50-53 | crafteo |
| 41 | Cuerpo (bajos) | Armadura de Dragón Verde (Bajos) (1215) | 50-53 | crafteo |
| 42 | Cuerpo | Cotas de Bandas Ocre (485) | 50-54 | crafteo |
| 42 | Cabeza | Casco Legendario (1276) | 40-40 | crafteo |
| 42 | Escudo | Escudo Dual (1267) | 20-20 | crafteo |
| 44 | Cuerpo | Armadura Escarlata (495) | 50-57 | crafteo |
| 44 | Escudo | Escudo de Torre (1003) | 22-22 | crafteo |
| 44 | Cuerpo (bajos) | Armadura de Esmeraldas (Bajos) (901) | 50-57 | crafteo |
| 45 | Cuerpo | Armadura de Dragón Negro (1217) | 50-58 | crafteo |
| 45 | Cabeza | Casco Bifurcado (1078) | 40-45 | crafteo |
| 45 | Cuerpo (bajos) | Armadura de Dragón Negro (Bajos) (1218) | 50-58 | crafteo |
| 46 | Cuerpo | Armadura de Dragón Blanco (876) | 52-58 | crafteo |
| 46 | Cuerpo (bajos) | Armadura de Dragón Blanco (Bajos) (878) | 52-58 | crafteo |
| 50 | Cuerpo | Armadura Legendaria (1211) | 54-60 | crafteo |
| 50 | Cabeza | Casco Vikingo (1079) | 45-50 | crafteo |
| 50 | Escudo | Escudo de Torre +1 (1002) | 23-23 | crafteo |
| 50 | Cuerpo (bajos) | Armadura Legendaria (Bajos) (1212) | 54-60 | crafteo |

#### Cazador

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda |
| 1 | Arma | Arco Simple Reforzado (1001) | 7-10 | tienda |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda |
| 6 | Cabeza | Casco de Campeón (132) | 5-10 | tienda |
| 6 | Escudo | Escudo de Hierro (128) | 7-7 | tienda |
| 6 | Arma | Arco Compuesto (479) | 9-12 | tienda |
| 8 | Cuerpo | Cota de Mallas (359) | 15-20 | tienda |
| 8 | Cuerpo (bajos) | Cota de Mallas (Bajos) (1022) | 15-20 | tienda |
| 10 | Cuerpo | Armadura de Cazador (360) | 20-25 | tienda |
| 10 | Arma | Ballesta (749) | 10-14 | tienda |
| 10 | Cuerpo (bajos) | Armadura de Cazador (Bajos) (1005) | 20-25 | tienda |
| 12 | Cabeza | Almete de Hierro (131) | 10-15 | tienda |
| 13 | Arma | Arco de Cazador (478) | 12-16 | crafteo |
| 15 | Cuerpo | Cota de Mallas +1 (1271) | 25-25 | tienda |
| 15 | Escudo | Escudo Imperial (133) | 12-12 | tienda |
| 18 | Cabeza | Celada (405) | 15-20 | tienda |
| 20 | Cuerpo | Armadura de Placas Completa (195) | 35-38 | tienda |
| 20 | Cuerpo (bajos) | Armadura de Placas Completa (Bajos) (243) | 35-38 | tienda |
| 25 | Arma | Arco Élfico (899) | 14-19 | crafteo |
| 26 | Cabeza | Celada Bárbara (1277) | 20-25 | tienda |
| 30 | Cuerpo | Armadura de Placas Completa +1 (390) | 40-44 | crafteo |
| 30 | Cabeza | Casco Pretoriano (990) | 28-32 | crafteo |
| 30 | Escudo | Escudo de León (658) | 15-15 | crafteo |
| 30 | Cuerpo (bajos) | Armadura Bruñida (Bajos) (500) | 40-45 | crafteo |
| 34 | Cuerpo | Armadura de Placas Completa +2 (391) | 45-48 | crafteo |
| 34 | Escudo | Escudo de León +1 (1100) | 16-16 | crafteo |
| 34 | Cuerpo (bajos) | Armadura de Placas Completa +2 (Bajos) (393) | 45-48 | crafteo |
| 36 | Cabeza | Casco Dorado (661) | 35-40 | crafteo |
| 38 | Escudo | Escudo Mediano (1268) | 18-18 | crafteo |
| 40 | Cuerpo | Armadura de Dragón Rojo (481) | 50-50 | crafteo |
| 40 | Cuerpo (bajos) | Armadura de Dragón Rojo (Bajos) (483) | 50-50 | crafteo |
| 41 | Cuerpo | Armadura de Dragón Verde (1214) | 50-53 | crafteo |
| 41 | Cuerpo (bajos) | Armadura de Dragón Verde (Bajos) (1215) | 50-53 | crafteo |
| 42 | Cuerpo | Cotas de Bandas Ocre (485) | 50-54 | crafteo |
| 42 | Cabeza | Casco Legendario (1276) | 40-40 | crafteo |
| 42 | Escudo | Escudo Dual (1267) | 20-20 | crafteo |
| 44 | Cuerpo | Armadura Escarlata (495) | 50-57 | crafteo |
| 44 | Cuerpo (bajos) | Armadura de Esmeraldas (Bajos) (901) | 50-57 | crafteo |
| 45 | Cuerpo | Armadura de Dragón Negro (1217) | 50-58 | crafteo |
| 45 | Cabeza | Casco Bifurcado (1078) | 40-45 | crafteo |
| 45 | Arma | Arco Caza Demonios (666) | 20-60 | crafteo |
| 45 | Cuerpo (bajos) | Armadura de Dragón Negro (Bajos) (1218) | 50-58 | crafteo |
| 46 | Cuerpo | Armadura de Dragón Blanco (876) | 52-58 | crafteo |
| 46 | Cuerpo (bajos) | Armadura de Dragón Blanco (Bajos) (878) | 52-58 | crafteo |
| 50 | Cuerpo | Armadura Legendaria (1211) | 54-60 | crafteo |
| 50 | Cuerpo (bajos) | Armadura Legendaria (Bajos) (1212) | 54-60 | crafteo |

#### Mercenario

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda |
| 1 | Arma | Espada Larga (2) | 4-8 | tienda |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda |
| 6 | Cabeza | Casco de Campeón (132) | 5-10 | tienda |
| 6 | Escudo | Escudo de Hierro (128) | 7-7 | tienda |
| 6 | Arma | Mandoble (19) | 4-10 | tienda |
| 8 | Cuerpo | Cota de Mallas (359) | 15-20 | tienda |
| 8 | Arma | Espada Vikinga (123) | 6-12 | tienda |
| 8 | Cuerpo (bajos) | Cota de Mallas (Bajos) (1022) | 15-20 | tienda |
| 9 | Arma | Cimitarra (399) | 6-14 | tienda |
| 10 | Cuerpo | Armadura de Cazador (360) | 20-25 | tienda |
| 10 | Arma | Alabarda (126) | 8-16 | tienda |
| 10 | Cuerpo (bajos) | Armadura de Cazador (Bajos) (1005) | 20-25 | tienda |
| 12 | Cabeza | Almete de Hierro (131) | 10-15 | tienda |
| 12 | Arma | Hacha de Dos Filos (129) | 8-20 | tienda |
| 15 | Cuerpo | Cota de Mallas +1 (1271) | 25-25 | tienda |
| 15 | Escudo | Escudo Imperial (133) | 12-12 | tienda |
| 15 | Arma | Spatha (569) | 16-19 | tienda |
| 18 | Cabeza | Celada (405) | 15-20 | tienda |
| 20 | Cuerpo | Armadura de Placas Completa (195) | 35-38 | tienda |
| 20 | Cuerpo (bajos) | Armadura de Placas Completa (Bajos) (243) | 35-38 | tienda |
| 26 | Cabeza | Celada Bárbara (1277) | 20-25 | tienda |
| 28 | Arma | Hacha de Plata +1 (1245) | 18-20 | crafteo |
| 30 | Cuerpo | Armadura de Placas Completa +1 (390) | 40-44 | crafteo |
| 30 | Cabeza | Casco Pretoriano (990) | 28-32 | crafteo |
| 30 | Escudo | Escudo de León (658) | 15-15 | crafteo |
| 30 | Arma | Hacha de Plata (1243) | 18-23 | crafteo |
| 30 | Cuerpo (bajos) | Armadura Bruñida (Bajos) (500) | 40-45 | crafteo |
| 34 | Cuerpo | Armadura de Placas Completa +2 (391) | 45-48 | crafteo |
| 34 | Escudo | Escudo de León +1 (1100) | 16-16 | crafteo |
| 34 | Cuerpo (bajos) | Armadura de Placas Completa +2 (Bajos) (393) | 45-48 | crafteo |
| 35 | Arma | Hacha Saramiana (1244) | 19-24 | crafteo |
| 36 | Cabeza | Casco Dorado (661) | 35-40 | crafteo |
| 38 | Escudo | Escudo Mediano (1268) | 18-18 | crafteo |
| 40 | Cuerpo | Armadura de Dragón Rojo (481) | 50-50 | crafteo |
| 40 | Arma | Espada Saramiana (1257) | 20-23 | crafteo |
| 40 | Cuerpo (bajos) | Armadura de Dragón Rojo (Bajos) (483) | 50-50 | crafteo |
| 41 | Cuerpo | Armadura de Dragón Verde (1214) | 50-53 | crafteo |
| 41 | Cuerpo (bajos) | Armadura de Dragón Verde (Bajos) (1215) | 50-53 | crafteo |
| 42 | Cuerpo | Cotas de Bandas Ocre (485) | 50-54 | crafteo |
| 42 | Cabeza | Casco Legendario (1276) | 40-40 | crafteo |
| 42 | Escudo | Escudo Dual (1267) | 20-20 | crafteo |
| 44 | Cuerpo | Armadura Escarlata (495) | 50-57 | crafteo |
| 44 | Escudo | Escudo de Torre (1003) | 22-22 | crafteo |
| 44 | Cuerpo (bajos) | Armadura de Esmeraldas (Bajos) (901) | 50-57 | crafteo |
| 45 | Cuerpo | Armadura de Dragón Negro (1217) | 50-58 | crafteo |
| 45 | Cabeza | Casco Bifurcado (1078) | 40-45 | crafteo |
| 45 | Cuerpo (bajos) | Armadura de Dragón Negro (Bajos) (1218) | 50-58 | crafteo |
| 46 | Cuerpo | Armadura de Dragón Blanco (876) | 52-58 | crafteo |
| 46 | Cuerpo (bajos) | Armadura de Dragón Blanco (Bajos) (878) | 52-58 | crafteo |
| 50 | Cuerpo | Armadura Legendaria (1211) | 54-60 | crafteo |
| 50 | Cabeza | Casco Vikingo (1079) | 45-50 | crafteo |
| 50 | Escudo | Escudo de Torre +1 (1002) | 23-23 | crafteo |
| 50 | Cuerpo (bajos) | Armadura Legendaria (Bajos) (1212) | 54-60 | crafteo |

#### Pescador

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda |
| 1 | Arma | Espada Larga (2) | 4-8 | tienda |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda |
| 10 | Cuerpo | Armadura de Cazador (360) | 20-25 | tienda |
| 10 | Cuerpo (bajos) | Armadura de Cazador (Bajos) (1005) | 20-25 | tienda |
| 13 | Arma | Daga +5 (746) | 6-8 | crafteo |
| 15 | Arma | Espada Corta +1 (743) | 6-9 | crafteo |
| 18 | Arma | Daga de Plata (559) | 7-9 | crafteo |
| 25 | Escudo | Escudo Arcano (1358) | 7-7 | crafteo |
| 30 | Arma | Daga Ígnea (1261) | 12-17 | crafteo |
| 35 | Cuerpo | Pantalones Arabicos (182) | 30-32 | crafteo |
| 45 | Arma | Daga Infernal (740) | 14-19 | crafteo |

#### Herrero

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda |
| 1 | Arma | Espada Larga (2) | 4-8 | tienda |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda |
| 6 | Cabeza | Casco de Campeón (132) | 5-10 | tienda |
| 6 | Escudo | Escudo de Hierro (128) | 7-7 | tienda |
| 6 | Arma | Mandoble (19) | 4-10 | tienda |
| 8 | Cuerpo | Cota de Mallas (359) | 15-20 | tienda |
| 8 | Arma | Espada Vikinga (123) | 6-12 | tienda |
| 8 | Cuerpo (bajos) | Cota de Mallas (Bajos) (1022) | 15-20 | tienda |
| 9 | Arma | Cimitarra (399) | 6-14 | tienda |
| 10 | Cuerpo | Armadura de Cazador (360) | 20-25 | tienda |
| 10 | Arma | Alabarda (126) | 8-16 | tienda |
| 10 | Cuerpo (bajos) | Armadura de Cazador (Bajos) (1005) | 20-25 | tienda |
| 11 | Arma | Kodachi (748) | 10-14 | tienda |
| 12 | Cabeza | Almete de Hierro (131) | 10-15 | tienda |
| 12 | Arma | Katana (124) | 9-19 | tienda |
| 15 | Cuerpo | Cota de Mallas +1 (1271) | 25-25 | tienda |
| 15 | Escudo | Escudo Imperial (133) | 12-12 | tienda |
| 15 | Arma | Spatha (569) | 16-19 | tienda |
| 18 | Cabeza | Celada (405) | 15-20 | tienda |
| 20 | Cuerpo | Armadura de Placas Completa (195) | 35-38 | tienda |
| 20 | Cuerpo (bajos) | Armadura de Placas Completa (Bajos) (243) | 35-38 | tienda |
| 26 | Cabeza | Celada Bárbara (1277) | 20-25 | tienda |
| 28 | Arma | Hacha de Plata +1 (1245) | 18-20 | crafteo |
| 30 | Cuerpo | Armadura de Placas Completa +1 (390) | 40-44 | crafteo |
| 30 | Cabeza | Casco Pretoriano (990) | 28-32 | crafteo |
| 30 | Escudo | Escudo de León (658) | 15-15 | crafteo |
| 30 | Arma | Hacha de Plata (1243) | 18-23 | crafteo |
| 30 | Cuerpo (bajos) | Armadura de Placas Completa +1 (Bajos) (392) | 40-44 | crafteo |
| 32 | Arma | Sica de Fuego (904) | 18-25 | crafteo |
| 34 | Cuerpo | Armadura de Placas Completa +2 (391) | 45-48 | crafteo |
| 34 | Escudo | Escudo de León +1 (1100) | 16-16 | crafteo |
| 34 | Cuerpo (bajos) | Armadura de Placas Completa +2 (Bajos) (393) | 45-48 | crafteo |
| 35 | Arma | Espada de Lazurt +1 (747) | 19-25 | crafteo |
| 36 | Cabeza | Casco Dorado (661) | 35-40 | crafteo |
| 38 | Escudo | Escudo Mediano (1268) | 18-18 | crafteo |
| 42 | Cabeza | Casco Legendario (1276) | 40-40 | crafteo |
| 42 | Escudo | Escudo Dual (1267) | 20-20 | crafteo |
| 44 | Escudo | Escudo de Torre (1003) | 22-22 | crafteo |
| 45 | Cabeza | Casco Bifurcado (1078) | 40-45 | crafteo |
| 50 | Escudo | Escudo de Torre +1 (1002) | 23-23 | crafteo |

#### Leñador

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda |
| 1 | Arma | Espada Larga (2) | 4-8 | tienda |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda |
| 10 | Cuerpo | Armadura de Cazador (360) | 20-25 | tienda |
| 10 | Arma | Hacha Bárbara (159) | 7-15 | tienda |
| 10 | Cuerpo (bajos) | Armadura de Cazador (Bajos) (1005) | 20-25 | tienda |
| 12 | Arma | Hacha de Dos Filos (129) | 8-20 | tienda |
| 25 | Escudo | Escudo Arcano (1358) | 7-7 | crafteo |
| 30 | Arma | Daga Ígnea (1261) | 12-17 | crafteo |
| 35 | Cuerpo | Pantalones Arabicos (182) | 30-32 | crafteo |
| 45 | Arma | Daga Infernal (740) | 14-19 | crafteo |

#### Minero

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda |
| 1 | Arma | Espada Larga (2) | 4-8 | tienda |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda |
| 6 | Escudo | Escudo de Hierro (128) | 7-7 | tienda |
| 10 | Cuerpo | Armadura de Cazador (360) | 20-25 | tienda |
| 10 | Arma | Martillo de Piedra (401) | 7-14 | tienda |
| 10 | Cuerpo (bajos) | Armadura de Cazador (Bajos) (1005) | 20-25 | tienda |
| 12 | Arma | Hacha de Dos Filos (129) | 8-20 | tienda |
| 30 | Arma | Daga Ígnea (1261) | 12-17 | crafteo |
| 35 | Cuerpo | Pantalones Arabicos (182) | 30-32 | crafteo |
| 45 | Arma | Daga Infernal (740) | 14-19 | crafteo |

#### Carpintero

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda |
| 1 | Arma | Espada Larga (2) | 4-8 | tienda |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda |
| 6 | Arma | Mandoble (19) | 4-10 | tienda |
| 10 | Cuerpo | Armadura de Cazador (360) | 20-25 | tienda |
| 10 | Arma | Hacha Bárbara (159) | 7-15 | tienda |
| 10 | Cuerpo (bajos) | Armadura de Cazador (Bajos) (1005) | 20-25 | tienda |
| 25 | Escudo | Escudo Arcano (1358) | 7-7 | crafteo |
| 30 | Arma | Daga Ígnea (1261) | 12-17 | crafteo |
| 35 | Cuerpo | Pantalones Arabicos (182) | 30-32 | crafteo |
| 45 | Arma | Daga Infernal (740) | 14-19 | crafteo |

#### Sastre

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Túnica de Aprendiz (238) | 5-10 | tienda |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda |
| 1 | Arma | Espada Corta (164) | 1-6 | tienda |
| 1 | Cuerpo (bajos) | Traje de Novio (Bajos) (236) | 6-6 | tienda |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo |
| 4 | Arma | Daga +2 (365) | 3-5 | tienda |
| 6 | Cuerpo | Túnica de Mago (196) | 8-12 | tienda |
| 6 | Arma | Daga +3 (366) | 4-6 | tienda |
| 8 | Cuerpo | Túnica de Monje (381) | 10-16 | tienda |
| 8 | Cuerpo (bajos) | Túnica Reforzada (Bajos) (525) | 10-16 | tienda |
| 10 | Cuerpo | Túnica Ceremonial (239) | 15-25 | tienda |
| 12 | Arma | Daga +4 (367) | 5-7 | crafteo |
| 13 | Arma | Daga +5 (746) | 6-8 | crafteo |
| 15 | Arma | Espada Corta +1 (743) | 6-9 | crafteo |
| 15 | Cuerpo (bajos) | Túnica del Aventurero (Bajos) (1226) | 25-28 | tienda |
| 18 | Cuerpo | Túnica de las Penumbras (528) | 25-30 | tienda |
| 18 | Cabeza | Celada (405) | 15-20 | tienda |
| 18 | Arma | Daga de Plata (559) | 7-9 | crafteo |
| 22 | Cuerpo | Túnica Infernal (45) | 25-30 | tienda |
| 22 | Cuerpo (bajos) | Túnica Celestial (Bajos) (1363) | 25-30 | tienda |
| 25 | Escudo | Escudo Arcano (1358) | 7-7 | crafteo |
| 30 | Cuerpo | Túnica de Absorción Mágica (RM +15) (1090) | 34-37 RM15 | crafteo |
| 30 | Arma | Daga Ígnea (1261) | 12-17 | crafteo |
| 30 | Cuerpo (bajos) | Túnica de Absorción Mágica (RM +15) (Bajos) (1092) | 34-37 RM15 | crafteo |
| 40 | Cuerpo | Túnica de Absorción Mágica (RM +5) (1091) | 38-42 RM5 | crafteo |
| 45 | Arma | Daga Infernal (740) | 14-19 | crafteo |
| 50 | Cuerpo | Túnica Dorada (519) | 42-46 | crafteo |
| 50 | Cuerpo (bajos) | Túnica Dorada (Bajos) (518) | 42-46 | crafteo |

## Cambios de datos (D-370, D-371)

### `obj.dat` (armas, armaduras, cascos y escudos)

Acumulado de D-370 y D-371 respecto del `obj.dat` anterior. Lo que cambió en D-371 (reglas de tienda hasta 40 y tramos Sacro) está además en la tabla siguiente.

| obj | nombre | cambio |
|---|---|---|
| 45 | Túnica Infernal | nivel 18 → 22 |
| 55 | Traje de Duque | def 20-20 → 6-6 |
| 56 | Vestido de Duquesa | def 20-20 → 6-6 |
| 131 | Almete de Hierro | nivel 13 → 12 |
| 132 | Casco de Campeón | nivel 12 → 6 |
| 133 | Escudo Imperial | nivel 12 → 15 |
| 135 | Coraza Clerical | nivel 25 → 30; precio 9320 → 32000; clases Cle+Gue+Gla+Pal+Her+Nig → Cle+Gue+Gla+Pal+Her |
| 182 | Pantalones Arabicos | def 35-35 → 30-32 |
| 195 | Armadura de Placas Completa | nivel 25 → 20; precio 1200 → 40000 |
| 236 | Traje de Novio (Bajos) | def 15-25 → 6-6 |
| 237 | Armadura de Asesino | def 30-35 → 35-39; nivel 25 → 40; precio 7566 → 55000; clases Ase → Ase+Lad |
| 238 | Túnica de Aprendiz | nivel 4 → 1 |
| 243 | Armadura de Placas Completa (Bajos) | nivel 25 → 20; precio 6324 → 40000 |
| 302 | Pantalones Arabicos Rojos | def 35-35 → 30-32 |
| 356 | Armadura de Pieles (Bajos) | nivel 35 → 30; clases Gue+Ase+Dru+Gla+Pal+Caz+Her → Gue+Ase+Lad+Dru+Gla+Pal+Caz+Her |
| 357 | Túnica de Druida | def 30-30 → 31-36; nivel 20 → 40; precio 12453 → 30000 |
| 360 | Armadura de Cazador | precio 20000 → 18000; clases Caz+Pes+Her+Leñ+Min+Car+Mer → Gue+Lad+Gla+Caz+Pes+Her+Leñ+Min+Car+Mer |
| 369 | Armadura de Asesino (Bajos) | def 30-35 → 35-39; nivel 25 → 40; precio 7566 → 55000; clases Ase → Ase+Lad |
| 390 | Armadura de Placas Completa +1 | nivel 32 → 30 |
| 392 | Armadura de Placas Completa +1 (Bajos) | nivel 32 → 30 |
| 398 | Sica | nivel 26 → 40 |
| 403 | Espada de Plata | nivel 25 → 35 |
| 405 | Celada | nivel 15 → 18 |
| 462 | Vestido de Princesa | def 20-25 → 6-6 |
| 467 | Estivalis | def 20-30 → 6-6 |
| 468 | Vestido de Condesa | def 15-15 → 6-6 |
| 477 | Traje de Novio | def 15-25 → 6-6 |
| 479 | Arco Compuesto | nivel 0 → 6 |
| 481 | Armadura de Dragón Rojo | nivel 35 → 40 |
| 482 | Armadura de Dragón Rojo (Mujer) | nivel 35 → 40 |
| 483 | Armadura de Dragón Rojo (Bajos) | nivel 35 → 40 |
| 485 | Cotas de Bandas Ocre | nivel 37 → 42; clases Gue+Gla+Pal+Caz+Sas+Mer → Gue+Gla+Pal+Caz+Mer |
| 487 | Armadura de Mithril (Mujer) | nivel 37 → 42 |
| 488 | Vestido Élfico | def 12-12 → 6-6 |
| 489 | Armadura de Placas Azul | nivel 28 → 33; precio 14020 → 50000 |
| 490 | Indumentaria de Minero | def 12-18 → 6-6 |
| 491 | Túnica Celestial | nivel 18 → 22 |
| 493 | Armadura de Placas Roja (Mujer) | nivel 30 → 40; precio 12322 → 60000 |
| 495 | Armadura Escarlata | nivel 39 → 44 |
| 496 | Armadura Completa Murex | nivel 35 → 38 |
| 497 | Armadura de Placas Roja | nivel 30 → 40; precio 11432 → 60000 |
| 500 | Armadura Bruñida (Bajos) | nivel 32 → 30 |
| 501 | Vestimenta de Campesino | def 3-10 → 3-6 |
| 502 | Vestimenta de Campesino (Bajos) | def 3-10 → 3-6 |
| 503 | Vestido Yamilet | def 25-30 → 6-6 |
| 508 | Vestimenta Legionaria (Mujer) | def 2-12 → 2-6 |
| 510 | Vestido Insinuante | def 15-25 → 6-6 |
| 511 | Vestido de Novia | def 15-25 → 6-6 |
| 512 | Vestido Doncella (Bajas) | def 3-12 → 3-6 |
| 513 | Vestido de Bruja | nivel 0 → 15; clases Cle+Mag+Ase+Lad+Bar+Dru+Gla+Pal+Caz+Sas+Mer+Nig → Cle+Mag+Bar+Dru+Sas+Nig |
| 514 | Vestido de Bruja (Drow) | nivel 0 → 15; clases Cle+Mag+Ase+Lad+Bar+Dru+Gla+Pal+Caz+Sas+Mer+Nig → Cle+Mag+Bar+Dru+Sas+Nig |
| 515 | Vestimenta de Ostentación | def 5-8 → 5-6 |
| 518 | Túnica Dorada (Bajos) | def 35-35 → 42-46; nivel 35 → 50; pieles 700/350/70 → 1500/800/600; clases todas → Cle+Mag+Bar+Dru+Sas+Nig |
| 519 | Túnica Dorada | def 35-35 → 42-46; nivel 35 → 50; pieles 700/350/70 → 1500/800/600; clases todas → Cle+Mag+Bar+Dru+Sas+Nig |
| 524 | Túnica Arcana (Bajos) | nivel 22 → 30 |
| 525 | Túnica Reforzada (Bajos) | def 20-25 → 10-16; nivel 15 → 8; precio 18000 → 5500 |
| 526 | Túnica Reforzada (Bajas) | def 20-25 → 10-16; nivel 15 → 8; precio 18000 → 5500 |
| 528 | Túnica de las Penumbras | nivel 15 → 18 |
| 550 | Vestido de Novia (Drow) | def 15-25 → 6-6 |
| 571 | Vestido de Marquesa | def 15-20 → 6-6 |
| 575 | Vestimentas de la Doncella de Banderbill | def 50-50 → 6-6 |
| 601 | Yelmo | nivel 22 → 40; precio 12376 → 35000 |
| 658 | Escudo de León | nivel 25 → 30 |
| 659 | Casco Imperial | nivel 0 → 25 |
| 660 | Casco Caótico | nivel 0 → 25 |
| 661 | Casco Dorado | nivel 30 → 36 |
| 666 | Arco Caza Demonios | nivel 32 → 45 |
| 668 | Harbinger Kin | nivel 40 → 45 |
| 709 | Arco Reforzado | nivel 1 → 15 |
| 740 | Daga Infernal | golpe 10-17 → 14-19; nivel 25 → 45 |
| 749 | Ballesta | nivel 0 → 10 |
| 872 | Armadura de Pieles | nivel 35 → 30; clases Gue+Ase+Dru+Gla+Pal+Caz+Her → Gue+Ase+Lad+Dru+Gla+Pal+Caz+Her |
| 873 | Armadura de Dragón Azul | nivel 38 → 44 |
| 874 | Armadura de Dragón Azul (Mujer) | nivel 38 → 44 |
| 875 | Armadura de Dragón Azul (Bajos) | nivel 38 → 44 |
| 876 | Armadura de Dragón Blanco | nivel 40 → 46 |
| 877 | Armadura de Dragón Blanco (Mujer) | nivel 40 → 46 |
| 878 | Armadura de Dragón Blanco (Bajos) | nivel 40 → 46 |
| 899 | Arco Élfico | nivel 1 → 25 |
| 901 | Armadura de Esmeraldas (Bajos) | nivel 39 → 44 |
| 903 | Armadura de Nigromante | def 40-45 → 44-48; nivel 35 → 45 |
| 945 | Traje Estival | def 20-30 → 6-6 |
| 950 | Traje de Marqués | def 15-20 → 6-6 |
| 951 | Indumentaria de Tabernero | def 5-10 → 5-6 |
| 962 | Traje de Arlequín | def 5-10 → 5-6 |
| 964 | Vestimenta Burguesa | def 10-15 → 6-6 |
| 966 | Traje de Conde | def 15-15 → 6-6 |
| 971 | Vestido de Novia (Bajas) | def 15-25 → 6-6 |
| 990 | Casco Pretoriano | def 30-35 → 28-32; nivel 25 → 30 |
| 991 | Gorro de Hechicería | nivel 28 → 40; precio 10000 → 20000 |
| 999 | Escudo De Plata +2 | nivel 18 → 40; precio 14000 → 30000 |
| 1002 | Escudo de Torre +1 | nivel 35 → 50 |
| 1003 | Escudo de Torre | nivel 34 → 44 |
| 1005 | Armadura de Cazador (Bajos) | precio 20000 → 18000; clases Caz+Pes+Her+Leñ+Min+Car+Mer → Gue+Lad+Gla+Caz+Pes+Her+Leñ+Min+Car+Mer |
| 1017 | Armadura de Nigromante (Bajos) | def 40-45 → 44-48; nivel 35 → 45 |
| 1078 | Casco Bifurcado | nivel 36 → 45 |
| 1079 | Casco Vikingo | nivel 40 → 50 |
| 1089 | Túnica de Nigromante | nivel 22 → 30 |
| 1090 | Túnica de Absorción Mágica (RM +15) | def 20-25 → 34-37; nivel 35 → 30; sk sastrería 100 → 90; pieles 1200/600/500 → 600/250/40; clases Cle+Mag+Ase+Bar+Dru+Gla+Pal+Caz+Sas+Nig → Cle+Mag+Bar+Dru+Sas+Nig |
| 1091 | Túnica de Absorción Mágica (RM +5) | def 20-20 → 38-42; nivel 24 → 40; sk sastrería 80 → 95; pieles 600/250/40 → 1200/600/500; clases Cle+Mag+Ase+Bar+Dru+Gla+Pal+Caz+Sas+Nig → Cle+Mag+Bar+Dru+Sas+Nig |
| 1092 | Túnica de Absorción Mágica (RM +15) (Bajos) | def 20-25 → 34-37; nivel 35 → 30; sk sastrería 100 → 90; pieles 1200/600/500 → 600/250/40; clases Cle+Mag+Ase+Bar+Dru+Gla+Pal+Caz+Sas+Nig → Cle+Mag+Bar+Dru+Sas+Nig |
| 1093 | Armadura de Placas Dorada (RM +10) | def 30-30 → 46-50; nivel 35 → 45; clases Cle+Gue+Gla+Pal+Caz+Nig → Cle+Gue+Gla+Pal+Caz |
| 1100 | Escudo de León +1 | nivel 30 → 34 |
| 1101 | Armadura de Placas Dorada (RM +10) (Bajos) | def 30-30 → 46-50; nivel 35 → 45; clases Cle+Gue+Gla+Pal+Caz+Nig → Cle+Gue+Gla+Pal+Caz |
| 1139 | Armadura de Cuero Endurecido (RM +10) | def 10-15 → 42-46; nivel 24 → 45; clases Cle+Gue+Ase+Lad+Bar+Dru+Gla+Pal+Caz+Mer+Nig → Ase+Lad+Bar |
| 1202 | Gorro Ancestral | def 20-23 → 19-22 |
| 1203 | Gorro Ígneo | nivel 32 → 40 |
| 1206 | Gorro Arcano | nivel 35 → 45 |
| 1210 | Túnica de Druida (Bajos) | def 30-30 → 31-36; nivel 20 → 40; precio 11242 → 30000 |
| 1211 | Armadura Legendaria | nivel 40 → 50 |
| 1212 | Armadura Legendaria (Bajos) | nivel 40 → 50 |
| 1213 | Armadura de Dragón Verde (Mujer) | nivel 36 → 41 |
| 1214 | Armadura de Dragón Verde | nivel 36 → 41 |
| 1215 | Armadura de Dragón Verde (Bajos) | nivel 36 → 41 |
| 1216 | Armadura de Dragón Negro (Mujer) | nivel 39 → 45 |
| 1217 | Armadura de Dragón Negro | nivel 39 → 45 |
| 1218 | Armadura de Dragón Negro (Bajos) | nivel 39 → 45 |
| 1231 | Túnica de Clérigo | nivel 22 → 30 |
| 1236 | Gorro de Aprendiz de Mago | nivel 10 → 6 |
| 1240 | Gorro de Hechicería | nivel 24 → 28 |
| 1243 | Hacha de Plata | nivel 25 → 30; clases Gue+Pal+Her+Mer → Gue+Gla+Pal+Her+Mer |
| 1244 | Hacha Saramiana | clases Gue+Pal+Her+Mer → Gue+Gla+Pal+Her+Mer |
| 1247 | Hacha de Piedra +1 | nivel 22 → 30 |
| 1261 | Daga Ígnea | nivel 24 → 30 |
| 1266 | Casco Nórdico | nivel 30 → 40 |
| 1267 | Escudo Dual | nivel 33 → 42 |
| 1268 | Escudo Mediano | nivel 32 → 38 |
| 1270 | Vestimentas de la Doncella de Banderbill | def 50-50 → 6-6 |
| 1271 | Cota de Mallas +1 | nivel 12 → 15; clases Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig → Cle+Gue+Ase+Lad+Gla+Pal+Caz+Her+Mer+Nig |
| 1276 | Casco Legendario | nivel 35 → 42 |
| 1277 | Celada Bárbara | nivel 18 → 26 |
| 1278 | Casco de Cruzado | nivel 0 → 30 |
| 1279 | Casco Infernal | nivel 0 → 30 |
| 1280 | Yelmo de la Resurrección | nivel 0 → 35 |
| 1281 | Yelmo de la Destrucción | nivel 0 → 35 |
| 1322 | Gorro de Hechicero Imperial (RM +5) | nivel 0 → 30 |
| 1323 | Gorro de Hechicero Caótico (RM +5) | nivel 0 → 30 |
| 1328 | Armadura de Placas Azul (Mujer) | nivel 28 → 33; precio 5000 → 50000 |
| 1363 | Túnica Celestial (Bajos) | nivel 18 → 22 |
| 1479 | Vestimentas Especiales del Parlamento | def 50-50 → 6-6 |
| 1480 | Vestimentas Especiales del Parlamento | def 50-50 → 6-6 |
| 1481 | Vestimentas Especiales del Parlamento (Bajos) | def 50-50 → 6-6 |
| 1482 | Vestimentas Especiales del Parlamento (Bajos) | def 50-50 → 6-6 |

#### Sólo D-371

| obj | nombre | cambio |
|---|---|---|
| 45 | Túnica Infernal | nivel 18 → 22 |
| 131 | Almete de Hierro | nivel 13 → 12 |
| 133 | Escudo Imperial | nivel 12 → 15 |
| 135 | Coraza Clerical | nivel 25 → 30; clases Cle+Gue+Gla+Pal+Her+Nig → Cle+Gue+Gla+Pal+Her |
| 237 | Armadura de Asesino | def 30-35 → 35-39; nivel 25 → 40; precio 32500 → 55000; clases Ase → Ase+Lad |
| 357 | Túnica de Druida | def 30-30 → 31-36; nivel 20 → 40; precio 12453 → 30000 |
| 369 | Armadura de Asesino (Bajos) | def 30-35 → 35-39; nivel 25 → 40; precio 32500 → 55000; clases Ase → Ase+Lad |
| 398 | Sica | nivel 26 → 40 |
| 403 | Espada de Plata | nivel 25 → 35 |
| 405 | Celada | nivel 15 → 18 |
| 489 | Armadura de Placas Azul | nivel 28 → 33 |
| 491 | Túnica Celestial | nivel 18 → 22 |
| 493 | Armadura de Placas Roja (Mujer) | nivel 30 → 40 |
| 496 | Armadura Completa Murex | nivel 36 → 38 |
| 497 | Armadura de Placas Roja | nivel 30 → 40 |
| 524 | Túnica Arcana (Bajos) | nivel 22 → 30 |
| 528 | Túnica de las Penumbras | nivel 15 → 18 |
| 601 | Yelmo | nivel 22 → 40; precio 12376 → 35000 |
| 658 | Escudo de León | nivel 28 → 30 |
| 661 | Casco Dorado | nivel 35 → 36 |
| 873 | Armadura de Dragón Azul | nivel 43 → 44 |
| 874 | Armadura de Dragón Azul (Mujer) | nivel 43 → 44 |
| 875 | Armadura de Dragón Azul (Bajos) | nivel 43 → 44 |
| 876 | Armadura de Dragón Blanco | nivel 47 → 46 |
| 877 | Armadura de Dragón Blanco (Mujer) | nivel 47 → 46 |
| 878 | Armadura de Dragón Blanco (Bajos) | nivel 47 → 46 |
| 990 | Casco Pretoriano | def 30-35 → 28-32 |
| 991 | Gorro de Hechicería | nivel 28 → 40; precio 10000 → 20000 |
| 999 | Escudo De Plata +2 | nivel 18 → 40; precio 14000 → 30000 |
| 1002 | Escudo de Torre +1 | nivel 48 → 50 |
| 1089 | Túnica de Nigromante | nivel 22 → 30 |
| 1100 | Escudo de León +1 | nivel 32 → 34 |
| 1202 | Gorro Ancestral | def 20-23 → 19-22 |
| 1203 | Gorro Ígneo | nivel 38 → 40 |
| 1210 | Túnica de Druida (Bajos) | def 30-30 → 31-36; nivel 20 → 40; precio 11242 → 30000 |
| 1231 | Túnica de Clérigo | nivel 22 → 30 |
| 1240 | Gorro de Hechicería | nivel 24 → 28 |
| 1243 | Hacha de Plata | nivel 25 → 30 |
| 1247 | Hacha de Piedra +1 | nivel 22 → 30 |
| 1266 | Casco Nórdico | nivel 38 → 40 |
| 1267 | Escudo Dual | nivel 40 → 42 |
| 1268 | Escudo Mediano | nivel 36 → 38 |
| 1271 | Cota de Mallas +1 | nivel 12 → 15 |
| 1277 | Celada Bárbara | nivel 18 → 26 |
| 1328 | Armadura de Placas Azul (Mujer) | nivel 28 → 33 |
| 1363 | Túnica Celestial (Bajos) | nivel 18 → 22 |

### Vendedores (`NPCs.dat`)

| NPC | vendedor | ítems | agrega | saca |
|---|---|---|---|---|
| 12 | SastreGeneral | 16 → 25 | Túnica de Monje (381), Túnica Ceremonial (239), Túnica de las Penumbras (528), Túnica de Druida (357), Túnica Reforzada (Bajos) (525), Túnica Reforzada (Bajas) (526), Túnica del Aventurero (Bajos) (1226), Túnica de Druida (Bajos) (1210), Gorro de Aprendiz de Mago (1236), Gorro de Aprendiz de Mago (1237), Gorro de Hechicería (1239), Gorro de Hechicería (991) | Vestimentas de Mujer (1273), Vestimenta de Campesino (501), Vestimenta de Campesino (Bajos) (502) |
| 17 | SastreRinkel | 24 → 25 | Túnica de Monje (381), Túnica Ceremonial (239), Túnica de las Penumbras (528), Túnica de Druida (357), Túnica del Aventurero (Bajos) (1226), Túnica de Druida (Bajos) (1210), Gorro de Hechicería (1239), Gorro de Hechicería (991) | Vestimentas de Hombre (32), Vestimentas de Hombre (35), Vestimentas de Bajo (240), Vestimentas de Mujer (1272), Vestimentas de Mujer (1273), Vestimenta de Campesino (501), Vestimenta de Campesino (Bajos) (502) |
| 21 | SastreBanderbill | 25 → 25 | Túnica de Aprendiz (238), Túnica de Druida (357), Túnica del Aventurero (Bajos) (1226) | Vestimenta de Ostentación (515), Gorro de Hechicería (1240), Gorro de Aprendiz de Mago (1238) |
| 27 | Sastre Tiama | 25 → 25 | Túnica de las Penumbras (528), Túnica de Druida (357), Túnica Reforzada (Bajos) (525), Túnica Reforzada (Bajas) (526), Túnica del Aventurero (Bajos) (1226), Túnica de Druida (Bajos) (1210), Gorro de Aprendiz de Mago (1236), Gorro de Aprendiz de Mago (1237) | Vestimentas de Hombre (32), Vestimentas de Hombre (35), Vestimentas de Bajo (240), Gorro de Hechicería (1240), Vestimentas de Gala (712), Ropaje de Batida (Mujer) (170), Vestimentas de Mujer (1272), Vestimentas de Mujer (1273) |
| 28 | SastreArghal | 23 → 25 | Túnica de Monje (381), Túnica Ceremonial (239), Túnica de Druida (357), Túnica del Aventurero (Bajos) (1226), Túnica de Druida (Bajos) (1210), Gorro de Aprendiz de Mago (1236), Gorro de Aprendiz de Mago (1237), Gorro de Hechicería (1239), Gorro de Hechicería (991) | Vestimentas de Hombre (32), Vestimentas de Hombre (35), Vestimentas de Mujer (1272), Vestimentas de Mujer (1273), Vestimentas de Bajo (240), Vestimenta de Campesino (501), Vestimenta de Campesino (Bajos) (502) |
| 29 | SastreLindos | 25 → 25 | Túnica de Aprendiz (238), Túnica de Monje (381), Túnica de las Penumbras (528), Túnica de Druida (357), Túnica del Aventurero (Bajos) (1226), Gorro de Aprendiz de Mago (1236), Gorro de Aprendiz de Mago (1237), Gorro de Hechicería (1239), Gorro de Hechicería (991) | Vestimentas de Hombre (32), Vestimentas de Hombre (35), Vestimentas de Mujer (1272), Vestimentas de Mujer (1273), Vestimenta de Campesino (501), Vestimenta de Campesino (Bajos) (502), Vestimentas de Gala (712), Ropaje de Batida (Mujer) (170), Vestimentas de Bajo (240) |
| 30 | SastreOrac | 13 → 25 | Túnica de Monje (381), Túnica Ceremonial (239), Túnica de las Penumbras (528), Túnica de Druida (357), Túnica Reforzada (Bajos) (525), Túnica Reforzada (Bajas) (526), Túnica del Aventurero (Bajos) (1226), Túnica de Druida (Bajos) (1210), Gorro de Aprendiz de Mago (1236), Gorro de Aprendiz de Mago (1237), Gorro de Hechicería (1239), Gorro de Hechicería (991) | — |
| 38 | ArmadurasGeneral | 25 → 25 | Cota de Mallas +1 (1271) | Escudo de Hierro +2 (1000) |
| 39 | SastreNix | 25 → 25 | Túnica Ceremonial (239), Túnica de las Penumbras (528) | Vestimenta de Campesino (501), Túnica de Mago (196) |
| 54 | SastreUllathorpe | 20 → 25 | Túnica Ceremonial (239), Túnica de las Penumbras (528), Túnica de Druida (357), Túnica Reforzada (Bajos) (525), Túnica Reforzada (Bajas) (526), Túnica del Aventurero (Bajos) (1226), Túnica de Druida (Bajos) (1210), Gorro de Aprendiz de Mago (1236), Gorro de Aprendiz de Mago (1237), Gorro de Hechicería (1239), Gorro de Hechicería (991) | Vestimentas de Hombre (32), Vestimentas de Hombre (35), Vestimentas de Mujer (1272), Vestimenta de Campesino (Bajos) (502), Túnica de Mago (196), Vestimentas de Bajo (240) |
| 56 | Herrero Armaduras Banderbill | 25 → 25 | Armadura de Cazador (Bajos) (1005), Cota de Mallas +1 (1271) | Armadura de Cuero (Mujer) (529), Escudo Imperial +1 (995) |
| 99 | SastreNuevaEsperanza | 25 → 25 | Túnica Ceremonial (239), Túnica de las Penumbras (528), Túnica de Druida (357), Túnica del Aventurero (Bajos) (1226), Túnica de Druida (Bajos) (1210), Gorro de Aprendiz de Mago (1236), Gorro de Aprendiz de Mago (1237) | Vestimentas de Mujer (1272), Vestimentas de Mujer (1273), Gorro de Hechicería (1240), Túnica de Mago (196), Ropaje de Batida (Mujer) (170), Vestimenta de Campesino (501), Vestimenta de Campesino (Bajos) (502) |
| 102 | SastreIlliandor | 22 → 25 | Túnica de Monje (381), Túnica Ceremonial (239), Túnica de las Penumbras (528), Túnica Reforzada (Bajos) (525), Túnica Reforzada (Bajas) (526), Túnica del Aventurero (Bajos) (1226), Túnica de Druida (Bajos) (1210), Gorro de Aprendiz de Mago (1236), Gorro de Aprendiz de Mago (1237) | Vestimentas de Hombre (32), Vestimentas de Hombre (35), Vestimentas de Mujer (1272), Vestimentas de Mujer (1273), Vestimentas de Bajo (240), Túnica de Mago (196) |
| 149 | Herrero Armaduras Tiama | 25 → 25 | Armadura de Cazador (Bajos) (1005) | Armadura de Cuero (Mujer) (529) |
| 167 | SastreSuramei | 21 → 25 | Túnica de Monje (381), Túnica Ceremonial (239), Túnica de las Penumbras (528), Túnica de Druida (357), Túnica Reforzada (Bajos) (525), Túnica Reforzada (Bajas) (526), Túnica de Druida (Bajos) (1210), Gorro de Aprendiz de Mago (1236), Gorro de Aprendiz de Mago (1237) | Vestimentas de Hombre (32), Vestimentas de Hombre (35), Vestimenta de Campesino (Bajos) (502), Vestimentas de Bajo (240), Túnica de Mago (196) |

Dejan de venderse en todo el mundo: Escudo Imperial +1 (995), Escudo de Hierro +2 (1000)


Los 11 herreros de armaduras y los sastres quedan con 25 lugares como máximo. Lo que se sacó de
los sastres son repeticiones de la ropa común (colores de Vestimentas de Hombre/Mujer/Bajo,
Campesino, Gala, Ropaje de Batida), que siguen en otros sastres, la Túnica de Mago (sigue en 5
sastres; la de Aprendiz y la de Monje cubren su tramo), la Vestimenta de Ostentación (sigue en
Lindos) y dos gorros repetidos (siguen en otros sastres). Banderbill conserva su ropa de nobles y
no suma Monje ni Penumbras (tiene Ceremonial). Dejan de venderse el Escudo de Hierro +2 y el
Escudo Imperial +1 (quedan entre el Hierro 7 y el Imperial 12 que venden todos).

## Cambios de datos (D-390)

Correcciones de las inconsistencias que encontró la guía [PROGRESION-CLASES.md](PROGRESION-CLASES.md).

### `obj.dat`

| obj | nombre | cambio | por qué |
|---|---|---|---|
| 1110 | (sección repetida) | se borró la segunda `[OBJ1110]` "Semillas de Fuego (Druidas)"; queda el Manual de Liderazgo | dos secciones con el mismo número: el servidor se quedaba con una cualquiera y el vendedor de Druida vendía el manual de $10.000.000. El pergamino real de Semillas es el 677 |
| 1195 | Cartel Deteriorado (sección repetida) | queda el cuerpo que usaba el servidor | sección repetida |
| 30, 475, 476 | Armadura de Cuero, Galera, Galeón | un solo `NoSeCae` | clave repetida |
| 1276 | Casco Legendario | `SkHerreria` 90; lingotes 450 / 275 / 120 | tenía las claves repetidas (skill 0); valores del plan |
| 398 | Sica | `MinELV` 40 | clave repetida (26 y 40): queda la del plan |
| 1266 | Casco Nórdico | 35–40 → 37–42 | el Sacro II igualaba al Casco Dorado (Sacro I) |
| 496 | Armadura Completa Murex | 45–48 → 47–50 | igualaba a la Placas Completa +2 (Sacro I) |
| 1079, 1002 | Casco Vikingo, Escudo de Torre +1 | también Clérigo, Paladín, Cazador y Asesino | el Sacro IV de casco y escudo era sólo de Guerrero, Gladiador y Mercenario; las clases de placas y la de cuero con escudo se quedaban en el III |
| 1331–1333 | Nudillos de Hierro / Plata / Oro | 1–5 sin nivel ($1.500) / 3–7 a 13 ($6.000) / 5–9 a 25 (fabricado) | antes Hierro pegaba más que Plata y Oro y no había escalera |
| 1082 | Flecha Explosiva | `MinELV` 22 | pedía menos nivel que la Flecha +3 (20) que supera |
| 1239, 1240, 991 | Gorro de Hechicería | "(Aprendiz)" 20, "(Adepto)" 28, "(Maestro)" 40 | tres gorros con el mismo nombre |
| 567, 761, 1153 | Desatar la Ira, Maldición, Detectar Invisibilidad | sin Paladín ni Asesino (`CP1..CP13`) | piden 1440–1800 de maná y esas clases llegan a 882–883 a nivel 50 |
| 1500–1593 | armaduras de facción | defensa, nivel y clases por tipo (ver "Armaduras de facción"); cuerpos por color de facción | regla del dueño: mejores que la tienda, peores que el Sacro III |
| 1597–1602 | Túnica de Hechicero Miliciano de 1ª, Armadura de Asesino Miliciano de 1ª y 2ª (+ Bajos) | nuevas, con gráficos existentes (217/216, 420/421) | la Milicia tenía una sola armadura (pesada) para todos |

Sin cambio, documentado:

- **Báculo del Deseo (710) y Báculo de Hechicero (DM +10) (1181)**: mismo daño, nivel, clases y receta;
  son dos aspectos del mismo báculo (dos gráficos). No se diferenció para no subir el 1 vs 1 del
  Mago (pedido del dueño).
- **Espada Mata Dragones**: se deja como está (arma de premio contra dragones, no de progresión).
- **Báculo Óseo (1251)**: no se repartió a más ciudades porque el Báculo Arcano (ahora en las 4
  principales) lo supera.
- **Prevención del mal y Arma mágica**: hechizos deshabilitados desde V0.9; sus pergaminos no se venden.

### Vendedores (`NPCs.dat`)

Lo que se vendía en una sola ciudad se agregó al vendedor del mismo rubro de Orac, Suramei,
Banderbill y Rinkel, sin pasar de 25 lugares. Para hacer lugar se sacaron cosas dominadas o
repetidas (siguen en otros vendedores salvo donde se dice):

| NPC | vendedor | agrega | saca |
|---|---|---|---|
| 18 / 20 / 22 / 55 | Herrero armas Orac / Rinkel / Suramei / Banderbill | Sica (398), Báculo Arcano (400), Báculo de Aquâlin (1248) | Horquilla (9) y Sable (125) en los cuatro; además Daga Arrojadiza (671) en Orac, Hacha de Piedra (1246) en Rinkel y Martillo de Guerra (1144) en Suramei y Banderbill |
| 19 / 23 / 38 / 56 | Herrero armaduras Rinkel / Suramei / General / Banderbill | Celada Bárbara (1277), Escudo de Plata +2 (999) (Banderbill ya lo tenía) | Coraza Clerical (135); Armadura de Cuero (Mujer) (529) en 19, 23 y 38 |
| 17 / 21 / 30 / 167 | Sastre Rinkel / Banderbill / Orac / Suramei | Túnica Infernal (45), Túnica Celestial (491), Túnica Celestial (Bajos) (1363) | ropa común repetida: Vestimentas de Hombre/Mujer/Bajo, Gala, Batida, Vestido Insinuante, Campesino (según el sastre) |
| 104 | Hechizos de Druida | Semillas de Fuego (677) en lugar del Manual de Liderazgo; Implosión (568) | — |
| 154 / 157 | Hechizos de Clérigo / de Bardo | Implosión (568) | — |
| 625 | Intendente de la Milicia | 1597–1602 | — |

Dominadas: Horquilla < Espada Larga; Sable = Mandoble y más caro; Martillo de Guerra = Spatha;
Hacha de Piedra < Hacha de Dos Filos +1; Coraza Clerical 35 < Placas Completa 36,5 (nivel 20, mismas
clases). El Martillo de Guerra sigue en Arghâl (125), la Hacha de Piedra en 7/16/122/37/148.

## Pendiente

- Diseños faltantes: apéndice C (el dueño los dibuja; después se dan de alta).
- Sets para criaturas (PvE) y objetos de premio: candidatos en el apéndice B.
- Escudo de tienda máxima: el Escudo de Plata +2 (40) lo venden Banderbill y, desde D-390, Orac,
  Suramei, Rinkel, Ullathorpe, Lindos y la Arena (vendedor 38).
- Ladrón: sin casco (como en Expansiones); su balance (2–4 % de victorias en la matriz) es de 2.2,
  no de ropa.
- Trabajadores: sólo hasta Armadura de Cazador / Pantalones Arábicos (Herrero: placas); no son
  clases de pelea.
- Nombres "Sacro": opcional renombrar los objetos fabricados (ver "Tramos").

## Apéndice A — Inventario de armas, armaduras, cascos y escudos

`obj.dat` de `datos-editados/` después de D-370, D-371 y D-390. Marcas: B = para bajos (`RazaEnana`), M/H = sólo
mujer/hombre, R1/C1/M1 = Real/Caos/Milicia, N = newbie, arco, apuñ = apuñala, staff = báculo con
bonus de daño mágico, rm = resistencia mágica. Vendedores por número de NPC (ver
`listar_comerciantes` en `tests/equipamiento.rs`): armaduras 38 General (Ullathorpe, Lindos,
Orac, Arena, avanzadas), 123 Nix, 56 Banderbill, 124 Arghâl, 19 Rinkel, 70 Illiandor, 26 Nueva
Esperanza, 23 Suramei, 149 Tiama, 103 enanos (no está puesto en ningún mapa); sastres 12 General, 54 Ullathorpe, 39 Nix, 21
Banderbill, 28 Arghâl, 17 Rinkel, 29 Lindos, 30 Orac, 102 Illiandor, 99 Nueva Esperanza, 167
Suramei, 27 Tiama; armas 7 General, 16 Ullathorpe, 122 Nix, 55 Banderbill, 125 Arghâl, 20
Rinkel, 37 Lindos, 18 Orac, 71 Illiandor, 25 Nueva Esperanza, 22 Suramei, 148 Tiama; 44
Carpintero; 621–625 intendentes de facción (621/622 Nix, 623/624 Orac, 625 Illiandor). Todos los
de ciudad (salvo el 38 General y los intendentes) están también en Fuerte Arandae (475).

### Armaduras y túnicas

| obj | nombre | def | niv | clases | marcas | precio | vendedores (NPC) | se fabrica (skill) |
|---|---|---|---|---|---|---|---|---|
| 31 | Vestimentas de Hombre | 0-0 | 0 | todas |  | 50 | 12,54,39,28,17,29,30,102,99,167,27 | Sastre (10) |
| 32 | Vestimentas de Hombre | 0-0 | 0 | todas |  | 50 | 12,99 | Sastre (10) |
| 35 | Vestimentas de Hombre | 0-0 | 0 | todas |  | 50 | 12,99 | Sastre (10) |
| 463 | Vestimentas comunes (Newbies) | 0-0 | 0 | todas |  | 0 | — | — |
| 464 | Vestimentas comunes (Newbies) | 0-0 | 0 | todas |  | 0 | — | — |
| 465 | Vestimentas comunes (Newbies) | 0-0 | 0 | todas |  | 0 | — | — |
| 240 | Vestimentas de Bajo | 0-0 | 0 | todas | B | 25 | 12,30,99 | Sastre (10) |
| 486 | Vestimentas de Bajo | 0-0 | 0 | todas | B | 25 | 12,54,39,28,17,29,30,102,99,167,27 | Sastre (10) |
| 1097 | Vestimentas Tribales | 0-0 | 0 | todas |  | 41 | 12,54 | Sastre (10) |
| 1098 | Vestimentas Tribales | 0-0 | 0 | todas |  | 41 | 12,54 | Sastre (10) |
| 1099 | Vestimentas Tribales | 0-0 | 0 | todas |  | 41 | 12,54 | Sastre (10) |
| 1087 | Vestimentas Tribales (Newbies) | 0-0 | 0 | todas | N | 0 | — | — |
| 987 | Vestimentas Tribales (Newbies) | 0-0 | 0 | todas |  | 0 | — | — |
| 988 | Vestimentas Tribales (Newbies) | 0-0 | 0 | todas |  | 0 | — | — |
| 1272 | Vestimentas de Mujer | 0-0 | 0 | todas | M | 50 | 12 | Sastre (10) |
| 1273 | Vestimentas de Mujer | 0-0 | 0 | todas | M | 50 | 54,30 | Sastre (10) |
| 1274 | Vestimentas de Mujer | 0-0 | 0 | todas | M | 50 | 12,54,39,28,17,29,30,102,99,167,27 | Sastre (10) |
| 1283 | Vestimentas de Mujer (Newbies) | 0-0 | 0 | todas | M | 0 | — | — |
| 1284 | Vestimentas de Mujer (Newbies) | 0-0 | 0 | todas | M | 0 | — | — |
| 1285 | Vestimentas de Mujer (Newbies) | 0-0 | 0 | todas | M | 0 | — | — |
| 1309 | Sotana (Bajos) | 0-0 | 0 | todas | B | 4000 | 29,102,167 | — |
| 1179 | Vestimenta de Noble Rojiza | 0-0 | 0 | todas |  | 20000 | 21 | — |
| 1228 | Vestimenta de Noble Dorada | 0-0 | 0 | todas |  | 20000 | 21 | — |
| 170 | Ropaje de Batida (Mujer) | 0-0 | 0 | todas | M | 50 | 54,39,28 | — |
| 1370 | Túnica del comité de las tinieblas | 0-0 | 0 | todas | C1 | 0 | — | — |
| 1378 | Túnica OT [QUEST] | 0-0 | 0 | todas | rm15 | 0 | — | — |
| 466 | Vestimentas de Bajo (Newbies) | 1-1 | 0 | todas | B | 0 | — | — |
| 562 | Vestimentas de Bajo (Newbies) | 1-1 | 0 | todas | B | 0 | — | — |
| 527 | Vestimentas de Baja | 1-2 | 0 | todas | B M | 25 | 12,54,39,21,28,17,29,30,102,99,167,27 | Sastre (15) |
| 563 | Vestimentas de Baja (Newbies) | 1-2 | 0 | todas | B M | 0 | — | — |
| 712 | Vestimentas de Gala | 2-3 | 0 | todas |  | 250 | 167 | — |
| 713 | Vestimentas de Gala (Bajos) | 2-3 | 0 | todas | B | 250 | 27 | — |
| 648 | Vestido de Gala | 2-4 | 0 | no Sas+Mer | M | 100 | 29,27 | — |
| 508 | Vestimenta Legionaria (Mujer) | 2-6 | 0 | no Mag+Sas+Mer | M | 3000 | 17,29 | — |
| 501 | Vestimenta de Campesino | 3-6 | 0 | no Mag+Sas+Mer |  | 400 | 54,30,102 | — |
| 502 | Vestimenta de Campesino (Bajos) | 3-6 | 0 | no Mag+Sas+Mer | B | 200 | 39,30,102 | — |
| 382 | Vestido Azul | 3-6 | 0 | todas | M | 1000 | 39,29 | — |
| 512 | Vestido Doncella (Bajas) | 3-6 | 0 | no Gue | B M | 4000 | 99 | — |
| 80 | Ropaje Rinkeliano | 5-5 | 0 | todas |  | 150 | 17 | — |
| 515 | Vestimenta de Ostentación | 5-6 | 0 | todas |  | 2400 | 29 | — |
| 951 | Indumentaria de Tabernero | 5-6 | 0 | no Lad+Pes+Her+Leñ+Min+Car+Sas |  | 10000 | 54,29,102 | — |
| 962 | Traje de Arlequín | 5-6 | 0 | no Lad+Pes+Her+Leñ+Min+Car+Sas |  | 10000 | 102 | — |
| 945 | Traje Estival | 6-6 | 0 | no Lad+Pes+Her+Leñ+Min+Car+Sas |  | 100000 | 167 | — |
| 950 | Traje de Marqués | 6-6 | 0 | no Lad+Pes+Her+Leñ+Min+Car+Sas |  | 450000 | 21 | — |
| 490 | Indumentaria de Minero | 6-6 | 0 | no Mag+Sas+Mer |  | 22000 | 39,27 | — |
| 964 | Vestimenta Burguesa | 6-6 | 0 | no Lad+Pes+Her+Leñ+Min+Car+Sas |  | 50000 | 21 | — |
| 966 | Traje de Conde | 6-6 | 0 | no Lad+Pes+Her+Leñ+Min+Car+Sas |  | 225000 | 21 | — |
| 55 | Traje de Duque | 6-6 | 0 | no Lad+Pes+Her+Leñ+Min+Car+Sas |  | 700000 | 21 | — |
| 477 | Traje de Novio | 6-6 | 0 | todas |  | 120000 | 102 | — |
| 236 | Traje de Novio (Bajos) | 6-6 | 0 | todas | B | 120000 | 27 | — |
| 488 | Vestido Élfico | 6-6 | 0 | todas | M | 3000 | 102 | — |
| 503 | Vestido Yamilet | 6-6 | 0 | no Mag+Sas+Mer | M | 25000 | 167 | — |
| 510 | Vestido Insinuante | 6-6 | 0 | todas | M | 13000 | 39 | — |
| 511 | Vestido de Novia | 6-6 | 0 | todas | M | 120000 | 28 | — |
| 550 | Vestido de Novia (Drow) | 6-6 | 0 | todas | M | 120000 | 28,99 | — |
| 971 | Vestido de Novia (Bajas) | 6-6 | 0 | todas | B M | 120000 | 39,27 | — |
| 467 | Estivalis | 6-6 | 0 | todas | M | 100000 | 29 | — |
| 468 | Vestido de Condesa | 6-6 | 0 | todas | M | 225000 | 21 | — |
| 571 | Vestido de Marquesa | 6-6 | 0 | todas | M | 450000 | 21 | — |
| 462 | Vestido de Princesa | 6-6 | 0 | todas | M | 1000000 | 21 | — |
| 56 | Vestido de Duquesa | 6-6 | 0 | todas | M | 700000 | 21 | — |
| 575 | Vestimentas de la Doncella de Banderbill | 6-6 | 0 | todas | B M | 0 | — | — |
| 1270 | Vestimentas de la Doncella de Banderbill | 6-6 | 0 | todas | B M | 0 | — | — |
| 1479 | Vestimentas Especiales del Parlamento | 6-6 | 0 | todas |  | 0 | — | — |
| 1480 | Vestimentas Especiales del Parlamento | 6-6 | 0 | todas |  | 0 | — | — |
| 1481 | Vestimentas Especiales del Parlamento (Bajos) | 6-6 | 0 | todas | B | 0 | — | — |
| 1482 | Vestimentas Especiales del Parlamento (Bajos) | 6-6 | 0 | todas | B | 0 | — | — |
| 238 | Túnica de Aprendiz | 5-10 | 1 | Cle+Mag+Bar+Dru+Sas+Nig |  | 1500 | 12,54,39,21,28,17,29,30,102,99,167,27 | — |
| 30 | Armadura de Cuero | 10-10 | 0 | no Mag+Sas |  | 3000 | 38,123,56,124,19,70,26,23,149 | — |
| 529 | Armadura de Cuero (Mujer) | 10-10 | 0 | no Mag+Sas | M | 3000 | 123,124,70,26 | — |
| 1004 | Armadura de Cuero (Bajos) | 10-10 | 0 | no Mag+Sas | B | 3000 | 38,123,56,124,19,70,26,23,149 | — |
| 196 | Túnica de Mago | 8-12 | 6 | Cle+Mag+Bar+Dru+Sas+Nig |  | 3000 | 12,28,17,30 | — |
| 484 | Ropaje Reforzado | 10-15 | 20 | Gue+Gla+Pal+Caz+Her+Sas |  | 4000 | 54,28,17 | — |
| 381 | Túnica de Monje | 10-16 | 8 | Cle+Mag+Bar+Dru+Sas+Nig |  | 5500 | 12,54,39,28,17,29,30,102,99,167,27 | — |
| 525 | Túnica Reforzada (Bajos) | 10-16 | 8 | Cle+Mag+Bar+Dru+Sas+Nig | B | 5500 | 12,54,39,21,28,17,29,30,102,99,167,27 | — |
| 526 | Túnica Reforzada (Bajas) | 10-16 | 8 | Cle+Mag+Bar+Dru+Sas+Nig | B M | 5500 | 12,54,39,21,28,17,29,30,102,99,167,27 | — |
| 998 | Armadura de Cuero Endurecido | 15-15 | 6 | no Mag+Sas |  | 5000 | 38,123,56,124,19,70,26,23,149 | — |
| 359 | Cota de Mallas | 15-20 | 8 | no Mag+Bar+Dru+Pes+Leñ+Min+Car+Sas |  | 12000 | 38,123,56,124,19,70,26,23,149 | — |
| 1022 | Cota de Mallas (Bajos) | 15-20 | 8 | no Mag+Bar+Dru+Pes+Leñ+Min+Car+Sas | B | 12000 | 38,123,56,124,19,70,26,23,149 | — |
| 499 | Cota de Mallas (Mujer) | 15-20 | 8 | no Mag+Bar+Dru+Pes+Leñ+Min+Car+Sas | M | 12000 | 38,123,56,124,19,70,26,23,149 | — |
| 239 | Túnica Ceremonial | 15-25 | 10 | Cle+Mag+Bar+Dru+Sas+Nig |  | 14000 | 12,54,39,21,28,17,29,30,102,99,167,27 | — |
| 360 | Armadura de Cazador | 20-25 | 10 | no Cle+Mag+Ase+Bar+Dru+Pal+Sas+Nig |  | 18000 | 38,123,56,124,19,70,26,23,149 | — |
| 1005 | Armadura de Cazador (Bajos) | 20-25 | 10 | no Cle+Mag+Ase+Bar+Dru+Pal+Sas+Nig | B | 18000 | 38,123,56,124,19,70,26,23,149 | — |
| 513 | Vestido de Bruja | 20-30 | 15 | Cle+Mag+Bar+Dru+Sas+Nig | M | 18000 | 28,99 | — |
| 514 | Vestido de Bruja (Drow) | 20-30 | 15 | Cle+Mag+Bar+Dru+Sas+Nig | M | 18000 | 28,99 | — |
| 1271 | Cota de Mallas +1 | 25-25 | 15 | no Mag+Bar+Dru+Pes+Leñ+Min+Car+Sas |  | 22500 | 38,123,56,124,19,70,26,23,149 | — |
| 1226 | Túnica del Aventurero (Bajos) | 25-28 | 15 | Cle+Mag+Bar+Dru+Sas+Nig | B | 19000 | 12,54,39,21,28,17,29,30,102,99,167,27 | — |
| 45 | Túnica Infernal | 25-30 | 22 | Cle+Mag+Bar+Dru+Sas+Nig |  | 20500 | 28,21,17,30,167 | — |
| 491 | Túnica Celestial | 25-30 | 22 | Cle+Mag+Bar+Dru+Sas+Nig |  | 20500 | 27,21,17,30,167 | — |
| 1363 | Túnica Celestial (Bajos) | 25-30 | 22 | Cle+Mag+Bar+Dru+Sas+Nig | B | 20500 | 27,21,17,30,167 | — |
| 528 | Túnica de las Penumbras | 25-30 | 18 | Cle+Mag+Bar+Dru+Sas+Nig |  | 20000 | 12,54,39,28,17,29,30,102,99,167,27 | — |
| 182 | Pantalones Arabicos | 30-32 | 35 | todas |  | 0 | — | Sastre (100) |
| 302 | Pantalones Arabicos Rojos | 30-32 | 35 | todas |  | 0 | — | Sastre (100) |
| 524 | Túnica Arcana (Bajos) | 30-35 | 30 | Cle+Mag+Bar+Dru+Sas+Nig | B | 17545 | 99 | — |
| 1089 | Túnica de Nigromante | 30-35 | 30 | Cle+Mag+Bar+Dru+Sas+Nig |  | 15500 | 29 | — |
| 1231 | Túnica de Clérigo | 30-35 | 30 | Cle+Mag+Bar+Dru+Sas+Nig |  | 16453 | 27 | — |
| 357 | Túnica de Druida | 31-36 | 40 | Cle+Mag+Bar+Dru+Sas+Nig |  | 30000 | 12,54,39,21,28,17,29,30,102,99,167,27 | — |
| 1210 | Túnica de Druida (Bajos) | 31-36 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | B | 30000 | 12,54,39,21,28,17,29,30,102,99,167,27 | — |
| 1500 | Túnica de Clérigo del Caos de 1ª Jerarquía | 35-40 | 35 | Cle+Mag+Bar+Dru+Sas+Nig | C1 | 20000 | 623 | — |
| 1501 | Túnica de Clérigo del Caos de 1ª Jerarquía (Bajos) | 35-40 | 35 | Cle+Mag+Bar+Dru+Sas+Nig | B C1 | 20000 | 623 | — |
| 1502 | Túnica de Mago del Caos de 1ª Jerarquía | 35-40 | 35 | Cle+Mag+Bar+Dru+Sas+Nig | C1 | 20000 | 623 | — |
| 1503 | Túnica de Mago del Caos de 1ª Jerarquía (Bajos) | 35-40 | 35 | Cle+Mag+Bar+Dru+Sas+Nig | B C1 | 20000 | 623 | — |
| 1508 | Túnica de Bardo del Caos de 1ª Jerarquía | 35-40 | 35 | Cle+Mag+Bar+Dru+Sas+Nig | C1 | 20000 | 623 | — |
| 1509 | Túnica de Bardo del Caos de 1ª Jerarquía (Bajos) | 35-40 | 35 | Cle+Mag+Bar+Dru+Sas+Nig | B C1 | 20000 | 623 | — |
| 1510 | Túnica de Druida del Caos de 1ª Jerarquía | 35-40 | 35 | Cle+Mag+Bar+Dru+Sas+Nig | C1 | 20000 | 623 | — |
| 1511 | Túnica de Druida del Caos de 1ª Jerarquía (Bajos) | 35-40 | 35 | Cle+Mag+Bar+Dru+Sas+Nig | B C1 | 20000 | 623 | — |
| 1520 | Armadura de Nigromante del Caos de 1ª Jerarquía | 35-40 | 35 | Cle+Mag+Bar+Dru+Sas+Nig | C1 | 20000 | 623 | — |
| 1521 | Armadura de Nigromante del Caos de 1ª Jerarquía (Bajos) | 35-40 | 35 | Cle+Mag+Bar+Dru+Sas+Nig | B C1 | 20000 | 623 | — |
| 1544 | Túnica de Clérigo Imperial de 1ª Jerarquía | 35-40 | 35 | Cle+Mag+Bar+Dru+Sas+Nig | R1 | 20000 | 621 | — |
| 1545 | Túnica de Clérigo Imperial de 1ª Jerarquía (Bajos) | 35-40 | 35 | Cle+Mag+Bar+Dru+Sas+Nig | B R1 | 20000 | 621 | — |
| 1546 | Túnica de Mago Imperial de 1ª Jerarquía | 35-40 | 35 | Cle+Mag+Bar+Dru+Sas+Nig | R1 | 20000 | 621 | — |
| 1547 | Túnica de Mago Imperial de 1ª Jerarquía (Bajos) | 35-40 | 35 | Cle+Mag+Bar+Dru+Sas+Nig | B R1 | 20000 | 621 | — |
| 1552 | Túnica de Bardo Imperial de 1ª Jerarquía | 35-40 | 35 | Cle+Mag+Bar+Dru+Sas+Nig | R1 | 20000 | 621 | — |
| 1553 | Túnica de Bardo Imperial de 1ª Jerarquía (Bajos) | 35-40 | 35 | Cle+Mag+Bar+Dru+Sas+Nig | B R1 | 20000 | 621 | — |
| 1554 | Túnica de Druida Imperial de 1ª Jerarquía | 35-40 | 35 | Cle+Mag+Bar+Dru+Sas+Nig | R1 | 20000 | 621 | — |
| 1555 | Túnica de Druida Imperial de 1ª Jerarquía (Bajos) | 35-40 | 35 | Cle+Mag+Bar+Dru+Sas+Nig | B R1 | 20000 | 621 | — |
| 1564 | Armadura de Nigromante Imperial de 1ª Jerarquía | 35-40 | 35 | Cle+Mag+Bar+Dru+Sas+Nig | R1 | 20000 | 621 | — |
| 1565 | Armadura de Nigromante Imperial de 1ª Jerarquía (Bajos) | 35-40 | 35 | Cle+Mag+Bar+Dru+Sas+Nig | B R1 | 20000 | 621 | — |
| 135 | Coraza Clerical | 35-35 | 30 | Cle+Gue+Gla+Pal+Her |  | 32000 | 123,124,70,26,149 | — |
| 1090 | Túnica de Absorción Mágica (RM +15) | 34-37 | 30 | Cle+Mag+Bar+Dru+Sas+Nig | rm15 | 0 | — | Sastre (90) |
| 1092 | Túnica de Absorción Mágica (RM +15) (Bajos) | 34-37 | 30 | Cle+Mag+Bar+Dru+Sas+Nig | B rm15 | 0 | — | Sastre (90) |
| 195 | Armadura de Placas Completa | 35-38 | 20 | Cle+Gue+Gla+Pal+Caz+Her+Mer |  | 40000 | 38,123,56,124,19,70,26,23,149 | — |
| 243 | Armadura de Placas Completa (Bajos) | 35-38 | 20 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B | 40000 | 38,103,123,56,124,19,70,26,23,149 | — |
| 237 | Armadura de Asesino | 35-39 | 40 | Ase+Lad |  | 55000 | 38,123,56,124,19,70,26,23,149 | — |
| 369 | Armadura de Asesino (Bajos) | 35-39 | 40 | Ase+Lad | B | 55000 | 38,123,56,124,19,70,26,23,149 | — |
| 489 | Armadura de Placas Azul | 35-40 | 33 | Cle+Gue+Gla+Pal+Caz+Her+Mer |  | 50000 | 38,123,56,124,19,70,26,23,149 | — |
| 1328 | Armadura de Placas Azul (Mujer) | 35-40 | 33 | Cle+Gue+Gla+Pal+Caz+Her+Mer | M | 50000 | 38,123,56,124,19,70,26,23,149 | — |
| 1522 | Túnica de Clérigo del Caos de 2ª Jerarquía | 38-42 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | C1 | 30000 | 624 | — |
| 1523 | Túnica de Clérigo del Caos de 2ª Jerarquía (Bajos) | 38-42 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | B C1 | 30000 | 624 | — |
| 1524 | Túnica de Mago del Caos de 2ª Jerarquía | 38-42 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | C1 | 30000 | 624 | — |
| 1525 | Túnica de Mago del Caos de 2ª Jerarquía (Bajos) | 38-42 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | B C1 | 30000 | 624 | — |
| 1530 | Túnica de Bardo del Caos de 2ª Jerarquía | 38-42 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | C1 | 30000 | 624 | — |
| 1531 | Túnica de Bardo del Caos de 2ª Jerarquía (Bajos) | 38-42 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | B C1 | 30000 | 624 | — |
| 1532 | Túnica de Druida del Caos de 2ª Jerarquía | 38-42 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | C1 | 30000 | 624 | — |
| 1533 | Túnica de Druida del Caos de 2ª Jerarquía (Bajos) | 38-42 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | B C1 | 30000 | 624 | — |
| 1542 | Armadura de Nigromante del Caos de 2ª Jerarquía | 38-42 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | C1 | 30000 | 624 | — |
| 1543 | Armadura de Nigromante del Caos de 2ª Jerarquía (Bajos) | 38-42 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | B C1 | 30000 | 624 | — |
| 1566 | Túnica de Clérigo Imperial de 2ª Jerarquía | 38-42 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | R1 | 30000 | 622 | — |
| 1567 | Túnica de Clérigo Imperial de 2ª Jerarquía (Bajos) | 38-42 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | B R1 | 30000 | 622 | — |
| 1568 | Túnica de Mago Imperial de 2ª Jerarquía | 38-42 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | R1 | 30000 | 622 | — |
| 1569 | Túnica de Mago Imperial de 2ª Jerarquía (Bajos) | 38-42 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | B R1 | 30000 | 622 | — |
| 1574 | Túnica de Bardo Imperial de 2ª Jerarquía | 38-42 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | R1 | 30000 | 622 | — |
| 1575 | Túnica de Bardo Imperial de 2ª Jerarquía (Bajos) | 38-42 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | B R1 | 30000 | 622 | — |
| 1576 | Túnica de Druida Imperial de 2ª Jerarquía | 38-42 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | R1 | 30000 | 622 | — |
| 1577 | Túnica de Druida Imperial de 2ª Jerarquía (Bajos) | 38-42 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | B R1 | 30000 | 622 | — |
| 1586 | Armadura de Nigromante Imperial de 2ª Jerarquía | 38-42 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | R1 | 30000 | 622 | — |
| 1587 | Armadura de Nigromante Imperial de 2ª Jerarquía (Bajos) | 38-42 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | B R1 | 30000 | 622 | — |
| 1592 | Túnica de Hechicero Miliciano de 2ª Jerarquía | 38-42 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | M1 | 30000 | 625 | — |
| 1593 | Túnica de Hechicero Miliciano de 2ª Jerarquía (Bajos) | 38-42 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | B M1 | 30000 | 625 | — |
| 1597 | Túnica de Hechicero Miliciano de 1ª Jerarquía | 35-40 | 35 | Cle+Mag+Bar+Dru+Sas+Nig | M1 | 20000 | 625 | — |
| 1598 | Túnica de Hechicero Miliciano de 1ª Jerarquía (Bajos) | 35-40 | 35 | Cle+Mag+Bar+Dru+Sas+Nig | B M1 | 20000 | 625 | — |
| 1506 | Armadura de Asesino del Caos de 1ª Jerarquía | 39-43 | 35 | Ase+Lad+Pes+Leñ+Min+Car | C1 | 10000 | 623 | — |
| 1507 | Armadura de Asesino del Caos de 1ª Jerarquía (Bajos) | 39-43 | 35 | Ase+Lad+Pes+Leñ+Min+Car | B C1 | 10000 | 623 | — |
| 1550 | Armadura de Asesino Imperial de 1ª Jerarquía | 39-43 | 35 | Ase+Lad+Pes+Leñ+Min+Car | R1 | 10000 | 621 | — |
| 1551 | Armadura de Asesino Imperial de 1ª Jerarquía (Bajos) | 39-43 | 35 | Ase+Lad+Pes+Leñ+Min+Car | B R1 | 10000 | 621 | — |
| 497 | Armadura de Placas Roja | 37-42 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer |  | 60000 | 38,123,56,124,19,70,26,23,149 | — |
| 493 | Armadura de Placas Roja (Mujer) | 37-42 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | M | 60000 | 38,123,56,124,19,70,26,23,149 | — |
| 872 | Armadura de Pieles | 40-40 | 30 | Gue+Ase+Lad+Dru+Gla+Pal+Caz+Her |  | 2311 | — | Herrero (100) |
| 356 | Armadura de Pieles (Bajos) | 40-40 | 30 | Gue+Ase+Lad+Dru+Gla+Pal+Caz+Her | B | 2311 | — | Herrero (100) |
| 1091 | Túnica de Absorción Mágica (RM +5) | 38-42 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | rm5 | 0 | — | Sastre (95) |
| 1528 | Armadura de Asesino del Caos de 2ª Jerarquía | 41-45 | 40 | Ase+Lad+Pes+Leñ+Min+Car | C1 | 18000 | 624 | — |
| 1529 | Armadura de Asesino del Caos de 2ª Jerarquía (Bajos) | 41-45 | 40 | Ase+Lad+Pes+Leñ+Min+Car | B C1 | 18000 | 624 | — |
| 1572 | Armadura de Asesino Imperial de 2ª Jerarquía | 41-45 | 40 | Ase+Lad+Pes+Leñ+Min+Car | R1 | 18000 | 622 | — |
| 1573 | Armadura de Asesino Imperial de 2ª Jerarquía (Bajos) | 41-45 | 40 | Ase+Lad+Pes+Leñ+Min+Car | B R1 | 18000 | 622 | — |
| 390 | Armadura de Placas Completa +1 | 40-44 | 30 | Cle+Gue+Gla+Pal+Caz+Her+Mer |  | 0 | — | Herrero (75) |
| 392 | Armadura de Placas Completa +1 (Bajos) | 40-44 | 30 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B | 0 | — | Herrero (75) |
| 1504 | Armadura de Guerrero del Caos de 1ª Jerarquía | 45-49 | 35 | Cle+Gue+Gla+Pal+Caz+Her+Mer | C1 | 15000 | 623 | — |
| 1505 | Armadura de Guerrero del Caos de 1ª Jerarquía (Bajos) | 45-49 | 35 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B C1 | 15000 | 623 | — |
| 1512 | Armadura de Gladiador del Caos de 1ª Jerarquía | 45-49 | 35 | Cle+Gue+Gla+Pal+Caz+Her+Mer | C1 | 15000 | 623 | — |
| 1513 | Armadura de Gladiador del Caos de 1ª Jerarquía (Bajos) | 45-49 | 35 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B C1 | 15000 | 623 | — |
| 1514 | Armadura de Paladín del Caos de 1ª Jerarquía | 45-49 | 35 | Cle+Gue+Gla+Pal+Caz+Her+Mer | C1 | 15000 | 623 | — |
| 1515 | Armadura de Paladín del Caos de 1ª Jerarquía (Bajos) | 45-49 | 35 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B C1 | 15000 | 623 | — |
| 1516 | Armadura de Cazador del Caos de 1ª Jerarquía | 45-49 | 35 | Cle+Gue+Gla+Pal+Caz+Her+Mer | C1 | 15000 | 623 | — |
| 1517 | Armadura de Cazador del Caos de 1ª Jerarquía (Bajos) | 45-49 | 35 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B C1 | 15000 | 623 | — |
| 1518 | Armadura de Mercenario del Caos de 1ª Jerarquía | 45-49 | 35 | Cle+Gue+Gla+Pal+Caz+Her+Mer | C1 | 15000 | 623 | — |
| 1519 | Armadura de Mercenario del Caos de 1ª Jerarquía (Bajos) | 45-49 | 35 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B C1 | 15000 | 623 | — |
| 1548 | Armadura de Guerrero Imperial de 1ª Jerarquía | 45-49 | 35 | Cle+Gue+Gla+Pal+Caz+Her+Mer | R1 | 15000 | 621 | — |
| 1549 | Armadura de Guerrero Imperial de 1ª Jerarquía (Bajos) | 45-49 | 35 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B R1 | 15000 | 621 | — |
| 1556 | Armadura de Gladiador Imperial de 1ª Jerarquía | 45-49 | 35 | Cle+Gue+Gla+Pal+Caz+Her+Mer | R1 | 15000 | 621 | — |
| 1557 | Armadura de Gladiador Imperial de 1ª Jerarquía (Bajos) | 45-49 | 35 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B R1 | 15000 | 621 | — |
| 1558 | Armadura de Paladín Imperial de 1ª Jerarquía | 45-49 | 35 | Cle+Gue+Gla+Pal+Caz+Her+Mer | R1 | 15000 | 621 | — |
| 1559 | Armadura de Paladín Imperial de 1ª Jerarquía (Bajos) | 45-49 | 35 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B R1 | 15000 | 621 | — |
| 1560 | Armadura de Cazador Imperial de 1ª Jerarquía | 45-49 | 35 | Cle+Gue+Gla+Pal+Caz+Her+Mer | R1 | 15000 | 621 | — |
| 1561 | Armadura de Cazador Imperial de 1ª Jerarquía (Bajos) | 45-49 | 35 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B R1 | 15000 | 621 | — |
| 1562 | Armadura de Mercenario Imperial de 1ª Jerarquía | 45-49 | 35 | Cle+Gue+Gla+Pal+Caz+Her+Mer | R1 | 15000 | 621 | — |
| 1563 | Armadura de Mercenario Imperial de 1ª Jerarquía (Bajos) | 45-49 | 35 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B R1 | 15000 | 621 | — |
| 1588 | Vestimentas de Miliciano de 1ª Jerarquía | 45-49 | 35 | Cle+Gue+Gla+Pal+Caz+Her+Mer | M1 | 15000 | 625 | — |
| 1589 | Vestimentas de Miliciano de 1ª Jerarquía (Bajos) | 45-49 | 35 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B M1 | 15000 | 625 | — |
| 500 | Armadura Bruñida (Bajos) | 40-45 | 30 | Gue+Gla+Pal+Caz+Mer | B | 7545 | — | Herrero (75) |
| 1139 | Armadura de Cuero Endurecido (RM +10) | 42-46 | 45 | Ase+Lad+Bar | rm10 | 0 | — | Herrero (100) |
| 519 | Túnica Dorada | 42-46 | 50 | Cle+Mag+Bar+Dru+Sas+Nig |  | 0 | — | Sastre (100) |
| 518 | Túnica Dorada (Bajos) | 42-46 | 50 | Cle+Mag+Bar+Dru+Sas+Nig | B | 0 | — | Sastre (100) |
| 1526 | Armadura de Guerrero del Caos de 2ª Jerarquía | 48-52 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | C1 | 25000 | 624 | — |
| 1527 | Armadura de Guerrero del Caos de 2ª Jerarquía (Bajos) | 48-52 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B C1 | 25000 | 624 | — |
| 1534 | Armadura de Gladiador del Caos de 2ª Jerarquía | 48-52 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | C1 | 25000 | 624 | — |
| 1535 | Armadura de Gladiador del Caos de 2ª Jerarquía (Bajos) | 48-52 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B C1 | 25000 | 624 | — |
| 1536 | Armadura de Paladín del Caos de 2ª Jerarquía | 48-52 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | C1 | 25000 | 624 | — |
| 1537 | Armadura de Paladín del Caos de 2ª Jerarquía (Bajos) | 48-52 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B C1 | 25000 | 624 | — |
| 1538 | Armadura de Cazador del Caos de 2ª Jerarquía | 48-52 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | C1 | 25000 | 624 | — |
| 1539 | Armadura de Cazador del Caos de 2ª Jerarquía (Bajos) | 48-52 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B C1 | 25000 | 624 | — |
| 1540 | Armadura de Mercenario del Caos de 2ª Jerarquía | 48-52 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | C1 | 25000 | 624 | — |
| 1541 | Armadura de Mercenario del Caos de 2ª Jerarquía (Bajos) | 48-52 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B C1 | 25000 | 624 | — |
| 1570 | Armadura de Guerrero Imperial de 2ª Jerarquía | 48-52 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | R1 | 25000 | 622 | — |
| 1571 | Armadura de Guerrero Imperial de 2ª Jerarquía (Bajos) | 48-52 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B R1 | 25000 | 622 | — |
| 1578 | Armadura de Gladiador Imperial de 2ª Jerarquía | 48-52 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | R1 | 25000 | 622 | — |
| 1579 | Armadura de Gladiador Imperial de 2ª Jerarquía (Bajos) | 48-52 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B R1 | 25000 | 622 | — |
| 1580 | Armadura de Paladín Imperial de 2ª Jerarquía | 48-52 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | R1 | 25000 | 622 | — |
| 1581 | Armadura de Paladín Imperial de 2ª Jerarquía (Bajos) | 48-52 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B R1 | 25000 | 622 | — |
| 1582 | Armadura de Cazador Imperial de 2ª Jerarquía | 48-52 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | R1 | 25000 | 622 | — |
| 1583 | Armadura de Cazador Imperial de 2ª Jerarquía (Bajos) | 48-52 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B R1 | 25000 | 622 | — |
| 1584 | Armadura de Mercenario Imperial de 2ª Jerarquía | 48-52 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | R1 | 25000 | 622 | — |
| 1585 | Armadura de Mercenario Imperial de 2ª Jerarquía (Bajos) | 48-52 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B R1 | 25000 | 622 | — |
| 1590 | Armadura de Guerrero Miliciano de 2ª Jerarquía | 48-52 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | M1 | 25000 | 625 | — |
| 1591 | Armadura de Guerrero Miliciano de 2ª Jerarquía (Bajos) | 48-52 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B M1 | 25000 | 625 | — |
| 1599 | Armadura de Asesino Miliciano de 1ª Jerarquía | 39-43 | 35 | Ase+Lad+Pes+Leñ+Min+Car | M1 | 10000 | 625 | — |
| 1600 | Armadura de Asesino Miliciano de 1ª Jerarquía (Bajos) | 39-43 | 35 | Ase+Lad+Pes+Leñ+Min+Car | B M1 | 10000 | 625 | — |
| 1601 | Armadura de Asesino Miliciano de 2ª Jerarquía | 41-45 | 40 | Ase+Lad+Pes+Leñ+Min+Car | M1 | 18000 | 625 | — |
| 1602 | Armadura de Asesino Miliciano de 2ª Jerarquía (Bajos) | 41-45 | 40 | Ase+Lad+Pes+Leñ+Min+Car | B M1 | 18000 | 625 | — |
| 903 | Armadura de Nigromante | 44-48 | 45 | Nig |  | 5040 | — | Herrero (100) |
| 1017 | Armadura de Nigromante (Bajos) | 44-48 | 45 | Nig | B | 5040 | — | Herrero (100) |
| 391 | Armadura de Placas Completa +2 | 45-48 | 34 | Cle+Gue+Gla+Pal+Caz+Her+Mer |  | 0 | — | Herrero (80) |
| 393 | Armadura de Placas Completa +2 (Bajos) | 45-48 | 34 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B | 0 | 103 | Herrero (80) |
| 496 | Armadura Completa Murex | 47-50 | 38 | Gue+Gla+Pal+Caz+Mer |  | 1230 | — | Herrero (80) |
| 1093 | Armadura de Placas Dorada (RM +10) | 46-50 | 45 | Cle+Gue+Gla+Pal+Caz | rm10 | 2301 | — | Herrero (100) |
| 1101 | Armadura de Placas Dorada (RM +10) (Bajos) | 46-50 | 45 | Cle+Gue+Gla+Pal+Caz | B rm10 | 2301 | — | Herrero (100) |
| 481 | Armadura de Dragón Rojo | 50-50 | 40 | Gue+Gla+Pal+Caz+Mer |  | 0 | — | Herrero (83) |
| 482 | Armadura de Dragón Rojo (Mujer) | 50-50 | 40 | Gue+Gla+Pal+Caz+Mer | M | 0 | — | Herrero (83) |
| 483 | Armadura de Dragón Rojo (Bajos) | 50-50 | 40 | Gue+Gla+Pal+Caz+Mer | B | 0 | 103 | Herrero (83) |
| 1214 | Armadura de Dragón Verde | 50-53 | 41 | Gue+Gla+Pal+Caz+Mer |  | 0 | — | Herrero (85) |
| 1213 | Armadura de Dragón Verde (Mujer) | 50-53 | 41 | Gue+Gla+Pal+Caz+Mer | M | 0 | — | Herrero (85) |
| 1215 | Armadura de Dragón Verde (Bajos) | 50-53 | 41 | Gue+Gla+Pal+Caz+Mer | B | 0 | — | Herrero (85) |
| 485 | Cotas de Bandas Ocre | 50-54 | 42 | Gue+Gla+Pal+Caz+Mer |  | 0 | — | Herrero (87) |
| 487 | Armadura de Mithril (Mujer) | 50-54 | 42 | Gue+Gla+Pal+Caz+Mer | M | 0 | — | Herrero (87) |
| 873 | Armadura de Dragón Azul | 50-55 | 44 | Gue+Gla+Pal+Caz+Mer |  | 0 | — | Herrero (90) |
| 874 | Armadura de Dragón Azul (Mujer) | 50-55 | 44 | Gue+Gla+Pal+Caz+Mer | M | 0 | — | Herrero (90) |
| 875 | Armadura de Dragón Azul (Bajos) | 50-55 | 44 | Gue+Gla+Pal+Caz+Mer | B | 0 | — | Herrero (90) |
| 901 | Armadura de Esmeraldas (Bajos) | 50-57 | 44 | Gue+Gla+Pal+Caz+Mer | B | 2392 | — | Herrero (93) |
| 495 | Armadura Escarlata | 50-57 | 44 | Gue+Gla+Pal+Caz+Mer |  | 15640 | — | Herrero (93) |
| 1217 | Armadura de Dragón Negro | 50-58 | 45 | Gue+Gla+Pal+Caz+Mer |  | 9230 | — | Herrero (95) |
| 1216 | Armadura de Dragón Negro (Mujer) | 50-58 | 45 | Gue+Gla+Pal+Caz+Mer | M | 0 | — | Herrero (95) |
| 1218 | Armadura de Dragón Negro (Bajos) | 50-58 | 45 | Gue+Gla+Pal+Caz+Mer | B | 0 | — | Herrero (95) |
| 876 | Armadura de Dragón Blanco | 52-58 | 46 | Gue+Gla+Pal+Caz+Mer |  | 12402 | — | Herrero (97) |
| 877 | Armadura de Dragón Blanco (Mujer) | 52-58 | 46 | Gue+Gla+Pal+Caz+Mer | M | 0 | — | Herrero (97) |
| 878 | Armadura de Dragón Blanco (Bajos) | 52-58 | 46 | Gue+Gla+Pal+Caz+Mer | B | 12403 | — | Herrero (97) |
| 1211 | Armadura Legendaria | 54-60 | 50 | Gue+Gla+Pal+Caz+Mer |  | 12302 | — | Herrero (100) |
| 1212 | Armadura Legendaria (Bajos) | 54-60 | 50 | Gue+Gla+Pal+Caz+Mer | B | 12303 | — | Herrero (100) |

### Cascos y gorros

| obj | nombre | def | niv | clases | marcas | precio | vendedores (NPC) | se fabrica (skill) |
|---|---|---|---|---|---|---|---|---|
| 1275 | Corona de Flores | 0-0 | 0 | todas |  | 500 | — | — |
| 592 | Corona Simple | 0-0 | 20 | todas |  | 1000 | — | — |
| 1402 | Gorro de Navidad | 0-0 | 0 | todas |  | 10 | — | — |
| 1236 | Gorro de Aprendiz de Mago | 2-5 | 6 | Cle+Mag+Bar+Dru+Nig |  | 1200 | 12,54,39,21,28,17,29,30,102,99,167,27 | — |
| 1238 | Gorro de Aprendiz de Mago | 5-8 | 12 | Cle+Mag+Bar+Dru+Nig |  | 2400 | 39,17 | — |
| 132 | Casco de Campeón | 5-10 | 6 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 4000 | 38,123,56,124,19,70,26,23,149 | — |
| 1237 | Gorro de Aprendiz de Mago | 8-11 | 15 | Cle+Mag+Bar+Dru+Nig |  | 3600 | 12,54,39,21,28,17,29,30,102,99,167,27 | — |
| 1239 | Gorro de Hechicería (Aprendiz) | 11-14 | 20 | Cle+Mag+Bar+Dru+Nig |  | 4800 | 12,54,39,21,28,17,29,30,102,99,167,27 | — |
| 131 | Almete de Hierro | 10-15 | 12 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 6500 | 38,123,56,124,19,70,26,23,149 | — |
| 992 | Gorro Mágico (RM +10) | 15-15 | 24 | Cle+Mag+Bar+Dru+Nig | rm10 | 0 | — | — |
| 1240 | Gorro de Hechicería (Adepto) | 14-17 | 28 | Cle+Mag+Bar+Dru+Nig |  | 7000 | 39,102,167 | — |
| 405 | Celada | 15-20 | 18 | no Mag+Lad+Bar+Dru+Pes+Leñ+Min+Car |  | 15000 | 38,123,56,124,19,70,26,23,149 | — |
| 991 | Gorro de Hechicería (Maestro) | 17-20 | 40 | Cle+Mag+Bar+Dru+Nig |  | 20000 | 12,54,39,21,28,17,29,30,102,99,167,27 | — |
| 993 | Gorro Mágico (RM +20) | 20-20 | 35 | Cle+Mag+Bar+Dru+Nig | rm20 | 0 | — | — |
| 667 | Corona Imperial | 15-25 | 25 | todas |  | 0 | — | — |
| 1265 | Corona del Terror | 15-25 | 25 | todas |  | 0 | — | — |
| 659 | Casco Imperial | 20-20 | 25 | todas |  | 0 | — | — |
| 660 | Casco Caótico | 20-20 | 25 | todas |  | 0 | — | — |
| 1202 | Gorro Ancestral | 19-22 | 30 | Cle+Mag+Bar+Dru+Nig |  | 0 | — | Sastre (80) |
| 1203 | Gorro Ígneo | 21-24 | 40 | Cle+Mag+Bar+Dru+Nig |  | 0 | — | Sastre (90) |
| 1277 | Celada Bárbara | 20-25 | 26 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 30000 | 149,38,56,19,23 | — |
| 1206 | Gorro Arcano | 25-25 | 45 | Cle+Mag+Bar+Dru+Nig |  | 0 | — | Sastre (100) |
| 1322 | Gorro de Hechicero Imperial (RM +5) | 25-25 | 30 | todas | rm5 | 0 | — | — |
| 1323 | Gorro de Hechicero Caótico (RM +5) | 25-25 | 30 | todas | rm5 | 0 | — | — |
| 1278 | Casco de Cruzado | 25-25 | 30 | todas |  | 0 | — | — |
| 1279 | Casco Infernal | 25-25 | 30 | todas |  | 0 | — | — |
| 362 | Gafas de Ruthnar | 25-30 | 25 | todas |  | 999999999 | — | — |
| 601 | Yelmo | 25-30 | 40 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 35000 | 38,123,56,124,19,70,26,23,149 | — |
| 990 | Casco Pretoriano | 28-32 | 30 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 1230 | — | Herrero (87) |
| 1280 | Yelmo de la Resurrección | 30-30 | 35 | todas |  | 0 | — | — |
| 1281 | Yelmo de la Destrucción | 30-30 | 35 | todas |  | 0 | — | — |
| 661 | Casco Dorado | 35-40 | 36 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 2383 | — | Herrero (87) |
| 1266 | Casco Nórdico | 37-42 | 40 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer |  | 0 | — | Herrero (87) |
| 1276 | Casco Legendario | 40-40 | 42 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer |  | 0 | — | Herrero (90) |
| 1078 | Casco Bifurcado | 40-45 | 45 | Cle+Gue+Gla+Pal+Caz+Her+Mer |  | 14322 | — | Herrero (95) |
| 1079 | Casco Vikingo | 45-50 | 50 | Cle+Gue+Ase+Gla+Pal+Caz+Mer |  | 0 | — | Herrero (100) |

### Escudos

| obj | nombre | def | niv | clases | marcas | precio | vendedores (NPC) | se fabrica (skill) |
|---|---|---|---|---|---|---|---|---|
| 997 | Escudo de Madera | 1-1 | 0 | no Mag |  | 500 | 44 | — |
| 404 | Escudo de Tortuga | 2-2 | 2 | no Mag |  | 300 | 44 | — |
| 1007 | Escudo de Tortuga +1 | 3-3 | 4 | no Mag |  | 0 | — | Herrero (60) |
| 128 | Escudo de Hierro | 7-7 | 6 | no Mag+Lad+Bar+Dru+Pes+Leñ+Car+Sas |  | 2000 | 38,123,56,124,19,70,26,23,149 | — |
| 1358 | Escudo Arcano | 7-7 | 25 | no Mag |  | 1420 | — | Herrero (100) |
| 996 | Escudo de Hierro +1 | 8-8 | 7 | no Mag+Lad+Bar+Dru+Pes+Leñ+Car+Sas |  | 3000 | — | — |
| 1000 | Escudo de Hierro +2 | 9-9 | 8 | no Mag+Lad+Bar+Dru+Pes+Leñ+Car+Sas |  | 4000 | — | — |
| 133 | Escudo Imperial | 12-12 | 15 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 6000 | 38,123,56,124,19,70,26,23,149 | — |
| 995 | Escudo Imperial +1 | 13-13 | 15 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 10000 | — | — |
| 1088 | Escudo de Reflexión (RM +15) | 13-13 | 32 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig | rm15 | 0 | — | Herrero (100) |
| 999 | Escudo De Plata +2 | 14-14 | 40 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 30000 | 56,38,19,23 | — |
| 1180 | Escudo de Reflexión (RM +30) | 14-14 | 38 | Cle+Gue+Gla+Pal+Caz | rm30 | 0 | — | — |
| 657 | Escudo Real | 15-15 | 25 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 0 | — | — |
| 658 | Escudo de León | 15-15 | 30 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 0 | — | Herrero (75) |
| 1100 | Escudo de León +1 | 16-16 | 34 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 2302 | — | Herrero (80) |
| 1268 | Escudo Mediano | 18-18 | 38 | Cle+Gue+Gla+Pal+Caz+Her+Mer |  | 0 | — | Herrero (85) |
| 652 | Escudo Legendario | 20-20 | 45 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 60000000 | — | — |
| 654 | Escudo del Caballero | 20-20 | 45 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 60000000 | — | — |
| 736 | Escudo CoverAO | 20-20 | 45 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 60000000 | — | — |
| 1267 | Escudo Dual | 20-20 | 42 | Cle+Gue+Gla+Pal+Caz+Her+Mer |  | 0 | — | Herrero (90) |
| 1003 | Escudo de Torre | 22-22 | 44 | Gue+Gla+Pal+Her+Mer |  | 121212 | — | Herrero (95) |
| 1002 | Escudo de Torre +1 | 23-23 | 50 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer |  | 13102 | — | Herrero (100) |

### Armas

| obj | nombre | daño | niv | clases | marcas | precio | vendedores (NPC) | se fabrica (skill) |
|---|---|---|---|---|---|---|---|---|
| 127 | Hacha de Leñador | 0-0 | 0 | todas |  | 200 | 44 | Herrero (12) |
| 138 | Red de Pesca | 0-0 | 0 | todas |  | 700 | 41,58 | Carpintero (18) |
| 187 | Piquete de Minero | 0-0 | 0 | todas |  | 200 | 48 | Herrero (12) |
| 881 | Caña de Pesca | 0-0 | 0 | todas |  | 200 | 41,58 | Carpintero (12) |
| 885 | Tijeras | 0-0 | 0 | todas |  | 500 | 14 | Herrero (12) |
| 198 | Serrucho | 0-0 | 0 | todas |  | 50 | 44 | Herrero (12) |
| 389 | Martillo de Herrero | 0-0 | 0 | todas |  | 250 | 80,7,16,122,55,125,20,37,18,71,25,22,148 | Herrero (12) |
| 886 | Costurero | 0-0 | 0 | todas |  | 500 | 80 | — |
| 887 | Olla | 0-0 | 0 | todas |  | 500 | 14 | Herrero (12) |
| 15 | Daga | 1-3 | 0 | todas | apuñ | 20 | 7,16,122,55,125,20,37,18,71,25,22,148 | Herrero (10) |
| 994 | Daga de Corsario | 1-4 | 0 | todas | apuñ | 30 | 125,20 | — |
| 9 | Horquilla | 1-4 | 0 | Gue+Pal+Caz+Pes+Her+Car |  | 150 | 7,16,122,125,37,71,25,148 | — |
| 165 | Daga +1 | 2-4 | 0 | todas | apuñ | 200 | 7,16,122,55,125,20,37,18,71,25,22,148 | — |
| 164 | Espada Corta | 1-6 | 0 | todas | apuñ | 2000 | 7,16,122,55,125,20,37,18,71,25,22,148 | — |
| 365 | Daga +2 | 3-5 | 4 | todas | apuñ | 800 | 7,16,122,55,125,20,37,18,71,25,22,148 | — |
| 1355 | Arco Simple (Newbies) | 3-5 | 0 | no Mag+Gue+Mer | arco | 0 | — | — |
| 460 | Daga (Newbies) | 4-5 | 0 | todas | apuñ | 0 | — | — |
| 366 | Daga +3 | 4-6 | 6 | todas | apuñ | 5000 | 7,16,122,55,125,20,37,18,71,25,22,148 | — |
| 367 | Daga +4 | 5-7 | 12 | todas | apuñ | 0 | — | Herrero (60) |
| 2 | Espada Larga | 4-8 | 0 | no Mag+Lad+Bar+Dru+Sas |  | 350 | 7,16,122,55,125,20,37,18,71,25,22,148 | — |
| 574 | Martillo de Piedra (Newbies) | 2-10 | 0 | todas |  | 0 | — | — |
| 989 | Arco Simple | 5-8 | 0 | no Mag+Gue+Mer | arco | 120 | 44 | — |
| 1356 | Báculo (Newbies) | 4-9 | 0 | Mag+Dru+Nig |  | 0 | — | — |
| 746 | Daga +5 | 6-8 | 13 | todas | apuñ | 0 | — | Herrero (65) |
| 19 | Mandoble | 4-10 | 6 | Gue+Ase+Pal+Caz+Her+Car+Mer |  | 1800 | 7,16,122,55,125,20,37,18,71,25,22,148 | — |
| 125 | Sable | 4-10 | 6 | Gue+Ase+Pal+Her+Mer |  | 2000 | 7,16,122,125,37,71,25,148 | — |
| 743 | Espada Corta +1 | 6-9 | 15 | todas | apuñ | 0 | — | Herrero (70) |
| 559 | Daga de Plata | 7-9 | 18 | todas | apuñ | 0 | — | Herrero (75) |
| 1001 | Arco Simple Reforzado | 7-10 | 0 | no Mag | arco | 1600 | 44 | — |
| 710 | Baculo Del Deseo | 6-12 | 35 | Mag+Dru+Nig | staff | 0 | — | Herrero (65) |
| 123 | Espada Vikinga | 6-12 | 8 | Gue+Pal+Her+Mer |  | 3200 | 7,16,122,55,125,20,37,18,71,25,22,148 | — |
| 1181 | Báculo de Hechicero (DM +10) | 6-12 | 35 | Mag+Dru+Nig | staff | 0 | — | Herrero (65) |
| 399 | Cimitarra | 6-14 | 9 | Gue+Ase+Lad+Gla+Pal+Caz+Her+Mer+Nig |  | 4350 | 7,16,122,55,125,20,37,18,71,25,22,148 | — |
| 401 | Martillo de Piedra | 7-14 | 10 | Cle+Gue+Pal+Her+Leñ+Min+Mer |  | 4500 | 7,16,122,55,125,20,37,18,71,25,22,148 | — |
| 479 | Arco Compuesto | 9-12 | 6 | no Mag+Ase | arco | 1800 | 44 | — |
| 1251 | Báculo Óseo | 9-12 | 14 | Mag+Dru+Nig |  | 4321 | 71,25 | — |
| 159 | Hacha Bárbara | 7-15 | 10 | Gue+Pal+Her+Leñ+Car+Mer |  | 4986 | 7,16,122,55,125,20,37,18,71,25,22,148 | — |
| 748 | Kodachi | 10-14 | 11 | Gue+Ase+Pal+Her |  | 6345 | 7,122,55,20,37,18,71,25,22,148 | — |
| 126 | Alabarda | 8-16 | 10 | Gue+Pal+Her+Mer |  | 5290 | 7,16,122,55,125,20,37,18,71,25,22,148 | — |
| 749 | Ballesta | 10-14 | 10 | no Mag | arco | 700 | 44 | — |
| 564 | Arco de Cazador Abismal | 9-16 | 0 | todas | C1 arco | 0 | — | — |
| 655 | Arco de Cazador Imperial | 9-16 | 0 | todas | R1 arco | 0 | — | — |
| 1249 | Báculo del Orden (DM +4) | 10-15 | 0 | todas | R1 staff | 0 | — | — |
| 1250 | Báculo de la Destrucción (DM +4) | 10-15 | 0 | todas | C1 staff | 0 | — | — |
| 1246 | Hacha de Piedra | 12-14 | 20 | Gue+Pal+Her+Mer |  | 9500 | 7,16,122,37,148 | — |
| 709 | Arco Reforzado | 11-15 | 15 | Gue+Dru+Gla+Pal+Caz+Mer | arco | 0 | — | Carpintero (95) |
| 400 | Báculo Arcano | 10-16 | 8 | Mag+Dru+Nig |  | 5000 | 71,25,55,20,18,22 | — |
| 124 | Katana | 9-19 | 12 | Gue+Ase+Pal+Her |  | 5785 | 7,122,55,125,20,37,18,71,25,22,148 | — |
| 129 | Hacha de Dos Filos | 8-20 | 12 | Gue+Gla+Pal+Her+Leñ+Min+Mer |  | 6974 | 7,16,122,55,20,37,18,71,25,22,148 | — |
| 478 | Arco de Cazador | 12-16 | 13 | Caz | arco | 0 | — | Carpintero (90) |
| 1261 | Daga Ígnea | 12-17 | 30 | todas | apuñ | 2014 | — | Herrero (90) |
| 1080 | Hacha de Dos Filos +1 | 11-21 | 16 | Gue+Gla+Pal+Her+Mer |  | 8354 | 7,16,122,20,37,22,148 | — |
| 1094 | Hacha Orca | 15-17 | 24 | Gue+Pal+Her+Mer |  | 5432 | 16 | — |
| 740 | Daga Infernal | 14-19 | 45 | todas | apuñ | 2131 | — | Herrero (100) |
| 899 | Arco Élfico | 14-19 | 25 | Caz | arco | 5320 | — | Carpintero (100) |
| 1248 | Báculo de Aquâlin | 16-17 | 24 | Mag+Dru+Nig |  | 2400 | 71,25,55,20,18,22 | — |
| 569 | Spatha | 16-19 | 15 | Cle+Gue+Ase+Pal+Caz+Her+Mer+Nig |  | 8000 | 7,122,55,20,37,18,25,22,148 | — |
| 1144 | Martillo de Guerra | 15-20 | 15 | Cle+Gue+Pal+Her+Mer |  | 9000 | 125 | — |
| 403 | Espada de Plata | 15-21 | 35 | Cle+Gue+Ase+Pal+Her+Nig |  | 12500 | 55,125,18 | — |
| 1252 | Báculo de Larzüll | 17-20 | 28 | Mag+Dru+Nig |  | 2312 | — | Herrero (100) |
| 906 | Sica de Lazurt | 18-20 | 34 | Gue+Pal+Her |  | 7200 | — | Herrero (85) |
| 1245 | Hacha de Plata +1 | 18-20 | 28 | Gue+Pal+Her+Mer |  | 0 | — | Herrero (75) |
| 744 | Espada de Lazurt | 17-22 | 30 | Cle+Gue+Pal+Her |  | 2320 | — | Herrero (83) |
| 398 | Sica | 17-23 | 40 | Gue+Pal+Her |  | 15000 | 71,55,20,18,22 | — |
| 1247 | Hacha de Piedra +1 | 18-22 | 30 | Gue+Pal+Her+Mer |  | 10500 | 16,37,148 | — |
| 1148 | Martillo de Guerra +1 | 20-20 | 30 | Cle+Gue+Pal+Her+Mer |  | 0 | — | Herrero (80) |
| 984 | Espada de Tierra | 20-20 | 38 | Cle+Gue+Ase+Gla+Pal+Caz+Mer+Nig |  | 0 | — | — |
| 1243 | Hacha de Plata | 18-23 | 30 | Gue+Gla+Pal+Her+Mer |  | 0 | — | Herrero (70) |
| 978 | Espada de Guerrero Abismal | 18-23 | 0 | todas | C1 | 0 | — | — |
| 979 | Espada Imperial | 18-23 | 0 | todas | R1 | 0 | — | — |
| 904 | Sica de Fuego | 18-25 | 32 | Gue+Pal+Her |  | 0 | — | Herrero (83) |
| 1257 | Espada Saramiana | 20-23 | 40 | Gue+Pal+Her+Mer |  | 10120 | — | Herrero (97) |
| 1244 | Hacha Saramiana | 19-24 | 35 | Gue+Gla+Pal+Her+Mer |  | 4210 | — | Herrero (90) |
| 747 | Espada de Lazurt +1 | 19-25 | 35 | Cle+Gue+Pal+Her |  | 0 | — | Herrero (95) |
| 905 | Espada De Hielo | 20-25 | 38 | Cle+Gue+Pal+Caz+Mer |  | 0 | — | — |
| 668 | Harbinger Kin | 25-26 | 45 | Gue |  | 0 | — | Herrero (100) |
| 1095 | Espada Argentum | 25-29 | 40 | todas |  | 0 | — | — |
| 1147 | Báculo de Hechicero (DM +20) | 6000-6000 | 38 | Mag | mag+50 | 0 | — | — |
| 1192 | Espada de Aire | 7000-7000 | 38 | Cle+Gue+Ase+Gla+Pal+Caz+Mer+Nig |  | 0 | — | — |
| 1259 | Espada de Oro | 15000-15000 | 42 |  |  | 0 | — | — |
| 402 | Espada Mata Dragones | 385-430 | 35 | Gue |  | 250000 | — | Herrero (12) |
| 666 | Arco Caza Demonios | 20-60 | 45 | Caz | arco | 56320 | — | Carpintero (100) |
| 671 | Daga Arrojadiza | 1-3 | 0 | todas |  | 10 | 7,125 | — |
| 751 | Daga Arrojadiza +1 | 2-4 | 0 | todas |  | 14 | 125,18 | — |
| 576 | Daga Arrojadiza (Newbies) | 4-5 | 0 | todas |  | 0 | — | — |
| 741 | Jabalina | 6-12 | 4 | Gue+Gla |  | 24 | 44 | — |
| 656 | Lanza | 9-13 | 6 | Gue+Gla |  | 30 | 7,16,122,55,125,20,37,18,71,25,22,148 | — |
| 980 | Hacha Arrojadiza | 8-15 | 20 | Gue+Gla+Mer |  | 60 | 16 | — |
| 742 | Lanza +1 | 10-14 | 8 | Gue+Gla |  | 40 | 55,125 | — |
| 1241 | Hacha Arrojadiza +1 | 8-16 | 25 | Gue+Gla+Mer |  | 70 | 16 | — |
| 720 | Shuriken | 9-16 | 24 | Ase+Lad |  | 80 | 22 | — |
| 1594 | Arpón Común | 15-20 | 13 | Mer |  | 0 | — | — |
| 1595 | Arpón Reforzado | 17-22 | 22 | Mer |  | 0 | — | — |
| 1596 | Arpón Incendiario | 19-24 | 30 | Mer |  | 0 | — | — |

## Apéndice B — Candidatos para sets PvE y premios

Objetos de pelea que no se venden ni se fabrican (de GM, quests o sin uso). No se usaron en este
plan para dejarlos libres; los de daño 6000+ son de GM.

| obj | nombre | tipo | def/daño | niv | clases | nota |
|---|---|---|---|---|---|---|
| 362 | Gafas de Ruthnar | casco | 25-30 | 25 | todas | |
| 652 | Escudo Legendario | escudo | 20-20 | 45 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig | |
| 654 | Escudo del Caballero | escudo | 20-20 | 45 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig | |
| 657 | Escudo Real | escudo | 15-15 | 25 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig | |
| 659 | Casco Imperial | casco | 20-20 | 25 | todas | |
| 660 | Casco Caótico | casco | 20-20 | 25 | todas | |
| 667 | Corona Imperial | casco | 15-25 | 25 | todas | |
| 736 | Escudo CoverAO | escudo | 20-20 | 45 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig | |
| 905 | Espada De Hielo | arma | 20-25 | 38 | Cle+Gue+Pal+Caz+Mer | |
| 984 | Espada de Tierra | arma | 20-20 | 38 | Cle+Gue+Ase+Gla+Pal+Caz+Mer+Nig | |
| 992 | Gorro Mágico (RM +10) | casco | 15-15 RM10 | 24 | Cle+Mag+Bar+Dru+Nig | |
| 993 | Gorro Mágico (RM +20) | casco | 20-20 RM20 | 35 | Cle+Mag+Bar+Dru+Nig | |
| 995 | Escudo Imperial +1 | escudo | 13-13 | 15 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig | |
| 996 | Escudo de Hierro +1 | escudo | 8-8 | 7 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Min+Mer+Nig | |
| 1000 | Escudo de Hierro +2 | escudo | 9-9 | 8 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Min+Mer+Nig | |
| 1095 | Espada Argentum | arma | 25-29 | 40 | todas | |
| 1147 | Báculo de Hechicero (DM +20) | arma | 6000-6000 | 38 | Mag | |
| 1180 | Escudo de Reflexión (RM +30) | escudo | 14-14 RM30 | 38 | Cle+Gue+Gla+Pal+Caz | |
| 1192 | Espada de Aire | arma | 7000-7000 | 38 | Cle+Gue+Ase+Gla+Pal+Caz+Mer+Nig | |
| 1259 | Espada de Oro | arma | 15000-15000 | 42 |  | |
| 1265 | Corona del Terror | casco | 15-25 | 25 | todas | |
| 1278 | Casco de Cruzado | casco | 25-25 | 30 | todas | |
| 1279 | Casco Infernal | casco | 25-25 | 30 | todas | |
| 1280 | Yelmo de la Resurrección | casco | 30-30 | 35 | todas | |
| 1281 | Yelmo de la Destrucción | casco | 30-30 | 35 | todas | |
| 1322 | Gorro de Hechicero Imperial (RM +5) | casco | 25-25 RM5 | 30 | todas | |
| 1323 | Gorro de Hechicero Caótico (RM +5) | casco | 25-25 RM5 | 30 | todas | |
| 1594 | Arpón Común | arma | 15-20 | 13 | Mer | |
| 1595 | Arpón Reforzado | arma | 17-22 | 22 | Mer | |
| 1596 | Arpón Incendiario | arma | 19-24 | 30 | Mer | |

## Apéndice C — Diseños faltantes

Huecos del plan que no se cubren con un gráfico existente sin que quede mal. No se inventó nada:
el dueño los dibuja más adelante y después sólo hay que darles alta en `obj.dat` (y en la lista de
fabricación o en un vendedor). Defensa sugerida = promedio mín–máx del cuerpo.

| # | clase(s) | pieza | tramo / nivel | defensa sugerida | fuente | aspecto sugerido | mientras tanto |
|---|---|---|---|---|---|---|---|
| C1 | Asesino, Ladrón (+ Bajos) | cuerpo liviano | tienda media, 25 | 29–33 | herrero de armaduras | cuero tachonado oscuro, capucha | Cota de Mallas +1 (25) de 15 a 29 |
| C2 | Asesino, Ladrón (+ Bajos) | cuerpo liviano | Sacro II, 40 | 41–45 | herrería (pieles + lingotes) | cuero endurecido negro con placas en hombros | Armadura de Pieles (40) |
| C3 | Asesino, Ladrón, Bardo (+ Bajos) | cuerpo liviano | Sacro IV, 50 | 46–50 | herrería | cuero de dragón, tonos ocres o violetas | Cuero Endurecido RM +10 (44) |
| C4 | Mago, Clérigo, Bardo, Druida (+ Bajos) | túnica | Sacro III, 45 | 40–44 | sastrería | túnica larga bordada con runas, capucha | Absorción Mágica RM +5 (40) |
| C5 | Mago, Clérigo, Bardo, Druida, Nigromante | gorro | Sacro IV, 50 | 26–30 | sastrería | gorro alto dorado a juego con la Túnica Dorada | Gorro Arcano (25) |
| C6 | Mago, Clérigo, Bardo, Druida, Nigromante (+ Bajos) | túnica | tienda máxima, 40 | 31–36 | sastre de ciudad | túnica gris/azul lisa, sin marca de clase | **placeholder**: Túnica de Druida (se ve "de druida" en todas las clases) |
| C7 | pesadas (Bajos) | cuerpo pesado | tienda 33 y 40 | 37,5 / 39,5 | herrero de armaduras | Placas Azul y Roja cortas | Placas Completa (Bajos) (36,5) hasta el Sacro I |
| C8 | pesadas y livianas (Bajos) | cuerpo | tienda 15 | 25 | herrero de armaduras | Cota de Mallas +1 corta | Armadura de Cazador (Bajos) / Cota de Mallas (Bajos) |
| C9 | túnicas (Bajos) | túnica | Sacro II, 40 / Sacro III, 45 | 40 / 42 | sastrería | Absorción Mágica RM +5 corta; C4 corta | Absorción Mágica RM +15 (Bajos) (35,5) hasta la Dorada (Bajos) |
| C10 | Asesino, Ladrón, Bardo (Bajos) | cuerpo liviano | Sacro III, 45 | 44 | herrería | Cuero Endurecido RM +10 corto | Armadura de Pieles (Bajos) (40) |
| C11 | túnicas (Bajos) | túnica | 1–7 | 5–10 | sastre | Túnica de Aprendiz corta | ropa común de bajos (0–2) |
| C12 | pesadas de la Milicia (+ Bajos) | cuerpo pesado | facción 1.ª y 2.ª, 40 / 43 | 45–49 / 48–52 | Intendente de la Milicia | placas naranjas y doradas | Vestimentas de Miliciano (1588, cuero naranja) y la 420/421 |
| C13 | Milicia, todas | cuerpos de 2.ª jerarquía | facción 2.ª, 43 | ídem | Intendente de la Milicia | variante más ornamentada de la 1.ª | se repite el cuerpo de la 1.ª |
| C14 | Asesino, Ladrón (Armada, Caos, Milicia) | cuerpo liviano de facción | facción 1.ª y 2.ª | 39–43 / 41–45 | intendentes | cuero azul (Armada), rojo y negro (Caos), naranja (Milicia) | la del Asesino de cada facción (420/421 en la Milicia) |
| C15 | pesadas (Bajos), Armada Real | cuerpo pesado de 2.ª | facción 2.ª, 43 | 48–52 | Intendente Mayor | placas azules cortas | 323 (blanca y dorada) |

Si se dibujan, los nombres pueden llevar el sufijo de tramo ("Armadura de Cuero Sacra", "Túnica
Sacra III"), como pidió el dueño para lo que arman las profesiones.
