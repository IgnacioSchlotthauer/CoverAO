# Plan de equipamiento por clase y nivel (PLAN-COMBATE 2.5, D-370, D-371 y D-413)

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

Segundo pedido del dueño (D-413): *"Hay muchos productos con falta de información, de defensa
mínima y máx, ataque mínimo y máx, qué lvl mínimo necesita y qué level máximo requiere, veo muchas
cosas hasta level 12-16 y saltan directo al 40"*. Se rellenó la escalera de tienda para que cada
arquetipo tenga una mejora cada 4–6 niveles de 1 a 40 (sección "Escalera de tienda 1–40") y el
cliente nuevo muestra en la ayuda de cada objeto la defensa, el golpe, el nivel mínimo y quién lo
puede usar. **No hay nivel máximo**: `obj.dat` no tiene ninguna clave de nivel máximo y el servidor
no la controla (ni el VB6), así que un objeto se puede seguir usando para siempre; el cliente lo
dice así ("sin nivel máximo").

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
| Tienda inicial | 1–19 | Cuero 10 → Cuero Endurecido 15 (6) → Cota de Mallas 17,5 (8) → Armadura de Cazador 22,5 (10) → Cota +1 25 (15) | ídem | Aprendiz 7,5 (1) → Monje 13 (6) → Ceremonial 18 (12) → Penumbras 21 (16) | Campeón 7,5 (6) → Almete 12,5 (12) → Celada 17,5 (18); gorros 3,5 (6) → 6,5 (12) → 9,5 (18) | Madera 1 → Tortuga 2 → Hierro 7 (6) → Hierro +1 8 (12) → Hierro +2 9 (18) | — | precio |
| Tienda media | 20–39 | Ropaje Reforzado 28 (20) → Placas Completa 33 (25) → Coraza Clerical 35,5 (30) → Placas Azul 37,5 (35) | Ropaje Reforzado 28 (20) → Pantalones Arábicos 32 (25) → Pantalones Arábicos Rojos 34,5 (30) → Cuero Tachonado 36,5 (35, nueva) | Infernal 24 (20) → Celestial 27 (25) → Nigromante / Arcana (Bajos) 30 (30) → Túnica de Clérigo 32 (35) | Celada Bárbara 22,5 (24) → Yelmo de Hierro 24,5 (30, nuevo) → Yelmo de Acero 26 (35, nuevo); gorros 12,5 (24) → 15,5 (30) → 17 (35, nuevo) | Imperial 11 (24) → Imperial +1 12 (30) → Real 13 (35) | — | precio |
| **Tienda máxima** | **40** | **Placas Roja 39,5** | **Armadura de Asesino 38** (Ase+Lad) | **Túnica de Druida 33,5** (todas las clases de túnica) | **Yelmo 27,5; Gorro de Hechicería (Maestro) 18,5** | **Escudo de Plata +2 14** (Vendedor General, todas las ciudades) | — | 35.000–60.000 |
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

## Escalera de tienda 1–40 (D-413)

> **D-433 (progresión lenta)**: la regla pasó a **cada 5 niveles como mucho** (meta 3–4) de 1 a
> 40 con la tienda (test `la_tienda_mejora_cada_5_niveles_hasta_40`) y de 1 a 50 contando el Sacro
> (`con_lo_fabricado_mejora_cada_5_niveles_hasta_50`), con 104 objetos nuevos (1615–1718) que
> venden cuatro NPCs nuevos del Gremio en todas las ciudades. Ver
> [PLAN-PROGRESION-LENTA.md](PLAN-PROGRESION-LENTA.md). Lo que sigue es el estado de D-413.

Regla: para cada arquetipo y lugar hay algo **nuevo para comprar cada 6 niveles como mucho** de 1
a 40 (test de entonces `la_tienda_mejora_cada_6_niveles_hasta_40`), cada escalón mejor que el anterior y nunca
mejor que el Sacro del mismo nivel (test `la_tienda_nunca_supera_al_sacro_del_mismo_nivel`).
Cuentan sólo los comerciantes de las ciudades principales (Ullathorpe, Nix, Banderbill, Arghâl,
Rinkel, Illiandor, Nueva Esperanza, Suramei, Tiama, Lindos, Orac).

### Antes y después (último nivel con algo nuevo → siguiente)

| lugar | antes de D-413 | después |
|---|---|---|
| Cuerpo pesado | 1, 6, 8, 10, 15, 20, 33 → **40** | 1, 6, 8, 10, 15, 20, 25, 30, 35, 40 |
| Cuerpo liviano (Asesino, Ladrón) | 1, 6, 8, 10, 15 → **40** | 1, 6, 8, 10, 15, 20, 25, 30, 35, 40 |
| Túnicas | 1, 6, 8, 10, 18 → **30** → **40** | 1, 6, 12, 16, 20, 25, 30, 35, 40 |
| Casco | 6, 12, 18, 26 → **40** | 6, 12, 18, 24, 30, 35, 40 |
| Gorro | 6, 12, 15, 20, 28 → **40** | 6, 12, 18, 24, 30, 35, 40 |
| Escudo | 1, 2, 6 → 15 → **40** | 1, 2, 6, 12, 18, 24, 30, 35, 40 |
| Armas cuerpo a cuerpo | 1, 6, 9, 10, 12, 15 → **30/35** → 40 | 1, 6, 9, 10, 12, 15, 16, 20, 25, 30, 35, 40 |
| Dagas | 1, 4, 6 → **40** (el resto, crafteo) | 1, 6, 12, 18, 24, 30, 35, 40 |
| Báculos | 1, 8 → **24** → **40** | 6, 12, 18, 24, 30, 35, 40 |
| Arcos | 1, 6, 10 → **40** | 1, 6, 10, 16, 22, 28, 34, 40 |
| Flechas | 1 → **40** | 1, 6, 12, 18, 24 |

### Escalones (nivel mínimo, objeto y defensa o golpe mín–máx)

| lugar | escalera (nivel: objeto def/golpe) |
|---|---|
| Pesadas (Guerrero, Paladín, Gladiador, Mercenario, Cazador; Clérigo) | **1** Armadura de Cuero (30) 10–10 → **6** Armadura de Cuero Endurecido (998) 15–15 → **8** Cota de Mallas (359) 15–20 → **10** Armadura de Cazador (360) 20–25 → **15** Cota de Mallas +1 (1271) 25–25 → **20** Ropaje Reforzado (484) 26–30 → **25** Armadura de Placas Completa (195) 31–35 → **30** Coraza Clerical (135) 34–37 → **35** Armadura de Placas Azul (489) 35–40 → **40** Armadura de Placas Roja (497) 37–42 |
| Livianas (Asesino, Ladrón) | **1** Armadura de Cuero (30) 10–10 → **6** Armadura de Cuero Endurecido (998) 15–15 → **8** Cota de Mallas (359) 15–20 → **10** Armadura de Cazador (360) 20–25 → **15** Cota de Mallas +1 (1271) 25–25 → **20** Ropaje Reforzado (484) 26–30 → **25** Pantalones Arabicos (182) 30–34 → **30** Pantalones Arabicos Rojos (302) 33–36 → **35** Armadura de Cuero Tachonado (1603) 35–38 → **40** Armadura de Asesino (237) 36–40 |
| Túnicas (Mago, Bardo, Druida, Nigromante; Clérigo) | **1** Túnica de Aprendiz (238) 5–10 → **6** Túnica de Monje (381) 10–16 → **12** Túnica Ceremonial (239) 15–21 → **16** Túnica de las Penumbras (528) 18–24 → **20** Túnica Infernal (45) 22–26 → **25** Túnica Celestial (491) 24–30 → **30** Túnica de Nigromante (1089) 27–33 → **35** Túnica de Clérigo (1231) 29–35 → **40** Túnica de Druida (357) 31–36 |
| Casco (Gue, Pal, Gla, Mer, Ase, Caz, Clé, Nig) | **6** Casco de Campeón (132) 5–10 → **12** Almete de Hierro (131) 10–15 → **18** Celada (405) 15–20 → **24** Celada Bárbara (1277) 20–25 → **30** Yelmo de Hierro (1604) 23–26 → **35** Yelmo de Acero (1605) 24–28 → **40** Yelmo (601) 25–30 |
| Gorro (Mago, Bardo, Druida) | **6** Gorro de Aprendiz de Mago (1236) 2–5 → **12** Gorro de Aprendiz de Mago (1238) 5–8 → **18** Gorro de Aprendiz de Mago (1237) 8–11 → **24** Gorro de Hechicería (Aprendiz) (1239) 11–14 → **30** Gorro de Hechicería (Adepto) (1240) 14–17 → **35** Gorro de Hechicería (Experto) (1606) 16–18 → **40** Gorro de Hechicería (Maestro) (991) 17–20 |
| Escudo (Gue, Pal, Gla, Mer, Ase, Caz, Clé, Nig) | **1** Escudo de Madera (997) 1–1 → **2** Escudo de Tortuga (404) 2–2 → **6** Escudo de Hierro (128) 7–7 → **12** Escudo de Hierro +1 (996) 7–9 → **18** Escudo de Hierro +2 (1000) 8–10 → **24** Escudo Imperial (133) 10–12 → **30** Escudo Imperial +1 (995) 11–13 → **35** Escudo Real (657) 12–14 → **40** Escudo De Plata +2 (999) 13–15 |
| Arma: Guerrero, Paladín, Mercenario | **1** Espada Larga (2) 4–8 → **6** Sable (125) 4–10 → **9** Cimitarra (399) 6–14 → **10** Alabarda (126) 8–16 → **12** Hacha de Dos Filos (129) 8–20 → **15** Martillo de Piedra (401) 12–17 → **16** Hacha de Dos Filos +1 (1080) 11–21 → **20** Martillo de Guerra (1144) 15–19 → **25** Spatha (569) 16–19 → **30** Espada de Plata (403) 15–21 → **35** Hacha de Piedra +1 (1247) 18–21 → **40** Espada De Hielo (905) 17–23 |
| Arma: Gladiador (hachas; sus nudillos aparte) | **1** Espada Larga (2) 4–8 → **6** Sable (125) 4–10 → **9** Cimitarra (399) 6–14 → **12** Hacha de Dos Filos (129) 8–20 → **16** Hacha de Dos Filos +1 (1080) 11–21 → **20** Martillo de Guerra (1144) 15–19 → **25** Spatha (569) 16–19 → **30** Hacha de Piedra (1246) 15–21 → **35** Hacha de Piedra +1 (1247) 18–21 |
| Arma: Clérigo | **1** Espada Larga (2) 4–8 → **6** Sable (125) 4–10 → **9** Cimitarra (399) 6–14 → **15** Martillo de Piedra (401) 12–17 → **20** Martillo de Guerra (1144) 15–19 → **25** Spatha (569) 16–19 → **30** Espada de Plata (403) 15–21 → **35** Espada de Tierra (984) 17–21 → **40** Espada De Hielo (905) 17–23 |
| Arma: dagas (Asesino, Ladrón, Bardo) | **1** Espada Corta (164) 1–6 → **6** Daga +3 (366) 4–6 → **12** Daga +4 (367) 5–7 → **18** Daga +5 (746) 6–8 → **24** Espada Corta +1 (743) 6–11 → **30** Daga de Plata (559) 8–12 → **35** Daga de Acero (1607) 10–13 → **40** Daga Curva (1608) 11–15 |
| Arma: báculos (Mago, Druida, Nigromante) | **6** Báculo Óseo (1251) 9–12 → **12** Báculo Arcano (400) 10–16 → **18** Báculo de Aquâlin (1248) 16–17 → **24** Báculo de Larzüll (1252) 17–20 → **30** Báculo de Roble (DM +2) (1609) 17–21 DM +2 → **35** Báculo Rúnico (DM +3) (1610) 18–21 DM +3 → **40** Báculo de Cristal (DM +5) (1611) 18–22 DM +5 |
| Arma: arcos (Cazador) | **1** Arco Simple Reforzado (1001) 7–10 → **6** Arco Compuesto (479) 9–12 → **10** Ballesta (749) 10–14 → **16** Arco Reforzado (709) 11–16 → **22** Arco de Cazador (478) 12–18 → **28** Arco Élfico (899) 14–19 → **34** Arco Largo (1612) 15–21 → **40** Arco de Guerra (1613) 16–23 |
| Flechas (Cazador) | **1** Flecha (480) 4–6 → **6** Flecha +1 (551) 6–8 → **12** Flecha +2 (552) 8–10 → **18** Flecha +3 (553) 10–12 → **24** Flecha Explosiva (1082) 11–13 |

El Clérigo usa la escalera pesada desde la Cota +1 y las túnicas; el Cazador la pesada; el Bardo
túnicas y dagas; los trabajadores llegan hasta la Armadura de Cazador / Pantalones Arábicos (no
son clases de pelea). El Ladrón no usa casco y Mago, Ladrón, Bardo y Druida no usan escudo (como
en Expansiones). Las armas de daño mágico (DM) suman al daño de los hechizos (`EfectoMagico=14`).

### Dónde se compra (ciudades principales)

| comerciante | ciudades | qué vende de la escalera |
|---|---|---|
| Herrero de armaduras (123 Nix, 19 Rinkel, 56 Banderbill, 23 Suramei, 26 Nueva Esperanza, 70 Illiandor, 124 Arghâl, 149 Tiama, 38 General en Ullathorpe, Lindos y Orac) | todas | todo el cuerpo pesado y liviano hasta 40 salvo Pantalones y Cuero Tachonado, y todos los cascos (Campeón → Yelmo) |
| Herrero de armas (122 Nix, 20 Rinkel, 55 Banderbill, 22 Suramei, 25 Nueva Esperanza, 71 Illiandor, 125 Arghâl, 148 Tiama, 16 Ullathorpe, 18 Orac, 37 Lindos) | todas | espadas, hachas y martillos (Espada Larga → Espada de Hielo) y dagas (Espada Corta → Daga Curva) |
| Vendedor General (80) | todas | escudos (Hierro → Plata +2), Pantalones Arábicos, Pantalones Rojos, Cuero Tachonado, Báculo Óseo y Arcano, ropa común |
| Sastre de ciudad (54, 39, 21, 28, 17, 29, 30, 102, 99, 167, 27) | todas | todas las túnicas (Aprendiz → Druida, y las de bajos) y todos los gorros |
| Carpintero (44) | todas | arcos (Simple Reforzado → Arco de Guerra), flechas (+1, +2, +3, Explosiva), Escudo de Madera y Tortuga |
| Hechizos de Mago (47) / de Nigromante (61) | Banderbill, Orac, Rinkel, Suramei | báculos (Óseo → Cristal DM +5) |


## Decisiones

1. **Tramos** (regla del dueño, D-371): tienda de 1 a 40 con lo mejor de tienda a nivel 40
   (Placas Roja, Armadura de Asesino, Túnica de Druida, Yelmo, Gorro de Hechicería 17–20, Escudo
   de Plata +2, Espada de Hielo 17–23, Daga Curva 11–15, Báculo de Cristal DM +5, Arco de Guerra
   16–23). Sacro I desde 30, apenas mejor que esa tienda (+6 % pesadas y túnicas,
   +8 % livianas, +9 % casco, +7 % escudo; test: entre +0 y +20 %). Sacro II 38–42, Sacro III
   44–46, Sacro IV a 50 = el máximo de cada clase (test). Entre 30 y 39 lo fabricado ya supera a la
   tienda que se puede usar (test).
2. **Arquetipos**:
   - *Pesadas* (Guerrero, Paladín, Gladiador, Mercenario, Cazador): ver la tabla de tramos. El
     Clérigo usa las placas de tienda y las +1/+2 y termina en la Placas Dorada RM +10 (45).
   - *Livianas* (Asesino, Ladrón): cuero, Cota de Mallas (+1 a 15), Armadura de Cazador, Ropaje
     Reforzado (20), Pantalones Arábicos (25) y Rojos (30) (D-413: sólo Asesino y Ladrón), Cuero
     Tachonado (35, nueva), Armadura de Asesino (tienda máxima, 40, también Ladrón), Armadura de Pieles (Sacro I),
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
   (test). La Túnica Reforzada (Bajos/Bajas) baja a la altura de la de Monje (def. 10–16, nivel 6
   desde D-413) para que los magos gnomos y enanos tengan túnica antes del 15. **Ya no quedan
   huecos** (D-568): las que faltaban porque el cliente no traía el cuerpo corto (Cota de Mallas +1,
   Ropaje Reforzado, Coraza Clerical, Placas Azul y Roja, Pantalones Arábicos, Cuero Tachonado,
   Túnica de Clérigo, Cotas de Bandas Ocre) lo tienen, y en cada nivel lo mejor que consigue un
   bajo defiende igual que lo mejor que consigue un alto, en las 18 clases (test).
7. **Precios** de tienda en escalera: Cuero 3.000, Cuero Endurecido 5.000, Cota 12.000, Cazador
   18.000, Cota +1 22.500, Túnica de Druida 30.000, Coraza 32.000, Yelmo 35.000, Placas Completa
   40.000, Azul 50.000, Asesino 55.000, Roja 60.000 (alto, bajos y mujer igual). D-413 suma los
   escalones nuevos: Ropaje Reforzado 28.000, Pantalones Arábicos 30.000, Placas Completa 36.000,
   Pantalones Rojos 42.000, Coraza Clerical 45.000, Cuero Tachonado 50.000; cascos Celada Bárbara
   25.000, Yelmo de Hierro 30.000, Yelmo de Acero 34.000, Yelmo 38.000; escudos 3.000 (Hierro +1)
   a 18.000 (Real); armas 7.000 a 22.000 según el escalón.
8. **Tiendas** (D-413, ver "Dónde se compra"): cada sastre de ciudad vende **todas** las túnicas
   y gorros de la escalera (altos y bajos) más algo de ropa común; los herreros de armaduras todo
   el cuerpo y los cascos; los herreros de armas todas las armas cuerpo a cuerpo y dagas; el
   Vendedor General los escudos y la ropa liviana; el Carpintero arcos y flechas. Test: en cada una de las 11 ciudades,
   cada clase tiene ropa para comprar a nivel 1, 10 y 20 (bajos: 10 y 20).
9. **Armas**: tienda hasta 40 también (escalera de D-413: Martillo de Piedra 15, Martillo de
   Guerra 20, Spatha 25, Espada de Plata 30, Hacha de Piedra +1 / Espada de Tierra 35, Espada de
   Hielo 40); Sacro desde 30 (Hacha de Plata 30, Espada de Lazurt 30, Daga Ígnea 30) hasta
   Harbinger Kin, Daga Infernal (14–19) y Arco Cazademonios a 45. Arcos: Compuesto 6, Ballesta
   10, Reforzado 16, de Cazador 22, Élfico 28, Largo 34, de Guerra 40. El Gladiador puede usar las hachas de Plata y Saramiana. Armas de
   tope: Harbinger Kin (Guerrero), Espada Saramiana / Lazurt +1 (Paladín, Mercenario, Clérigo),
   Hacha Saramiana (Gladiador), Arco Cazademonios (Cazador), Daga Infernal (Asesino, Ladrón,
   Bardo), Báculo del Deseo / de Hechicero DM +10 (Mago, Druida, Nigromante). El Bardo y el Druida
   suman el Laúd y la Flauta (instrumentos, carpintería, D-342).

## Curva de defensa del cuerpo (promedio mín–máx, altos)

Lo mejor que puede vestir cada clase a ese nivel (tienda o Sacro), con la subida respecto de la
columna anterior; "tienda 39 → 40" es lo mejor de tienda antes y después del desbloqueo, "sacro
30" lo mejor fabricado a nivel 30. De 30 a 50 las pesadas suben +6–15 % por tramo; abajo los
saltos son mayores porque se parte de la ropa de nivel 1 (10). Desde D-413 la tienda sube
cada 5 niveles hasta 40 (ver "Escalera de tienda"); los ceros de 30 a 35 o 40 a 45 son de Sacro
(huecos de diseño del apéndice C), no de tienda.

| clase | 1 | 10 | 20 | 30 | 35 | 40 | 45 | 50 | tienda 39 → 40 | sacro 30 |
|---|---|---|---|---|---|---|---|---|---|---|
| Mago | 7.5 | 13 (+73 %) | 24 (+85 %) | 35.5 (+48 %) | 35.5 (+0 %) | 40 (+13 %) | 40 (+0 %) | 44 (+10 %) | 32 → 33.5 | 35.5 |
| Clérigo | 10 | 17.5 (+75 %) | 28 (+60 %) | 42 (+50 %) | 46.5 (+11 %) | 46.5 (+0 %) | 48 (+3 %) | 48 (+0 %) | 37.5 → 39.5 | 42 |
| Bardo | 10 | 15 (+50 %) | 24 (+60 %) | 35.5 (+48 %) | 35.5 (+0 %) | 40 (+13 %) | 44 (+10 %) | 44 (+0 %) | 32 → 33.5 | 35.5 |
| Druida | 10 | 15 (+50 %) | 24 (+60 %) | 40 (+67 %) | 40 (+0 %) | 40 (+0 %) | 40 (+0 %) | 44 (+10 %) | 32 → 33.5 | 40 |
| Nigromante | 10 | 17.5 (+75 %) | 24 (+37 %) | 35.5 (+48 %) | 35.5 (+0 %) | 40 (+13 %) | 46 (+15 %) | 46 (+0 %) | 32 → 33.5 | 35.5 |
| Asesino | 10 | 22.5 (+125 %) | 28 (+24 %) | 40 (+43 %) | 40 (+0 %) | 40 (+0 %) | 44 (+10 %) | 44 (+0 %) | 36.5 → 38 | 40 |
| Ladrón | 10 | 22.5 (+125 %) | 28 (+24 %) | 40 (+43 %) | 40 (+0 %) | 40 (+0 %) | 44 (+10 %) | 44 (+0 %) | 36.5 → 38 | 40 |
| Guerrero | 10 | 22.5 (+125 %) | 28 (+24 %) | 42 (+50 %) | 46.5 (+11 %) | 50 (+8 %) | 54 (+8 %) | 57 (+6 %) | 37.5 → 39.5 | 42 |
| Paladín | 10 | 22.5 (+125 %) | 28 (+24 %) | 42 (+50 %) | 46.5 (+11 %) | 50 (+8 %) | 54 (+8 %) | 57 (+6 %) | 37.5 → 39.5 | 42 |
| Gladiador | 10 | 22.5 (+125 %) | 28 (+24 %) | 42 (+50 %) | 46.5 (+11 %) | 50 (+8 %) | 54 (+8 %) | 57 (+6 %) | 37.5 → 39.5 | 42 |
| Cazador | 10 | 22.5 (+125 %) | 28 (+24 %) | 42 (+50 %) | 46.5 (+11 %) | 50 (+8 %) | 54 (+8 %) | 57 (+6 %) | 37.5 → 39.5 | 42 |
| Mercenario | 10 | 22.5 (+125 %) | 28 (+24 %) | 42 (+50 %) | 46.5 (+11 %) | 50 (+8 %) | 54 (+8 %) | 57 (+6 %) | 37.5 → 39.5 | 42 |
| Pescador | 10 | 22.5 (+125 %) | 22.5 (+0 %) | 34.5 (+53 %) | 34.5 (+0 %) | 34.5 (+0 %) | 34.5 (+0 %) | 34.5 (+0 %) | 34.5 → 34.5 | 1.5 |
| Herrero | 10 | 22.5 (+125 %) | 28 (+24 %) | 42 (+50 %) | 46.5 (+11 %) | 46.5 (+0 %) | 46.5 (+0 %) | 46.5 (+0 %) | 37.5 → 39.5 | 42 |
| Leñador | 10 | 22.5 (+125 %) | 22.5 (+0 %) | 34.5 (+53 %) | 34.5 (+0 %) | 34.5 (+0 %) | 34.5 (+0 %) | 34.5 (+0 %) | 34.5 → 34.5 | 1.5 |
| Minero | 10 | 22.5 (+125 %) | 22.5 (+0 %) | 34.5 (+53 %) | 34.5 (+0 %) | 34.5 (+0 %) | 34.5 (+0 %) | 34.5 (+0 %) | 34.5 → 34.5 | 1.5 |
| Carpintero | 10 | 22.5 (+125 %) | 22.5 (+0 %) | 34.5 (+53 %) | 34.5 (+0 %) | 34.5 (+0 %) | 34.5 (+0 %) | 34.5 (+0 %) | 34.5 → 34.5 | 1.5 |
| Sastre | 7.5 | 13 (+73 %) | 28 (+115 %) | 35.5 (+27 %) | 35.5 (+0 %) | 40 (+13 %) | 40 (+0 %) | 44 (+10 %) | 32 → 33.5 | 35.5 |

## Tabla por clase y nivel (cada 5 niveles)

Formato fijo para leer con programas: una fila por clase y nivel; `obj` entre paréntesis con el
nivel mínimo; def/daño = mínimo-máximo (RM = resistencia mágica); fuente `tienda: <comerciante>
(ciudades)` (lo vende ese comerciante; "todas" = las 11 ciudades principales) o `crafteo: <oficio>
<skill>` (herrería, carpintería o sastrería, con la habilidad mínima: aparece en la lista de
fabricación del taller desde esa habilidad). "cuerpo bajos" es la
versión para Enano y Gnomo. Las armaduras de facción van aparte (abajo). Al nivel 50 está el
equipo máximo de cada clase.

| clase | nivel | cuerpo | def | fuente | cuerpo bajos | def | cabeza | def | fuente | escudo | def | fuente | arma | daño | fuente |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Mago | 1 | Túnica de Aprendiz (238, niv 1) | 5-10 | tienda: sastre (todas) | Traje de Novio (Bajos) (236, niv 0) | 6-6 | — |  |  | — |  |  | Espada Corta (164, niv 0) | 1-6 | tienda: herrero de armas (todas) |
| Mago | 5 | Túnica de Aprendiz (238, niv 1) | 5-10 | tienda: sastre (todas) | Traje de Novio (Bajos) (236, niv 0) | 6-6 | — |  |  | — |  |  | Espada Corta (164, niv 0) | 1-6 | tienda: herrero de armas (todas) |
| Mago | 10 | Túnica de Monje (381, niv 6) | 10-16 | tienda: sastre (todas) | Túnica Reforzada (Bajos) (525, niv 6) | 10-16 | Gorro de Aprendiz de Mago (1236, niv 6) | 2-5 | tienda: sastre (todas) | — |  |  | Báculo Óseo (1251, niv 6) | 9-12 | tienda: hechizos de mago / hechizos de nigromante / vendedor general (todas) |
| Mago | 15 | Túnica Ceremonial (239, niv 12) | 15-21 | tienda: sastre (todas) | Túnica Reforzada (Bajos) (525, niv 6) | 10-16 | Gorro de Aprendiz de Mago (1238, niv 12) | 5-8 | tienda: sastre (todas) | — |  |  | Báculo Arcano (400, niv 12) | 10-16 | tienda: hechizos de mago / hechizos de nigromante / vendedor general (todas) |
| Mago | 20 | Túnica Infernal (45, niv 20) | 22-26 | tienda: sastre (todas) | Túnica del Aventurero (Bajos) (1226, niv 16) | 18-24 | Gorro de Aprendiz de Mago (1237, niv 18) | 8-11 | tienda: sastre (todas) | — |  |  | Báculo de Aquâlin (1248, niv 18) | 16-17 | tienda: hechizos de mago / hechizos de nigromante (Banderbill, Orac, Rinkel, Suramei) |
| Mago | 25 | Túnica Celestial (491, niv 25) | 24-30 | tienda: sastre (todas) | Túnica Celestial (Bajos) (1363, niv 25) | 24-30 | Gorro de Hechicería (Aprendiz) (1239, niv 24) | 11-14 | tienda: sastre (todas) | — |  |  | Báculo de Larzüll (1252, niv 24) | 17-20 | tienda: hechizos de mago / hechizos de nigromante (Banderbill, Orac, Rinkel, Suramei) |
| Mago | 30 | Túnica de Absorción Mágica (RM +15) (1090, niv 30) | 34-37 RM15 | crafteo: sastrería 90 | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Gorro Ancestral (1202, niv 30) | 19-22 | crafteo: sastrería 80 | — |  |  | Báculo de Roble (DM +2) (1609, niv 30) | 17-21 | tienda: hechizos de mago / hechizos de nigromante (Banderbill, Orac, Rinkel, Suramei) |
| Mago | 35 | Túnica de Absorción Mágica (RM +15) (1090, niv 30) | 34-37 RM15 | crafteo: sastrería 90 | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Gorro Ancestral (1202, niv 30) | 19-22 | crafteo: sastrería 80 | — |  |  | Báculo del Deseo (DM +10) (710, niv 35) | 6-12 | crafteo: herrería 65 |
| Mago | 40 | Túnica del Velo Arcano (RM +5) (1091, niv 40) | 38-42 RM5 | crafteo: sastrería 95 | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Gorro Ígneo (1203, niv 40) | 21-24 | crafteo: sastrería 90 | — |  |  | Báculo del Deseo (DM +10) (710, niv 35) | 6-12 | crafteo: herrería 65 |
| Mago | 45 | Túnica del Velo Arcano (RM +5) (1091, niv 40) | 38-42 RM5 | crafteo: sastrería 95 | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Gorro Arcano (1206, niv 45) | 25-25 | crafteo: sastrería 100 | — |  |  | Báculo del Deseo (DM +10) (710, niv 35) | 6-12 | crafteo: herrería 65 |
| Mago | 50 | Túnica Dorada (519, niv 50) | 42-46 | crafteo: sastrería 100 | Túnica Dorada (Bajos) (518, niv 50) | 42-46 | Gorro Arcano (1206, niv 45) | 25-25 | crafteo: sastrería 100 | — |  |  | Báculo del Deseo (DM +10) (710, niv 35) | 6-12 | crafteo: herrería 65 |
| Clérigo | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda: carpintero (todas) | Espada Larga (2, niv 0) | 4-8 | tienda: herrero de armas (todas) |
| Clérigo | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Espada Larga (2, niv 0) | 4-8 | tienda: herrero de armas (todas) |
| Clérigo | 10 | Cota de Mallas (359, niv 8) | 15-20 | tienda: herrero de armaduras (todas) | Cota de Mallas (Bajos) (1022, niv 8) | 15-20 | Casco de Campeón (132, niv 6) | 5-10 | tienda: herrero de armaduras (todas) | Escudo de Hierro (128, niv 6) | 7-7 | tienda: vendedor general (todas) | Cimitarra (399, niv 9) | 6-14 | tienda: herrero de armas (todas) |
| Clérigo | 15 | Cota de Mallas +1 (1271, niv 15) | 25-25 | tienda: herrero de armaduras (todas) | Cota de Mallas (Bajos) (1022, niv 8) | 15-20 | Almete de Hierro (131, niv 12) | 10-15 | tienda: herrero de armaduras (todas) | Escudo de Hierro +1 (996, niv 12) | 7-9 | tienda: vendedor general (todas) | Martillo de Piedra (401, niv 15) | 12-17 | tienda: herrero de armas (todas) |
| Clérigo | 20 | Ropaje Reforzado (484, niv 20) | 26-30 | tienda: herrero de armaduras (todas) | Túnica del Aventurero (Bajos) (1226, niv 16) | 18-24 | Celada (405, niv 18) | 15-20 | tienda: herrero de armaduras (todas) | Escudo de Hierro +2 (1000, niv 18) | 8-10 | tienda: vendedor general (todas) | Martillo de Guerra (1144, niv 20) | 15-19 | tienda: herrero de armas (todas) |
| Clérigo | 25 | Armadura de Placas Completa (195, niv 25) | 31-35 | tienda: herrero de armaduras (todas) | Armadura de Placas Completa (Bajos) (243, niv 25) | 31-35 | Celada Bárbara (1277, niv 24) | 20-25 | tienda: herrero de armaduras (todas) | Escudo Imperial (133, niv 24) | 10-12 | tienda: vendedor general (todas) | Spatha (569, niv 25) | 16-19 | tienda: herrero de armas (todas) |
| Clérigo | 30 | Armadura de Placas Completa +1 (390, niv 30) | 40-44 | crafteo: herrería 75 | Armadura de Placas Completa +1 (Bajos) (392, niv 30) | 40-44 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo: herrería 87 | Escudo de León (658, niv 30) | 15-15 | crafteo: herrería 75 | Martillo de Guerra +1 (1148, niv 30) | 20-20 | crafteo: herrería 80 |
| Clérigo | 35 | Armadura de Placas Completa +2 (391, niv 34) | 45-48 | crafteo: herrería 80 | Armadura de Placas Completa +2 (Bajos) (393, niv 34) | 45-48 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo: herrería 87 | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo: herrería 80 | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo: herrería 95 |
| Clérigo | 40 | Armadura de Placas Completa +2 (391, niv 34) | 45-48 | crafteo: herrería 80 | Armadura de Placas Completa +2 (Bajos) (393, niv 34) | 45-48 | Casco Nórdico (1266, niv 40) | 37-42 | crafteo: herrería 87 | Escudo Mediano (1268, niv 38) | 18-18 | crafteo: herrería 85 | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo: herrería 95 |
| Clérigo | 45 | Armadura de Placas Dorada (RM +10) (1093, niv 45) | 46-50 RM10 | crafteo: herrería 100 | Armadura de Placas Dorada (RM +10) (Bajos) (1101, niv 45) | 46-50 RM10 | Casco Bifurcado (1078, niv 45) | 40-45 | crafteo: herrería 95 | Escudo Dual (1267, niv 42) | 20-20 | crafteo: herrería 90 | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo: herrería 95 |
| Clérigo | 50 | Armadura de Placas Dorada (RM +10) (1093, niv 45) | 46-50 RM10 | crafteo: herrería 100 | Armadura de Placas Dorada (RM +10) (Bajos) (1101, niv 45) | 46-50 RM10 | Casco Vikingo (1079, niv 50) | 45-50 | crafteo: herrería 100 | Escudo de Torre +1 (1002, niv 50) | 23-23 | crafteo: herrería 100 | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo: herrería 95 |
| Bardo | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda: carpintero (todas) | Espada Corta (164, niv 0) | 1-6 | tienda: herrero de armas (todas) |
| Bardo | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Espada Corta (164, niv 0) | 1-6 | tienda: herrero de armas (todas) |
| Bardo | 10 | Armadura de Cuero Endurecido (998, niv 6) | 15-15 | tienda: herrero de armaduras (todas) | Túnica Reforzada (Bajos) (525, niv 6) | 10-16 | Gorro de Aprendiz de Mago (1236, niv 6) | 2-5 | tienda: sastre (todas) | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Daga +3 (366, niv 6) | 4-6 | tienda: herrero de armas (todas) |
| Bardo | 15 | Túnica Ceremonial (239, niv 12) | 15-21 | tienda: sastre (todas) | Túnica Reforzada (Bajos) (525, niv 6) | 10-16 | Gorro de Aprendiz de Mago (1238, niv 12) | 5-8 | tienda: sastre (todas) | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Daga +4 (367, niv 12) | 5-7 | tienda: herrero de armas (todas) |
| Bardo | 20 | Túnica Infernal (45, niv 20) | 22-26 | tienda: sastre (todas) | Túnica del Aventurero (Bajos) (1226, niv 16) | 18-24 | Gorro de Aprendiz de Mago (1237, niv 18) | 8-11 | tienda: sastre (todas) | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Daga +5 (746, niv 18) | 6-8 | tienda: herrero de armas (todas) |
| Bardo | 25 | Túnica Celestial (491, niv 25) | 24-30 | tienda: sastre (todas) | Túnica Celestial (Bajos) (1363, niv 25) | 24-30 | Gorro de Hechicería (Aprendiz) (1239, niv 24) | 11-14 | tienda: sastre (todas) | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Espada Corta +1 (743, niv 24) | 6-11 | tienda: herrero de armas (todas) |
| Bardo | 30 | Túnica de Absorción Mágica (RM +15) (1090, niv 30) | 34-37 RM15 | crafteo: sastrería 90 | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Gorro Ancestral (1202, niv 30) | 19-22 | crafteo: sastrería 80 | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Ígnea (1261, niv 30) | 12-17 | crafteo: herrería 90 |
| Bardo | 35 | Túnica de Absorción Mágica (RM +15) (1090, niv 30) | 34-37 RM15 | crafteo: sastrería 90 | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Gorro Ancestral (1202, niv 30) | 19-22 | crafteo: sastrería 80 | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Ígnea (1261, niv 30) | 12-17 | crafteo: herrería 90 |
| Bardo | 40 | Túnica del Velo Arcano (RM +5) (1091, niv 40) | 38-42 RM5 | crafteo: sastrería 95 | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Gorro Ígneo (1203, niv 40) | 21-24 | crafteo: sastrería 90 | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Ígnea (1261, niv 30) | 12-17 | crafteo: herrería 90 |
| Bardo | 45 | Armadura de Cuero de Basilisco (RM +10) (1139, niv 45) | 42-46 RM10 | crafteo: herrería 100 | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Gorro Arcano (1206, niv 45) | 25-25 | crafteo: sastrería 100 | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Infernal (740, niv 45) | 14-19 | crafteo: herrería 100 |
| Bardo | 50 | Armadura de Cuero de Basilisco (RM +10) (1139, niv 45) | 42-46 RM10 | crafteo: herrería 100 | Túnica Dorada (Bajos) (518, niv 50) | 42-46 | Gorro Arcano (1206, niv 45) | 25-25 | crafteo: sastrería 100 | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Infernal (740, niv 45) | 14-19 | crafteo: herrería 100 |
| Druida | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda: carpintero (todas) | Arco Simple Reforzado (1001, niv 0) | 7-10 | tienda: carpintero (todas) |
| Druida | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Arco Simple Reforzado (1001, niv 0) | 7-10 | tienda: carpintero (todas) |
| Druida | 10 | Armadura de Cuero Endurecido (998, niv 6) | 15-15 | tienda: herrero de armaduras (todas) | Túnica Reforzada (Bajos) (525, niv 6) | 10-16 | Gorro de Aprendiz de Mago (1236, niv 6) | 2-5 | tienda: sastre (todas) | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Báculo Óseo (1251, niv 6) | 9-12 | tienda: hechizos de mago / hechizos de nigromante / vendedor general (todas) |
| Druida | 15 | Túnica Ceremonial (239, niv 12) | 15-21 | tienda: sastre (todas) | Túnica Reforzada (Bajos) (525, niv 6) | 10-16 | Gorro de Aprendiz de Mago (1238, niv 12) | 5-8 | tienda: sastre (todas) | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Báculo Arcano (400, niv 12) | 10-16 | tienda: hechizos de mago / hechizos de nigromante / vendedor general (todas) |
| Druida | 20 | Túnica Infernal (45, niv 20) | 22-26 | tienda: sastre (todas) | Túnica del Aventurero (Bajos) (1226, niv 16) | 18-24 | Gorro de Aprendiz de Mago (1237, niv 18) | 8-11 | tienda: sastre (todas) | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Báculo de Aquâlin (1248, niv 18) | 16-17 | tienda: hechizos de mago / hechizos de nigromante (Banderbill, Orac, Rinkel, Suramei) |
| Druida | 25 | Túnica Celestial (491, niv 25) | 24-30 | tienda: sastre (todas) | Túnica Celestial (Bajos) (1363, niv 25) | 24-30 | Gorro de Hechicería (Aprendiz) (1239, niv 24) | 11-14 | tienda: sastre (todas) | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Báculo de Larzüll (1252, niv 24) | 17-20 | tienda: hechizos de mago / hechizos de nigromante (Banderbill, Orac, Rinkel, Suramei) |
| Druida | 30 | Armadura de Pieles (872, niv 30) | 40-40 | crafteo: herrería 100 | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | Gorro Ancestral (1202, niv 30) | 19-22 | crafteo: sastrería 80 | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Báculo de Roble (DM +2) (1609, niv 30) | 17-21 | tienda: hechizos de mago / hechizos de nigromante (Banderbill, Orac, Rinkel, Suramei) |
| Druida | 35 | Armadura de Pieles (872, niv 30) | 40-40 | crafteo: herrería 100 | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | Gorro Ancestral (1202, niv 30) | 19-22 | crafteo: sastrería 80 | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Báculo del Deseo (DM +10) (710, niv 35) | 6-12 | crafteo: herrería 65 |
| Druida | 40 | Túnica del Velo Arcano (RM +5) (1091, niv 40) | 38-42 RM5 | crafteo: sastrería 95 | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | Gorro Ígneo (1203, niv 40) | 21-24 | crafteo: sastrería 90 | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Báculo del Deseo (DM +10) (710, niv 35) | 6-12 | crafteo: herrería 65 |
| Druida | 45 | Túnica del Velo Arcano (RM +5) (1091, niv 40) | 38-42 RM5 | crafteo: sastrería 95 | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | Gorro Arcano (1206, niv 45) | 25-25 | crafteo: sastrería 100 | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Báculo del Deseo (DM +10) (710, niv 35) | 6-12 | crafteo: herrería 65 |
| Druida | 50 | Túnica Dorada (519, niv 50) | 42-46 | crafteo: sastrería 100 | Túnica Dorada (Bajos) (518, niv 50) | 42-46 | Gorro Arcano (1206, niv 45) | 25-25 | crafteo: sastrería 100 | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Báculo del Deseo (DM +10) (710, niv 35) | 6-12 | crafteo: herrería 65 |
| Nigromante | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda: carpintero (todas) | Arco Simple Reforzado (1001, niv 0) | 7-10 | tienda: carpintero (todas) |
| Nigromante | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Arco Simple Reforzado (1001, niv 0) | 7-10 | tienda: carpintero (todas) |
| Nigromante | 10 | Cota de Mallas (359, niv 8) | 15-20 | tienda: herrero de armaduras (todas) | Cota de Mallas (Bajos) (1022, niv 8) | 15-20 | Casco de Campeón (132, niv 6) | 5-10 | tienda: herrero de armaduras (todas) | Escudo de Hierro (128, niv 6) | 7-7 | tienda: vendedor general (todas) | Báculo Óseo (1251, niv 6) | 9-12 | tienda: hechizos de mago / hechizos de nigromante / vendedor general (todas) |
| Nigromante | 15 | Túnica Ceremonial (239, niv 12) | 15-21 | tienda: sastre (todas) | Cota de Mallas (Bajos) (1022, niv 8) | 15-20 | Almete de Hierro (131, niv 12) | 10-15 | tienda: herrero de armaduras (todas) | Escudo de Hierro +1 (996, niv 12) | 7-9 | tienda: vendedor general (todas) | Báculo Arcano (400, niv 12) | 10-16 | tienda: hechizos de mago / hechizos de nigromante / vendedor general (todas) |
| Nigromante | 20 | Túnica Infernal (45, niv 20) | 22-26 | tienda: sastre (todas) | Túnica del Aventurero (Bajos) (1226, niv 16) | 18-24 | Celada (405, niv 18) | 15-20 | tienda: herrero de armaduras (todas) | Escudo de Hierro +2 (1000, niv 18) | 8-10 | tienda: vendedor general (todas) | Báculo de Aquâlin (1248, niv 18) | 16-17 | tienda: hechizos de mago / hechizos de nigromante (Banderbill, Orac, Rinkel, Suramei) |
| Nigromante | 25 | Túnica Celestial (491, niv 25) | 24-30 | tienda: sastre (todas) | Túnica Celestial (Bajos) (1363, niv 25) | 24-30 | Celada Bárbara (1277, niv 24) | 20-25 | tienda: herrero de armaduras (todas) | Escudo Imperial (133, niv 24) | 10-12 | tienda: vendedor general (todas) | Báculo de Larzüll (1252, niv 24) | 17-20 | tienda: hechizos de mago / hechizos de nigromante (Banderbill, Orac, Rinkel, Suramei) |
| Nigromante | 30 | Túnica de Absorción Mágica (RM +15) (1090, niv 30) | 34-37 RM15 | crafteo: sastrería 90 | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo: herrería 87 | Escudo de León (658, niv 30) | 15-15 | crafteo: herrería 75 | Báculo de Roble (DM +2) (1609, niv 30) | 17-21 | tienda: hechizos de mago / hechizos de nigromante (Banderbill, Orac, Rinkel, Suramei) |
| Nigromante | 35 | Túnica de Absorción Mágica (RM +15) (1090, niv 30) | 34-37 RM15 | crafteo: sastrería 90 | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo: herrería 87 | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo: herrería 80 | Báculo del Deseo (DM +10) (710, niv 35) | 6-12 | crafteo: herrería 65 |
| Nigromante | 40 | Túnica del Velo Arcano (RM +5) (1091, niv 40) | 38-42 RM5 | crafteo: sastrería 95 | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Casco Dorado (661, niv 36) | 35-40 | crafteo: herrería 87 | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo: herrería 80 | Báculo del Deseo (DM +10) (710, niv 35) | 6-12 | crafteo: herrería 65 |
| Nigromante | 45 | Armadura de Nigromante (903, niv 45) | 44-48 | crafteo: herrería 100 | Armadura de Nigromante (Bajos) (1017, niv 45) | 44-48 | Casco Dorado (661, niv 36) | 35-40 | crafteo: herrería 87 | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo: herrería 80 | Báculo del Deseo (DM +10) (710, niv 35) | 6-12 | crafteo: herrería 65 |
| Nigromante | 50 | Armadura de Nigromante (903, niv 45) | 44-48 | crafteo: herrería 100 | Armadura de Nigromante (Bajos) (1017, niv 45) | 44-48 | Casco Dorado (661, niv 36) | 35-40 | crafteo: herrería 87 | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo: herrería 80 | Báculo del Deseo (DM +10) (710, niv 35) | 6-12 | crafteo: herrería 65 |
| Asesino | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda: carpintero (todas) | Espada Corta (164, niv 0) | 1-6 | tienda: herrero de armas (todas) |
| Asesino | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Espada Corta (164, niv 0) | 1-6 | tienda: herrero de armas (todas) |
| Asesino | 10 | Armadura de Cazador (360, niv 10) | 20-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Casco de Campeón (132, niv 6) | 5-10 | tienda: herrero de armaduras (todas) | Escudo de Hierro (128, niv 6) | 7-7 | tienda: vendedor general (todas) | Daga +3 (366, niv 6) | 4-6 | tienda: herrero de armas (todas) |
| Asesino | 15 | Cota de Mallas +1 (1271, niv 15) | 25-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Almete de Hierro (131, niv 12) | 10-15 | tienda: herrero de armaduras (todas) | Escudo de Hierro +1 (996, niv 12) | 7-9 | tienda: vendedor general (todas) | Daga +4 (367, niv 12) | 5-7 | tienda: herrero de armas (todas) |
| Asesino | 20 | Ropaje Reforzado (484, niv 20) | 26-30 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Celada (405, niv 18) | 15-20 | tienda: herrero de armaduras (todas) | Escudo de Hierro +2 (1000, niv 18) | 8-10 | tienda: vendedor general (todas) | Daga +5 (746, niv 18) | 6-8 | tienda: herrero de armas (todas) |
| Asesino | 25 | Pantalones Arabicos (182, niv 25) | 30-34 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Celada Bárbara (1277, niv 24) | 20-25 | tienda: herrero de armaduras (todas) | Escudo Imperial (133, niv 24) | 10-12 | tienda: vendedor general (todas) | Espada Corta +1 (743, niv 24) | 6-11 | tienda: herrero de armas (todas) |
| Asesino | 30 | Armadura de Pieles (872, niv 30) | 40-40 | crafteo: herrería 100 | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo: herrería 87 | Escudo de León (658, niv 30) | 15-15 | crafteo: herrería 75 | Daga Ígnea (1261, niv 30) | 12-17 | crafteo: herrería 90 |
| Asesino | 35 | Armadura de Pieles (872, niv 30) | 40-40 | crafteo: herrería 100 | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo: herrería 87 | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo: herrería 80 | Daga Ígnea (1261, niv 30) | 12-17 | crafteo: herrería 90 |
| Asesino | 40 | Armadura de Pieles (872, niv 30) | 40-40 | crafteo: herrería 100 | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | Casco Nórdico (1266, niv 40) | 37-42 | crafteo: herrería 87 | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo: herrería 80 | Daga Ígnea (1261, niv 30) | 12-17 | crafteo: herrería 90 |
| Asesino | 45 | Armadura de Cuero de Basilisco (RM +10) (1139, niv 45) | 42-46 RM10 | crafteo: herrería 100 | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | Casco Legendario (1276, niv 42) | 40-40 | crafteo: herrería 90 | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo: herrería 80 | Daga Infernal (740, niv 45) | 14-19 | crafteo: herrería 100 |
| Asesino | 50 | Armadura de Cuero de Basilisco (RM +10) (1139, niv 45) | 42-46 RM10 | crafteo: herrería 100 | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | Casco Vikingo (1079, niv 50) | 45-50 | crafteo: herrería 100 | Escudo de Torre +1 (1002, niv 50) | 23-23 | crafteo: herrería 100 | Daga Infernal (740, niv 45) | 14-19 | crafteo: herrería 100 |
| Ladrón | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda: carpintero (todas) | Espada Corta (164, niv 0) | 1-6 | tienda: herrero de armas (todas) |
| Ladrón | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Espada Corta (164, niv 0) | 1-6 | tienda: herrero de armas (todas) |
| Ladrón | 10 | Armadura de Cazador (360, niv 10) | 20-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Daga +3 (366, niv 6) | 4-6 | tienda: herrero de armas (todas) |
| Ladrón | 15 | Cota de Mallas +1 (1271, niv 15) | 25-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Daga +4 (367, niv 12) | 5-7 | tienda: herrero de armas (todas) |
| Ladrón | 20 | Ropaje Reforzado (484, niv 20) | 26-30 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Daga +5 (746, niv 18) | 6-8 | tienda: herrero de armas (todas) |
| Ladrón | 25 | Pantalones Arabicos (182, niv 25) | 30-34 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Espada Corta +1 (743, niv 24) | 6-11 | tienda: herrero de armas (todas) |
| Ladrón | 30 | Armadura de Pieles (872, niv 30) | 40-40 | crafteo: herrería 100 | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Ígnea (1261, niv 30) | 12-17 | crafteo: herrería 90 |
| Ladrón | 35 | Armadura de Pieles (872, niv 30) | 40-40 | crafteo: herrería 100 | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Ígnea (1261, niv 30) | 12-17 | crafteo: herrería 90 |
| Ladrón | 40 | Armadura de Pieles (872, niv 30) | 40-40 | crafteo: herrería 100 | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Ígnea (1261, niv 30) | 12-17 | crafteo: herrería 90 |
| Ladrón | 45 | Armadura de Cuero de Basilisco (RM +10) (1139, niv 45) | 42-46 RM10 | crafteo: herrería 100 | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Infernal (740, niv 45) | 14-19 | crafteo: herrería 100 |
| Ladrón | 50 | Armadura de Cuero de Basilisco (RM +10) (1139, niv 45) | 42-46 RM10 | crafteo: herrería 100 | Armadura de Pieles (Bajos) (356, niv 30) | 40-40 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Infernal (740, niv 45) | 14-19 | crafteo: herrería 100 |
| Guerrero | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda: carpintero (todas) | Espada Larga (2, niv 0) | 4-8 | tienda: herrero de armas (todas) |
| Guerrero | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Espada Larga (2, niv 0) | 4-8 | tienda: herrero de armas (todas) |
| Guerrero | 10 | Armadura de Cazador (360, niv 10) | 20-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Casco de Campeón (132, niv 6) | 5-10 | tienda: herrero de armaduras (todas) | Escudo de Hierro (128, niv 6) | 7-7 | tienda: vendedor general (todas) | Alabarda (126, niv 10) | 8-16 | tienda: herrero de armas (todas) |
| Guerrero | 15 | Cota de Mallas +1 (1271, niv 15) | 25-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Almete de Hierro (131, niv 12) | 10-15 | tienda: herrero de armaduras (todas) | Escudo de Hierro +1 (996, niv 12) | 7-9 | tienda: vendedor general (todas) | Martillo de Piedra (401, niv 15) | 12-17 | tienda: herrero de armas (todas) |
| Guerrero | 20 | Ropaje Reforzado (484, niv 20) | 26-30 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Celada (405, niv 18) | 15-20 | tienda: herrero de armaduras (todas) | Escudo de Hierro +2 (1000, niv 18) | 8-10 | tienda: vendedor general (todas) | Martillo de Guerra (1144, niv 20) | 15-19 | tienda: herrero de armas (todas) |
| Guerrero | 25 | Armadura de Placas Completa (195, niv 25) | 31-35 | tienda: herrero de armaduras (todas) | Armadura de Placas Completa (Bajos) (243, niv 25) | 31-35 | Celada Bárbara (1277, niv 24) | 20-25 | tienda: herrero de armaduras (todas) | Escudo Imperial (133, niv 24) | 10-12 | tienda: vendedor general (todas) | Spatha (569, niv 25) | 16-19 | tienda: herrero de armas (todas) |
| Guerrero | 30 | Armadura de Placas Completa +1 (390, niv 30) | 40-44 | crafteo: herrería 75 | Armadura Bruñida (Bajos) (500, niv 30) | 40-45 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo: herrería 87 | Escudo de León (658, niv 30) | 15-15 | crafteo: herrería 75 | Hacha de Plata (1243, niv 30) | 18-23 | crafteo: herrería 70 |
| Guerrero | 35 | Armadura de Placas Completa +2 (391, niv 34) | 45-48 | crafteo: herrería 80 | Armadura de Placas Completa +2 (Bajos) (393, niv 34) | 45-48 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo: herrería 87 | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo: herrería 80 | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo: herrería 95 |
| Guerrero | 40 | Armadura de Dragón Rojo (481, niv 40) | 50-50 | crafteo: herrería 83 | Armadura de Dragón Rojo (Bajos) (483, niv 40) | 50-50 | Casco Nórdico (1266, niv 40) | 37-42 | crafteo: herrería 87 | Escudo Mediano (1268, niv 38) | 18-18 | crafteo: herrería 85 | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo: herrería 95 |
| Guerrero | 45 | Armadura de Dragón Negro (1217, niv 45) | 50-58 | crafteo: herrería 95 | Armadura de Dragón Negro (Bajos) (1218, niv 45) | 50-58 | Casco Bifurcado (1078, niv 45) | 40-45 | crafteo: herrería 95 | Escudo de Torre (1003, niv 44) | 22-22 | crafteo: herrería 95 | Harbinger Kin (668, niv 45) | 25-26 | crafteo: herrería 100 |
| Guerrero | 50 | Armadura Legendaria (1211, niv 50) | 54-60 | crafteo: herrería 100 | Armadura Legendaria (Bajos) (1212, niv 50) | 54-60 | Casco Vikingo (1079, niv 50) | 45-50 | crafteo: herrería 100 | Escudo de Torre +1 (1002, niv 50) | 23-23 | crafteo: herrería 100 | Harbinger Kin (668, niv 45) | 25-26 | crafteo: herrería 100 |
| Paladín | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda: carpintero (todas) | Espada Larga (2, niv 0) | 4-8 | tienda: herrero de armas (todas) |
| Paladín | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Espada Larga (2, niv 0) | 4-8 | tienda: herrero de armas (todas) |
| Paladín | 10 | Armadura de Cazador (360, niv 10) | 20-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Casco de Campeón (132, niv 6) | 5-10 | tienda: herrero de armaduras (todas) | Escudo de Hierro (128, niv 6) | 7-7 | tienda: vendedor general (todas) | Alabarda (126, niv 10) | 8-16 | tienda: herrero de armas (todas) |
| Paladín | 15 | Cota de Mallas +1 (1271, niv 15) | 25-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Almete de Hierro (131, niv 12) | 10-15 | tienda: herrero de armaduras (todas) | Escudo de Hierro +1 (996, niv 12) | 7-9 | tienda: vendedor general (todas) | Martillo de Piedra (401, niv 15) | 12-17 | tienda: herrero de armas (todas) |
| Paladín | 20 | Ropaje Reforzado (484, niv 20) | 26-30 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Celada (405, niv 18) | 15-20 | tienda: herrero de armaduras (todas) | Escudo de Hierro +2 (1000, niv 18) | 8-10 | tienda: vendedor general (todas) | Martillo de Guerra (1144, niv 20) | 15-19 | tienda: herrero de armas (todas) |
| Paladín | 25 | Armadura de Placas Completa (195, niv 25) | 31-35 | tienda: herrero de armaduras (todas) | Armadura de Placas Completa (Bajos) (243, niv 25) | 31-35 | Celada Bárbara (1277, niv 24) | 20-25 | tienda: herrero de armaduras (todas) | Escudo Imperial (133, niv 24) | 10-12 | tienda: vendedor general (todas) | Spatha (569, niv 25) | 16-19 | tienda: herrero de armas (todas) |
| Paladín | 30 | Armadura de Placas Completa +1 (390, niv 30) | 40-44 | crafteo: herrería 75 | Armadura Bruñida (Bajos) (500, niv 30) | 40-45 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo: herrería 87 | Escudo de León (658, niv 30) | 15-15 | crafteo: herrería 75 | Hacha de Plata (1243, niv 30) | 18-23 | crafteo: herrería 70 |
| Paladín | 35 | Armadura de Placas Completa +2 (391, niv 34) | 45-48 | crafteo: herrería 80 | Armadura de Placas Completa +2 (Bajos) (393, niv 34) | 45-48 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo: herrería 87 | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo: herrería 80 | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo: herrería 95 |
| Paladín | 40 | Armadura de Dragón Rojo (481, niv 40) | 50-50 | crafteo: herrería 83 | Armadura de Dragón Rojo (Bajos) (483, niv 40) | 50-50 | Casco Nórdico (1266, niv 40) | 37-42 | crafteo: herrería 87 | Escudo Mediano (1268, niv 38) | 18-18 | crafteo: herrería 85 | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo: herrería 95 |
| Paladín | 45 | Armadura de Dragón Negro (1217, niv 45) | 50-58 | crafteo: herrería 95 | Armadura de Dragón Negro (Bajos) (1218, niv 45) | 50-58 | Casco Bifurcado (1078, niv 45) | 40-45 | crafteo: herrería 95 | Escudo de Torre (1003, niv 44) | 22-22 | crafteo: herrería 95 | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo: herrería 95 |
| Paladín | 50 | Armadura Legendaria (1211, niv 50) | 54-60 | crafteo: herrería 100 | Armadura Legendaria (Bajos) (1212, niv 50) | 54-60 | Casco Vikingo (1079, niv 50) | 45-50 | crafteo: herrería 100 | Escudo de Torre +1 (1002, niv 50) | 23-23 | crafteo: herrería 100 | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo: herrería 95 |
| Gladiador | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda: carpintero (todas) | Espada Larga (2, niv 0) | 4-8 | tienda: herrero de armas (todas) |
| Gladiador | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Espada Larga (2, niv 0) | 4-8 | tienda: herrero de armas (todas) |
| Gladiador | 10 | Armadura de Cazador (360, niv 10) | 20-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Casco de Campeón (132, niv 6) | 5-10 | tienda: herrero de armaduras (todas) | Escudo de Hierro (128, niv 6) | 7-7 | tienda: vendedor general (todas) | Cimitarra (399, niv 9) | 6-14 | tienda: herrero de armas (todas) |
| Gladiador | 15 | Cota de Mallas +1 (1271, niv 15) | 25-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Almete de Hierro (131, niv 12) | 10-15 | tienda: herrero de armaduras (todas) | Escudo de Hierro +1 (996, niv 12) | 7-9 | tienda: vendedor general (todas) | Hacha de Dos Filos (129, niv 12) | 8-20 | tienda: herrero de armas (todas) |
| Gladiador | 20 | Ropaje Reforzado (484, niv 20) | 26-30 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Celada (405, niv 18) | 15-20 | tienda: herrero de armaduras (todas) | Escudo de Hierro +2 (1000, niv 18) | 8-10 | tienda: vendedor general (todas) | Martillo de Guerra (1144, niv 20) | 15-19 | tienda: herrero de armas (todas) |
| Gladiador | 25 | Armadura de Placas Completa (195, niv 25) | 31-35 | tienda: herrero de armaduras (todas) | Armadura de Placas Completa (Bajos) (243, niv 25) | 31-35 | Celada Bárbara (1277, niv 24) | 20-25 | tienda: herrero de armaduras (todas) | Escudo Imperial (133, niv 24) | 10-12 | tienda: vendedor general (todas) | Spatha (569, niv 25) | 16-19 | tienda: herrero de armas (todas) |
| Gladiador | 30 | Armadura de Placas Completa +1 (390, niv 30) | 40-44 | crafteo: herrería 75 | Armadura Bruñida (Bajos) (500, niv 30) | 40-45 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo: herrería 87 | Escudo de León (658, niv 30) | 15-15 | crafteo: herrería 75 | Hacha de Plata (1243, niv 30) | 18-23 | crafteo: herrería 70 |
| Gladiador | 35 | Armadura de Placas Completa +2 (391, niv 34) | 45-48 | crafteo: herrería 80 | Armadura de Placas Completa +2 (Bajos) (393, niv 34) | 45-48 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo: herrería 87 | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo: herrería 80 | Hacha Saramiana (1244, niv 35) | 19-24 | crafteo: herrería 90 |
| Gladiador | 40 | Armadura de Dragón Rojo (481, niv 40) | 50-50 | crafteo: herrería 83 | Armadura de Dragón Rojo (Bajos) (483, niv 40) | 50-50 | Casco Nórdico (1266, niv 40) | 37-42 | crafteo: herrería 87 | Escudo Mediano (1268, niv 38) | 18-18 | crafteo: herrería 85 | Hacha Saramiana (1244, niv 35) | 19-24 | crafteo: herrería 90 |
| Gladiador | 45 | Armadura de Dragón Negro (1217, niv 45) | 50-58 | crafteo: herrería 95 | Armadura de Dragón Negro (Bajos) (1218, niv 45) | 50-58 | Casco Bifurcado (1078, niv 45) | 40-45 | crafteo: herrería 95 | Escudo de Torre (1003, niv 44) | 22-22 | crafteo: herrería 95 | Hacha Saramiana (1244, niv 35) | 19-24 | crafteo: herrería 90 |
| Gladiador | 50 | Armadura Legendaria (1211, niv 50) | 54-60 | crafteo: herrería 100 | Armadura Legendaria (Bajos) (1212, niv 50) | 54-60 | Casco Vikingo (1079, niv 50) | 45-50 | crafteo: herrería 100 | Escudo de Torre +1 (1002, niv 50) | 23-23 | crafteo: herrería 100 | Hacha Saramiana (1244, niv 35) | 19-24 | crafteo: herrería 90 |
| Cazador | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda: carpintero (todas) | Arco Simple Reforzado (1001, niv 0) | 7-10 | tienda: carpintero (todas) |
| Cazador | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Arco Simple Reforzado (1001, niv 0) | 7-10 | tienda: carpintero (todas) |
| Cazador | 10 | Armadura de Cazador (360, niv 10) | 20-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Casco de Campeón (132, niv 6) | 5-10 | tienda: herrero de armaduras (todas) | Escudo de Hierro (128, niv 6) | 7-7 | tienda: vendedor general (todas) | Ballesta (749, niv 10) | 10-14 | tienda: carpintero (todas) |
| Cazador | 15 | Cota de Mallas +1 (1271, niv 15) | 25-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Almete de Hierro (131, niv 12) | 10-15 | tienda: herrero de armaduras (todas) | Escudo de Hierro +1 (996, niv 12) | 7-9 | tienda: vendedor general (todas) | Ballesta (749, niv 10) | 10-14 | tienda: carpintero (todas) |
| Cazador | 20 | Ropaje Reforzado (484, niv 20) | 26-30 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Celada (405, niv 18) | 15-20 | tienda: herrero de armaduras (todas) | Escudo de Hierro +2 (1000, niv 18) | 8-10 | tienda: vendedor general (todas) | Arco Reforzado (709, niv 16) | 11-16 | tienda: carpintero (todas) |
| Cazador | 25 | Armadura de Placas Completa (195, niv 25) | 31-35 | tienda: herrero de armaduras (todas) | Armadura de Placas Completa (Bajos) (243, niv 25) | 31-35 | Celada Bárbara (1277, niv 24) | 20-25 | tienda: herrero de armaduras (todas) | Escudo Imperial (133, niv 24) | 10-12 | tienda: vendedor general (todas) | Arco de Cazador (478, niv 22) | 12-18 | tienda: carpintero (todas) |
| Cazador | 30 | Armadura de Placas Completa +1 (390, niv 30) | 40-44 | crafteo: herrería 75 | Armadura Bruñida (Bajos) (500, niv 30) | 40-45 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo: herrería 87 | Escudo de León (658, niv 30) | 15-15 | crafteo: herrería 75 | Arco Élfico (899, niv 28) | 14-19 | tienda: carpintero (todas) |
| Cazador | 35 | Armadura de Placas Completa +2 (391, niv 34) | 45-48 | crafteo: herrería 80 | Armadura de Placas Completa +2 (Bajos) (393, niv 34) | 45-48 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo: herrería 87 | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo: herrería 80 | Arco Largo (1612, niv 34) | 15-21 | tienda: carpintero (todas) |
| Cazador | 40 | Armadura de Dragón Rojo (481, niv 40) | 50-50 | crafteo: herrería 83 | Armadura de Dragón Rojo (Bajos) (483, niv 40) | 50-50 | Casco Nórdico (1266, niv 40) | 37-42 | crafteo: herrería 87 | Escudo Mediano (1268, niv 38) | 18-18 | crafteo: herrería 85 | Arco de Guerra (1613, niv 40) | 16-23 | tienda: carpintero (todas) |
| Cazador | 45 | Armadura de Dragón Negro (1217, niv 45) | 50-58 | crafteo: herrería 95 | Armadura de Dragón Negro (Bajos) (1218, niv 45) | 50-58 | Casco Bifurcado (1078, niv 45) | 40-45 | crafteo: herrería 95 | Escudo Dual (1267, niv 42) | 20-20 | crafteo: herrería 90 | Arco Cazademonios (666, niv 45) | 20-60 | crafteo: carpintería 100 |
| Cazador | 50 | Armadura Legendaria (1211, niv 50) | 54-60 | crafteo: herrería 100 | Armadura Legendaria (Bajos) (1212, niv 50) | 54-60 | Casco Vikingo (1079, niv 50) | 45-50 | crafteo: herrería 100 | Escudo de Torre +1 (1002, niv 50) | 23-23 | crafteo: herrería 100 | Arco Cazademonios (666, niv 45) | 20-60 | crafteo: carpintería 100 |
| Mercenario | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda: carpintero (todas) | Espada Larga (2, niv 0) | 4-8 | tienda: herrero de armas (todas) |
| Mercenario | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Espada Larga (2, niv 0) | 4-8 | tienda: herrero de armas (todas) |
| Mercenario | 10 | Armadura de Cazador (360, niv 10) | 20-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Casco de Campeón (132, niv 6) | 5-10 | tienda: herrero de armaduras (todas) | Escudo de Hierro (128, niv 6) | 7-7 | tienda: vendedor general (todas) | Alabarda (126, niv 10) | 8-16 | tienda: herrero de armas (todas) |
| Mercenario | 15 | Cota de Mallas +1 (1271, niv 15) | 25-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Almete de Hierro (131, niv 12) | 10-15 | tienda: herrero de armaduras (todas) | Escudo de Hierro +1 (996, niv 12) | 7-9 | tienda: vendedor general (todas) | Martillo de Piedra (401, niv 15) | 12-17 | tienda: herrero de armas (todas) |
| Mercenario | 20 | Ropaje Reforzado (484, niv 20) | 26-30 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Celada (405, niv 18) | 15-20 | tienda: herrero de armaduras (todas) | Escudo de Hierro +2 (1000, niv 18) | 8-10 | tienda: vendedor general (todas) | Martillo de Guerra (1144, niv 20) | 15-19 | tienda: herrero de armas (todas) |
| Mercenario | 25 | Armadura de Placas Completa (195, niv 25) | 31-35 | tienda: herrero de armaduras (todas) | Armadura de Placas Completa (Bajos) (243, niv 25) | 31-35 | Celada Bárbara (1277, niv 24) | 20-25 | tienda: herrero de armaduras (todas) | Escudo Imperial (133, niv 24) | 10-12 | tienda: vendedor general (todas) | Spatha (569, niv 25) | 16-19 | tienda: herrero de armas (todas) |
| Mercenario | 30 | Armadura de Placas Completa +1 (390, niv 30) | 40-44 | crafteo: herrería 75 | Armadura Bruñida (Bajos) (500, niv 30) | 40-45 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo: herrería 87 | Escudo de León (658, niv 30) | 15-15 | crafteo: herrería 75 | Hacha de Plata (1243, niv 30) | 18-23 | crafteo: herrería 70 |
| Mercenario | 35 | Armadura de Placas Completa +2 (391, niv 34) | 45-48 | crafteo: herrería 80 | Armadura de Placas Completa +2 (Bajos) (393, niv 34) | 45-48 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo: herrería 87 | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo: herrería 80 | Hacha Saramiana (1244, niv 35) | 19-24 | crafteo: herrería 90 |
| Mercenario | 40 | Armadura de Dragón Rojo (481, niv 40) | 50-50 | crafteo: herrería 83 | Armadura de Dragón Rojo (Bajos) (483, niv 40) | 50-50 | Casco Nórdico (1266, niv 40) | 37-42 | crafteo: herrería 87 | Escudo Mediano (1268, niv 38) | 18-18 | crafteo: herrería 85 | Espada Saramiana (1257, niv 40) | 20-23 | crafteo: herrería 97 |
| Mercenario | 45 | Armadura de Dragón Negro (1217, niv 45) | 50-58 | crafteo: herrería 95 | Armadura de Dragón Negro (Bajos) (1218, niv 45) | 50-58 | Casco Bifurcado (1078, niv 45) | 40-45 | crafteo: herrería 95 | Escudo de Torre (1003, niv 44) | 22-22 | crafteo: herrería 95 | Espada Saramiana (1257, niv 40) | 20-23 | crafteo: herrería 97 |
| Mercenario | 50 | Armadura Legendaria (1211, niv 50) | 54-60 | crafteo: herrería 100 | Armadura Legendaria (Bajos) (1212, niv 50) | 54-60 | Casco Vikingo (1079, niv 50) | 45-50 | crafteo: herrería 100 | Escudo de Torre +1 (1002, niv 50) | 23-23 | crafteo: herrería 100 | Espada Saramiana (1257, niv 40) | 20-23 | crafteo: herrería 97 |
| Pescador | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda: carpintero (todas) | Espada Larga (2, niv 0) | 4-8 | tienda: herrero de armas (todas) |
| Pescador | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Espada Larga (2, niv 0) | 4-8 | tienda: herrero de armas (todas) |
| Pescador | 10 | Armadura de Cazador (360, niv 10) | 20-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Espada Larga (2, niv 0) | 4-8 | tienda: herrero de armas (todas) |
| Pescador | 15 | Armadura de Cazador (360, niv 10) | 20-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Daga +4 (367, niv 12) | 5-7 | tienda: herrero de armas (todas) |
| Pescador | 20 | Armadura de Cazador (360, niv 10) | 20-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Daga +5 (746, niv 18) | 6-8 | tienda: herrero de armas (todas) |
| Pescador | 25 | Pantalones Arabicos (182, niv 25) | 30-34 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Espada Corta +1 (743, niv 24) | 6-11 | tienda: herrero de armas (todas) |
| Pescador | 30 | Pantalones Arabicos Rojos (302, niv 30) | 33-36 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Ígnea (1261, niv 30) | 12-17 | crafteo: herrería 90 |
| Pescador | 35 | Pantalones Arabicos Rojos (302, niv 30) | 33-36 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Ígnea (1261, niv 30) | 12-17 | crafteo: herrería 90 |
| Pescador | 40 | Pantalones Arabicos Rojos (302, niv 30) | 33-36 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Ígnea (1261, niv 30) | 12-17 | crafteo: herrería 90 |
| Pescador | 45 | Pantalones Arabicos Rojos (302, niv 30) | 33-36 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Infernal (740, niv 45) | 14-19 | crafteo: herrería 100 |
| Pescador | 50 | Pantalones Arabicos Rojos (302, niv 30) | 33-36 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Infernal (740, niv 45) | 14-19 | crafteo: herrería 100 |
| Herrero | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda: carpintero (todas) | Espada Larga (2, niv 0) | 4-8 | tienda: herrero de armas (todas) |
| Herrero | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Espada Larga (2, niv 0) | 4-8 | tienda: herrero de armas (todas) |
| Herrero | 10 | Armadura de Cazador (360, niv 10) | 20-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Casco de Campeón (132, niv 6) | 5-10 | tienda: herrero de armaduras (todas) | Escudo de Hierro (128, niv 6) | 7-7 | tienda: vendedor general (todas) | Alabarda (126, niv 10) | 8-16 | tienda: herrero de armas (todas) |
| Herrero | 15 | Cota de Mallas +1 (1271, niv 15) | 25-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Almete de Hierro (131, niv 12) | 10-15 | tienda: herrero de armaduras (todas) | Escudo de Hierro +1 (996, niv 12) | 7-9 | tienda: vendedor general (todas) | Martillo de Piedra (401, niv 15) | 12-17 | tienda: herrero de armas (todas) |
| Herrero | 20 | Ropaje Reforzado (484, niv 20) | 26-30 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | Celada (405, niv 18) | 15-20 | tienda: herrero de armaduras (todas) | Escudo de Hierro +2 (1000, niv 18) | 8-10 | tienda: vendedor general (todas) | Martillo de Guerra (1144, niv 20) | 15-19 | tienda: herrero de armas (todas) |
| Herrero | 25 | Armadura de Placas Completa (195, niv 25) | 31-35 | tienda: herrero de armaduras (todas) | Armadura de Placas Completa (Bajos) (243, niv 25) | 31-35 | Celada Bárbara (1277, niv 24) | 20-25 | tienda: herrero de armaduras (todas) | Escudo Imperial (133, niv 24) | 10-12 | tienda: vendedor general (todas) | Spatha (569, niv 25) | 16-19 | tienda: herrero de armas (todas) |
| Herrero | 30 | Armadura de Placas Completa +1 (390, niv 30) | 40-44 | crafteo: herrería 75 | Armadura de Placas Completa +1 (Bajos) (392, niv 30) | 40-44 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo: herrería 87 | Escudo de León (658, niv 30) | 15-15 | crafteo: herrería 75 | Hacha de Plata (1243, niv 30) | 18-23 | crafteo: herrería 70 |
| Herrero | 35 | Armadura de Placas Completa +2 (391, niv 34) | 45-48 | crafteo: herrería 80 | Armadura de Placas Completa +2 (Bajos) (393, niv 34) | 45-48 | Casco Pretoriano (990, niv 30) | 28-32 | crafteo: herrería 87 | Escudo de León +1 (1100, niv 34) | 16-16 | crafteo: herrería 80 | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo: herrería 95 |
| Herrero | 40 | Armadura de Placas Completa +2 (391, niv 34) | 45-48 | crafteo: herrería 80 | Armadura de Placas Completa +2 (Bajos) (393, niv 34) | 45-48 | Casco Nórdico (1266, niv 40) | 37-42 | crafteo: herrería 87 | Escudo Mediano (1268, niv 38) | 18-18 | crafteo: herrería 85 | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo: herrería 95 |
| Herrero | 45 | Armadura de Placas Completa +2 (391, niv 34) | 45-48 | crafteo: herrería 80 | Armadura de Placas Completa +2 (Bajos) (393, niv 34) | 45-48 | Casco Bifurcado (1078, niv 45) | 40-45 | crafteo: herrería 95 | Escudo de Torre (1003, niv 44) | 22-22 | crafteo: herrería 95 | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo: herrería 95 |
| Herrero | 50 | Armadura de Placas Completa +2 (391, niv 34) | 45-48 | crafteo: herrería 80 | Armadura de Placas Completa +2 (Bajos) (393, niv 34) | 45-48 | Casco Bifurcado (1078, niv 45) | 40-45 | crafteo: herrería 95 | Escudo de Torre +1 (1002, niv 50) | 23-23 | crafteo: herrería 100 | Espada de Lazurt +1 (747, niv 35) | 19-25 | crafteo: herrería 95 |
| Leñador | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda: carpintero (todas) | Espada Larga (2, niv 0) | 4-8 | tienda: herrero de armas (todas) |
| Leñador | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Espada Larga (2, niv 0) | 4-8 | tienda: herrero de armas (todas) |
| Leñador | 10 | Armadura de Cazador (360, niv 10) | 20-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Espada Larga (2, niv 0) | 4-8 | tienda: herrero de armas (todas) |
| Leñador | 15 | Armadura de Cazador (360, niv 10) | 20-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Martillo de Piedra (401, niv 15) | 12-17 | tienda: herrero de armas (todas) |
| Leñador | 20 | Armadura de Cazador (360, niv 10) | 20-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Martillo de Piedra (401, niv 15) | 12-17 | tienda: herrero de armas (todas) |
| Leñador | 25 | Pantalones Arabicos (182, niv 25) | 30-34 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Martillo de Piedra (401, niv 15) | 12-17 | tienda: herrero de armas (todas) |
| Leñador | 30 | Pantalones Arabicos Rojos (302, niv 30) | 33-36 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Martillo de Piedra (401, niv 15) | 12-17 | tienda: herrero de armas (todas) |
| Leñador | 35 | Pantalones Arabicos Rojos (302, niv 30) | 33-36 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Martillo de Piedra (401, niv 15) | 12-17 | tienda: herrero de armas (todas) |
| Leñador | 40 | Pantalones Arabicos Rojos (302, niv 30) | 33-36 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Martillo de Piedra (401, niv 15) | 12-17 | tienda: herrero de armas (todas) |
| Leñador | 45 | Pantalones Arabicos Rojos (302, niv 30) | 33-36 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Infernal (740, niv 45) | 14-19 | crafteo: herrería 100 |
| Leñador | 50 | Pantalones Arabicos Rojos (302, niv 30) | 33-36 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Infernal (740, niv 45) | 14-19 | crafteo: herrería 100 |
| Minero | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda: carpintero (todas) | Espada Larga (2, niv 0) | 4-8 | tienda: herrero de armas (todas) |
| Minero | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Espada Larga (2, niv 0) | 4-8 | tienda: herrero de armas (todas) |
| Minero | 10 | Armadura de Cazador (360, niv 10) | 20-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Hierro (128, niv 6) | 7-7 | tienda: vendedor general (todas) | Espada Larga (2, niv 0) | 4-8 | tienda: herrero de armas (todas) |
| Minero | 15 | Armadura de Cazador (360, niv 10) | 20-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Hierro +1 (996, niv 12) | 7-9 | tienda: vendedor general (todas) | Martillo de Piedra (401, niv 15) | 12-17 | tienda: herrero de armas (todas) |
| Minero | 20 | Armadura de Cazador (360, niv 10) | 20-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Hierro +2 (1000, niv 18) | 8-10 | tienda: vendedor general (todas) | Martillo de Piedra (401, niv 15) | 12-17 | tienda: herrero de armas (todas) |
| Minero | 25 | Pantalones Arabicos (182, niv 25) | 30-34 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Hierro +2 (1000, niv 18) | 8-10 | tienda: vendedor general (todas) | Martillo de Piedra (401, niv 15) | 12-17 | tienda: herrero de armas (todas) |
| Minero | 30 | Pantalones Arabicos Rojos (302, niv 30) | 33-36 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Hierro +2 (1000, niv 18) | 8-10 | tienda: vendedor general (todas) | Martillo de Piedra (401, niv 15) | 12-17 | tienda: herrero de armas (todas) |
| Minero | 35 | Pantalones Arabicos Rojos (302, niv 30) | 33-36 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Hierro +2 (1000, niv 18) | 8-10 | tienda: vendedor general (todas) | Martillo de Piedra (401, niv 15) | 12-17 | tienda: herrero de armas (todas) |
| Minero | 40 | Pantalones Arabicos Rojos (302, niv 30) | 33-36 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Hierro +2 (1000, niv 18) | 8-10 | tienda: vendedor general (todas) | Martillo de Piedra (401, niv 15) | 12-17 | tienda: herrero de armas (todas) |
| Minero | 45 | Pantalones Arabicos Rojos (302, niv 30) | 33-36 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Hierro +2 (1000, niv 18) | 8-10 | tienda: vendedor general (todas) | Daga Infernal (740, niv 45) | 14-19 | crafteo: herrería 100 |
| Minero | 50 | Pantalones Arabicos Rojos (302, niv 30) | 33-36 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Hierro +2 (1000, niv 18) | 8-10 | tienda: vendedor general (todas) | Daga Infernal (740, niv 45) | 14-19 | crafteo: herrería 100 |
| Carpintero | 1 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda: carpintero (todas) | Espada Larga (2, niv 0) | 4-8 | tienda: herrero de armas (todas) |
| Carpintero | 5 | Armadura de Cuero (30, niv 0) | 10-10 | tienda: herrero de armaduras (todas) | Armadura de Cuero (Bajos) (1004, niv 0) | 10-10 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Espada Larga (2, niv 0) | 4-8 | tienda: herrero de armas (todas) |
| Carpintero | 10 | Armadura de Cazador (360, niv 10) | 20-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Espada Larga (2, niv 0) | 4-8 | tienda: herrero de armas (todas) |
| Carpintero | 15 | Armadura de Cazador (360, niv 10) | 20-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Daga +4 (367, niv 12) | 5-7 | tienda: herrero de armas (todas) |
| Carpintero | 20 | Armadura de Cazador (360, niv 10) | 20-25 | tienda: herrero de armaduras (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Daga +5 (746, niv 18) | 6-8 | tienda: herrero de armas (todas) |
| Carpintero | 25 | Pantalones Arabicos (182, niv 25) | 30-34 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Espada Corta +1 (743, niv 24) | 6-11 | tienda: herrero de armas (todas) |
| Carpintero | 30 | Pantalones Arabicos Rojos (302, niv 30) | 33-36 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Ígnea (1261, niv 30) | 12-17 | crafteo: herrería 90 |
| Carpintero | 35 | Pantalones Arabicos Rojos (302, niv 30) | 33-36 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Ígnea (1261, niv 30) | 12-17 | crafteo: herrería 90 |
| Carpintero | 40 | Pantalones Arabicos Rojos (302, niv 30) | 33-36 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Ígnea (1261, niv 30) | 12-17 | crafteo: herrería 90 |
| Carpintero | 45 | Pantalones Arabicos Rojos (302, niv 30) | 33-36 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Infernal (740, niv 45) | 14-19 | crafteo: herrería 100 |
| Carpintero | 50 | Pantalones Arabicos Rojos (302, niv 30) | 33-36 | tienda: vendedor general (todas) | Armadura de Cazador (Bajos) (1005, niv 10) | 20-25 | — |  |  | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Infernal (740, niv 45) | 14-19 | crafteo: herrería 100 |
| Sastre | 1 | Túnica de Aprendiz (238, niv 1) | 5-10 | tienda: sastre (todas) | Traje de Novio (Bajos) (236, niv 0) | 6-6 | — |  |  | Escudo de Madera (997, niv 0) | 1-1 | tienda: carpintero (todas) | Espada Corta (164, niv 0) | 1-6 | tienda: herrero de armas (todas) |
| Sastre | 5 | Túnica de Aprendiz (238, niv 1) | 5-10 | tienda: sastre (todas) | Traje de Novio (Bajos) (236, niv 0) | 6-6 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Espada Corta (164, niv 0) | 1-6 | tienda: herrero de armas (todas) |
| Sastre | 10 | Túnica de Monje (381, niv 6) | 10-16 | tienda: sastre (todas) | Túnica Reforzada (Bajos) (525, niv 6) | 10-16 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Daga +3 (366, niv 6) | 4-6 | tienda: herrero de armas (todas) |
| Sastre | 15 | Túnica Ceremonial (239, niv 12) | 15-21 | tienda: sastre (todas) | Túnica Reforzada (Bajos) (525, niv 6) | 10-16 | — |  |  | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Daga +4 (367, niv 12) | 5-7 | tienda: herrero de armas (todas) |
| Sastre | 20 | Ropaje Reforzado (484, niv 20) | 26-30 | tienda: herrero de armaduras (todas) | Túnica del Aventurero (Bajos) (1226, niv 16) | 18-24 | Celada (405, niv 18) | 15-20 | tienda: herrero de armaduras (todas) | Escudo de Tortuga +1 (1007, niv 4) | 3-3 | crafteo: herrería 60 | Daga +5 (746, niv 18) | 6-8 | tienda: herrero de armas (todas) |
| Sastre | 25 | Ropaje Reforzado (484, niv 20) | 26-30 | tienda: herrero de armaduras (todas) | Túnica Celestial (Bajos) (1363, niv 25) | 24-30 | Celada (405, niv 18) | 15-20 | tienda: herrero de armaduras (todas) | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Espada Corta +1 (743, niv 24) | 6-11 | tienda: herrero de armas (todas) |
| Sastre | 30 | Túnica de Absorción Mágica (RM +15) (1090, niv 30) | 34-37 RM15 | crafteo: sastrería 90 | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Celada (405, niv 18) | 15-20 | tienda: herrero de armaduras (todas) | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Ígnea (1261, niv 30) | 12-17 | crafteo: herrería 90 |
| Sastre | 35 | Túnica de Absorción Mágica (RM +15) (1090, niv 30) | 34-37 RM15 | crafteo: sastrería 90 | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Celada (405, niv 18) | 15-20 | tienda: herrero de armaduras (todas) | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Ígnea (1261, niv 30) | 12-17 | crafteo: herrería 90 |
| Sastre | 40 | Túnica del Velo Arcano (RM +5) (1091, niv 40) | 38-42 RM5 | crafteo: sastrería 95 | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Celada (405, niv 18) | 15-20 | tienda: herrero de armaduras (todas) | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Ígnea (1261, niv 30) | 12-17 | crafteo: herrería 90 |
| Sastre | 45 | Túnica del Velo Arcano (RM +5) (1091, niv 40) | 38-42 RM5 | crafteo: sastrería 95 | Túnica de Absorción Mágica (RM +15) (Bajos) (1092, niv 30) | 34-37 RM15 | Celada (405, niv 18) | 15-20 | tienda: herrero de armaduras (todas) | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Infernal (740, niv 45) | 14-19 | crafteo: herrería 100 |
| Sastre | 50 | Túnica Dorada (519, niv 50) | 42-46 | crafteo: sastrería 100 | Túnica Dorada (Bajos) (518, niv 50) | 42-46 | Celada (405, niv 18) | 15-20 | tienda: herrero de armaduras (todas) | Escudo Arcano (1358, niv 25) | 7-7 | crafteo: herrería 100 | Daga Infernal (740, niv 45) | 14-19 | crafteo: herrería 100 |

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
  vende una armadura que todavía no se puede vestir: el noble enlista en los tres ejércitos desde
  el nivel 40 (D-651; la Armada y la Milicia eran 25), con sus muertes, y la ropa de 1.ª llega con `/RECOMPENSA` al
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
| 1 | Cuerpo | Túnica de Aprendiz (238) | 5-10 | tienda: sastre (todas) |
| 1 | Arma | Espada Corta (164) | 1-6 | tienda: herrero de armas (todas) |
| 1 | Cuerpo (bajos) | Traje de Novio (Bajos) (236) | 6-6 | tienda: sastre (Tiama) |
| 6 | Cuerpo | Túnica de Monje (381) | 10-16 | tienda: sastre (todas) |
| 6 | Cabeza | Gorro de Aprendiz de Mago (1236) | 2-5 | tienda: sastre (todas) |
| 6 | Arma | Báculo Óseo (1251) | 9-12 | tienda: hechizos de mago / hechizos de nigromante / vendedor general (todas) |
| 6 | Cuerpo (bajos) | Túnica Reforzada (Bajos) (525) | 10-16 | tienda: sastre (todas) |
| 12 | Cuerpo | Túnica Ceremonial (239) | 15-21 | tienda: sastre (todas) |
| 12 | Cabeza | Gorro de Aprendiz de Mago (1238) | 5-8 | tienda: sastre (todas) |
| 12 | Arma | Báculo Arcano (400) | 10-16 | tienda: hechizos de mago / hechizos de nigromante / vendedor general (todas) |
| 16 | Cuerpo | Túnica de las Penumbras (528) | 18-24 | tienda: sastre (todas) |
| 16 | Cuerpo (bajos) | Túnica del Aventurero (Bajos) (1226) | 18-24 | tienda: sastre (todas) |
| 18 | Cabeza | Gorro de Aprendiz de Mago (1237) | 8-11 | tienda: sastre (todas) |
| 18 | Arma | Báculo de Aquâlin (1248) | 16-17 | tienda: hechizos de mago / hechizos de nigromante (Banderbill, Orac, Rinkel, Suramei) |
| 20 | Cuerpo | Túnica Infernal (45) | 22-26 | tienda: sastre (todas) |
| 24 | Cabeza | Gorro de Hechicería (Aprendiz) (1239) | 11-14 | tienda: sastre (todas) |
| 24 | Arma | Báculo de Larzüll (1252) | 17-20 | tienda: hechizos de mago / hechizos de nigromante (Banderbill, Orac, Rinkel, Suramei) |
| 25 | Cuerpo | Túnica Celestial (491) | 24-30 | tienda: sastre (todas) |
| 25 | Cuerpo (bajos) | Túnica Celestial (Bajos) (1363) | 24-30 | tienda: sastre (todas) |
| 30 | Cuerpo | Túnica de Absorción Mágica (RM +15) (1090) | 34-37 RM15 | crafteo: sastrería 90 |
| 30 | Cabeza | Gorro Ancestral (1202) | 19-22 | crafteo: sastrería 80 |
| 30 | Arma | Báculo de Roble (DM +2) (1609) | 17-21 | tienda: hechizos de mago / hechizos de nigromante (Banderbill, Orac, Rinkel, Suramei) |
| 30 | Cuerpo (bajos) | Túnica de Absorción Mágica (RM +15) (Bajos) (1092) | 34-37 RM15 | crafteo: sastrería 90 |
| 35 | Arma | Báculo del Deseo (DM +10) (710) | 6-12 | crafteo: herrería 65 |
| 40 | Cuerpo | Túnica del Velo Arcano (RM +5) (1091) | 38-42 RM5 | crafteo: sastrería 95 |
| 40 | Cabeza | Gorro Ígneo (1203) | 21-24 | crafteo: sastrería 90 |
| 45 | Cabeza | Gorro Arcano (1206) | 25-25 | crafteo: sastrería 100 |
| 50 | Cuerpo | Túnica Dorada (519) | 42-46 | crafteo: sastrería 100 |
| 50 | Cuerpo (bajos) | Túnica Dorada (Bajos) (518) | 42-46 | crafteo: sastrería 100 |

#### Clérigo

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda: herrero de armaduras (todas) |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda: carpintero (todas) |
| 1 | Arma | Espada Larga (2) | 4-8 | tienda: herrero de armas (todas) |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda: herrero de armaduras (todas) |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda: carpintero (todas) |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo: herrería 60 |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda: herrero de armaduras (todas) |
| 6 | Cabeza | Casco de Campeón (132) | 5-10 | tienda: herrero de armaduras (todas) |
| 6 | Escudo | Escudo de Hierro (128) | 7-7 | tienda: vendedor general (todas) |
| 6 | Arma | Sable (125) | 4-10 | tienda: herrero de armas (todas) |
| 6 | Cuerpo (bajos) | Túnica Reforzada (Bajos) (525) | 10-16 | tienda: sastre (todas) |
| 8 | Cuerpo | Cota de Mallas (359) | 15-20 | tienda: herrero de armaduras (todas) |
| 8 | Cuerpo (bajos) | Cota de Mallas (Bajos) (1022) | 15-20 | tienda: herrero de armaduras (todas) |
| 9 | Arma | Cimitarra (399) | 6-14 | tienda: herrero de armas (todas) |
| 12 | Cuerpo | Túnica Ceremonial (239) | 15-21 | tienda: sastre (todas) |
| 12 | Cabeza | Almete de Hierro (131) | 10-15 | tienda: herrero de armaduras (todas) |
| 12 | Escudo | Escudo de Hierro +1 (996) | 7-9 | tienda: vendedor general (todas) |
| 15 | Cuerpo | Cota de Mallas +1 (1271) | 25-25 | tienda: herrero de armaduras (todas) |
| 15 | Arma | Martillo de Piedra (401) | 12-17 | tienda: herrero de armas (todas) |
| 16 | Cuerpo (bajos) | Túnica del Aventurero (Bajos) (1226) | 18-24 | tienda: sastre (todas) |
| 18 | Cabeza | Celada (405) | 15-20 | tienda: herrero de armaduras (todas) |
| 18 | Escudo | Escudo de Hierro +2 (1000) | 8-10 | tienda: vendedor general (todas) |
| 20 | Cuerpo | Ropaje Reforzado (484) | 26-30 | tienda: herrero de armaduras (todas) |
| 20 | Arma | Martillo de Guerra (1144) | 15-19 | tienda: herrero de armas (todas) |
| 24 | Cabeza | Celada Bárbara (1277) | 20-25 | tienda: herrero de armaduras (todas) |
| 24 | Escudo | Escudo Imperial (133) | 10-12 | tienda: vendedor general (todas) |
| 25 | Cuerpo | Armadura de Placas Completa (195) | 31-35 | tienda: herrero de armaduras (todas) |
| 25 | Arma | Spatha (569) | 16-19 | tienda: herrero de armas (todas) |
| 25 | Cuerpo (bajos) | Armadura de Placas Completa (Bajos) (243) | 31-35 | tienda: herrero de armaduras (todas) |
| 30 | Cuerpo | Armadura de Placas Completa +1 (390) | 40-44 | crafteo: herrería 75 |
| 30 | Cabeza | Casco Pretoriano (990) | 28-32 | crafteo: herrería 87 |
| 30 | Escudo | Escudo de León (658) | 15-15 | crafteo: herrería 75 |
| 30 | Arma | Martillo de Guerra +1 (1148) | 20-20 | crafteo: herrería 80 |
| 30 | Cuerpo (bajos) | Armadura de Placas Completa +1 (Bajos) (392) | 40-44 | crafteo: herrería 75 |
| 34 | Cuerpo | Armadura de Placas Completa +2 (391) | 45-48 | crafteo: herrería 80 |
| 34 | Escudo | Escudo de León +1 (1100) | 16-16 | crafteo: herrería 80 |
| 34 | Cuerpo (bajos) | Armadura de Placas Completa +2 (Bajos) (393) | 45-48 | crafteo: herrería 80 |
| 35 | Arma | Espada de Lazurt +1 (747) | 19-25 | crafteo: herrería 95 |
| 36 | Cabeza | Casco Dorado (661) | 35-40 | crafteo: herrería 87 |
| 38 | Escudo | Escudo Mediano (1268) | 18-18 | crafteo: herrería 85 |
| 40 | Cabeza | Casco Nórdico (1266) | 37-42 | crafteo: herrería 87 |
| 42 | Cabeza | Casco Legendario (1276) | 40-40 | crafteo: herrería 90 |
| 42 | Escudo | Escudo Dual (1267) | 20-20 | crafteo: herrería 90 |
| 45 | Cuerpo | Armadura de Placas Dorada (RM +10) (1093) | 46-50 RM10 | crafteo: herrería 100 |
| 45 | Cabeza | Casco Bifurcado (1078) | 40-45 | crafteo: herrería 95 |
| 45 | Cuerpo (bajos) | Armadura de Placas Dorada (RM +10) (Bajos) (1101) | 46-50 RM10 | crafteo: herrería 100 |
| 50 | Cabeza | Casco Vikingo (1079) | 45-50 | crafteo: herrería 100 |
| 50 | Escudo | Escudo de Torre +1 (1002) | 23-23 | crafteo: herrería 100 |

#### Bardo

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda: herrero de armaduras (todas) |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda: carpintero (todas) |
| 1 | Arma | Espada Corta (164) | 1-6 | tienda: herrero de armas (todas) |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda: herrero de armaduras (todas) |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda: carpintero (todas) |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo: herrería 60 |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda: herrero de armaduras (todas) |
| 6 | Cabeza | Gorro de Aprendiz de Mago (1236) | 2-5 | tienda: sastre (todas) |
| 6 | Arma | Daga +3 (366) | 4-6 | tienda: herrero de armas (todas) |
| 6 | Cuerpo (bajos) | Túnica Reforzada (Bajos) (525) | 10-16 | tienda: sastre (todas) |
| 12 | Cuerpo | Túnica Ceremonial (239) | 15-21 | tienda: sastre (todas) |
| 12 | Cabeza | Gorro de Aprendiz de Mago (1238) | 5-8 | tienda: sastre (todas) |
| 12 | Arma | Daga +4 (367) | 5-7 | tienda: herrero de armas (todas) |
| 16 | Cuerpo | Túnica de las Penumbras (528) | 18-24 | tienda: sastre (todas) |
| 16 | Cuerpo (bajos) | Túnica del Aventurero (Bajos) (1226) | 18-24 | tienda: sastre (todas) |
| 18 | Cabeza | Gorro de Aprendiz de Mago (1237) | 8-11 | tienda: sastre (todas) |
| 18 | Arma | Daga +5 (746) | 6-8 | tienda: herrero de armas (todas) |
| 20 | Cuerpo | Túnica Infernal (45) | 22-26 | tienda: sastre (todas) |
| 24 | Cabeza | Gorro de Hechicería (Aprendiz) (1239) | 11-14 | tienda: sastre (todas) |
| 24 | Arma | Espada Corta +1 (743) | 6-11 | tienda: herrero de armas (todas) |
| 25 | Cuerpo | Túnica Celestial (491) | 24-30 | tienda: sastre (todas) |
| 25 | Escudo | Escudo Arcano (1358) | 7-7 | crafteo: herrería 100 |
| 25 | Cuerpo (bajos) | Túnica Celestial (Bajos) (1363) | 24-30 | tienda: sastre (todas) |
| 30 | Cuerpo | Túnica de Absorción Mágica (RM +15) (1090) | 34-37 RM15 | crafteo: sastrería 90 |
| 30 | Cabeza | Gorro Ancestral (1202) | 19-22 | crafteo: sastrería 80 |
| 30 | Arma | Daga Ígnea (1261) | 12-17 | crafteo: herrería 90 |
| 30 | Cuerpo (bajos) | Túnica de Absorción Mágica (RM +15) (Bajos) (1092) | 34-37 RM15 | crafteo: sastrería 90 |
| 40 | Cuerpo | Túnica del Velo Arcano (RM +5) (1091) | 38-42 RM5 | crafteo: sastrería 95 |
| 40 | Cabeza | Gorro Ígneo (1203) | 21-24 | crafteo: sastrería 90 |
| 45 | Cuerpo | Armadura de Cuero de Basilisco (RM +10) (1139) | 42-46 RM10 | crafteo: herrería 100 |
| 45 | Cabeza | Gorro Arcano (1206) | 25-25 | crafteo: sastrería 100 |
| 45 | Arma | Daga Infernal (740) | 14-19 | crafteo: herrería 100 |
| 50 | Cuerpo (bajos) | Túnica Dorada (Bajos) (518) | 42-46 | crafteo: sastrería 100 |

#### Druida

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda: herrero de armaduras (todas) |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda: carpintero (todas) |
| 1 | Arma | Arco Simple Reforzado (1001) | 7-10 | tienda: carpintero (todas) |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda: herrero de armaduras (todas) |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda: carpintero (todas) |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo: herrería 60 |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda: herrero de armaduras (todas) |
| 6 | Cabeza | Gorro de Aprendiz de Mago (1236) | 2-5 | tienda: sastre (todas) |
| 6 | Arma | Báculo Óseo (1251) | 9-12 | tienda: hechizos de mago / hechizos de nigromante / vendedor general (todas) |
| 6 | Cuerpo (bajos) | Túnica Reforzada (Bajos) (525) | 10-16 | tienda: sastre (todas) |
| 12 | Cuerpo | Túnica Ceremonial (239) | 15-21 | tienda: sastre (todas) |
| 12 | Cabeza | Gorro de Aprendiz de Mago (1238) | 5-8 | tienda: sastre (todas) |
| 12 | Arma | Báculo Arcano (400) | 10-16 | tienda: hechizos de mago / hechizos de nigromante / vendedor general (todas) |
| 16 | Cuerpo | Túnica de las Penumbras (528) | 18-24 | tienda: sastre (todas) |
| 16 | Cuerpo (bajos) | Túnica del Aventurero (Bajos) (1226) | 18-24 | tienda: sastre (todas) |
| 18 | Cabeza | Gorro de Aprendiz de Mago (1237) | 8-11 | tienda: sastre (todas) |
| 18 | Arma | Báculo de Aquâlin (1248) | 16-17 | tienda: hechizos de mago / hechizos de nigromante (Banderbill, Orac, Rinkel, Suramei) |
| 20 | Cuerpo | Túnica Infernal (45) | 22-26 | tienda: sastre (todas) |
| 24 | Cabeza | Gorro de Hechicería (Aprendiz) (1239) | 11-14 | tienda: sastre (todas) |
| 24 | Arma | Báculo de Larzüll (1252) | 17-20 | tienda: hechizos de mago / hechizos de nigromante (Banderbill, Orac, Rinkel, Suramei) |
| 25 | Cuerpo | Túnica Celestial (491) | 24-30 | tienda: sastre (todas) |
| 25 | Escudo | Escudo Arcano (1358) | 7-7 | crafteo: herrería 100 |
| 25 | Cuerpo (bajos) | Túnica Celestial (Bajos) (1363) | 24-30 | tienda: sastre (todas) |
| 30 | Cuerpo | Armadura de Pieles (872) | 40-40 | crafteo: herrería 100 |
| 30 | Cabeza | Gorro Ancestral (1202) | 19-22 | crafteo: sastrería 80 |
| 30 | Arma | Báculo de Roble (DM +2) (1609) | 17-21 | tienda: hechizos de mago / hechizos de nigromante (Banderbill, Orac, Rinkel, Suramei) |
| 30 | Cuerpo (bajos) | Armadura de Pieles (Bajos) (356) | 40-40 | crafteo: herrería 100 |
| 35 | Arma | Báculo del Deseo (DM +10) (710) | 6-12 | crafteo: herrería 65 |
| 40 | Cuerpo | Túnica del Velo Arcano (RM +5) (1091) | 38-42 RM5 | crafteo: sastrería 95 |
| 40 | Cabeza | Gorro Ígneo (1203) | 21-24 | crafteo: sastrería 90 |
| 45 | Cabeza | Gorro Arcano (1206) | 25-25 | crafteo: sastrería 100 |
| 50 | Cuerpo | Túnica Dorada (519) | 42-46 | crafteo: sastrería 100 |
| 50 | Cuerpo (bajos) | Túnica Dorada (Bajos) (518) | 42-46 | crafteo: sastrería 100 |

#### Nigromante

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda: herrero de armaduras (todas) |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda: carpintero (todas) |
| 1 | Arma | Arco Simple Reforzado (1001) | 7-10 | tienda: carpintero (todas) |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda: herrero de armaduras (todas) |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda: carpintero (todas) |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo: herrería 60 |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda: herrero de armaduras (todas) |
| 6 | Cabeza | Casco de Campeón (132) | 5-10 | tienda: herrero de armaduras (todas) |
| 6 | Escudo | Escudo de Hierro (128) | 7-7 | tienda: vendedor general (todas) |
| 6 | Arma | Báculo Óseo (1251) | 9-12 | tienda: hechizos de mago / hechizos de nigromante / vendedor general (todas) |
| 6 | Cuerpo (bajos) | Túnica Reforzada (Bajos) (525) | 10-16 | tienda: sastre (todas) |
| 8 | Cuerpo | Cota de Mallas (359) | 15-20 | tienda: herrero de armaduras (todas) |
| 8 | Cuerpo (bajos) | Cota de Mallas (Bajos) (1022) | 15-20 | tienda: herrero de armaduras (todas) |
| 12 | Cuerpo | Túnica Ceremonial (239) | 15-21 | tienda: sastre (todas) |
| 12 | Cabeza | Almete de Hierro (131) | 10-15 | tienda: herrero de armaduras (todas) |
| 12 | Escudo | Escudo de Hierro +1 (996) | 7-9 | tienda: vendedor general (todas) |
| 12 | Arma | Báculo Arcano (400) | 10-16 | tienda: hechizos de mago / hechizos de nigromante / vendedor general (todas) |
| 16 | Cuerpo | Túnica de las Penumbras (528) | 18-24 | tienda: sastre (todas) |
| 16 | Cuerpo (bajos) | Túnica del Aventurero (Bajos) (1226) | 18-24 | tienda: sastre (todas) |
| 18 | Cabeza | Celada (405) | 15-20 | tienda: herrero de armaduras (todas) |
| 18 | Escudo | Escudo de Hierro +2 (1000) | 8-10 | tienda: vendedor general (todas) |
| 18 | Arma | Báculo de Aquâlin (1248) | 16-17 | tienda: hechizos de mago / hechizos de nigromante (Banderbill, Orac, Rinkel, Suramei) |
| 20 | Cuerpo | Túnica Infernal (45) | 22-26 | tienda: sastre (todas) |
| 24 | Cabeza | Celada Bárbara (1277) | 20-25 | tienda: herrero de armaduras (todas) |
| 24 | Escudo | Escudo Imperial (133) | 10-12 | tienda: vendedor general (todas) |
| 24 | Arma | Báculo de Larzüll (1252) | 17-20 | tienda: hechizos de mago / hechizos de nigromante (Banderbill, Orac, Rinkel, Suramei) |
| 25 | Cuerpo | Túnica Celestial (491) | 24-30 | tienda: sastre (todas) |
| 25 | Cuerpo (bajos) | Túnica Celestial (Bajos) (1363) | 24-30 | tienda: sastre (todas) |
| 30 | Cuerpo | Túnica de Absorción Mágica (RM +15) (1090) | 34-37 RM15 | crafteo: sastrería 90 |
| 30 | Cabeza | Casco Pretoriano (990) | 28-32 | crafteo: herrería 87 |
| 30 | Escudo | Escudo de León (658) | 15-15 | crafteo: herrería 75 |
| 30 | Arma | Báculo de Roble (DM +2) (1609) | 17-21 | tienda: hechizos de mago / hechizos de nigromante (Banderbill, Orac, Rinkel, Suramei) |
| 30 | Cuerpo (bajos) | Túnica de Absorción Mágica (RM +15) (Bajos) (1092) | 34-37 RM15 | crafteo: sastrería 90 |
| 34 | Escudo | Escudo de León +1 (1100) | 16-16 | crafteo: herrería 80 |
| 35 | Arma | Báculo del Deseo (DM +10) (710) | 6-12 | crafteo: herrería 65 |
| 36 | Cabeza | Casco Dorado (661) | 35-40 | crafteo: herrería 87 |
| 40 | Cuerpo | Túnica del Velo Arcano (RM +5) (1091) | 38-42 RM5 | crafteo: sastrería 95 |
| 45 | Cuerpo | Armadura de Nigromante (903) | 44-48 | crafteo: herrería 100 |
| 45 | Cuerpo (bajos) | Armadura de Nigromante (Bajos) (1017) | 44-48 | crafteo: herrería 100 |

#### Asesino

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda: herrero de armaduras (todas) |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda: carpintero (todas) |
| 1 | Arma | Espada Corta (164) | 1-6 | tienda: herrero de armas (todas) |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda: herrero de armaduras (todas) |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda: carpintero (todas) |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo: herrería 60 |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda: herrero de armaduras (todas) |
| 6 | Cabeza | Casco de Campeón (132) | 5-10 | tienda: herrero de armaduras (todas) |
| 6 | Escudo | Escudo de Hierro (128) | 7-7 | tienda: vendedor general (todas) |
| 6 | Arma | Daga +3 (366) | 4-6 | tienda: herrero de armas (todas) |
| 8 | Cuerpo | Cota de Mallas (359) | 15-20 | tienda: herrero de armaduras (todas) |
| 8 | Cuerpo (bajos) | Cota de Mallas (Bajos) (1022) | 15-20 | tienda: herrero de armaduras (todas) |
| 10 | Cuerpo | Armadura de Cazador (360) | 20-25 | tienda: herrero de armaduras (todas) |
| 10 | Cuerpo (bajos) | Armadura de Cazador (Bajos) (1005) | 20-25 | tienda: herrero de armaduras (todas) |
| 12 | Cabeza | Almete de Hierro (131) | 10-15 | tienda: herrero de armaduras (todas) |
| 12 | Escudo | Escudo de Hierro +1 (996) | 7-9 | tienda: vendedor general (todas) |
| 12 | Arma | Daga +4 (367) | 5-7 | tienda: herrero de armas (todas) |
| 15 | Cuerpo | Cota de Mallas +1 (1271) | 25-25 | tienda: herrero de armaduras (todas) |
| 18 | Cabeza | Celada (405) | 15-20 | tienda: herrero de armaduras (todas) |
| 18 | Escudo | Escudo de Hierro +2 (1000) | 8-10 | tienda: vendedor general (todas) |
| 18 | Arma | Daga +5 (746) | 6-8 | tienda: herrero de armas (todas) |
| 20 | Cuerpo | Ropaje Reforzado (484) | 26-30 | tienda: herrero de armaduras (todas) |
| 24 | Cabeza | Celada Bárbara (1277) | 20-25 | tienda: herrero de armaduras (todas) |
| 24 | Escudo | Escudo Imperial (133) | 10-12 | tienda: vendedor general (todas) |
| 24 | Arma | Espada Corta +1 (743) | 6-11 | tienda: herrero de armas (todas) |
| 25 | Cuerpo | Pantalones Arabicos (182) | 30-34 | tienda: vendedor general (todas) |
| 30 | Cuerpo | Armadura de Pieles (872) | 40-40 | crafteo: herrería 100 |
| 30 | Cabeza | Casco Pretoriano (990) | 28-32 | crafteo: herrería 87 |
| 30 | Escudo | Escudo de León (658) | 15-15 | crafteo: herrería 75 |
| 30 | Arma | Daga Ígnea (1261) | 12-17 | crafteo: herrería 90 |
| 30 | Cuerpo (bajos) | Armadura de Pieles (Bajos) (356) | 40-40 | crafteo: herrería 100 |
| 34 | Escudo | Escudo de León +1 (1100) | 16-16 | crafteo: herrería 80 |
| 36 | Cabeza | Casco Dorado (661) | 35-40 | crafteo: herrería 87 |
| 40 | Cabeza | Casco Nórdico (1266) | 37-42 | crafteo: herrería 87 |
| 42 | Cabeza | Casco Legendario (1276) | 40-40 | crafteo: herrería 90 |
| 45 | Cuerpo | Armadura de Cuero de Basilisco (RM +10) (1139) | 42-46 RM10 | crafteo: herrería 100 |
| 45 | Arma | Daga Infernal (740) | 14-19 | crafteo: herrería 100 |
| 50 | Cabeza | Casco Vikingo (1079) | 45-50 | crafteo: herrería 100 |
| 50 | Escudo | Escudo de Torre +1 (1002) | 23-23 | crafteo: herrería 100 |

#### Ladrón

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda: herrero de armaduras (todas) |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda: carpintero (todas) |
| 1 | Arma | Espada Corta (164) | 1-6 | tienda: herrero de armas (todas) |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda: herrero de armaduras (todas) |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda: carpintero (todas) |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo: herrería 60 |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda: herrero de armaduras (todas) |
| 6 | Arma | Daga +3 (366) | 4-6 | tienda: herrero de armas (todas) |
| 8 | Cuerpo | Cota de Mallas (359) | 15-20 | tienda: herrero de armaduras (todas) |
| 8 | Cuerpo (bajos) | Cota de Mallas (Bajos) (1022) | 15-20 | tienda: herrero de armaduras (todas) |
| 10 | Cuerpo | Armadura de Cazador (360) | 20-25 | tienda: herrero de armaduras (todas) |
| 10 | Cuerpo (bajos) | Armadura de Cazador (Bajos) (1005) | 20-25 | tienda: herrero de armaduras (todas) |
| 12 | Arma | Daga +4 (367) | 5-7 | tienda: herrero de armas (todas) |
| 15 | Cuerpo | Cota de Mallas +1 (1271) | 25-25 | tienda: herrero de armaduras (todas) |
| 18 | Arma | Daga +5 (746) | 6-8 | tienda: herrero de armas (todas) |
| 20 | Cuerpo | Ropaje Reforzado (484) | 26-30 | tienda: herrero de armaduras (todas) |
| 24 | Arma | Espada Corta +1 (743) | 6-11 | tienda: herrero de armas (todas) |
| 25 | Cuerpo | Pantalones Arabicos (182) | 30-34 | tienda: vendedor general (todas) |
| 25 | Escudo | Escudo Arcano (1358) | 7-7 | crafteo: herrería 100 |
| 30 | Cuerpo | Armadura de Pieles (872) | 40-40 | crafteo: herrería 100 |
| 30 | Arma | Daga Ígnea (1261) | 12-17 | crafteo: herrería 90 |
| 30 | Cuerpo (bajos) | Armadura de Pieles (Bajos) (356) | 40-40 | crafteo: herrería 100 |
| 45 | Cuerpo | Armadura de Cuero de Basilisco (RM +10) (1139) | 42-46 RM10 | crafteo: herrería 100 |
| 45 | Arma | Daga Infernal (740) | 14-19 | crafteo: herrería 100 |

#### Guerrero

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda: herrero de armaduras (todas) |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda: carpintero (todas) |
| 1 | Arma | Espada Larga (2) | 4-8 | tienda: herrero de armas (todas) |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda: herrero de armaduras (todas) |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda: carpintero (todas) |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo: herrería 60 |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda: herrero de armaduras (todas) |
| 6 | Cabeza | Casco de Campeón (132) | 5-10 | tienda: herrero de armaduras (todas) |
| 6 | Escudo | Escudo de Hierro (128) | 7-7 | tienda: vendedor general (todas) |
| 6 | Arma | Sable (125) | 4-10 | tienda: herrero de armas (todas) |
| 8 | Cuerpo | Cota de Mallas (359) | 15-20 | tienda: herrero de armaduras (todas) |
| 8 | Cuerpo (bajos) | Cota de Mallas (Bajos) (1022) | 15-20 | tienda: herrero de armaduras (todas) |
| 9 | Arma | Cimitarra (399) | 6-14 | tienda: herrero de armas (todas) |
| 10 | Cuerpo | Armadura de Cazador (360) | 20-25 | tienda: herrero de armaduras (todas) |
| 10 | Arma | Alabarda (126) | 8-16 | tienda: herrero de armas (todas) |
| 10 | Cuerpo (bajos) | Armadura de Cazador (Bajos) (1005) | 20-25 | tienda: herrero de armaduras (todas) |
| 12 | Cabeza | Almete de Hierro (131) | 10-15 | tienda: herrero de armaduras (todas) |
| 12 | Escudo | Escudo de Hierro +1 (996) | 7-9 | tienda: vendedor general (todas) |
| 12 | Arma | Hacha de Dos Filos (129) | 8-20 | tienda: herrero de armas (todas) |
| 15 | Cuerpo | Cota de Mallas +1 (1271) | 25-25 | tienda: herrero de armaduras (todas) |
| 15 | Arma | Martillo de Piedra (401) | 12-17 | tienda: herrero de armas (todas) |
| 16 | Arma | Hacha de Dos Filos +1 (1080) | 11-21 | tienda: herrero de armas (todas) |
| 18 | Cabeza | Celada (405) | 15-20 | tienda: herrero de armaduras (todas) |
| 18 | Escudo | Escudo de Hierro +2 (1000) | 8-10 | tienda: vendedor general (todas) |
| 20 | Cuerpo | Ropaje Reforzado (484) | 26-30 | tienda: herrero de armaduras (todas) |
| 20 | Arma | Martillo de Guerra (1144) | 15-19 | tienda: herrero de armas (todas) |
| 24 | Cabeza | Celada Bárbara (1277) | 20-25 | tienda: herrero de armaduras (todas) |
| 24 | Escudo | Escudo Imperial (133) | 10-12 | tienda: vendedor general (todas) |
| 25 | Cuerpo | Armadura de Placas Completa (195) | 31-35 | tienda: herrero de armaduras (todas) |
| 25 | Arma | Spatha (569) | 16-19 | tienda: herrero de armas (todas) |
| 25 | Cuerpo (bajos) | Armadura de Placas Completa (Bajos) (243) | 31-35 | tienda: herrero de armaduras (todas) |
| 28 | Arma | Hacha de Plata Ligera (1245) | 18-20 | crafteo: herrería 75 |
| 30 | Cuerpo | Armadura de Placas Completa +1 (390) | 40-44 | crafteo: herrería 75 |
| 30 | Cabeza | Casco Pretoriano (990) | 28-32 | crafteo: herrería 87 |
| 30 | Escudo | Escudo de León (658) | 15-15 | crafteo: herrería 75 |
| 30 | Arma | Hacha de Plata (1243) | 18-23 | crafteo: herrería 70 |
| 30 | Cuerpo (bajos) | Armadura Bruñida (Bajos) (500) | 40-45 | crafteo: herrería 75 |
| 32 | Arma | Sica de Fuego (904) | 18-25 | crafteo: herrería 83 |
| 34 | Cuerpo | Armadura de Placas Completa +2 (391) | 45-48 | crafteo: herrería 80 |
| 34 | Escudo | Escudo de León +1 (1100) | 16-16 | crafteo: herrería 80 |
| 34 | Cuerpo (bajos) | Armadura de Placas Completa +2 (Bajos) (393) | 45-48 | crafteo: herrería 80 |
| 35 | Arma | Espada de Lazurt +1 (747) | 19-25 | crafteo: herrería 95 |
| 36 | Cabeza | Casco Dorado (661) | 35-40 | crafteo: herrería 87 |
| 38 | Cuerpo | Armadura Completa Murex (496) | 47-50 | crafteo: herrería 80 |
| 38 | Escudo | Escudo Mediano (1268) | 18-18 | crafteo: herrería 85 |
| 40 | Cuerpo | Armadura de Dragón Rojo (481) | 50-50 | crafteo: herrería 83 |
| 40 | Cabeza | Casco Nórdico (1266) | 37-42 | crafteo: herrería 87 |
| 40 | Cuerpo (bajos) | Armadura de Dragón Rojo (Bajos) (483) | 50-50 | crafteo: herrería 83 |
| 41 | Cuerpo | Armadura de Dragón Verde (1214) | 50-53 | crafteo: herrería 85 |
| 41 | Cuerpo (bajos) | Armadura de Dragón Verde (Bajos) (1215) | 50-53 | crafteo: herrería 85 |
| 42 | Cuerpo | Cotas de Bandas Ocre (485) | 50-54 | crafteo: herrería 87 |
| 42 | Cabeza | Casco Legendario (1276) | 40-40 | crafteo: herrería 90 |
| 42 | Escudo | Escudo Dual (1267) | 20-20 | crafteo: herrería 90 |
| 44 | Cuerpo | Armadura Escarlata (495) | 50-57 | crafteo: herrería 93 |
| 44 | Escudo | Escudo de Torre (1003) | 22-22 | crafteo: herrería 95 |
| 44 | Cuerpo (bajos) | Armadura de Esmeraldas (Bajos) (901) | 50-57 | crafteo: herrería 93 |
| 45 | Cuerpo | Armadura de Dragón Negro (1217) | 50-58 | crafteo: herrería 95 |
| 45 | Cabeza | Casco Bifurcado (1078) | 40-45 | crafteo: herrería 95 |
| 45 | Arma | Harbinger Kin (668) | 25-26 | crafteo: herrería 100 |
| 45 | Cuerpo (bajos) | Armadura de Dragón Negro (Bajos) (1218) | 50-58 | crafteo: herrería 95 |
| 46 | Cuerpo | Armadura de Dragón Blanco (876) | 52-58 | crafteo: herrería 97 |
| 46 | Cuerpo (bajos) | Armadura de Dragón Blanco (Bajos) (878) | 52-58 | crafteo: herrería 97 |
| 50 | Cuerpo | Armadura Legendaria (1211) | 54-60 | crafteo: herrería 100 |
| 50 | Cabeza | Casco Vikingo (1079) | 45-50 | crafteo: herrería 100 |
| 50 | Escudo | Escudo de Torre +1 (1002) | 23-23 | crafteo: herrería 100 |
| 50 | Cuerpo (bajos) | Armadura Legendaria (Bajos) (1212) | 54-60 | crafteo: herrería 100 |

#### Paladín

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda: herrero de armaduras (todas) |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda: carpintero (todas) |
| 1 | Arma | Espada Larga (2) | 4-8 | tienda: herrero de armas (todas) |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda: herrero de armaduras (todas) |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda: carpintero (todas) |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo: herrería 60 |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda: herrero de armaduras (todas) |
| 6 | Cabeza | Casco de Campeón (132) | 5-10 | tienda: herrero de armaduras (todas) |
| 6 | Escudo | Escudo de Hierro (128) | 7-7 | tienda: vendedor general (todas) |
| 6 | Arma | Sable (125) | 4-10 | tienda: herrero de armas (todas) |
| 8 | Cuerpo | Cota de Mallas (359) | 15-20 | tienda: herrero de armaduras (todas) |
| 8 | Cuerpo (bajos) | Cota de Mallas (Bajos) (1022) | 15-20 | tienda: herrero de armaduras (todas) |
| 9 | Arma | Cimitarra (399) | 6-14 | tienda: herrero de armas (todas) |
| 10 | Cuerpo | Armadura de Cazador (360) | 20-25 | tienda: herrero de armaduras (todas) |
| 10 | Arma | Alabarda (126) | 8-16 | tienda: herrero de armas (todas) |
| 10 | Cuerpo (bajos) | Armadura de Cazador (Bajos) (1005) | 20-25 | tienda: herrero de armaduras (todas) |
| 12 | Cabeza | Almete de Hierro (131) | 10-15 | tienda: herrero de armaduras (todas) |
| 12 | Escudo | Escudo de Hierro +1 (996) | 7-9 | tienda: vendedor general (todas) |
| 12 | Arma | Hacha de Dos Filos (129) | 8-20 | tienda: herrero de armas (todas) |
| 15 | Cuerpo | Cota de Mallas +1 (1271) | 25-25 | tienda: herrero de armaduras (todas) |
| 15 | Arma | Martillo de Piedra (401) | 12-17 | tienda: herrero de armas (todas) |
| 16 | Arma | Hacha de Dos Filos +1 (1080) | 11-21 | tienda: herrero de armas (todas) |
| 18 | Cabeza | Celada (405) | 15-20 | tienda: herrero de armaduras (todas) |
| 18 | Escudo | Escudo de Hierro +2 (1000) | 8-10 | tienda: vendedor general (todas) |
| 20 | Cuerpo | Ropaje Reforzado (484) | 26-30 | tienda: herrero de armaduras (todas) |
| 20 | Arma | Martillo de Guerra (1144) | 15-19 | tienda: herrero de armas (todas) |
| 24 | Cabeza | Celada Bárbara (1277) | 20-25 | tienda: herrero de armaduras (todas) |
| 24 | Escudo | Escudo Imperial (133) | 10-12 | tienda: vendedor general (todas) |
| 25 | Cuerpo | Armadura de Placas Completa (195) | 31-35 | tienda: herrero de armaduras (todas) |
| 25 | Arma | Spatha (569) | 16-19 | tienda: herrero de armas (todas) |
| 25 | Cuerpo (bajos) | Armadura de Placas Completa (Bajos) (243) | 31-35 | tienda: herrero de armaduras (todas) |
| 28 | Arma | Hacha de Plata Ligera (1245) | 18-20 | crafteo: herrería 75 |
| 30 | Cuerpo | Armadura de Placas Completa +1 (390) | 40-44 | crafteo: herrería 75 |
| 30 | Cabeza | Casco Pretoriano (990) | 28-32 | crafteo: herrería 87 |
| 30 | Escudo | Escudo de León (658) | 15-15 | crafteo: herrería 75 |
| 30 | Arma | Hacha de Plata (1243) | 18-23 | crafteo: herrería 70 |
| 30 | Cuerpo (bajos) | Armadura Bruñida (Bajos) (500) | 40-45 | crafteo: herrería 75 |
| 32 | Arma | Sica de Fuego (904) | 18-25 | crafteo: herrería 83 |
| 34 | Cuerpo | Armadura de Placas Completa +2 (391) | 45-48 | crafteo: herrería 80 |
| 34 | Escudo | Escudo de León +1 (1100) | 16-16 | crafteo: herrería 80 |
| 34 | Cuerpo (bajos) | Armadura de Placas Completa +2 (Bajos) (393) | 45-48 | crafteo: herrería 80 |
| 35 | Arma | Espada de Lazurt +1 (747) | 19-25 | crafteo: herrería 95 |
| 36 | Cabeza | Casco Dorado (661) | 35-40 | crafteo: herrería 87 |
| 38 | Cuerpo | Armadura Completa Murex (496) | 47-50 | crafteo: herrería 80 |
| 38 | Escudo | Escudo Mediano (1268) | 18-18 | crafteo: herrería 85 |
| 40 | Cuerpo | Armadura de Dragón Rojo (481) | 50-50 | crafteo: herrería 83 |
| 40 | Cabeza | Casco Nórdico (1266) | 37-42 | crafteo: herrería 87 |
| 40 | Cuerpo (bajos) | Armadura de Dragón Rojo (Bajos) (483) | 50-50 | crafteo: herrería 83 |
| 41 | Cuerpo | Armadura de Dragón Verde (1214) | 50-53 | crafteo: herrería 85 |
| 41 | Cuerpo (bajos) | Armadura de Dragón Verde (Bajos) (1215) | 50-53 | crafteo: herrería 85 |
| 42 | Cuerpo | Cotas de Bandas Ocre (485) | 50-54 | crafteo: herrería 87 |
| 42 | Cabeza | Casco Legendario (1276) | 40-40 | crafteo: herrería 90 |
| 42 | Escudo | Escudo Dual (1267) | 20-20 | crafteo: herrería 90 |
| 44 | Cuerpo | Armadura Escarlata (495) | 50-57 | crafteo: herrería 93 |
| 44 | Escudo | Escudo de Torre (1003) | 22-22 | crafteo: herrería 95 |
| 44 | Cuerpo (bajos) | Armadura de Esmeraldas (Bajos) (901) | 50-57 | crafteo: herrería 93 |
| 45 | Cuerpo | Armadura de Dragón Negro (1217) | 50-58 | crafteo: herrería 95 |
| 45 | Cabeza | Casco Bifurcado (1078) | 40-45 | crafteo: herrería 95 |
| 45 | Cuerpo (bajos) | Armadura de Dragón Negro (Bajos) (1218) | 50-58 | crafteo: herrería 95 |
| 46 | Cuerpo | Armadura de Dragón Blanco (876) | 52-58 | crafteo: herrería 97 |
| 46 | Cuerpo (bajos) | Armadura de Dragón Blanco (Bajos) (878) | 52-58 | crafteo: herrería 97 |
| 50 | Cuerpo | Armadura Legendaria (1211) | 54-60 | crafteo: herrería 100 |
| 50 | Cabeza | Casco Vikingo (1079) | 45-50 | crafteo: herrería 100 |
| 50 | Escudo | Escudo de Torre +1 (1002) | 23-23 | crafteo: herrería 100 |
| 50 | Cuerpo (bajos) | Armadura Legendaria (Bajos) (1212) | 54-60 | crafteo: herrería 100 |

#### Gladiador

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda: herrero de armaduras (todas) |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda: carpintero (todas) |
| 1 | Arma | Espada Larga (2) | 4-8 | tienda: herrero de armas (todas) |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda: herrero de armaduras (todas) |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda: carpintero (todas) |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo: herrería 60 |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda: herrero de armaduras (todas) |
| 6 | Cabeza | Casco de Campeón (132) | 5-10 | tienda: herrero de armaduras (todas) |
| 6 | Escudo | Escudo de Hierro (128) | 7-7 | tienda: vendedor general (todas) |
| 6 | Arma | Sable (125) | 4-10 | tienda: herrero de armas (todas) |
| 8 | Cuerpo | Cota de Mallas (359) | 15-20 | tienda: herrero de armaduras (todas) |
| 8 | Cuerpo (bajos) | Cota de Mallas (Bajos) (1022) | 15-20 | tienda: herrero de armaduras (todas) |
| 9 | Arma | Cimitarra (399) | 6-14 | tienda: herrero de armas (todas) |
| 10 | Cuerpo | Armadura de Cazador (360) | 20-25 | tienda: herrero de armaduras (todas) |
| 10 | Cuerpo (bajos) | Armadura de Cazador (Bajos) (1005) | 20-25 | tienda: herrero de armaduras (todas) |
| 12 | Cabeza | Almete de Hierro (131) | 10-15 | tienda: herrero de armaduras (todas) |
| 12 | Escudo | Escudo de Hierro +1 (996) | 7-9 | tienda: vendedor general (todas) |
| 12 | Arma | Hacha de Dos Filos (129) | 8-20 | tienda: herrero de armas (todas) |
| 15 | Cuerpo | Cota de Mallas +1 (1271) | 25-25 | tienda: herrero de armaduras (todas) |
| 16 | Arma | Hacha de Dos Filos +1 (1080) | 11-21 | tienda: herrero de armas (todas) |
| 18 | Cabeza | Celada (405) | 15-20 | tienda: herrero de armaduras (todas) |
| 18 | Escudo | Escudo de Hierro +2 (1000) | 8-10 | tienda: vendedor general (todas) |
| 20 | Cuerpo | Ropaje Reforzado (484) | 26-30 | tienda: herrero de armaduras (todas) |
| 20 | Arma | Martillo de Guerra (1144) | 15-19 | tienda: herrero de armas (todas) |
| 24 | Cabeza | Celada Bárbara (1277) | 20-25 | tienda: herrero de armaduras (todas) |
| 24 | Escudo | Escudo Imperial (133) | 10-12 | tienda: vendedor general (todas) |
| 25 | Cuerpo | Armadura de Placas Completa (195) | 31-35 | tienda: herrero de armaduras (todas) |
| 25 | Arma | Spatha (569) | 16-19 | tienda: herrero de armas (todas) |
| 25 | Cuerpo (bajos) | Armadura de Placas Completa (Bajos) (243) | 31-35 | tienda: herrero de armaduras (todas) |
| 30 | Cuerpo | Armadura de Placas Completa +1 (390) | 40-44 | crafteo: herrería 75 |
| 30 | Cabeza | Casco Pretoriano (990) | 28-32 | crafteo: herrería 87 |
| 30 | Escudo | Escudo de León (658) | 15-15 | crafteo: herrería 75 |
| 30 | Arma | Hacha de Plata (1243) | 18-23 | crafteo: herrería 70 |
| 30 | Cuerpo (bajos) | Armadura Bruñida (Bajos) (500) | 40-45 | crafteo: herrería 75 |
| 34 | Cuerpo | Armadura de Placas Completa +2 (391) | 45-48 | crafteo: herrería 80 |
| 34 | Escudo | Escudo de León +1 (1100) | 16-16 | crafteo: herrería 80 |
| 34 | Cuerpo (bajos) | Armadura de Placas Completa +2 (Bajos) (393) | 45-48 | crafteo: herrería 80 |
| 35 | Arma | Hacha Saramiana (1244) | 19-24 | crafteo: herrería 90 |
| 36 | Cabeza | Casco Dorado (661) | 35-40 | crafteo: herrería 87 |
| 38 | Cuerpo | Armadura Completa Murex (496) | 47-50 | crafteo: herrería 80 |
| 38 | Escudo | Escudo Mediano (1268) | 18-18 | crafteo: herrería 85 |
| 40 | Cuerpo | Armadura de Dragón Rojo (481) | 50-50 | crafteo: herrería 83 |
| 40 | Cabeza | Casco Nórdico (1266) | 37-42 | crafteo: herrería 87 |
| 40 | Cuerpo (bajos) | Armadura de Dragón Rojo (Bajos) (483) | 50-50 | crafteo: herrería 83 |
| 41 | Cuerpo | Armadura de Dragón Verde (1214) | 50-53 | crafteo: herrería 85 |
| 41 | Cuerpo (bajos) | Armadura de Dragón Verde (Bajos) (1215) | 50-53 | crafteo: herrería 85 |
| 42 | Cuerpo | Cotas de Bandas Ocre (485) | 50-54 | crafteo: herrería 87 |
| 42 | Cabeza | Casco Legendario (1276) | 40-40 | crafteo: herrería 90 |
| 42 | Escudo | Escudo Dual (1267) | 20-20 | crafteo: herrería 90 |
| 44 | Cuerpo | Armadura Escarlata (495) | 50-57 | crafteo: herrería 93 |
| 44 | Escudo | Escudo de Torre (1003) | 22-22 | crafteo: herrería 95 |
| 44 | Cuerpo (bajos) | Armadura de Esmeraldas (Bajos) (901) | 50-57 | crafteo: herrería 93 |
| 45 | Cuerpo | Armadura de Dragón Negro (1217) | 50-58 | crafteo: herrería 95 |
| 45 | Cabeza | Casco Bifurcado (1078) | 40-45 | crafteo: herrería 95 |
| 45 | Cuerpo (bajos) | Armadura de Dragón Negro (Bajos) (1218) | 50-58 | crafteo: herrería 95 |
| 46 | Cuerpo | Armadura de Dragón Blanco (876) | 52-58 | crafteo: herrería 97 |
| 46 | Cuerpo (bajos) | Armadura de Dragón Blanco (Bajos) (878) | 52-58 | crafteo: herrería 97 |
| 50 | Cuerpo | Armadura Legendaria (1211) | 54-60 | crafteo: herrería 100 |
| 50 | Cabeza | Casco Vikingo (1079) | 45-50 | crafteo: herrería 100 |
| 50 | Escudo | Escudo de Torre +1 (1002) | 23-23 | crafteo: herrería 100 |
| 50 | Cuerpo (bajos) | Armadura Legendaria (Bajos) (1212) | 54-60 | crafteo: herrería 100 |

#### Cazador

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda: herrero de armaduras (todas) |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda: carpintero (todas) |
| 1 | Arma | Arco Simple Reforzado (1001) | 7-10 | tienda: carpintero (todas) |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda: herrero de armaduras (todas) |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda: carpintero (todas) |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo: herrería 60 |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda: herrero de armaduras (todas) |
| 6 | Cabeza | Casco de Campeón (132) | 5-10 | tienda: herrero de armaduras (todas) |
| 6 | Escudo | Escudo de Hierro (128) | 7-7 | tienda: vendedor general (todas) |
| 6 | Arma | Arco Compuesto (479) | 9-12 | tienda: carpintero (todas) |
| 8 | Cuerpo | Cota de Mallas (359) | 15-20 | tienda: herrero de armaduras (todas) |
| 8 | Cuerpo (bajos) | Cota de Mallas (Bajos) (1022) | 15-20 | tienda: herrero de armaduras (todas) |
| 10 | Cuerpo | Armadura de Cazador (360) | 20-25 | tienda: herrero de armaduras (todas) |
| 10 | Arma | Ballesta (749) | 10-14 | tienda: carpintero (todas) |
| 10 | Cuerpo (bajos) | Armadura de Cazador (Bajos) (1005) | 20-25 | tienda: herrero de armaduras (todas) |
| 12 | Cabeza | Almete de Hierro (131) | 10-15 | tienda: herrero de armaduras (todas) |
| 12 | Escudo | Escudo de Hierro +1 (996) | 7-9 | tienda: vendedor general (todas) |
| 15 | Cuerpo | Cota de Mallas +1 (1271) | 25-25 | tienda: herrero de armaduras (todas) |
| 16 | Arma | Arco Reforzado (709) | 11-16 | tienda: carpintero (todas) |
| 18 | Cabeza | Celada (405) | 15-20 | tienda: herrero de armaduras (todas) |
| 18 | Escudo | Escudo de Hierro +2 (1000) | 8-10 | tienda: vendedor general (todas) |
| 20 | Cuerpo | Ropaje Reforzado (484) | 26-30 | tienda: herrero de armaduras (todas) |
| 22 | Arma | Arco de Cazador (478) | 12-18 | tienda: carpintero (todas) |
| 24 | Cabeza | Celada Bárbara (1277) | 20-25 | tienda: herrero de armaduras (todas) |
| 24 | Escudo | Escudo Imperial (133) | 10-12 | tienda: vendedor general (todas) |
| 25 | Cuerpo | Armadura de Placas Completa (195) | 31-35 | tienda: herrero de armaduras (todas) |
| 25 | Cuerpo (bajos) | Armadura de Placas Completa (Bajos) (243) | 31-35 | tienda: herrero de armaduras (todas) |
| 28 | Arma | Arco Élfico (899) | 14-19 | tienda: carpintero (todas) |
| 30 | Cuerpo | Armadura de Placas Completa +1 (390) | 40-44 | crafteo: herrería 75 |
| 30 | Cabeza | Casco Pretoriano (990) | 28-32 | crafteo: herrería 87 |
| 30 | Escudo | Escudo de León (658) | 15-15 | crafteo: herrería 75 |
| 30 | Cuerpo (bajos) | Armadura Bruñida (Bajos) (500) | 40-45 | crafteo: herrería 75 |
| 34 | Cuerpo | Armadura de Placas Completa +2 (391) | 45-48 | crafteo: herrería 80 |
| 34 | Escudo | Escudo de León +1 (1100) | 16-16 | crafteo: herrería 80 |
| 34 | Arma | Arco Largo (1612) | 15-21 | tienda: carpintero (todas) |
| 34 | Cuerpo (bajos) | Armadura de Placas Completa +2 (Bajos) (393) | 45-48 | crafteo: herrería 80 |
| 36 | Cabeza | Casco Dorado (661) | 35-40 | crafteo: herrería 87 |
| 38 | Cuerpo | Armadura Completa Murex (496) | 47-50 | crafteo: herrería 80 |
| 38 | Escudo | Escudo Mediano (1268) | 18-18 | crafteo: herrería 85 |
| 40 | Cuerpo | Armadura de Dragón Rojo (481) | 50-50 | crafteo: herrería 83 |
| 40 | Cabeza | Casco Nórdico (1266) | 37-42 | crafteo: herrería 87 |
| 40 | Arma | Arco de Guerra (1613) | 16-23 | tienda: carpintero (todas) |
| 40 | Cuerpo (bajos) | Armadura de Dragón Rojo (Bajos) (483) | 50-50 | crafteo: herrería 83 |
| 41 | Cuerpo | Armadura de Dragón Verde (1214) | 50-53 | crafteo: herrería 85 |
| 41 | Cuerpo (bajos) | Armadura de Dragón Verde (Bajos) (1215) | 50-53 | crafteo: herrería 85 |
| 42 | Cuerpo | Cotas de Bandas Ocre (485) | 50-54 | crafteo: herrería 87 |
| 42 | Cabeza | Casco Legendario (1276) | 40-40 | crafteo: herrería 90 |
| 42 | Escudo | Escudo Dual (1267) | 20-20 | crafteo: herrería 90 |
| 44 | Cuerpo | Armadura Escarlata (495) | 50-57 | crafteo: herrería 93 |
| 44 | Cuerpo (bajos) | Armadura de Esmeraldas (Bajos) (901) | 50-57 | crafteo: herrería 93 |
| 45 | Cuerpo | Armadura de Dragón Negro (1217) | 50-58 | crafteo: herrería 95 |
| 45 | Cabeza | Casco Bifurcado (1078) | 40-45 | crafteo: herrería 95 |
| 45 | Arma | Arco Cazademonios (666) | 20-60 | crafteo: carpintería 100 |
| 45 | Cuerpo (bajos) | Armadura de Dragón Negro (Bajos) (1218) | 50-58 | crafteo: herrería 95 |
| 46 | Cuerpo | Armadura de Dragón Blanco (876) | 52-58 | crafteo: herrería 97 |
| 46 | Cuerpo (bajos) | Armadura de Dragón Blanco (Bajos) (878) | 52-58 | crafteo: herrería 97 |
| 50 | Cuerpo | Armadura Legendaria (1211) | 54-60 | crafteo: herrería 100 |
| 50 | Cabeza | Casco Vikingo (1079) | 45-50 | crafteo: herrería 100 |
| 50 | Escudo | Escudo de Torre +1 (1002) | 23-23 | crafteo: herrería 100 |
| 50 | Cuerpo (bajos) | Armadura Legendaria (Bajos) (1212) | 54-60 | crafteo: herrería 100 |

#### Mercenario

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda: herrero de armaduras (todas) |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda: carpintero (todas) |
| 1 | Arma | Espada Larga (2) | 4-8 | tienda: herrero de armas (todas) |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda: herrero de armaduras (todas) |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda: carpintero (todas) |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo: herrería 60 |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda: herrero de armaduras (todas) |
| 6 | Cabeza | Casco de Campeón (132) | 5-10 | tienda: herrero de armaduras (todas) |
| 6 | Escudo | Escudo de Hierro (128) | 7-7 | tienda: vendedor general (todas) |
| 6 | Arma | Sable (125) | 4-10 | tienda: herrero de armas (todas) |
| 8 | Cuerpo | Cota de Mallas (359) | 15-20 | tienda: herrero de armaduras (todas) |
| 8 | Cuerpo (bajos) | Cota de Mallas (Bajos) (1022) | 15-20 | tienda: herrero de armaduras (todas) |
| 9 | Arma | Cimitarra (399) | 6-14 | tienda: herrero de armas (todas) |
| 10 | Cuerpo | Armadura de Cazador (360) | 20-25 | tienda: herrero de armaduras (todas) |
| 10 | Arma | Alabarda (126) | 8-16 | tienda: herrero de armas (todas) |
| 10 | Cuerpo (bajos) | Armadura de Cazador (Bajos) (1005) | 20-25 | tienda: herrero de armaduras (todas) |
| 12 | Cabeza | Almete de Hierro (131) | 10-15 | tienda: herrero de armaduras (todas) |
| 12 | Escudo | Escudo de Hierro +1 (996) | 7-9 | tienda: vendedor general (todas) |
| 12 | Arma | Hacha de Dos Filos (129) | 8-20 | tienda: herrero de armas (todas) |
| 15 | Cuerpo | Cota de Mallas +1 (1271) | 25-25 | tienda: herrero de armaduras (todas) |
| 15 | Arma | Martillo de Piedra (401) | 12-17 | tienda: herrero de armas (todas) |
| 16 | Arma | Hacha de Dos Filos +1 (1080) | 11-21 | tienda: herrero de armas (todas) |
| 18 | Cabeza | Celada (405) | 15-20 | tienda: herrero de armaduras (todas) |
| 18 | Escudo | Escudo de Hierro +2 (1000) | 8-10 | tienda: vendedor general (todas) |
| 20 | Cuerpo | Ropaje Reforzado (484) | 26-30 | tienda: herrero de armaduras (todas) |
| 20 | Arma | Martillo de Guerra (1144) | 15-19 | tienda: herrero de armas (todas) |
| 24 | Cabeza | Celada Bárbara (1277) | 20-25 | tienda: herrero de armaduras (todas) |
| 24 | Escudo | Escudo Imperial (133) | 10-12 | tienda: vendedor general (todas) |
| 25 | Cuerpo | Armadura de Placas Completa (195) | 31-35 | tienda: herrero de armaduras (todas) |
| 25 | Arma | Spatha (569) | 16-19 | tienda: herrero de armas (todas) |
| 25 | Cuerpo (bajos) | Armadura de Placas Completa (Bajos) (243) | 31-35 | tienda: herrero de armaduras (todas) |
| 28 | Arma | Hacha de Plata Ligera (1245) | 18-20 | crafteo: herrería 75 |
| 30 | Cuerpo | Armadura de Placas Completa +1 (390) | 40-44 | crafteo: herrería 75 |
| 30 | Cabeza | Casco Pretoriano (990) | 28-32 | crafteo: herrería 87 |
| 30 | Escudo | Escudo de León (658) | 15-15 | crafteo: herrería 75 |
| 30 | Arma | Hacha de Plata (1243) | 18-23 | crafteo: herrería 70 |
| 30 | Cuerpo (bajos) | Armadura Bruñida (Bajos) (500) | 40-45 | crafteo: herrería 75 |
| 34 | Cuerpo | Armadura de Placas Completa +2 (391) | 45-48 | crafteo: herrería 80 |
| 34 | Escudo | Escudo de León +1 (1100) | 16-16 | crafteo: herrería 80 |
| 34 | Cuerpo (bajos) | Armadura de Placas Completa +2 (Bajos) (393) | 45-48 | crafteo: herrería 80 |
| 35 | Arma | Hacha Saramiana (1244) | 19-24 | crafteo: herrería 90 |
| 36 | Cabeza | Casco Dorado (661) | 35-40 | crafteo: herrería 87 |
| 38 | Cuerpo | Armadura Completa Murex (496) | 47-50 | crafteo: herrería 80 |
| 38 | Escudo | Escudo Mediano (1268) | 18-18 | crafteo: herrería 85 |
| 40 | Cuerpo | Armadura de Dragón Rojo (481) | 50-50 | crafteo: herrería 83 |
| 40 | Cabeza | Casco Nórdico (1266) | 37-42 | crafteo: herrería 87 |
| 40 | Arma | Espada Saramiana (1257) | 20-23 | crafteo: herrería 97 |
| 40 | Cuerpo (bajos) | Armadura de Dragón Rojo (Bajos) (483) | 50-50 | crafteo: herrería 83 |
| 41 | Cuerpo | Armadura de Dragón Verde (1214) | 50-53 | crafteo: herrería 85 |
| 41 | Cuerpo (bajos) | Armadura de Dragón Verde (Bajos) (1215) | 50-53 | crafteo: herrería 85 |
| 42 | Cuerpo | Cotas de Bandas Ocre (485) | 50-54 | crafteo: herrería 87 |
| 42 | Cabeza | Casco Legendario (1276) | 40-40 | crafteo: herrería 90 |
| 42 | Escudo | Escudo Dual (1267) | 20-20 | crafteo: herrería 90 |
| 44 | Cuerpo | Armadura Escarlata (495) | 50-57 | crafteo: herrería 93 |
| 44 | Escudo | Escudo de Torre (1003) | 22-22 | crafteo: herrería 95 |
| 44 | Cuerpo (bajos) | Armadura de Esmeraldas (Bajos) (901) | 50-57 | crafteo: herrería 93 |
| 45 | Cuerpo | Armadura de Dragón Negro (1217) | 50-58 | crafteo: herrería 95 |
| 45 | Cabeza | Casco Bifurcado (1078) | 40-45 | crafteo: herrería 95 |
| 45 | Cuerpo (bajos) | Armadura de Dragón Negro (Bajos) (1218) | 50-58 | crafteo: herrería 95 |
| 46 | Cuerpo | Armadura de Dragón Blanco (876) | 52-58 | crafteo: herrería 97 |
| 46 | Cuerpo (bajos) | Armadura de Dragón Blanco (Bajos) (878) | 52-58 | crafteo: herrería 97 |
| 50 | Cuerpo | Armadura Legendaria (1211) | 54-60 | crafteo: herrería 100 |
| 50 | Cabeza | Casco Vikingo (1079) | 45-50 | crafteo: herrería 100 |
| 50 | Escudo | Escudo de Torre +1 (1002) | 23-23 | crafteo: herrería 100 |
| 50 | Cuerpo (bajos) | Armadura Legendaria (Bajos) (1212) | 54-60 | crafteo: herrería 100 |

#### Pescador

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda: herrero de armaduras (todas) |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda: carpintero (todas) |
| 1 | Arma | Espada Larga (2) | 4-8 | tienda: herrero de armas (todas) |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda: herrero de armaduras (todas) |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda: carpintero (todas) |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo: herrería 60 |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda: herrero de armaduras (todas) |
| 10 | Cuerpo | Armadura de Cazador (360) | 20-25 | tienda: herrero de armaduras (todas) |
| 10 | Cuerpo (bajos) | Armadura de Cazador (Bajos) (1005) | 20-25 | tienda: herrero de armaduras (todas) |
| 12 | Arma | Daga +4 (367) | 5-7 | tienda: herrero de armas (todas) |
| 18 | Arma | Daga +5 (746) | 6-8 | tienda: herrero de armas (todas) |
| 24 | Arma | Espada Corta +1 (743) | 6-11 | tienda: herrero de armas (todas) |
| 25 | Cuerpo | Pantalones Arabicos (182) | 30-34 | tienda: vendedor general (todas) |
| 25 | Escudo | Escudo Arcano (1358) | 7-7 | crafteo: herrería 100 |
| 30 | Cuerpo | Pantalones Arabicos Rojos (302) | 33-36 | tienda: vendedor general (todas) |
| 30 | Arma | Daga Ígnea (1261) | 12-17 | crafteo: herrería 90 |
| 45 | Arma | Daga Infernal (740) | 14-19 | crafteo: herrería 100 |

#### Herrero

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda: herrero de armaduras (todas) |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda: carpintero (todas) |
| 1 | Arma | Espada Larga (2) | 4-8 | tienda: herrero de armas (todas) |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda: herrero de armaduras (todas) |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda: carpintero (todas) |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo: herrería 60 |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda: herrero de armaduras (todas) |
| 6 | Cabeza | Casco de Campeón (132) | 5-10 | tienda: herrero de armaduras (todas) |
| 6 | Escudo | Escudo de Hierro (128) | 7-7 | tienda: vendedor general (todas) |
| 6 | Arma | Sable (125) | 4-10 | tienda: herrero de armas (todas) |
| 8 | Cuerpo | Cota de Mallas (359) | 15-20 | tienda: herrero de armaduras (todas) |
| 8 | Cuerpo (bajos) | Cota de Mallas (Bajos) (1022) | 15-20 | tienda: herrero de armaduras (todas) |
| 9 | Arma | Cimitarra (399) | 6-14 | tienda: herrero de armas (todas) |
| 10 | Cuerpo | Armadura de Cazador (360) | 20-25 | tienda: herrero de armaduras (todas) |
| 10 | Arma | Alabarda (126) | 8-16 | tienda: herrero de armas (todas) |
| 10 | Cuerpo (bajos) | Armadura de Cazador (Bajos) (1005) | 20-25 | tienda: herrero de armaduras (todas) |
| 12 | Cabeza | Almete de Hierro (131) | 10-15 | tienda: herrero de armaduras (todas) |
| 12 | Escudo | Escudo de Hierro +1 (996) | 7-9 | tienda: vendedor general (todas) |
| 12 | Arma | Hacha de Dos Filos (129) | 8-20 | tienda: herrero de armas (todas) |
| 15 | Cuerpo | Cota de Mallas +1 (1271) | 25-25 | tienda: herrero de armaduras (todas) |
| 15 | Arma | Martillo de Piedra (401) | 12-17 | tienda: herrero de armas (todas) |
| 16 | Arma | Hacha de Dos Filos +1 (1080) | 11-21 | tienda: herrero de armas (todas) |
| 18 | Cabeza | Celada (405) | 15-20 | tienda: herrero de armaduras (todas) |
| 18 | Escudo | Escudo de Hierro +2 (1000) | 8-10 | tienda: vendedor general (todas) |
| 20 | Cuerpo | Ropaje Reforzado (484) | 26-30 | tienda: herrero de armaduras (todas) |
| 20 | Arma | Martillo de Guerra (1144) | 15-19 | tienda: herrero de armas (todas) |
| 24 | Cabeza | Celada Bárbara (1277) | 20-25 | tienda: herrero de armaduras (todas) |
| 24 | Escudo | Escudo Imperial (133) | 10-12 | tienda: vendedor general (todas) |
| 25 | Cuerpo | Armadura de Placas Completa (195) | 31-35 | tienda: herrero de armaduras (todas) |
| 25 | Arma | Spatha (569) | 16-19 | tienda: herrero de armas (todas) |
| 25 | Cuerpo (bajos) | Armadura de Placas Completa (Bajos) (243) | 31-35 | tienda: herrero de armaduras (todas) |
| 28 | Arma | Hacha de Plata Ligera (1245) | 18-20 | crafteo: herrería 75 |
| 30 | Cuerpo | Armadura de Placas Completa +1 (390) | 40-44 | crafteo: herrería 75 |
| 30 | Cabeza | Casco Pretoriano (990) | 28-32 | crafteo: herrería 87 |
| 30 | Escudo | Escudo de León (658) | 15-15 | crafteo: herrería 75 |
| 30 | Arma | Hacha de Plata (1243) | 18-23 | crafteo: herrería 70 |
| 30 | Cuerpo (bajos) | Armadura de Placas Completa +1 (Bajos) (392) | 40-44 | crafteo: herrería 75 |
| 32 | Arma | Sica de Fuego (904) | 18-25 | crafteo: herrería 83 |
| 34 | Cuerpo | Armadura de Placas Completa +2 (391) | 45-48 | crafteo: herrería 80 |
| 34 | Escudo | Escudo de León +1 (1100) | 16-16 | crafteo: herrería 80 |
| 34 | Cuerpo (bajos) | Armadura de Placas Completa +2 (Bajos) (393) | 45-48 | crafteo: herrería 80 |
| 35 | Arma | Espada de Lazurt +1 (747) | 19-25 | crafteo: herrería 95 |
| 36 | Cabeza | Casco Dorado (661) | 35-40 | crafteo: herrería 87 |
| 38 | Escudo | Escudo Mediano (1268) | 18-18 | crafteo: herrería 85 |
| 40 | Cabeza | Casco Nórdico (1266) | 37-42 | crafteo: herrería 87 |
| 42 | Cabeza | Casco Legendario (1276) | 40-40 | crafteo: herrería 90 |
| 42 | Escudo | Escudo Dual (1267) | 20-20 | crafteo: herrería 90 |
| 44 | Escudo | Escudo de Torre (1003) | 22-22 | crafteo: herrería 95 |
| 45 | Cabeza | Casco Bifurcado (1078) | 40-45 | crafteo: herrería 95 |
| 50 | Escudo | Escudo de Torre +1 (1002) | 23-23 | crafteo: herrería 100 |

#### Leñador

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda: herrero de armaduras (todas) |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda: carpintero (todas) |
| 1 | Arma | Espada Larga (2) | 4-8 | tienda: herrero de armas (todas) |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda: herrero de armaduras (todas) |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda: carpintero (todas) |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo: herrería 60 |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda: herrero de armaduras (todas) |
| 10 | Cuerpo | Armadura de Cazador (360) | 20-25 | tienda: herrero de armaduras (todas) |
| 10 | Cuerpo (bajos) | Armadura de Cazador (Bajos) (1005) | 20-25 | tienda: herrero de armaduras (todas) |
| 12 | Arma | Hacha de Dos Filos (129) | 8-20 | tienda: herrero de armas (todas) |
| 15 | Arma | Martillo de Piedra (401) | 12-17 | tienda: herrero de armas (todas) |
| 25 | Cuerpo | Pantalones Arabicos (182) | 30-34 | tienda: vendedor general (todas) |
| 25 | Escudo | Escudo Arcano (1358) | 7-7 | crafteo: herrería 100 |
| 30 | Cuerpo | Pantalones Arabicos Rojos (302) | 33-36 | tienda: vendedor general (todas) |
| 45 | Arma | Daga Infernal (740) | 14-19 | crafteo: herrería 100 |

#### Minero

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda: herrero de armaduras (todas) |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda: carpintero (todas) |
| 1 | Arma | Espada Larga (2) | 4-8 | tienda: herrero de armas (todas) |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda: herrero de armaduras (todas) |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda: carpintero (todas) |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo: herrería 60 |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda: herrero de armaduras (todas) |
| 6 | Escudo | Escudo de Hierro (128) | 7-7 | tienda: vendedor general (todas) |
| 10 | Cuerpo | Armadura de Cazador (360) | 20-25 | tienda: herrero de armaduras (todas) |
| 10 | Cuerpo (bajos) | Armadura de Cazador (Bajos) (1005) | 20-25 | tienda: herrero de armaduras (todas) |
| 12 | Escudo | Escudo de Hierro +1 (996) | 7-9 | tienda: vendedor general (todas) |
| 12 | Arma | Hacha de Dos Filos (129) | 8-20 | tienda: herrero de armas (todas) |
| 15 | Arma | Martillo de Piedra (401) | 12-17 | tienda: herrero de armas (todas) |
| 18 | Escudo | Escudo de Hierro +2 (1000) | 8-10 | tienda: vendedor general (todas) |
| 25 | Cuerpo | Pantalones Arabicos (182) | 30-34 | tienda: vendedor general (todas) |
| 30 | Cuerpo | Pantalones Arabicos Rojos (302) | 33-36 | tienda: vendedor general (todas) |
| 45 | Arma | Daga Infernal (740) | 14-19 | crafteo: herrería 100 |

#### Carpintero

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Armadura de Cuero (30) | 10-10 | tienda: herrero de armaduras (todas) |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda: carpintero (todas) |
| 1 | Arma | Espada Larga (2) | 4-8 | tienda: herrero de armas (todas) |
| 1 | Cuerpo (bajos) | Armadura de Cuero (Bajos) (1004) | 10-10 | tienda: herrero de armaduras (todas) |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda: carpintero (todas) |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo: herrería 60 |
| 6 | Cuerpo | Armadura de Cuero Endurecido (998) | 15-15 | tienda: herrero de armaduras (todas) |
| 10 | Cuerpo | Armadura de Cazador (360) | 20-25 | tienda: herrero de armaduras (todas) |
| 10 | Cuerpo (bajos) | Armadura de Cazador (Bajos) (1005) | 20-25 | tienda: herrero de armaduras (todas) |
| 12 | Arma | Daga +4 (367) | 5-7 | tienda: herrero de armas (todas) |
| 18 | Arma | Daga +5 (746) | 6-8 | tienda: herrero de armas (todas) |
| 24 | Arma | Espada Corta +1 (743) | 6-11 | tienda: herrero de armas (todas) |
| 25 | Cuerpo | Pantalones Arabicos (182) | 30-34 | tienda: vendedor general (todas) |
| 25 | Escudo | Escudo Arcano (1358) | 7-7 | crafteo: herrería 100 |
| 30 | Cuerpo | Pantalones Arabicos Rojos (302) | 33-36 | tienda: vendedor general (todas) |
| 30 | Arma | Daga Ígnea (1261) | 12-17 | crafteo: herrería 90 |
| 45 | Arma | Daga Infernal (740) | 14-19 | crafteo: herrería 100 |

#### Sastre

| nivel | cambia | objeto | def/daño | fuente |
|---|---|---|---|---|
| 1 | Cuerpo | Túnica de Aprendiz (238) | 5-10 | tienda: sastre (todas) |
| 1 | Escudo | Escudo de Madera (997) | 1-1 | tienda: carpintero (todas) |
| 1 | Arma | Espada Corta (164) | 1-6 | tienda: herrero de armas (todas) |
| 1 | Cuerpo (bajos) | Traje de Novio (Bajos) (236) | 6-6 | tienda: sastre (Tiama) |
| 2 | Escudo | Escudo de Tortuga (404) | 2-2 | tienda: carpintero (todas) |
| 4 | Escudo | Escudo de Tortuga +1 (1007) | 3-3 | crafteo: herrería 60 |
| 6 | Cuerpo | Túnica de Monje (381) | 10-16 | tienda: sastre (todas) |
| 6 | Arma | Daga +3 (366) | 4-6 | tienda: herrero de armas (todas) |
| 6 | Cuerpo (bajos) | Túnica Reforzada (Bajos) (525) | 10-16 | tienda: sastre (todas) |
| 12 | Cuerpo | Túnica Ceremonial (239) | 15-21 | tienda: sastre (todas) |
| 12 | Arma | Daga +4 (367) | 5-7 | tienda: herrero de armas (todas) |
| 16 | Cuerpo | Túnica de las Penumbras (528) | 18-24 | tienda: sastre (todas) |
| 16 | Cuerpo (bajos) | Túnica del Aventurero (Bajos) (1226) | 18-24 | tienda: sastre (todas) |
| 18 | Cabeza | Celada (405) | 15-20 | tienda: herrero de armaduras (todas) |
| 18 | Arma | Daga +5 (746) | 6-8 | tienda: herrero de armas (todas) |
| 20 | Cuerpo | Ropaje Reforzado (484) | 26-30 | tienda: herrero de armaduras (todas) |
| 24 | Arma | Espada Corta +1 (743) | 6-11 | tienda: herrero de armas (todas) |
| 25 | Escudo | Escudo Arcano (1358) | 7-7 | crafteo: herrería 100 |
| 25 | Cuerpo (bajos) | Túnica Celestial (Bajos) (1363) | 24-30 | tienda: sastre (todas) |
| 30 | Cuerpo | Túnica de Absorción Mágica (RM +15) (1090) | 34-37 RM15 | crafteo: sastrería 90 |
| 30 | Arma | Daga Ígnea (1261) | 12-17 | crafteo: herrería 90 |
| 30 | Cuerpo (bajos) | Túnica de Absorción Mágica (RM +15) (Bajos) (1092) | 34-37 RM15 | crafteo: sastrería 90 |
| 40 | Cuerpo | Túnica del Velo Arcano (RM +5) (1091) | 38-42 RM5 | crafteo: sastrería 95 |
| 45 | Arma | Daga Infernal (740) | 14-19 | crafteo: herrería 100 |
| 50 | Cuerpo | Túnica Dorada (519) | 42-46 | crafteo: sastrería 100 |
| 50 | Cuerpo (bajos) | Túnica Dorada (Bajos) (518) | 42-46 | crafteo: sastrería 100 |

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
| 666 | Arco Cazademonios | nivel 32 → 45 |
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
| 1091 | Túnica del Velo Arcano (RM +5) | def 20-20 → 38-42; nivel 24 → 40; sk sastrería 80 → 95; pieles 600/250/40 → 1200/600/500; clases Cle+Mag+Ase+Bar+Dru+Gla+Pal+Caz+Sas+Nig → Cle+Mag+Bar+Dru+Sas+Nig |
| 1092 | Túnica de Absorción Mágica (RM +15) (Bajos) | def 20-25 → 34-37; nivel 35 → 30; sk sastrería 100 → 90; pieles 1200/600/500 → 600/250/40; clases Cle+Mag+Ase+Bar+Dru+Gla+Pal+Caz+Sas+Nig → Cle+Mag+Bar+Dru+Sas+Nig |
| 1093 | Armadura de Placas Dorada (RM +10) | def 30-30 → 46-50; nivel 35 → 45; clases Cle+Gue+Gla+Pal+Caz+Nig → Cle+Gue+Gla+Pal+Caz |
| 1100 | Escudo de León +1 | nivel 30 → 34 |
| 1101 | Armadura de Placas Dorada (RM +10) (Bajos) | def 30-30 → 46-50; nivel 35 → 45; clases Cle+Gue+Gla+Pal+Caz+Nig → Cle+Gue+Gla+Pal+Caz |
| 1139 | Armadura de Cuero de Basilisco (RM +10) | def 10-15 → 42-46; nivel 24 → 45; clases Cle+Gue+Ase+Lad+Bar+Dru+Gla+Pal+Caz+Mer+Nig → Ase+Lad+Bar |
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
- **Espada Matadragones**: se deja como está (arma de premio contra dragones, no de progresión).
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

## Cambios de datos (D-413)

Pedido: "veo muchas cosas hasta level 12-16 y saltan directo al 40". Se usaron objetos que ya
existían (con gráfico) cambiando nivel, defensa/golpe, precio, clases o quién los vende; sólo se
crearon 11 objetos donde ningún existente servía, todos con un gráfico ya existente (apéndice C,
C16–C26). Defensa y golpe = mín–máx.

### `obj.dat`

| obj | objeto | cambio |
|---|---|---|
| 360 / 1005 | Armadura de Cazador (+ Bajos) | también Paladín y Asesino (escalón 10) |
| 1271 | Cota de Mallas +1 | ya no Nigromante (es pesada/liviana) |
| 484 | Ropaje Reforzado | def 26–30, nivel 20, $28.000; también Mercenario, Asesino, Ladrón, Clérigo |
| 195 / 243 | Armadura de Placas Completa (+ Bajos) | def 31–35, nivel 25 (antes 20), $36.000 |
| 135 | Coraza Clerical | def 34–37, nivel 30, $45.000; también Mercenario y Cazador |
| 489 / 1328 | Armadura de Placas Azul (+ Mujer) | nivel 35 (antes 33) |
| 237 / 369 | Armadura de Asesino (+ Bajos) | def 36–40 |
| 182 | Pantalones Arábicos | def 30–34, nivel 25 (antes 35), $30.000; sólo Asesino, Ladrón y trabajadores |
| 302 | Pantalones Arábicos Rojos | def 33–36, nivel 30 (antes 35), $42.000; ídem |
| 381, 525, 526 | Túnica de Monje, Reforzada (Bajos/Bajas) | nivel 6 |
| 239 | Túnica Ceremonial | def 15–21, nivel 12 |
| 528 / 1226 | Túnica de las Penumbras / del Aventurero (Bajos) | def 18–24, nivel 16 |
| 45 | Túnica Infernal | def 22–26, nivel 20 |
| 491 / 1363 | Túnica Celestial (+ Bajos) | def 24–30, nivel 25 |
| 1089 / 524 | Túnica de Nigromante / Arcana (Bajos) | def 27–33 (nivel 30) |
| 1231 | Túnica de Clérigo | def 29–35, nivel 35, $26.000 |
| 1277 | Celada Bárbara | nivel 24, $25.000 |
| 601 | Yelmo | $38.000 |
| 1237, 1239, 1240 | gorros de Aprendiz / Hechicería (Aprendiz, Adepto) | nivel 18, 24 y 30 ($10.000 el Adepto) |
| 996, 1000 | Escudo de Hierro +1 / +2 | def 7–9 nivel 12 $3.000 / 8–10 nivel 18 $4.500 |
| 133, 995 | Escudo Imperial / +1 | def 10–12 nivel 24 $8.000 / 11–13 nivel 30 $12.000 |
| 657 | Escudo Real | def 12–14, nivel 35, $18.000 (antes premio sin fuente) |
| 999 | Escudo de Plata +2 | def 13–15 |
| 125, 399 | Sable, Cimitarra | también Clérigo (y el Sable Gladiador) |
| 401 | Martillo de Piedra | golpe 12–17, nivel 15, $7.000 |
| 1144 | Martillo de Guerra | golpe 15–19, nivel 20, también Gladiador |
| 569 | Spatha | nivel 25, $11.000, también Gladiador |
| 403 | Espada de Plata | nivel 30 |
| 1246 / 1247 | Hacha de Piedra / +1 | 15–21 nivel 30 $12.000 / 18–21 nivel 35 $14.000; también Gladiador |
| 984 | Espada de Tierra | golpe 17–21, nivel 35, $14.000; sin efecto mágico (no estaba implementado) |
| 905 | Espada de Hielo | golpe 17–23, nivel 40, $16.000; sin `Congela` (no estaba implementado) |
| 367, 746 | Daga +4 / +5 | $7.000 / nivel 18 $9.000 |
| 743 | Espada Corta +1 | golpe 6–11, nivel 24, $11.000 |
| 559 | Daga de Plata | golpe 8–12, nivel 30, $13.000 |
| 1251, 400, 1248, 1252 | Báculo Óseo, Arcano, de Aquâlin, de Larzüll | nivel 6, 12, 18, 24 |
| 709, 478, 899 | Arco Reforzado, de Cazador, Élfico | 11–16 nivel 16; 12–18 nivel 22; nivel 28 |
| 551, 552, 553, 1082 | Flecha +1, +2, +3, Explosiva | $50 / 60 / 75 / 90 (la Flecha común vale 40); +3 nivel 18, Explosiva nivel 24 |
| 749 | Ballesta | $2.500 (costaba menos que el Arco Compuesto del nivel 6) |
| 31, 32, 35, 170, 240, 486, 1097–1099, 1272–1274, 463–465, 987, 988, 1087, 1283–1285 | ropa común y de newbie | def 1–2 (no tenían defensa) |
| 1179 / 1228 | Vestimentas Nobles Rojiza / Dorada | def 5–6 |
| 1147 | Báculo de Garveloth (DM +20) | golpe 17–22 (tenía 6000 y pegaba 9000), `EfectoMagico=14` y `CuantoAumento=20` (estaba mal escrito `CuantoAumenta=50`, sin efecto), `Aura`, sonidos y `StaRequerido=30` como en V0.9 |
| 1192 | Espada de Aire | golpe 20–24 (tenía 7000; la suelta el Golem protector del Aire) |
| 1259 | Espada de Oro | golpe 26–30 (tenía 15000; la suelta el Golem de oro; ninguna clase la usa, como en V0.9) |
| 1309 | Sotana (Bajos) | def 3–6 |
| 592, 1275, 1402 | Corona Simple, Corona de Flores, Gorro de Navidad | def 1 |

Objetos nuevos (`[OBJ1603]`–`[OBJ1613]`, `NumOBJs=1613`, gráfico reusado, ver C16–C26):

| obj | objeto | def/golpe | nivel | precio | clases | lo vende |
|---|---|---|---|---|---|---|
| 1603 | Armadura de Cuero Tachonado | 35–38 | 35 | 50.000 | Asesino, Ladrón | Vendedor General (todas) |
| 1604 | Yelmo de Hierro | 23–26 | 30 | 30.000 | como el Yelmo | herrero de armaduras (todas) |
| 1605 | Yelmo de Acero | 24–28 | 35 | 34.000 | como el Yelmo | herrero de armaduras (todas) |
| 1606 | Gorro de Hechicería (Experto) | 16–18 | 35 | 14.000 | como el Adepto | sastre (todas) |
| 1607 | Daga de Acero | 10–13 apuñala | 35 | 15.000 | todas | herrero de armas (todas) |
| 1608 | Daga Curva | 11–15 apuñala | 40 | 18.000 | todas | herrero de armas (todas) |
| 1609 | Báculo de Roble (DM +2) | 17–21 | 30 | 12.000 | Mago, Druida, Nigromante | hechizos de mago / nigromante |
| 1610 | Báculo Rúnico (DM +3) | 18–21 | 35 | 16.000 | ídem | ídem |
| 1611 | Báculo de Cristal (DM +5) | 18–22 | 40 | 22.000 | ídem | ídem |
| 1612 | Arco Largo | 15–21 | 34 | 14.000 | Cazador | carpintero (todas) |
| 1613 | Arco de Guerra | 16–23 | 40 | 18.000 | Cazador | carpintero (todas) |

### Vendedores (`NPCs.dat`)

Todos los comerciantes de ciudad ya tenían las 25 casillas llenas, así que se rehicieron las
listas para que entre la escalera completa:

- **Herreros de armaduras** (123, 19, 56, 23, 26, 70, 124, 149, 38): Cuero, Cuero (Bajos), Cuero
  Endurecido, Cota de Mallas, Cota (Bajos), Cota (Mujer), Armadura de Cazador (+ Bajos), Cota +1,
  Ropaje Reforzado, Placas Completa (+ Bajos), Coraza Clerical, Placas Azul, Roja (+ Mujer),
  Asesino (+ Bajos) y los cascos Campeón, Almete, Celada, Celada Bárbara, Yelmo de Hierro,
  Yelmo de Acero, Yelmo.
- **Herreros de armas** (122, 20, 55, 22, 25, 71, 125, 148, 16, 18, 37): dagas (Espada Corta → Daga
  Curva) y la escalera cuerpo a cuerpo (Espada Larga → Espada de Hielo).
- **Herrería General** (7, Arena / avanzadas / Fuerte Arandae): las armas variadas que salieron de
  las ciudades (Mandoble, Vikinga, Katana, Kodachi, Hacha Bárbara, Lanza +1, Sica, Hacha Orca,
  hachas y dagas arrojadizas, Dagas +1/+2, Daga de Corsario, Horquilla).
- **Carpintero** (44): suma Arco Reforzado, de Cazador, Élfico, Largo, de Guerra y las flechas +1,
  +2, +3 y Explosiva.
- **Vendedor General** (80): suma ropa común, escudos (Hierro → Plata +2), Pantalones Arábicos (y
  Rojos), Cuero Tachonado, Báculo Óseo y Arcano, Daga y Shuriken.
- **Hechizos de Mago** (47) y **de Nigromante** (61): báculos Óseo → Cristal (DM +5).
- **Sastres de ciudad** (54, 39, 21, 28, 17, 29, 30, 102, 99, 167, 27): todas las túnicas de la
  escalera (altos y bajos: Aprendiz, Monje, Reforzada, Ceremonial, Aventurero, Penumbras,
  Infernal, Celestial (+ Bajos), Nigromante, Arcana (Bajos), Clérigo, Druida (+ Bajos)), todos los
  gorros y hasta 4 trajes propios de esa ciudad.
- **Sastrería General** (12, Arena / avanzadas / Fuerte Arandae): ropa común y los trajes que
  salieron de las ciudades (Marquesa, Conde, Condesa, Burguesa, Nobles, Gala, Batida, Túnica de
  Mago, Reforzada (Bajas), Cuero (Mujer), Placas Azul (Mujer)).

Ningún objeto que antes se vendía quedó sin vendedor, salvo el "Hacha" (3, sin `ObjType`).

### Lo que ve el jugador (cliente nuevo y editor)

- La ayuda de cada objeto (inventario, tienda, bóveda y taller) muestra siempre el **golpe
  mín–máx** de armas, nudillos y munición, la **defensa mín–máx** de armaduras, cascos, escudos y
  anillos, el **nivel mínimo** ("Nivel: desde N, sin nivel máximo"), **quién lo puede usar**
  (clases, o "todas"), y si corresponde la raza (alto / bajo), el sexo, la facción, la
  resistencia mágica y el daño mágico. Lo saca de `datos-cliente` (generado por `ao-publicar`); el
  cliente VB6 no cambia.
- El editor de datos (`ao-dateditor`) muestra en la lista de objetos el tipo, la defensa o el
  golpe y el nivel mínimo.
- Nivel máximo: no existe en `obj.dat` ni en el servidor (VB6 tampoco); por eso no se agregó.

## Set Glacial (D-434)

Sacro intermedio de nivel 43 con los gráficos de la prueba de PixelLab, sólo fabricado (no lo
vende ningún NPC): **Armadura de Escamas Glaciales** (1764) y **(Bajos)** (1765), Asesino y
Ladrón, defensa 42–45, sastrería 97 (1000 piel de lobo, 500 de oso pardo, 700 de oso polar);
**Espada Glacial** (1766), Guerrero, Gladiador, Paladín, Mercenario, Asesino y Ladrón, golpe
21–26, herrería 98 (450 hierro, 400 plata, 200 oro). Mejoran al Sacro de 40 sin pasar al de 45.
La Espada de Tierra (984) pasó de `Anim=33` (que no existía en el cliente y ahora es la Espada
Glacial) a la espada común (4). Detalle en [PLAN-PROGRESION-LENTA.md](PLAN-PROGRESION-LENTA.md).

D-437 completa el set, también nivel 43 y sólo fabricado: **Armadura de Placas Glaciales** (1767) y
**(Bajos)** (1768), Guerrero, Paladín, Gladiador, Mercenario y Cazador, defensa 51–55, herrería 94
(400 hierro, 390 plata, 420 oro); **Túnica Glacial** (1769) y **(Bajos)** (1770), Mago, Nigromante
y Bardo, 41–45, sastrería 97 (1300 piel de lobo, 650 de oso pardo, 520 de oso polar); **Yelmo
Glacial** (1771), las clases de placas y el Clérigo, 40–44, herrería 93; **Gorro Glacial** (1772),
Mago, Druida y Bardo, 22–25, sastrería 95; **Escudo Glacial** (1773), las clases de placas y el
Clérigo, 21, herrería 92; **Báculo Glacial (DM +11)** (1774), Mago, Druida y Nigromante, golpe
11–17, herrería 75; **Arco Glacial** (1775), Cazador, golpe 18–30, carpintería 98 (4500 madera).
Cada una mejora a la tienda y al Sacro anterior de su clase sin llegar al Sacro siguiente.

D-442 suma cuatro sets temáticos más, repartidos por la escalera fabricada y con gorro para las
clases de gorro en cada uno: **Silvestre** (nivel 31, 1776–1787: placas, túnica, cuero, yelmo,
gorro, escudo, espada, báculo DM +6 y arco), **Volcánico** (38, 1788–1798: placas, túnica, cuero,
yelmo, gorro, escudo, báculo DM +10 y arco de nivel 36), **Celestial** (41, 1799–1811: placas de
nivel 40, túnica, cuero, yelmo de nivel 42, gorro, escudo, espada, báculo DM +11, arco y daga) y
**Abisal** (46, 1812–1821: placas, escamas, yelmo, gorro, espada, báculo DM +12, arco y daga).
Todo se fabrica (no lo vende ningún NPC), los cuerpos tienen versión (Bajos) y cada pieza mejora
a la tienda y a todo lo fabricado hasta su nivel sin llegar a la próxima mejora fabricada; stats
y recetas en [PLAN-PROGRESION-LENTA.md](PLAN-PROGRESION-LENTA.md). El Gorro Glacial queda sólo
para las clases de gorro (Mago, Clérigo, Druida, Bardo y Nigromante).

## Pendiente

- Diseños faltantes: apéndice C (el dueño los dibuja; después se dan de alta).
- Sets para criaturas (PvE) y objetos de premio: candidatos en el apéndice B.
- Escudo de tienda máxima: el Escudo de Plata +2 (40) lo vende desde D-413 el Vendedor General de
  todas las ciudades (antes Banderbill, Orac, Suramei, Rinkel, Ullathorpe, Lindos y la Arena).
- **Razas bajas (D-413, sin resolver)**: la escalera de cuerpo para Enano y Gnomo sigue con
  saltos porque no hay versión corta de los escalones nuevos: pesadas 1, 8, 10 → 25 (Placas
  Completa (Bajos)) → 40 (Sacro I desde 30); livianas 1, 8, 10 → 40 (Asesino (Bajos)); túnicas 1
  → 6 → 16 → 25 → 30 → 40. Hacen falta cuerpos cortos (apéndice C, C7–C11 y C27) y lugar en los
  vendedores (todas las listas de ciudad están en 25). Cascos, escudos y armas no dependen de la
  raza y no tienen saltos.
- **Nudillos (D-413, sin resolver)**: la línea de nudillos (Hierro 1, Plata 13, Oro 25 por
  herrería) no se tocó; el Gladiador sube con hachas y martillos de tienda.
- Armas con efecto mágico de parálisis o congelamiento (`EfectoMagico=11`, `Congela`): el servidor
  no los implementa; la Espada de Hielo y la de Tierra quedaron sin efecto para no prometer algo
  que no pasa.
- Ladrón: sin casco (como en Expansiones); su balance (2–4 % de victorias en la matriz) es de 2.2,
  no de ropa.
- Trabajadores: hasta Armadura de Cazador y Pantalones Arábicos (25) / Rojos (30) (Herrero:
  placas); no son clases de pelea.
- Nombres "Sacro": opcional renombrar los objetos fabricados (ver "Tramos").

## Apéndice A — Inventario de armas, armaduras, cascos y escudos

`obj.dat` de `datos-editados/` después de D-370, D-371, D-390 y D-413. Marcas: B = para bajos (`RazaEnana`), M/H = sólo
mujer/hombre, R1/C1/M1 = Real/Caos/Milicia, N = newbie, arco, apuñ = apuñala, staff = báculo con
bonus de daño mágico, rm = resistencia mágica. Vendedores por número de NPC (ver
`listar_comerciantes` en `tests/equipamiento.rs`): armaduras 38 General (Ullathorpe, Lindos,
Orac, Arena, avanzadas), 123 Nix, 56 Banderbill, 124 Arghâl, 19 Rinkel, 70 Illiandor, 26 Nueva
Esperanza, 23 Suramei, 149 Tiama, 103 enanos (no está puesto en ningún mapa); sastres 12 General, 54 Ullathorpe, 39 Nix, 21
Banderbill, 28 Arghâl, 17 Rinkel, 29 Lindos, 30 Orac, 102 Illiandor, 99 Nueva Esperanza, 167
Suramei, 27 Tiama; armas 7 General, 16 Ullathorpe, 122 Nix, 55 Banderbill, 125 Arghâl, 20
Rinkel, 37 Lindos, 18 Orac, 71 Illiandor, 25 Nueva Esperanza, 22 Suramei, 148 Tiama; 44
Carpintero; 80 Vendedor General (escudos, Pantalones, Cuero Tachonado y báculos baratos, todas
las ciudades); 47 Hechizos de Mago y 61 de Nigromante (báculos; Banderbill, Orac, Rinkel,
Suramei); 621–625 intendentes de facción (621/622 Nix, 623/624 Orac, 625 Illiandor). Todos los
de ciudad (salvo el 38 General y los intendentes) están también en Fuerte Arandae (475).

### Armaduras y túnicas

| obj | nombre | def | niv | clases | marcas | precio | vendedores (NPC) | se fabrica (skill) |
|---|---|---|---|---|---|---|---|---|
| 1370 | Túnica del comité de las tinieblas | 0-0 | 0 | todas | C1 | 0 | — | — |
| 1378 | Túnica OT [QUEST] | 0-0 | 0 | todas | rm15 | 0 | — | — |
| 466 | Vestimentas de Bajo (Newbies) | 1-1 | 0 | todas | B | 0 | — | — |
| 562 | Vestimentas de Bajo (Newbies) | 1-1 | 0 | todas | B | 0 | — | — |
| 31 | Vestimentas de Hombre | 1-2 | 0 | todas |  | 50 | 80,12 | Sastre (10) |
| 32 | Vestimentas de Hombre | 1-2 | 0 | todas |  | 50 | 12 | Sastre (10) |
| 35 | Vestimentas de Hombre | 1-2 | 0 | todas |  | 50 | 12 | Sastre (10) |
| 463 | Vestimentas comunes (Newbies) | 1-2 | 0 | todas |  | 0 | — | — |
| 464 | Vestimentas comunes (Newbies) | 1-2 | 0 | todas |  | 0 | — | — |
| 465 | Vestimentas comunes (Newbies) | 1-2 | 0 | todas |  | 0 | — | — |
| 240 | Vestimentas de Bajo | 1-2 | 0 | todas | B | 25 | 12 | Sastre (10) |
| 486 | Vestimentas de Bajo | 1-2 | 0 | todas | B | 25 | 80,12 | Sastre (10) |
| 1097 | Vestimentas Tribales | 1-2 | 0 | todas |  | 41 | 54 | Sastre (10) |
| 1098 | Vestimentas Tribales | 1-2 | 0 | todas |  | 41 | 54 | Sastre (10) |
| 1099 | Vestimentas Tribales | 1-2 | 0 | todas |  | 41 | 54 | Sastre (10) |
| 1087 | Vestimentas Tribales (Newbies) | 1-2 | 0 | todas | N | 0 | — | — |
| 987 | Vestimentas Tribales (Newbies) | 1-2 | 0 | todas |  | 0 | — | — |
| 988 | Vestimentas Tribales (Newbies) | 1-2 | 0 | todas |  | 0 | — | — |
| 1272 | Vestimentas de Mujer | 1-2 | 0 | todas | M | 50 | — | Sastre (10) |
| 1273 | Vestimentas de Mujer | 1-2 | 0 | todas | M | 50 | 12 | Sastre (10) |
| 1274 | Vestimentas de Mujer | 1-2 | 0 | todas | M | 50 | 80,12 | Sastre (10) |
| 1283 | Vestimentas de Mujer (Newbies) | 1-2 | 0 | todas | M | 0 | — | — |
| 1284 | Vestimentas de Mujer (Newbies) | 1-2 | 0 | todas | M | 0 | — | — |
| 1285 | Vestimentas de Mujer (Newbies) | 1-2 | 0 | todas | M | 0 | — | — |
| 527 | Vestimentas de Baja | 1-2 | 0 | todas | B M | 25 | 80,12 | Sastre (15) |
| 563 | Vestimentas de Baja (Newbies) | 1-2 | 0 | todas | B M | 0 | — | — |
| 170 | Ropaje de Batida (Mujer) | 1-2 | 0 | todas | M | 50 | 12 | — |
| 712 | Vestimentas de Gala | 2-3 | 0 | todas |  | 250 | 167 | — |
| 713 | Vestimentas de Gala (Bajos) | 2-3 | 0 | todas | B | 250 | 27 | — |
| 648 | Vestido de Gala | 2-4 | 0 | no Sas+Mer | M | 100 | 12 | — |
| 508 | Vestimenta Legionaria (Mujer) | 2-6 | 0 | no Mag+Sas+Mer | M | 3000 | 17,29 | — |
| 501 | Vestimenta de Campesino | 3-6 | 0 | no Mag+Sas+Mer |  | 400 | 30 | — |
| 502 | Vestimenta de Campesino (Bajos) | 3-6 | 0 | no Mag+Sas+Mer | B | 200 | 30 | — |
| 1309 | Sotana (Bajos) | 3-6 | 0 | todas | B | 4000 | 167 | — |
| 382 | Vestido Azul | 3-6 | 0 | todas | M | 1000 | 39,29 | — |
| 512 | Vestido Doncella (Bajas) | 3-6 | 0 | no Gue | B M | 4000 | 99 | — |
| 80 | Ropaje Rinkeliano | 5-5 | 0 | todas |  | 150 | 17 | — |
| 515 | Vestimenta de Ostentación | 5-6 | 0 | todas |  | 2400 | 29 | — |
| 1179 | Vestimenta de Noble Rojiza | 5-6 | 0 | todas |  | 20000 | 12 | — |
| 1228 | Vestimenta de Noble Dorada | 5-6 | 0 | todas |  | 20000 | 12 | — |
| 951 | Indumentaria de Tabernero | 5-6 | 0 | no Lad+Pes+Her+Leñ+Min+Car+Sas |  | 10000 | 54,102 | — |
| 962 | Traje de Arlequín | 5-6 | 0 | no Lad+Pes+Her+Leñ+Min+Car+Sas |  | 10000 | 102 | — |
| 945 | Traje Estival | 6-6 | 0 | no Lad+Pes+Her+Leñ+Min+Car+Sas |  | 100000 | 167 | — |
| 950 | Traje de Marqués | 6-6 | 0 | no Lad+Pes+Her+Leñ+Min+Car+Sas |  | 450000 | 21 | — |
| 490 | Indumentaria de Minero | 6-6 | 0 | no Mag+Sas+Mer |  | 22000 | 39,27 | — |
| 964 | Vestimenta Burguesa | 6-6 | 0 | no Lad+Pes+Her+Leñ+Min+Car+Sas |  | 50000 | 12 | — |
| 966 | Traje de Conde | 6-6 | 0 | no Lad+Pes+Her+Leñ+Min+Car+Sas |  | 225000 | 12 | — |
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
| 468 | Vestido de Condesa | 6-6 | 0 | todas | M | 225000 | 12 | — |
| 571 | Vestido de Marquesa | 6-6 | 0 | todas | M | 450000 | 12 | — |
| 462 | Vestido de Princesa | 6-6 | 0 | todas | M | 1000000 | 21 | — |
| 56 | Vestido de Duquesa | 6-6 | 0 | todas | M | 700000 | 21 | — |
| 575 | Vestimentas de la Doncella de Banderbill | 6-6 | 0 | todas | B M | 0 | — | — |
| 1270 | Vestimentas de la Doncella de Banderbill | 6-6 | 0 | todas | B M | 0 | — | — |
| 1479 | Vestimentas Especiales del Parlamento | 6-6 | 0 | todas |  | 0 | — | — |
| 1480 | Vestimentas Especiales del Parlamento | 6-6 | 0 | todas |  | 0 | — | — |
| 1481 | Vestimentas Especiales del Parlamento (Bajos) | 6-6 | 0 | todas | B | 0 | — | — |
| 1482 | Vestimentas Especiales del Parlamento (Bajos) | 6-6 | 0 | todas | B | 0 | — | — |
| 238 | Túnica de Aprendiz | 5-10 | 1 | Cle+Mag+Bar+Dru+Sas+Nig |  | 1500 | 54,39,21,28,17,29,30,102,99,167,27 | — |
| 30 | Armadura de Cuero | 10-10 | 0 | no Mag+Sas |  | 3000 | 38,123,56,124,19,70,26,23,149 | — |
| 529 | Armadura de Cuero (Mujer) | 10-10 | 0 | no Mag+Sas | M | 3000 | 12 | — |
| 1004 | Armadura de Cuero (Bajos) | 10-10 | 0 | no Mag+Sas | B | 3000 | 38,123,56,124,19,70,26,23,149 | — |
| 196 | Túnica de Mago | 8-12 | 6 | Cle+Mag+Bar+Dru+Sas+Nig |  | 3000 | 12 | — |
| 381 | Túnica de Monje | 10-16 | 6 | Cle+Mag+Bar+Dru+Sas+Nig |  | 5500 | 54,39,21,28,17,29,30,102,99,167,27 | — |
| 525 | Túnica Reforzada (Bajos) | 10-16 | 6 | Cle+Mag+Bar+Dru+Sas+Nig | B | 5500 | 54,39,21,28,17,29,30,102,99,167,27 | — |
| 526 | Túnica Reforzada (Bajas) | 10-16 | 6 | Cle+Mag+Bar+Dru+Sas+Nig | B M | 5500 | 12 | — |
| 998 | Armadura de Cuero Endurecido | 15-15 | 6 | no Mag+Sas |  | 5000 | 38,123,56,124,19,70,26,23,149 | — |
| 359 | Cota de Mallas | 15-20 | 8 | no Mag+Bar+Dru+Pes+Leñ+Min+Car+Sas |  | 12000 | 38,123,56,124,19,70,26,23,149 | — |
| 1022 | Cota de Mallas (Bajos) | 15-20 | 8 | no Mag+Bar+Dru+Pes+Leñ+Min+Car+Sas | B | 12000 | 38,123,56,124,19,70,26,23,149 | — |
| 499 | Cota de Mallas (Mujer) | 15-20 | 8 | no Mag+Bar+Dru+Pes+Leñ+Min+Car+Sas | M | 12000 | 38,123,56,124,19,70,26,23,149 | — |
| 239 | Túnica Ceremonial | 15-21 | 12 | Cle+Mag+Bar+Dru+Sas+Nig |  | 14000 | 54,39,21,28,17,29,30,102,99,167,27 | — |
| 1226 | Túnica del Aventurero (Bajos) | 18-24 | 16 | Cle+Mag+Bar+Dru+Sas+Nig | B | 19000 | 54,39,21,28,17,29,30,102,99,167,27 | — |
| 528 | Túnica de las Penumbras | 18-24 | 16 | Cle+Mag+Bar+Dru+Sas+Nig |  | 20000 | 54,39,21,28,17,29,30,102,99,167,27 | — |
| 360 | Armadura de Cazador | 20-25 | 10 | no Cle+Mag+Bar+Dru+Sas+Nig |  | 18000 | 38,123,56,124,19,70,26,23,149 | — |
| 1005 | Armadura de Cazador (Bajos) | 20-25 | 10 | no Cle+Mag+Bar+Dru+Sas+Nig | B | 18000 | 38,123,56,124,19,70,26,23,149 | — |
| 45 | Túnica Infernal | 22-26 | 20 | Cle+Mag+Bar+Dru+Sas+Nig |  | 20500 | 54,39,21,28,17,29,30,102,99,167,27 | — |
| 513 | Vestido de Bruja | 20-30 | 15 | Cle+Mag+Bar+Dru+Sas+Nig | M | 18000 | 28,99 | — |
| 514 | Vestido de Bruja (Drow) | 20-30 | 15 | Cle+Mag+Bar+Dru+Sas+Nig | M | 18000 | 28,99 | — |
| 1271 | Cota de Mallas +1 | 25-25 | 15 | Cle+Gue+Ase+Lad+Gla+Pal+Caz+Her+Mer |  | 22500 | 38,123,56,124,19,70,26,23,149 | — |
| 491 | Túnica Celestial | 24-30 | 25 | Cle+Mag+Bar+Dru+Sas+Nig |  | 20500 | 54,39,21,28,17,29,30,102,99,167,27 | — |
| 1363 | Túnica Celestial (Bajos) | 24-30 | 25 | Cle+Mag+Bar+Dru+Sas+Nig | B | 20500 | 54,39,21,28,17,29,30,102,99,167,27 | — |
| 484 | Ropaje Reforzado | 26-30 | 20 | no Mag+Bar+Dru+Pes+Leñ+Min+Car+Nig |  | 28000 | 38,123,56,124,19,70,26,23,149 | — |
| 524 | Túnica Arcana (Bajos) | 27-33 | 30 | Cle+Mag+Bar+Dru+Sas+Nig | B | 17545 | 54,39,21,28,17,29,30,102,99,167,27 | — |
| 1089 | Túnica de Nigromante | 27-33 | 30 | Cle+Mag+Bar+Dru+Sas+Nig |  | 15500 | 54,39,21,28,17,29,30,102,99,167,27 | — |
| 182 | Pantalones Arabicos | 30-34 | 25 | Ase+Lad+Pes+Her+Leñ+Min+Car |  | 30000 | 80 | Sastre (100) |
| 1231 | Túnica de Clérigo | 29-35 | 35 | Cle+Mag+Bar+Dru+Sas+Nig |  | 26000 | 54,39,21,28,17,29,30,102,99,167,27 | — |
| 195 | Armadura de Placas Completa | 31-35 | 25 | Cle+Gue+Gla+Pal+Caz+Her+Mer |  | 36000 | 38,123,56,124,19,70,26,23,149 | — |
| 243 | Armadura de Placas Completa (Bajos) | 31-35 | 25 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B | 36000 | 38,103,123,56,124,19,70,26,23,149 | — |
| 357 | Túnica de Druida | 31-36 | 40 | Cle+Mag+Bar+Dru+Sas+Nig |  | 30000 | 54,39,21,28,17,29,30,102,99,167,27 | — |
| 1210 | Túnica de Druida (Bajos) | 31-36 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | B | 30000 | 54,39,21,28,17,29,30,102,99,167,27 | — |
| 302 | Pantalones Arabicos Rojos | 33-36 | 30 | Ase+Lad+Pes+Her+Leñ+Min+Car |  | 42000 | 80 | Sastre (100) |
| 135 | Coraza Clerical | 34-37 | 30 | Cle+Gue+Gla+Pal+Caz+Her+Mer |  | 45000 | 38,123,56,124,19,70,26,23,149 | — |
| 1090 | Túnica de Absorción Mágica (RM +15) | 34-37 | 30 | Cle+Mag+Bar+Dru+Sas+Nig | rm15 | 0 | — | Sastre (90) |
| 1092 | Túnica de Absorción Mágica (RM +15) (Bajos) | 34-37 | 30 | Cle+Mag+Bar+Dru+Sas+Nig | B rm15 | 0 | — | Sastre (90) |
| 1603 | Armadura de Cuero Tachonado | 35-38 | 35 | Ase+Lad |  | 50000 | 80 | — |
| 489 | Armadura de Placas Azul | 35-40 | 35 | Cle+Gue+Gla+Pal+Caz+Her+Mer |  | 50000 | 38,123,56,124,19,70,26,23,149 | — |
| 1328 | Armadura de Placas Azul (Mujer) | 35-40 | 35 | Cle+Gue+Gla+Pal+Caz+Her+Mer | M | 50000 | 12 | — |
| 1500 | Túnica de Clérigo del Caos de 1ª Jerarquía | 35-40 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | C1 | 20000 | 623 | — |
| 1501 | Túnica de Clérigo del Caos de 1ª Jerarquía (Bajos) | 35-40 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | B C1 | 20000 | 623 | — |
| 1502 | Túnica de Mago del Caos de 1ª Jerarquía | 35-40 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | C1 | 20000 | 623 | — |
| 1503 | Túnica de Mago del Caos de 1ª Jerarquía (Bajos) | 35-40 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | B C1 | 20000 | 623 | — |
| 1508 | Túnica de Bardo del Caos de 1ª Jerarquía | 35-40 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | C1 | 20000 | 623 | — |
| 1509 | Túnica de Bardo del Caos de 1ª Jerarquía (Bajos) | 35-40 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | B C1 | 20000 | 623 | — |
| 1510 | Túnica de Druida del Caos de 1ª Jerarquía | 35-40 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | C1 | 20000 | 623 | — |
| 1511 | Túnica de Druida del Caos de 1ª Jerarquía (Bajos) | 35-40 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | B C1 | 20000 | 623 | — |
| 1520 | Armadura de Nigromante del Caos de 1ª Jerarquía | 35-40 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | C1 | 20000 | 623 | — |
| 1521 | Armadura de Nigromante del Caos de 1ª Jerarquía (Bajos) | 35-40 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | B C1 | 20000 | 623 | — |
| 1544 | Túnica de Clérigo Imperial de 1ª Jerarquía | 35-40 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | R1 | 20000 | 621 | — |
| 1545 | Túnica de Clérigo Imperial de 1ª Jerarquía (Bajos) | 35-40 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | B R1 | 20000 | 621 | — |
| 1546 | Túnica de Mago Imperial de 1ª Jerarquía | 35-40 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | R1 | 20000 | 621 | — |
| 1547 | Túnica de Mago Imperial de 1ª Jerarquía (Bajos) | 35-40 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | B R1 | 20000 | 621 | — |
| 1552 | Túnica de Bardo Imperial de 1ª Jerarquía | 35-40 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | R1 | 20000 | 621 | — |
| 1553 | Túnica de Bardo Imperial de 1ª Jerarquía (Bajos) | 35-40 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | B R1 | 20000 | 621 | — |
| 1554 | Túnica de Druida Imperial de 1ª Jerarquía | 35-40 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | R1 | 20000 | 621 | — |
| 1555 | Túnica de Druida Imperial de 1ª Jerarquía (Bajos) | 35-40 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | B R1 | 20000 | 621 | — |
| 1564 | Armadura de Nigromante Imperial de 1ª Jerarquía | 35-40 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | R1 | 20000 | 621 | — |
| 1565 | Armadura de Nigromante Imperial de 1ª Jerarquía (Bajos) | 35-40 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | B R1 | 20000 | 621 | — |
| 1597 | Túnica de Hechicero Miliciano de 1ª Jerarquía | 35-40 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | M1 | 20000 | 625 | — |
| 1598 | Túnica de Hechicero Miliciano de 1ª Jerarquía (Bajos) | 35-40 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | B M1 | 20000 | 625 | — |
| 237 | Armadura de Asesino | 36-40 | 40 | Ase+Lad |  | 55000 | 38,123,56,124,19,70,26,23,149 | — |
| 369 | Armadura de Asesino (Bajos) | 36-40 | 40 | Ase+Lad | B | 55000 | 38,123,56,124,19,70,26,23,149 | — |
| 497 | Armadura de Placas Roja | 37-42 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer |  | 60000 | 38,123,56,124,19,70,26,23,149 | — |
| 493 | Armadura de Placas Roja (Mujer) | 37-42 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | M | 60000 | 38,123,56,124,19,70,26,23,149 | — |
| 872 | Armadura de Pieles | 40-40 | 30 | Gue+Ase+Lad+Dru+Gla+Pal+Caz+Her |  | 2311 | — | Herrero (100) |
| 356 | Armadura de Pieles (Bajos) | 40-40 | 30 | Gue+Ase+Lad+Dru+Gla+Pal+Caz+Her | B | 2311 | — | Herrero (100) |
| 1091 | Túnica del Velo Arcano (RM +5) | 38-42 | 40 | Cle+Mag+Bar+Dru+Sas+Nig | rm5 | 0 | — | Sastre (95) |
| 1522 | Túnica de Clérigo del Caos de 2ª Jerarquía | 38-42 | 43 | Cle+Mag+Bar+Dru+Sas+Nig | C1 | 30000 | 624 | — |
| 1523 | Túnica de Clérigo del Caos de 2ª Jerarquía (Bajos) | 38-42 | 43 | Cle+Mag+Bar+Dru+Sas+Nig | B C1 | 30000 | 624 | — |
| 1524 | Túnica de Mago del Caos de 2ª Jerarquía | 38-42 | 43 | Cle+Mag+Bar+Dru+Sas+Nig | C1 | 30000 | 624 | — |
| 1525 | Túnica de Mago del Caos de 2ª Jerarquía (Bajos) | 38-42 | 43 | Cle+Mag+Bar+Dru+Sas+Nig | B C1 | 30000 | 624 | — |
| 1530 | Túnica de Bardo del Caos de 2ª Jerarquía | 38-42 | 43 | Cle+Mag+Bar+Dru+Sas+Nig | C1 | 30000 | 624 | — |
| 1531 | Túnica de Bardo del Caos de 2ª Jerarquía (Bajos) | 38-42 | 43 | Cle+Mag+Bar+Dru+Sas+Nig | B C1 | 30000 | 624 | — |
| 1532 | Túnica de Druida del Caos de 2ª Jerarquía | 38-42 | 43 | Cle+Mag+Bar+Dru+Sas+Nig | C1 | 30000 | 624 | — |
| 1533 | Túnica de Druida del Caos de 2ª Jerarquía (Bajos) | 38-42 | 43 | Cle+Mag+Bar+Dru+Sas+Nig | B C1 | 30000 | 624 | — |
| 1542 | Armadura de Nigromante del Caos de 2ª Jerarquía | 38-42 | 43 | Cle+Mag+Bar+Dru+Sas+Nig | C1 | 30000 | 624 | — |
| 1543 | Armadura de Nigromante del Caos de 2ª Jerarquía (Bajos) | 38-42 | 43 | Cle+Mag+Bar+Dru+Sas+Nig | B C1 | 30000 | 624 | — |
| 1566 | Túnica de Clérigo Imperial de 2ª Jerarquía | 38-42 | 43 | Cle+Mag+Bar+Dru+Sas+Nig | R1 | 30000 | 622 | — |
| 1567 | Túnica de Clérigo Imperial de 2ª Jerarquía (Bajos) | 38-42 | 43 | Cle+Mag+Bar+Dru+Sas+Nig | B R1 | 30000 | 622 | — |
| 1568 | Túnica de Mago Imperial de 2ª Jerarquía | 38-42 | 43 | Cle+Mag+Bar+Dru+Sas+Nig | R1 | 30000 | 622 | — |
| 1569 | Túnica de Mago Imperial de 2ª Jerarquía (Bajos) | 38-42 | 43 | Cle+Mag+Bar+Dru+Sas+Nig | B R1 | 30000 | 622 | — |
| 1574 | Túnica de Bardo Imperial de 2ª Jerarquía | 38-42 | 43 | Cle+Mag+Bar+Dru+Sas+Nig | R1 | 30000 | 622 | — |
| 1575 | Túnica de Bardo Imperial de 2ª Jerarquía (Bajos) | 38-42 | 43 | Cle+Mag+Bar+Dru+Sas+Nig | B R1 | 30000 | 622 | — |
| 1576 | Túnica de Druida Imperial de 2ª Jerarquía | 38-42 | 43 | Cle+Mag+Bar+Dru+Sas+Nig | R1 | 30000 | 622 | — |
| 1577 | Túnica de Druida Imperial de 2ª Jerarquía (Bajos) | 38-42 | 43 | Cle+Mag+Bar+Dru+Sas+Nig | B R1 | 30000 | 622 | — |
| 1586 | Armadura de Nigromante Imperial de 2ª Jerarquía | 38-42 | 43 | Cle+Mag+Bar+Dru+Sas+Nig | R1 | 30000 | 622 | — |
| 1587 | Armadura de Nigromante Imperial de 2ª Jerarquía (Bajos) | 38-42 | 43 | Cle+Mag+Bar+Dru+Sas+Nig | B R1 | 30000 | 622 | — |
| 1592 | Túnica de Hechicero Miliciano de 2ª Jerarquía | 38-42 | 43 | Cle+Mag+Bar+Dru+Sas+Nig | M1 | 30000 | 625 | — |
| 1593 | Túnica de Hechicero Miliciano de 2ª Jerarquía (Bajos) | 38-42 | 43 | Cle+Mag+Bar+Dru+Sas+Nig | B M1 | 30000 | 625 | — |
| 1506 | Armadura de Asesino del Caos de 1ª Jerarquía | 39-43 | 40 | Ase+Lad+Pes+Leñ+Min+Car | C1 | 10000 | 623 | — |
| 1507 | Armadura de Asesino del Caos de 1ª Jerarquía (Bajos) | 39-43 | 40 | Ase+Lad+Pes+Leñ+Min+Car | B C1 | 10000 | 623 | — |
| 1550 | Armadura de Asesino Imperial de 1ª Jerarquía | 39-43 | 40 | Ase+Lad+Pes+Leñ+Min+Car | R1 | 10000 | 621 | — |
| 1551 | Armadura de Asesino Imperial de 1ª Jerarquía (Bajos) | 39-43 | 40 | Ase+Lad+Pes+Leñ+Min+Car | B R1 | 10000 | 621 | — |
| 1599 | Armadura de Asesino Miliciano de 1ª Jerarquía | 39-43 | 40 | Ase+Lad+Pes+Leñ+Min+Car | M1 | 10000 | 625 | — |
| 1600 | Armadura de Asesino Miliciano de 1ª Jerarquía (Bajos) | 39-43 | 40 | Ase+Lad+Pes+Leñ+Min+Car | B M1 | 10000 | 625 | — |
| 390 | Armadura de Placas Completa +1 | 40-44 | 30 | Cle+Gue+Gla+Pal+Caz+Her+Mer |  | 0 | — | Herrero (75) |
| 392 | Armadura de Placas Completa +1 (Bajos) | 40-44 | 30 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B | 0 | — | Herrero (75) |
| 500 | Armadura Bruñida (Bajos) | 40-45 | 30 | Gue+Gla+Pal+Caz+Mer | B | 7545 | — | Herrero (75) |
| 1528 | Armadura de Asesino del Caos de 2ª Jerarquía | 41-45 | 43 | Ase+Lad+Pes+Leñ+Min+Car | C1 | 18000 | 624 | — |
| 1529 | Armadura de Asesino del Caos de 2ª Jerarquía (Bajos) | 41-45 | 43 | Ase+Lad+Pes+Leñ+Min+Car | B C1 | 18000 | 624 | — |
| 1572 | Armadura de Asesino Imperial de 2ª Jerarquía | 41-45 | 43 | Ase+Lad+Pes+Leñ+Min+Car | R1 | 18000 | 622 | — |
| 1573 | Armadura de Asesino Imperial de 2ª Jerarquía (Bajos) | 41-45 | 43 | Ase+Lad+Pes+Leñ+Min+Car | B R1 | 18000 | 622 | — |
| 1601 | Armadura de Asesino Miliciano de 2ª Jerarquía | 41-45 | 43 | Ase+Lad+Pes+Leñ+Min+Car | M1 | 18000 | 625 | — |
| 1602 | Armadura de Asesino Miliciano de 2ª Jerarquía (Bajos) | 41-45 | 43 | Ase+Lad+Pes+Leñ+Min+Car | B M1 | 18000 | 625 | — |
| 1139 | Armadura de Cuero de Basilisco (RM +10) | 42-46 | 45 | Ase+Lad+Bar | rm10 | 0 | — | Herrero (100) |
| 519 | Túnica Dorada | 42-46 | 50 | Cle+Mag+Bar+Dru+Sas+Nig |  | 0 | — | Sastre (100) |
| 518 | Túnica Dorada (Bajos) | 42-46 | 50 | Cle+Mag+Bar+Dru+Sas+Nig | B | 0 | — | Sastre (100) |
| 903 | Armadura de Nigromante | 44-48 | 45 | Nig |  | 5040 | — | Herrero (100) |
| 1017 | Armadura de Nigromante (Bajos) | 44-48 | 45 | Nig | B | 5040 | — | Herrero (100) |
| 391 | Armadura de Placas Completa +2 | 45-48 | 34 | Cle+Gue+Gla+Pal+Caz+Her+Mer |  | 0 | — | Herrero (80) |
| 393 | Armadura de Placas Completa +2 (Bajos) | 45-48 | 34 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B | 0 | 103 | Herrero (80) |
| 1504 | Armadura de Guerrero del Caos de 1ª Jerarquía | 45-49 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | C1 | 15000 | 623 | — |
| 1505 | Armadura de Guerrero del Caos de 1ª Jerarquía (Bajos) | 45-49 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B C1 | 15000 | 623 | — |
| 1512 | Armadura de Gladiador del Caos de 1ª Jerarquía | 45-49 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | C1 | 15000 | 623 | — |
| 1513 | Armadura de Gladiador del Caos de 1ª Jerarquía (Bajos) | 45-49 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B C1 | 15000 | 623 | — |
| 1514 | Armadura de Paladín del Caos de 1ª Jerarquía | 45-49 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | C1 | 15000 | 623 | — |
| 1515 | Armadura de Paladín del Caos de 1ª Jerarquía (Bajos) | 45-49 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B C1 | 15000 | 623 | — |
| 1516 | Armadura de Cazador del Caos de 1ª Jerarquía | 45-49 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | C1 | 15000 | 623 | — |
| 1517 | Armadura de Cazador del Caos de 1ª Jerarquía (Bajos) | 45-49 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B C1 | 15000 | 623 | — |
| 1518 | Armadura de Mercenario del Caos de 1ª Jerarquía | 45-49 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | C1 | 15000 | 623 | — |
| 1519 | Armadura de Mercenario del Caos de 1ª Jerarquía (Bajos) | 45-49 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B C1 | 15000 | 623 | — |
| 1548 | Armadura de Guerrero Imperial de 1ª Jerarquía | 45-49 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | R1 | 15000 | 621 | — |
| 1549 | Armadura de Guerrero Imperial de 1ª Jerarquía (Bajos) | 45-49 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B R1 | 15000 | 621 | — |
| 1556 | Armadura de Gladiador Imperial de 1ª Jerarquía | 45-49 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | R1 | 15000 | 621 | — |
| 1557 | Armadura de Gladiador Imperial de 1ª Jerarquía (Bajos) | 45-49 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B R1 | 15000 | 621 | — |
| 1558 | Armadura de Paladín Imperial de 1ª Jerarquía | 45-49 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | R1 | 15000 | 621 | — |
| 1559 | Armadura de Paladín Imperial de 1ª Jerarquía (Bajos) | 45-49 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B R1 | 15000 | 621 | — |
| 1560 | Armadura de Cazador Imperial de 1ª Jerarquía | 45-49 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | R1 | 15000 | 621 | — |
| 1561 | Armadura de Cazador Imperial de 1ª Jerarquía (Bajos) | 45-49 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B R1 | 15000 | 621 | — |
| 1562 | Armadura de Mercenario Imperial de 1ª Jerarquía | 45-49 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | R1 | 15000 | 621 | — |
| 1563 | Armadura de Mercenario Imperial de 1ª Jerarquía (Bajos) | 45-49 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B R1 | 15000 | 621 | — |
| 1588 | Vestimentas de Miliciano de 1ª Jerarquía | 45-49 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | M1 | 15000 | 625 | — |
| 1589 | Vestimentas de Miliciano de 1ª Jerarquía (Bajos) | 45-49 | 40 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B M1 | 15000 | 625 | — |
| 1093 | Armadura de Placas Dorada (RM +10) | 46-50 | 45 | Cle+Gue+Gla+Pal+Caz | rm10 | 2301 | — | Herrero (100) |
| 1101 | Armadura de Placas Dorada (RM +10) (Bajos) | 46-50 | 45 | Cle+Gue+Gla+Pal+Caz | B rm10 | 2301 | — | Herrero (100) |
| 496 | Armadura Completa Murex | 47-50 | 38 | Gue+Gla+Pal+Caz+Mer |  | 1230 | — | Herrero (80) |
| 481 | Armadura de Dragón Rojo | 50-50 | 40 | Gue+Gla+Pal+Caz+Mer |  | 0 | — | Herrero (83) |
| 482 | Armadura de Dragón Rojo (Mujer) | 50-50 | 40 | Gue+Gla+Pal+Caz+Mer | M | 0 | — | Herrero (83) |
| 483 | Armadura de Dragón Rojo (Bajos) | 50-50 | 40 | Gue+Gla+Pal+Caz+Mer | B | 0 | 103 | Herrero (83) |
| 1526 | Armadura de Guerrero del Caos de 2ª Jerarquía | 48-52 | 43 | Cle+Gue+Gla+Pal+Caz+Her+Mer | C1 | 25000 | 624 | — |
| 1527 | Armadura de Guerrero del Caos de 2ª Jerarquía (Bajos) | 48-52 | 43 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B C1 | 25000 | 624 | — |
| 1534 | Armadura de Gladiador del Caos de 2ª Jerarquía | 48-52 | 43 | Cle+Gue+Gla+Pal+Caz+Her+Mer | C1 | 25000 | 624 | — |
| 1535 | Armadura de Gladiador del Caos de 2ª Jerarquía (Bajos) | 48-52 | 43 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B C1 | 25000 | 624 | — |
| 1536 | Armadura de Paladín del Caos de 2ª Jerarquía | 48-52 | 43 | Cle+Gue+Gla+Pal+Caz+Her+Mer | C1 | 25000 | 624 | — |
| 1537 | Armadura de Paladín del Caos de 2ª Jerarquía (Bajos) | 48-52 | 43 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B C1 | 25000 | 624 | — |
| 1538 | Armadura de Cazador del Caos de 2ª Jerarquía | 48-52 | 43 | Cle+Gue+Gla+Pal+Caz+Her+Mer | C1 | 25000 | 624 | — |
| 1539 | Armadura de Cazador del Caos de 2ª Jerarquía (Bajos) | 48-52 | 43 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B C1 | 25000 | 624 | — |
| 1540 | Armadura de Mercenario del Caos de 2ª Jerarquía | 48-52 | 43 | Cle+Gue+Gla+Pal+Caz+Her+Mer | C1 | 25000 | 624 | — |
| 1541 | Armadura de Mercenario del Caos de 2ª Jerarquía (Bajos) | 48-52 | 43 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B C1 | 25000 | 624 | — |
| 1570 | Armadura de Guerrero Imperial de 2ª Jerarquía | 48-52 | 43 | Cle+Gue+Gla+Pal+Caz+Her+Mer | R1 | 25000 | 622 | — |
| 1571 | Armadura de Guerrero Imperial de 2ª Jerarquía (Bajos) | 48-52 | 43 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B R1 | 25000 | 622 | — |
| 1578 | Armadura de Gladiador Imperial de 2ª Jerarquía | 48-52 | 43 | Cle+Gue+Gla+Pal+Caz+Her+Mer | R1 | 25000 | 622 | — |
| 1579 | Armadura de Gladiador Imperial de 2ª Jerarquía (Bajos) | 48-52 | 43 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B R1 | 25000 | 622 | — |
| 1580 | Armadura de Paladín Imperial de 2ª Jerarquía | 48-52 | 43 | Cle+Gue+Gla+Pal+Caz+Her+Mer | R1 | 25000 | 622 | — |
| 1581 | Armadura de Paladín Imperial de 2ª Jerarquía (Bajos) | 48-52 | 43 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B R1 | 25000 | 622 | — |
| 1582 | Armadura de Cazador Imperial de 2ª Jerarquía | 48-52 | 43 | Cle+Gue+Gla+Pal+Caz+Her+Mer | R1 | 25000 | 622 | — |
| 1583 | Armadura de Cazador Imperial de 2ª Jerarquía (Bajos) | 48-52 | 43 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B R1 | 25000 | 622 | — |
| 1584 | Armadura de Mercenario Imperial de 2ª Jerarquía | 48-52 | 43 | Cle+Gue+Gla+Pal+Caz+Her+Mer | R1 | 25000 | 622 | — |
| 1585 | Armadura de Mercenario Imperial de 2ª Jerarquía (Bajos) | 48-52 | 43 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B R1 | 25000 | 622 | — |
| 1590 | Armadura de Guerrero Miliciano de 2ª Jerarquía | 48-52 | 43 | Cle+Gue+Gla+Pal+Caz+Her+Mer | M1 | 25000 | 625 | — |
| 1591 | Armadura de Guerrero Miliciano de 2ª Jerarquía (Bajos) | 48-52 | 43 | Cle+Gue+Gla+Pal+Caz+Her+Mer | B M1 | 25000 | 625 | — |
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
| 1275 | Corona de Flores | 1-1 | 0 | todas |  | 500 | — | — |
| 592 | Corona Simple | 1-1 | 20 | todas |  | 1000 | — | — |
| 1402 | Gorro de Navidad | 1-1 | 0 | todas |  | 10 | — | — |
| 1236 | Gorro de Aprendiz de Mago | 2-5 | 6 | Cle+Mag+Bar+Dru+Nig |  | 1200 | 54,39,21,28,17,29,30,102,99,167,27 | — |
| 1238 | Gorro de Aprendiz de Mago | 5-8 | 12 | Cle+Mag+Bar+Dru+Nig |  | 2400 | 54,39,21,28,17,29,30,102,99,167,27 | — |
| 132 | Casco de Campeón | 5-10 | 6 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 4000 | 38,123,56,124,19,70,26,23,149 | — |
| 1237 | Gorro de Aprendiz de Mago | 8-11 | 18 | Cle+Mag+Bar+Dru+Nig |  | 3600 | 54,39,21,28,17,29,30,102,99,167,27 | — |
| 1239 | Gorro de Hechicería (Aprendiz) | 11-14 | 24 | Cle+Mag+Bar+Dru+Nig |  | 4800 | 54,39,21,28,17,29,30,102,99,167,27 | — |
| 131 | Almete de Hierro | 10-15 | 12 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 6500 | 38,123,56,124,19,70,26,23,149 | — |
| 992 | Gorro Mágico (RM +10) | 15-15 | 24 | Cle+Mag+Bar+Dru+Nig | rm10 | 0 | — | — |
| 1240 | Gorro de Hechicería (Adepto) | 14-17 | 30 | Cle+Mag+Bar+Dru+Nig |  | 10000 | 54,39,21,28,17,29,30,102,99,167,27 | — |
| 1606 | Gorro de Hechicería (Experto) | 16-18 | 35 | Cle+Mag+Bar+Dru+Nig |  | 14000 | 54,39,21,28,17,29,30,102,99,167,27 | — |
| 405 | Celada | 15-20 | 18 | no Mag+Lad+Bar+Dru+Pes+Leñ+Min+Car |  | 15000 | 38,123,56,124,19,70,26,23,149 | — |
| 991 | Gorro de Hechicería (Maestro) | 17-20 | 40 | Cle+Mag+Bar+Dru+Nig |  | 20000 | 54,39,21,28,17,29,30,102,99,167,27 | — |
| 993 | Gorro Mágico (RM +20) | 20-20 | 35 | Cle+Mag+Bar+Dru+Nig | rm20 | 0 | — | — |
| 667 | Corona Imperial | 15-25 | 25 | todas |  | 0 | — | — |
| 1265 | Corona del Terror | 15-25 | 25 | todas |  | 0 | — | — |
| 659 | Casco Imperial | 20-20 | 25 | todas |  | 0 | — | — |
| 660 | Casco Caótico | 20-20 | 25 | todas |  | 0 | — | — |
| 1202 | Gorro Ancestral | 19-22 | 30 | Cle+Mag+Bar+Dru+Nig |  | 0 | — | Sastre (80) |
| 1203 | Gorro Ígneo | 21-24 | 40 | Cle+Mag+Bar+Dru+Nig |  | 0 | — | Sastre (90) |
| 1277 | Celada Bárbara | 20-25 | 24 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 25000 | 38,123,56,124,19,70,26,23,149 | — |
| 1604 | Yelmo de Hierro | 23-26 | 30 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 30000 | 38,123,56,124,19,70,26,23,149 | — |
| 1206 | Gorro Arcano | 25-25 | 45 | Cle+Mag+Bar+Dru+Nig |  | 0 | — | Sastre (100) |
| 1322 | Gorro de Hechicero Imperial (RM +5) | 25-25 | 30 | todas | rm5 | 0 | — | — |
| 1323 | Gorro de Hechicero Caótico (RM +5) | 25-25 | 30 | todas | rm5 | 0 | — | — |
| 1278 | Casco de Cruzado | 25-25 | 30 | todas |  | 0 | — | — |
| 1279 | Casco Infernal | 25-25 | 30 | todas |  | 0 | — | — |
| 1605 | Yelmo de Acero | 24-28 | 35 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 34000 | 38,123,56,124,19,70,26,23,149 | — |
| 362 | Gafas de Ruthnar | 25-30 | 25 | todas |  | 999999999 | — | — |
| 601 | Yelmo | 25-30 | 40 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 38000 | 38,123,56,124,19,70,26,23,149 | — |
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
| 128 | Escudo de Hierro | 7-7 | 6 | no Mag+Lad+Bar+Dru+Pes+Leñ+Car+Sas |  | 2000 | 80 | — |
| 1358 | Escudo Arcano | 7-7 | 25 | no Mag |  | 1420 | — | Herrero (100) |
| 996 | Escudo de Hierro +1 | 7-9 | 12 | no Mag+Lad+Bar+Dru+Pes+Leñ+Car+Sas |  | 3000 | 80 | — |
| 1000 | Escudo de Hierro +2 | 8-10 | 18 | no Mag+Lad+Bar+Dru+Pes+Leñ+Car+Sas |  | 4500 | 80 | — |
| 133 | Escudo Imperial | 10-12 | 24 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 8000 | 80 | — |
| 995 | Escudo Imperial +1 | 11-13 | 30 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 12000 | 80 | — |
| 657 | Escudo Real | 12-14 | 35 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 18000 | 80 | — |
| 1088 | Escudo de Reflexión (RM +15) | 13-13 | 32 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig | rm15 | 0 | — | Herrero (100) |
| 999 | Escudo De Plata +2 | 13-15 | 40 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 30000 | 80 | — |
| 1180 | Escudo de Reflexión (RM +30) | 14-14 | 38 | Cle+Gue+Gla+Pal+Caz | rm30 | 0 | — | — |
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
| 389 | Martillo de Herrero | 0-0 | 0 | todas |  | 250 | 80,7 | Herrero (12) |
| 886 | Costurero | 0-0 | 0 | todas |  | 500 | 80 | — |
| 887 | Olla | 0-0 | 0 | todas |  | 500 | 14 | Herrero (12) |
| 15 | Daga | 1-3 | 0 | todas | apuñ | 20 | 80,7 | Herrero (10) |
| 994 | Daga de Corsario | 1-4 | 0 | todas | apuñ | 30 | 7 | — |
| 9 | Horquilla | 1-4 | 0 | Gue+Pal+Caz+Pes+Her+Car |  | 150 | 7 | — |
| 165 | Daga +1 | 2-4 | 0 | todas | apuñ | 200 | 7 | — |
| 164 | Espada Corta | 1-6 | 0 | todas | apuñ | 2000 | 7,16,122,55,125,20,37,18,71,25,22,148 | — |
| 365 | Daga +2 | 3-5 | 4 | todas | apuñ | 800 | 7 | — |
| 1355 | Arco Simple (Newbies) | 3-5 | 0 | no Mag+Gue+Mer | arco | 0 | — | — |
| 460 | Daga (Newbies) | 4-5 | 0 | todas | apuñ | 0 | — | — |
| 366 | Daga +3 | 4-6 | 6 | todas | apuñ | 5000 | 16,122,55,125,20,37,18,71,25,22,148 | — |
| 367 | Daga +4 | 5-7 | 12 | todas | apuñ | 7000 | 16,122,55,125,20,37,18,71,25,22,148 | Herrero (60) |
| 2 | Espada Larga | 4-8 | 0 | no Mag+Lad+Bar+Dru+Sas |  | 350 | 7,16,122,55,125,20,37,18,71,25,22,148 | — |
| 574 | Martillo de Piedra (Newbies) | 2-10 | 0 | todas |  | 0 | — | — |
| 989 | Arco Simple | 5-8 | 0 | no Mag+Gue+Mer | arco | 120 | 44 | — |
| 1356 | Báculo (Newbies) | 4-9 | 0 | Mag+Dru+Nig |  | 0 | — | — |
| 746 | Daga +5 | 6-8 | 18 | todas | apuñ | 9000 | 16,122,55,125,20,37,18,71,25,22,148 | Herrero (65) |
| 19 | Mandoble | 4-10 | 6 | Gue+Ase+Pal+Caz+Her+Car+Mer |  | 1800 | 7 | — |
| 125 | Sable | 4-10 | 6 | Cle+Gue+Ase+Gla+Pal+Her+Mer |  | 2000 | 16,122,55,125,20,37,18,71,25,22,148 | — |
| 743 | Espada Corta +1 | 6-11 | 24 | todas | apuñ | 11000 | 16,122,55,125,20,37,18,71,25,22,148 | Herrero (70) |
| 1001 | Arco Simple Reforzado | 7-10 | 0 | no Mag | arco | 1600 | 44 | — |
| 710 | Báculo del Deseo (DM +10) | 6-12 | 35 | Mag+Dru+Nig | staff | 0 | — | Herrero (65) |
| 123 | Espada Vikinga | 6-12 | 8 | Gue+Pal+Her+Mer |  | 3200 | 7 | — |
| 1181 | Báculo de Hechicero (DM +10) | 6-12 | 35 | Mag+Dru+Nig | staff | 0 | — | Herrero (65) |
| 559 | Daga de Plata | 8-12 | 30 | todas | apuñ | 13000 | 16,122,55,125,20,37,18,71,25,22,148 | Herrero (75) |
| 399 | Cimitarra | 6-14 | 9 | no Mag+Bar+Dru+Pes+Leñ+Min+Car+Sas |  | 4350 | 16,122,55,125,20,37,18,71,25,22,148 | — |
| 479 | Arco Compuesto | 9-12 | 6 | no Mag+Ase | arco | 1800 | 44 | — |
| 1251 | Báculo Óseo | 9-12 | 6 | Mag+Dru+Nig |  | 3000 | 80,47,61 | — |
| 159 | Hacha Bárbara | 7-15 | 10 | Gue+Pal+Her+Leñ+Car+Mer |  | 4986 | 7 | — |
| 1607 | Daga de Acero | 10-13 | 35 | todas | apuñ | 15000 | 16,122,55,125,20,37,18,71,25,22,148 | — |
| 748 | Kodachi | 10-14 | 11 | Gue+Ase+Pal+Her |  | 6345 | 7 | — |
| 126 | Alabarda | 8-16 | 10 | Gue+Pal+Her+Mer |  | 5290 | 16,122,55,125,20,37,18,71,25,22,148 | — |
| 749 | Ballesta | 10-14 | 10 | no Mag | arco | 2500 | 44 | — |
| 564 | Arco de Cazador Abismal | 9-16 | 0 | todas | C1 arco | 0 | — | — |
| 655 | Arco de Cazador Imperial | 9-16 | 0 | todas | R1 arco | 0 | — | — |
| 1249 | Báculo del Orden (DM +4) | 10-15 | 0 | todas | R1 staff | 0 | — | — |
| 1250 | Báculo de la Destrucción (DM +4) | 10-15 | 0 | todas | C1 staff | 0 | — | — |
| 400 | Báculo Arcano | 10-16 | 12 | Mag+Dru+Nig |  | 5000 | 80,47,61 | — |
| 1608 | Daga Curva | 11-15 | 40 | todas | apuñ | 18000 | 16,122,55,125,20,37,18,71,25,22,148 | — |
| 709 | Arco Reforzado | 11-16 | 16 | Gue+Dru+Gla+Pal+Caz+Mer | arco | 4000 | 44 | Carpintero (95) |
| 124 | Katana | 9-19 | 12 | Gue+Ase+Pal+Her |  | 5785 | 7 | — |
| 129 | Hacha de Dos Filos | 8-20 | 12 | Gue+Gla+Pal+Her+Leñ+Min+Mer |  | 6974 | 16,122,55,125,20,37,18,71,25,22,148 | — |
| 1261 | Daga Ígnea | 12-17 | 30 | todas | apuñ | 2014 | — | Herrero (90) |
| 401 | Martillo de Piedra | 12-17 | 15 | Cle+Gue+Pal+Her+Leñ+Min+Mer |  | 7000 | 16,122,55,125,20,37,18,71,25,22,148 | — |
| 478 | Arco de Cazador | 12-18 | 22 | Caz | arco | 7000 | 44 | Carpintero (90) |
| 1080 | Hacha de Dos Filos +1 | 11-21 | 16 | Gue+Gla+Pal+Her+Mer |  | 8354 | 16,122,55,125,20,37,18,71,25,22,148 | — |
| 1094 | Hacha Orca | 15-17 | 24 | Gue+Pal+Her+Mer |  | 5432 | 7 | — |
| 740 | Daga Infernal | 14-19 | 45 | todas | apuñ | 2131 | — | Herrero (100) |
| 899 | Arco Élfico | 14-19 | 28 | Caz | arco | 10000 | 44 | Carpintero (100) |
| 1248 | Báculo de Aquâlin | 16-17 | 18 | Mag+Dru+Nig |  | 6000 | 47,61 | — |
| 1144 | Martillo de Guerra | 15-19 | 20 | Cle+Gue+Gla+Pal+Her+Mer |  | 9000 | 16,122,55,125,20,37,18,71,25,22,148 | — |
| 569 | Spatha | 16-19 | 25 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig |  | 11000 | 16,122,55,125,20,37,18,71,25,22,148 | — |
| 403 | Espada de Plata | 15-21 | 30 | Cle+Gue+Ase+Pal+Her+Nig |  | 12500 | 7,16,122,55,125,20,37,18,71,25,22,148 | — |
| 1246 | Hacha de Piedra | 15-21 | 30 | Gue+Gla+Pal+Her+Mer |  | 12000 | 7,16,122,55,125,20,37,18,71,25,22,148 | — |
| 1612 | Arco Largo | 15-21 | 34 | Caz | arco | 14000 | 44 | — |
| 1252 | Báculo de Larzüll | 17-20 | 24 | Mag+Dru+Nig |  | 9000 | 47,61 | Herrero (100) |
| 906 | Sica de Lazurt | 18-20 | 34 | Gue+Pal+Her |  | 7200 | — | Herrero (85) |
| 1245 | Hacha de Plata Ligera | 18-20 | 28 | Gue+Pal+Her+Mer |  | 0 | — | Herrero (75) |
| 984 | Espada de Tierra | 17-21 | 35 | Cle+Gue+Ase+Gla+Pal+Caz+Mer+Nig |  | 14000 | 16,122,55,125,20,37,18,71,25,22,148 | — |
| 1609 | Báculo de Roble (DM +2) | 17-21 | 30 | Mag+Dru+Nig | staff | 12000 | 47,61 | — |
| 744 | Espada de Lazurt | 17-22 | 30 | Cle+Gue+Pal+Her |  | 2320 | — | Herrero (83) |
| 1247 | Hacha de Piedra +1 | 18-21 | 35 | Gue+Gla+Pal+Her+Mer |  | 14000 | 7,16,122,55,125,20,37,18,71,25,22,148 | — |
| 1147 | Báculo de Garveloth (DM +20) | 17-22 | 38 | Mag | staff | 0 | — | — |
| 1610 | Báculo Rúnico (DM +3) | 18-21 | 35 | Mag+Dru+Nig | staff | 16000 | 47,61 | — |
| 1613 | Arco de Guerra | 16-23 | 40 | Caz | arco | 18000 | 44 | — |
| 398 | Sica | 17-23 | 40 | Gue+Pal+Her |  | 15000 | 7 | — |
| 1148 | Martillo de Guerra +1 | 20-20 | 30 | Cle+Gue+Pal+Her+Mer |  | 0 | — | Herrero (80) |
| 905 | Espada De Hielo | 17-23 | 40 | Cle+Gue+Pal+Caz+Mer |  | 16000 | 16,122,55,125,20,37,18,71,25,22,148 | — |
| 1611 | Báculo de Cristal (DM +5) | 18-22 | 40 | Mag+Dru+Nig | staff | 22000 | 47,61 | — |
| 1243 | Hacha de Plata | 18-23 | 30 | Gue+Gla+Pal+Her+Mer |  | 0 | — | Herrero (70) |
| 978 | Espada de Guerrero Abismal | 18-23 | 0 | todas | C1 | 0 | — | — |
| 979 | Espada Imperial | 18-23 | 0 | todas | R1 | 0 | — | — |
| 904 | Sica de Fuego | 18-25 | 32 | Gue+Pal+Her |  | 0 | — | Herrero (83) |
| 1257 | Espada Saramiana | 20-23 | 40 | Gue+Pal+Her+Mer |  | 10120 | — | Herrero (97) |
| 1244 | Hacha Saramiana | 19-24 | 35 | Gue+Gla+Pal+Her+Mer |  | 4210 | — | Herrero (90) |
| 747 | Espada de Lazurt +1 | 19-25 | 35 | Cle+Gue+Pal+Her |  | 0 | — | Herrero (95) |
| 1192 | Espada de Aire | 20-24 | 38 | Cle+Gue+Ase+Gla+Pal+Caz+Mer+Nig |  | 0 | — | — |
| 668 | Harbinger Kin | 25-26 | 45 | Gue |  | 0 | — | Herrero (100) |
| 1095 | Espada Argentum | 25-29 | 40 | todas |  | 0 | — | — |
| 1259 | Espada de Oro | 26-30 | 42 |  |  | 0 | — | — |
| 402 | Espada Matadragones | 385-430 | 35 | Gue |  | 250000 | — | Herrero (12) |
| 666 | Arco Cazademonios | 20-60 | 45 | Caz | arco | 56320 | — | Carpintero (100) |
| 671 | Daga Arrojadiza | 1-3 | 0 | todas |  | 10 | 7 | — |
| 751 | Daga Arrojadiza +1 | 2-4 | 0 | todas |  | 14 | 7 | — |
| 576 | Daga Arrojadiza (Newbies) | 4-5 | 0 | todas |  | 0 | — | — |
| 741 | Jabalina | 6-12 | 4 | Gue+Gla |  | 24 | 44 | — |
| 656 | Lanza | 9-13 | 6 | Gue+Gla |  | 30 | 16,122,55,125,20,37,18,71,25,22,148 | — |
| 980 | Hacha Arrojadiza | 8-15 | 20 | Gue+Gla+Mer |  | 60 | 7 | — |
| 742 | Lanza +1 | 10-14 | 8 | Gue+Gla |  | 40 | 7 | — |
| 1241 | Hacha Arrojadiza +1 | 8-16 | 25 | Gue+Gla+Mer |  | 70 | 7 | — |
| 720 | Shuriken | 9-16 | 24 | Ase+Lad |  | 80 | 80 | — |
| 1594 | Arpón Común | 15-20 | 13 | Mer |  | 0 | — | — |
| 1595 | Arpón Reforzado | 17-22 | 22 | Mer |  | 0 | — | — |
| 1596 | Arpón Incendiario | 19-24 | 30 | Mer |  | 0 | — | — |

## Apéndice B — Candidatos para sets PvE y premios

Objetos de pelea que no se venden ni se fabrican (de GM, quests o sin uso). No se usaron en este
plan para dejarlos libres. Los tres que tenían golpe 6000+ (1147, 1192, 1259) se pueden conseguir
jugando, así que D-413 les devolvió el golpe de CoverAO V0.9. D-413 sacó de esta lista los que ahora
vende la tienda (Escudo Real, Escudos de Hierro +1/+2, Imperial +1, Espadas de Hielo y Tierra).

| obj | nombre | tipo | def/daño | niv | clases | nota |
|---|---|---|---|---|---|---|
| 362 | Gafas de Ruthnar | casco | 25-30 | 25 | todas | |
| 652 | Escudo Legendario | escudo | 20-20 | 45 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig | |
| 654 | Escudo del Caballero | escudo | 20-20 | 45 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig | |
| 659 | Casco Imperial | casco | 20-20 | 25 | todas | |
| 660 | Casco Caótico | casco | 20-20 | 25 | todas | |
| 667 | Corona Imperial | casco | 15-25 | 25 | todas | |
| 736 | Escudo CoverAO | escudo | 20-20 | 45 | Cle+Gue+Ase+Gla+Pal+Caz+Her+Mer+Nig | |
| 992 | Gorro Mágico (RM +10) | casco | 15-15 RM10 | 24 | Cle+Mag+Bar+Dru+Nig | |
| 993 | Gorro Mágico (RM +20) | casco | 20-20 RM20 | 35 | Cle+Mag+Bar+Dru+Nig | |
| 1095 | Espada Argentum | arma | 25-29 | 40 | todas | |
| 1147 | Báculo de Garveloth (DM +20) | arma | 17-22 DM20 | 38 | Mag | lo vende el Gran Hechicero Garveloth (614); D-413: tenía 6000 (pegaba 9000), valores de V0.9 |
| 1180 | Escudo de Reflexión (RM +30) | escudo | 14-14 RM30 | 38 | Cle+Gue+Gla+Pal+Caz | |
| 1192 | Espada de Aire | arma | 20-24 | 38 | Cle+Gue+Ase+Gla+Pal+Caz+Mer+Nig | la suelta el Golem protector del Aire (601); D-413: tenía 7000, valores de V0.9 |
| 1259 | Espada de Oro | arma | 26-30 | 42 |  | la suelta el Golem de oro (575); ninguna clase la puede usar (como en V0.9); D-413: tenía 15000 |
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
| C1 | Asesino, Ladrón (+ Bajos) | cuerpo liviano | tienda media, 25–35 | 32–36,5 | herrero de armaduras | cuero tachonado oscuro, capucha | D-413: Pantalones Arábicos (25), Rojos (30) y Cuero Tachonado (35, con el cuerpo de la Cuero Endurecido); falta el diseño propio y la versión corta |
| C2 | Asesino, Ladrón (+ Bajos) | cuerpo liviano | Sacro II, 40 | 41–45 | herrería (pieles + lingotes) | cuero endurecido negro con placas en hombros | Armadura de Pieles (40) |
| C3 | Asesino, Ladrón, Bardo (+ Bajos) | cuerpo liviano | Sacro IV, 50 | 46–50 | herrería | cuero de dragón, tonos ocres o violetas | Cuero Endurecido RM +10 (44) |
| C4 | Mago, Clérigo, Bardo, Druida (+ Bajos) | túnica | Sacro III, 45 | 40–44 | sastrería | túnica larga bordada con runas, capucha | Absorción Mágica RM +5 (40) |
| C5 | Mago, Clérigo, Bardo, Druida, Nigromante | gorro | Sacro IV, 50 | 26–30 | sastrería | gorro alto dorado a juego con la Túnica Dorada | Gorro Arcano (25) |
| C6 | Mago, Clérigo, Bardo, Druida, Nigromante (+ Bajos) | túnica | tienda máxima, 40 | 31–36 | sastre de ciudad | túnica gris/azul lisa, sin marca de clase | **placeholder**: Túnica de Druida (se ve "de druida" en todas las clases) |
| C7 | pesadas (Bajos) | cuerpo pesado | tienda 20, 30, 35 y 40 | 28 / 35,5 / 37,5 / 39,5 | herrero de armaduras | Ropaje Reforzado, Coraza Clerical, Placas Azul y Roja cortas | Placas Completa (Bajos) (33, nivel 25) hasta el Sacro I |
| C8 | pesadas y livianas (Bajos) | cuerpo | tienda 15 | 25 | herrero de armaduras | Cota de Mallas +1 corta | Armadura de Cazador (Bajos) (22,5, nivel 10) |
| C9 | túnicas (Bajos) | túnica | Sacro II, 40 / Sacro III, 45 | 40 / 42 | sastrería | Absorción Mágica RM +5 corta; C4 corta | Absorción Mágica RM +15 (Bajos) (35,5) hasta la Dorada (Bajos) |
| C10 | Asesino, Ladrón, Bardo (Bajos) | cuerpo liviano | Sacro III, 45 | 44 | herrería | Cuero Endurecido RM +10 corto | Armadura de Pieles (Bajos) (40) |
| C11 | túnicas (Bajos) | túnica | 1–7 | 5–10 | sastre | Túnica de Aprendiz corta | ropa común de bajos (0–2) |
| C12 | pesadas de la Milicia (+ Bajos) | cuerpo pesado | facción 1.ª y 2.ª, 40 / 43 | 45–49 / 48–52 | Intendente de la Milicia | placas naranjas y doradas | Vestimentas de Miliciano (1588, cuero naranja) y la 420/421 |
| C13 | Milicia, todas | cuerpos de 2.ª jerarquía | facción 2.ª, 43 | ídem | Intendente de la Milicia | variante más ornamentada de la 1.ª | se repite el cuerpo de la 1.ª |
| C14 | Asesino, Ladrón (Armada, Caos, Milicia) | cuerpo liviano de facción | facción 1.ª y 2.ª | 39–43 / 41–45 | intendentes | cuero azul (Armada), rojo y negro (Caos), naranja (Milicia) | la del Asesino de cada facción (420/421 en la Milicia) |
| C15 | pesadas (Bajos), Armada Real | cuerpo pesado de 2.ª | facción 2.ª, 43 | 48–52 | Intendente Mayor | placas azules cortas | 323 (blanca y dorada) |
| C16 | Asesino, Ladrón | Armadura de Cuero Tachonado (1603, creada en D-413) | tienda 35 | 35–38 | Vendedor General | cuero tachonado oscuro | usa el cuerpo y el ícono de la Armadura de Cuero Endurecido (998) |
| C17 | cascos | Yelmo de Hierro (1604, D-413) | tienda 30 | 23–26 | herrero de armaduras | yelmo cerrado de hierro | usa el casco y el ícono del Almete de Hierro (131) |
| C18 | cascos | Yelmo de Acero (1605, D-413) | tienda 35 | 24–28 | herrero de armaduras | yelmo de acero pulido | usa el casco y el ícono de la Celada (405) |
| C19 | Mago, Bardo, Druida | Gorro de Hechicería (Experto) (1606, D-413) | tienda 35 | 16–18 | sastre | gorro de hechicería con ribete plateado | usa el del Adepto (1240) |
| C20 | dagas | Daga de Acero (1607, D-413) | tienda 35 | 10–13 | herrero de armas | daga de hoja ancha | ícono de la Daga +4 (367) |
| C21 | dagas | Daga Curva (1608, D-413) | tienda 40 | 11–15 | herrero de armas | daga curva | ícono de la Daga de Plata (559) |
| C22 | Mago, Druida, Nigromante | Báculo de Roble (DM +2) (1609, D-413) | tienda 30 | 17–21 | hechizos de mago / nigromante | báculo de madera con hojas | ícono del Báculo Arcano (400) |
| C23 | ídem | Báculo Rúnico (DM +3) (1610, D-413) | tienda 35 | 18–21 | ídem | báculo con runas | ícono del Báculo Óseo (1251) |
| C24 | ídem | Báculo de Cristal (DM +5) (1611, D-413) | tienda 40 | 18–22 | ídem | báculo con cristal en la punta | ícono del Báculo del Orden (1249) |
| C25 | Cazador | Arco Largo (1612, D-413) | tienda 34 | 15–21 | carpintero | arco largo de tejo | ícono del Arco Reforzado (709) |
| C26 | Cazador | Arco de Guerra (1613, D-413) | tienda 40 | 16–23 | carpintero | arco recurvo reforzado | ícono del Arco Élfico (899) |
| C27 | livianas y túnicas (Bajos) | cuerpos cortos de tienda | 12–35 | como los altos | herrero de armaduras / sastre | Ropaje Reforzado, Pantalones (y Rojos), Cuero Tachonado, Túnica Ceremonial, Infernal y de Clérigo cortas | los bajos saltan de 10 a 40 (livianas) y tienen escalones cada 5–10 en túnicas (ver "Pendiente") |

Si se dibujan, los nombres pueden llevar el sufijo de tramo ("Armadura de Cuero Sacra", "Túnica
Sacra III"), como pidió el dueño para lo que arman las profesiones.
