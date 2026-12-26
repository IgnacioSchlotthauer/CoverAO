# Matriz de combate 1 vs 1 (PLAN-COMBATE 1.3)

Simulación de duelos entre todas las clases jugables a niveles 1, 15, 30, 40 y 50, con y sin
pociones, sobre el servidor Rust real (paquetes de cliente, intervalos de `Server.ini`, reloj
simulado, datos de `Servidor/` con `datos-editados/` encima). Sirve para detectar resultados
imposibles y errores del port, y como base de números para 2.1 (errores) y 2.2 (balance).

- Simulador: `server-rs/crates/ao-server/tests/matriz_combate.rs`.
- Datos crudos de la corrida (detalle de las 822 celdas, fichas de equipo y anomalías
  automáticas): [`MATRIZ-COMBATE-datos.md`](MATRIZ-COMBATE-datos.md).
- Corrida: 822 enfrentamientos × 20 duelos (semillas distintas, repetibles), 545 s reales con 3
  hilos en `--release`, el 16/12/2026 sobre los datos de `datos-editados` de ese momento (ya con
  D-301). Si cambian `obj.dat`, `NPCs.dat`, `Hechizos.dat` o `Balance.dat` hay que volver a
  correrla.

## Cómo correrlo

```sh
cd server-rs
# Humo (entra en `cargo test`, ~1,5 s en release, ~5 s en debug): Guerrero vs Mago y
# Cazador vs Paladín a nivel 30 por paquetes, con daño, flechas y muerte verificados.
cargo test -p ao-server --test matriz_combate

# Matriz completa (~9 min en release con 3 hilos):
cargo test --release -p ao-server --test matriz_combate -- --ignored --nocapture matriz_completa
# Variables: MATRIZ_REPS=20  MATRIZ_HILOS=3  MATRIZ_NIVELES=1,15,30,40,50
#            MATRIZ_SALIDA=<archivo .md> (por defecto temp/matriz-combate.md)
#            MATRIZ_TOPE_S=300 (tope de un duelo)  MATRIZ_SIN_RAZAS=1 (saltea razas y trabajadores)
#            MATRIZ_DEPURAR=1 (imprime los mensajes de consola después de cada hechizo)

# Catálogo de tiendas, hechizos de daño y equipo elegido por clase y nivel:
cargo test --release -p ao-server --test matriz_combate -- --ignored --nocapture catalogo_de_tiendas
```

## Método y supuestos

- **Camino real**: se crea la cuenta y el personaje por `CreateNewAccount`/`ConnectAccount`/
  `LoginNewChar`, se equipa con `EquipItem`, se aprenden hechizos usando el pergamino
  (`UseItem`), se camina con `Walk`, se gira con `ChangeHeading`, se pega con `Attack`, se tira
  con `CastSpell` + `WorkLeftClick` (MAGIA), se dispara con `WorkLeftClick` (PROYECTILES) y se
  toman pociones con `UseItem`. Nada se calcula en el test: el resultado sale de los paquetes
  `UserHittedUser`, `UserSwing`, `BlockedWithShieldOther` y los mensajes de consola, y se
  compara con la vida que pierde el rival en `World`.
- **Tiempo**: reloj simulado (`w.ticks`), `game_timer` cada 40 ms y `auditoria_timer` cada
  1000 ms. Intervalos de `Server.ini`: golpe 1500 ms, hechizo 1400, flechas 1400, combo
  golpe↔hechizo 400 (`combo_estricto`), paso 200 ms. Pociones cada 450 ms (lo que deja el
  cliente VB6 con la U, `INT_USEITEMU`, Declares.bas:82; el servidor permitiría 125 ms).
- **Arena**: mapa 1, rectángulo de 11 × 5 con trigger 6 (zona de pelea) y sin NPCs. Los dos
  arrancan a 6 baldosas en la misma fila; el orden de actuación dentro de cada tick es al azar.
  Un duelo termina con una muerte o a los 300 s (empate).
- **Clases**: las 12 de combate (Mago, Clérigo, Guerrero, Asesino, Ladrón, Bardo, Druida,
  Gladiador, Paladín, Cazador, Mercenario, Nigromante), humanas. Trabajadores (Pescador,
  Herrero, Leñador, Minero, Carpintero, Sastre) sólo a nivel 30 contra Guerrero y Mago. Razas
  (Elfo, Elfo Oscuro, Gnomo, Enano, Orco) a nivel 40 para Guerrero, Mago, Cazador, Paladín,
  Asesino y Clérigo, contra la misma clase humana.
- **Atributos** (fijos, como una tirada buena de creación antes de los modificadores de raza):
  clases de golpe F18 A18 C18 I10 Car6; clases de magia I18 A18 C18 F10 Car6.
- **Niveles**: se sube con `check_user_level` (vida, maná y golpe como en el juego). Skills de
  combate (armas, proyectiles, magia, evasión, tácticas, escudos, artes, apuñalar, resistencia,
  meditar) al tope del nivel (`level_skill`).
- **Equipo**: lo mejor que vende algún NPC comerciante (`Comercia=1`) y que el `EquipItem` real
  acepta para esa clase, raza y nivel: arma, arco y flechas (Cazador, 500), armadura, casco
  (`SubTipo=1`), escudo (`SubTipo=2`) y anillo con defensa mágica. Sin objetos de facción ni de
  newbie. Las armas arrojadizas se descartan (no pegan con `Attack`, D-165).
- **Hechizos**: se aprenden los pergaminos de daño vendidos que la clase puede usar. Se elige
  el que más daño hace en 5 lanzamientos con el maná lleno (promedio × min(maná/costo, 5)), para
  no abrir con uno que vacía el maná de una vez.
- **IA**:
  - *Mago* (Mago, Druida, Nigromante con hechizo): tira desde donde está cada vez que el
    intervalo y el maná dan; sin maná camina y pega.
  - *Híbrido* (Clérigo, Asesino, Bardo, Paladín): camina, pega al lado y tira el hechizo cuando
    puede (respetando el combo de 400 ms).
  - *Cuerpo a cuerpo* (Guerrero, Ladrón, Gladiador, Mercenario, trabajadores): camina hasta
    quedar al lado en línea recta, gira y pega en cada intervalo.
  - *Arquero* (Cazador): dispara en rango (|dx| ≤ 8, |dy| ≤ 6) en cada intervalo de flechas.
  - Si lo desarman vuelve a equipar el arma (como haría un jugador).
  - *Con pociones*: 100 rojas y 100 azules; roja con vida < 65 %, azul con maná < 2 hechizos.
  - Nadie paraliza, inmoviliza, se aleja ni se cura con hechizos: los magos pierden su mejor
    herramienta (mantener distancia), así que su fila es una cota inferior.

## Lectura rápida

Esta sección es la lectura de la **primera corrida** (antes de 2.1). Lo que cambió después está en
las secciones "Después de…" de abajo; en particular:

- *Ya corregido*: el Mercenario tiene sus entradas en `Balance.dat` (D-343: `MODVIDA` 9,5 como el
  Paladín, ataque y daño de guerrero liviano) y queda en 31–53 %; el Sastre sigue sin pelear.
  *Proyectil mágico* cuesta 6 de maná y hace 2–7 (D-360); la *Túnica de Nigromante* pide clase y
  nivel (D-343).

Lectura original:

- **Mercenario (y Sastre) no podían ganar**: 0–4 % en todos los niveles. No tenían entradas en
  `Balance.dat` (dato original, D-310): todos sus modificadores eran 0 ⇒ ataque, evasión y daño
  físico 0 y `MODVIDA` 0 (49 HP a nivel 30, 68 a nivel 50; un Guerrero tiene 301 y 486).
- **Nivel 1**: todo se decidía en el primer golpe o hechizo (mediana 0,5 s). Los que tienen maná
  mataban con *Proyectil mágico*, que costaba 0 de maná y hacía 10–30 contra 16–21 HP; los de golpe
  perdían porque todos vestían la *Túnica de Nigromante* (def. 30–35) que se vendía sin nivel
  mínimo ni restricción de clase, y una Espada Larga casi no la pasaba.
- **Desde nivel 15**: Paladín, Cazador y Guerrero dominan (70–91 % del total de su fila),
  siguen Clérigo (61–79 %) y Asesino (38–71 %). El Mago es el peor de los de maná (27–38 % sin pociones, 9–26 % con pociones) y
  pierde 0/20 contra Guerrero, Paladín y Cazador desde nivel 30: con evasión 0,2 recibe
  83–100 % de los golpes y dos golpes de Sica (hasta 178 a nivel 30, 224 a nivel 50) lo matan,
  mientras él hace 50–55 de DPS con *Corriente eléctrica*.
- **Ladrón**: 12 % en todos los niveles; sólo le gana al Mercenario. Cimitarra (la mejor que
  acepta), daño de clase 0,8 y túnica: 3–8 de DPS contra 60–100 del resto.
- **Con pociones**: la roja cura 30 cada 450 ms (66 HP/s; con el intervalo del servidor serían
  240 HP/s), más que el DPS de Ladrón, Mago y Mercenario: Ladrón vs Ladrón y Mercenario vs
  Mercenario empatan siempre a los 300 s, Mago vs Mago a nivel 30 empata 19 de 20. Los de golpe
  fuerte suben a 85–91 %.
- **TTK** (mediana de las celdas entre clases de combate, sin Mercenario): sin pociones 0,5 s
  (niv 1), 3,5 s (15), 3,9 s (30), 4,4 s (40), 5,1 s (50); con pociones 0,6 / 64 / 27 / 16 /
  15 s. Ninguna celda pasa de 5 min salvo los empates por pociones.
- **No apareció ningún error del port en el camino de la pelea**: ningún golpe con daño
  negativo, ningún hechizo de daño que quite 0 o "falle en silencio", ninguna clase con 0 % de
  acierto, cada flecha disparada gastó exactamente una flecha, y la vida que pierde la víctima
  coincide con el daño informado (salvo curación con pociones y el exceso del último golpe).
  Lo raro que sale es dato original o comportamiento del VB6 (ver Anomalías).

## Después de 2.1 (D-340..D-343)

Corrida reducida (`MATRIZ_REPS=8`, 822 celdas, 50 s en release) con los arreglos del paso 2.1:
`Balance.dat` completo (Mercenario, Sastre, Nigromante sin armas, Carpintero 10 → 1), mínimos y
máximos de Proyectil Mágico y Apocalipsis, túnicas de clase de magia con el nivel y las clases de
V0.9, escudo sin skills, laúd equipado. Las tablas de abajo son de **antes** (20 duelos).

% total de la fila sin pociones (con pociones entre paréntesis):

| nivel | Mago | Cler | Guer | Ases | Ladr | Bard | Drui | Glad | Pala | Caza | Merc | Nigr |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 69 (69) | 80 (66) | 23 (30) | 65 (74) | 12 (10) | 68 (71) | 74 (67) | 24 (26) | 26 (23) | 61 (61) | **25 (28)** | 76 (71) |
| 15 | 32 (20) | 69 (71) | 66 (95) | 61 (40) | 3 (0) | 42 (32) | 45 (30) | 31 (40) | 77 (79) | 76 (85) | **48 (51)** | 47 (51) |
| 30 | 23 (0) | 77 (61) | 72 (86) | 57 (66) | 5 (9) | 50 (20) | 45 (29) | 35 (35) | 81 (88) | 81 (88) | **38 (58)** | 39 (50) |
| 40 | 21 (5) | 74 (53) | 82 (92) | 56 (65) | 3 (8) | 47 (22) | 33 (29) | 36 (39) | 77 (81) | 85 (91) | **54 (68)** | 28 (48) |
| 50 | 20 (14) | 73 (62) | 74 (90) | 55 (59) | 4 (3) | 54 (26) | 35 (28) | 32 (36) | 80 (78) | 83 (89) | **54 (65)** | 33 (44) |

- **Mercenario**: de 0–4 % a 25–54 % sin pociones (51–68 % con pociones desde nivel 15); 282 HP a
  nivel 30 y 474 a nivel 50 (antes 49 y 68; Guerrero 301 y 486). Queda en el medio de la tabla,
  con el Gladiador por debajo.
- **Sastre** (nivel 30): 192 HP (antes 48), contra Mago dura 3,9 s en vez de 0,5 y contra Guerrero
  4,9 s en vez de 0,6, con 50 % de acierto (antes 0 %) y golpes de hasta 42. Sigue perdiendo
  siempre, como los otros trabajadores.
- **Carpintero** (evasión 10 → 1): ya no esquiva el 91 % de los golpes del Guerrero (le acierta
  31 %); antes le ganaba 9 de 20, ahora 0 de 8, como Herrero y Sastre.
- **Nivel 1**: la mediana de TTK pasa de 0,5 a 0,6 s y los duelos que se definen con el primer
  hechizo de 11 a 8 celdas: Proyectil Mágico sigue haciendo 10–30 (más el bonus de nivel) gratis
  contra 16–21 HP, así que los de maná siguen en 65–80 % (balance, 2.2). Los de golpe ya no visten
  la Túnica de Nigromante (ni la de Clérigo, Infernal...: piden nivel 4–22 y clase de magia), sino
  el Traje Estival (467, def. 20–30, sin requisitos tampoco en V0.9) o el Traje de Novio: queda
  para 2.2.
- Desde nivel 15 el resto no cambia (±5 puntos, ruido de 8 duelos): Paladín, Cazador y Guerrero
  arriba; Mago 20–32 %; Ladrón 3–5 %.

## Después de 2.2 (hechizos y pociones, D-360/D-361)

Corrida reducida (`MATRIZ_REPS=8 MATRIZ_SOLO_TIENDA=1 MATRIZ_SIN_RAZAS=1`, 40 s en release; sólo
equipo de tienda, como las corridas anteriores, para comparar) con la auditoría de hechizos
([AUDITORIA-HECHIZOS.md](AUDITORIA-HECHIZOS.md): Proyectil mágico 6 de maná y 2–7, escalera de
daño con menos maná, Ráfaga ígnea sólo contra criaturas, Semillas de fuego 70–90, curaciones) y
una poción cada 500 ms (`IntervaloPociones`). El simulador sigue intentando una poción cada 450 ms:
la adelantada se ignora y la vuelve a pedir en el tick siguiente, así que toma una cada ~520 ms
(antes 450). La corrida tomó también los cambios de `obj.dat`/`NPCs.dat` que el paso de
equipamiento tenía a medio hacer en ese momento; hay que repetirla cuando ese paso termine.

% total de la fila sin pociones (con pociones entre paréntesis):

| nivel | Mago | Cler | Guer | Ases | Ladr | Bard | Drui | Glad | Pala | Caza | Merc | Nigr |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 38 (15) | 64 (57) | 69 (79) | 69 (58) | 21 (48) | 49 (30) | 36 (14) | 47 (66) | 50 (73) | 81 (90) | 45 (68) | 38 (11) |
| 15 | 33 (18) | 72 (70) | 69 (86) | 69 (56) | 2 (0) | 38 (31) | 47 (32) | 32 (30) | 76 (86) | 74 (84) | 46 (54) | 44 (46) |
| 30 | 24 (0) | 67 (71) | 77 (83) | 69 (66) | 5 (8) | 46 (32) | 50 (26) | 29 (27) | 83 (91) | 81 (85) | 30 (56) | 43 (47) |
| 40 | 21 (4) | 70 (53) | 78 (85) | 75 (66) | 3 (8) | 45 (24) | 33 (28) | 34 (42) | 82 (88) | 82 (85) | 50 (69) | 27 (42) |
| 50 | 16 (5) | 66 (61) | 73 (90) | 72 (65) | 4 (9) | 50 (25) | 41 (25) | 29 (44) | 82 (82) | 80 (85) | 50 (62) | 33 (43) |

- **Nivel 1**: se terminó el dominio de los de maná. Antes (2.1) Mago 69, Clérigo 80, Druida 74,
  Nigromante 76 y Bardo 68 %; ahora 38 / 64 / 36 / 38 / 49 %, y los de golpe suben (Guerrero
  23 → 69, Paladín 26 → 50, Gladiador 24 → 47). El Proyectil mágico ya no es gratis ni mata en
  uno o dos (2–7 contra 16–21 de vida): la mediana de TTK pasa de 0,6 a 3,0 s. (El simulador pone las skills en el tope del nivel: con magia 3 un
  personaje de nivel 1 sólo tiene el Proyectil.)
- **Mago en niveles altos**: 24 / 21 / 16 % en 30 / 40 / 50 (antes 23 / 21 / 20): no se lo subió
  (pedido del dueño: es normal que sea de los peores en el 1 vs 1). Sigue tirando Corriente
  eléctrica; la Descarga eléctrica más barata hace el mismo daño por lanzamiento y la Ráfaga ígnea
  no sirve contra usuarios. El resto de las filas desde nivel 15 se mueve dentro del ruido de 8
  duelos (Semillas de fuego 100–130 → 70–90 no cambia la fila del Druida: la matriz lo hace tirar
  Corriente eléctrica o Implosión).
- **Pociones**: con una cada ~520 ms la roja cura ~58 vida/s (antes 66 al ritmo de 450 ms y 240 al
  del servidor) y los duelos con pociones terminan mucho antes: mediana de TTK 9,9 / 45 / 9,3 / 9,1
  / 8,9 s (niveles 1 / 15 / 30 / 40 / 50; antes 0,6 / 64 / 27 / 16 / 15 s). Empates a 300 s: 40 de
  3120 duelos con pociones, casi todos Ladrón contra Ladrón (8/8 en 15, 30 y 40, 3/8 en 50) y Mago
  contra Mago en nivel 30 (8/8), que hacen menos daño por segundo que lo que cura la roja. Ninguna
  otra celda empata más de 2 de 8.

## Después de 2.5 (equipamiento, D-370/D-371)

Corrida completa (`MATRIZ_REPS=8`, 822 celdas, 45 s en release) con el plan de equipamiento
([PLAN-EQUIPAMIENTO.md](PLAN-EQUIPAMIENTO.md)): trajes cosméticos (defensa tope 6), tienda de 1 a
40 con lo mejor de tienda a 40, equipo Sacro (fabricado) desde 30 y máximo a 50. Incluye la
auditoría de hechizos de 2.2. El catálogo de la matriz suma ahora lo que se fabrica y a igual
defensa elige lo más barato; entre corchetes, la misma corrida con `MATRIZ_SOLO_TIENDA=1` (sólo
tienda, como las corridas anteriores).

% total de la fila sin pociones (con pociones entre paréntesis):

| nivel | Mago | Cler | Guer | Ases | Ladr | Bard | Drui | Glad | Pala | Caza | Merc | Nigr |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 38 (14) | 62 (56) | 70 (79) | 69 (59) | 20 (48) | 49 (30) | 35 (10) | 48 (65) | 50 (73) | 81 (90) | 46 (67) | 38 (15) |
| 15 | 31 (16) | 74 (65) | 68 (84) | 76 (59) | 2 (0) | 44 (33) | 41 (23) | 32 (44) | 74 (85) | 73 (92) | 49 (65) | 41 (36) |
| 30 | 21 (0) | 59 (67) | 74 (77) | 67 (75) | 4 (11) | 52 (44) | 48 (26) | 34 (45) | 80 (92) | 85 (82) | 31 (45) | 43 (32) |
| 40 | 22 (0) | 65 (48) | 79 (83) | 73 (75) | 4 (9) | 42 (29) | 25 (22) | 41 (51) | 80 (86) | 83 (88) | 53 (66) | 32 (38) |
| 50 | 17 (5) | 68 (52) | 73 (83) | 76 (70) | 4 (14) | 51 (32) | 28 (21) | 30 (51) | 79 (77) | 92 (94) | 49 (65) | 30 (34) |

Sólo tienda [`MATRIZ_SOLO_TIENDA=1`]:

| nivel | Mago | Cler | Guer | Ases | Ladr | Bard | Drui | Glad | Pala | Caza | Merc | Nigr |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 38 (14) | 62 (57) | 70 (79) | 69 (58) | 20 (48) | 49 (32) | 35 (7) | 48 (65) | 50 (73) | 81 (90) | 47 (67) | 34 (15) |
| 15 | 30 (17) | 74 (66) | 69 (85) | 70 (53) | 2 (0) | 42 (33) | 42 (26) | 32 (41) | 77 (88) | 74 (86) | 50 (59) | 41 (45) |
| 30 | 25 (0) | 67 (69) | 76 (84) | 66 (64) | 5 (8) | 48 (30) | 49 (30) | 31 (35) | 83 (91) | 81 (83) | 33 (54) | 41 (43) |
| 40 | 22 (4) | 70 (53) | 78 (84) | 75 (72) | 4 (8) | 44 (23) | 33 (29) | 34 (44) | 82 (88) | 82 (84) | 50 (66) | 27 (42) |
| 50 | 16 (7) | 66 (60) | 72 (90) | 73 (68) | 3 (5) | 49 (26) | 42 (26) | 29 (46) | 82 (81) | 80 (85) | 50 (64) | 33 (40) |

- **Nivel 1** casi igual que después de 2.2: los trajes sin requisitos ya no le daban ventaja a
  nadie en la matriz porque el catálogo sólo toma lo que se vende o fabrica con clase y nivel; el
  cambio es para jugadores reales, que podían comprar o recibir esos trajes.
- **Con Sacro (30–50)** las filas se mueven dentro del ruido de 8 duelos (±6 puntos): todos suben
  su defensa a la vez, así que el orden no cambia. Paladín, Cazador y Guerrero siguen arriba; Mago
  16–22 % y Ladrón 3–5 % (balance de 2.2, no de ropa).
- Los que más se mueven con Sacro: Druida a 50 (42 → 28 %; la ficha cambia Túnica de Druida y
  Báculo de Aquâlin por Túnica Dorada y Báculo de Larzüll: la diferencia parece venir del báculo,
  queda para revisar con el paso de armas) y Asesino a 30 con pociones (64 → 75 %: Armadura de
  Pieles 40 y Daga Ígnea contra Cota de Mallas +1 25 y Daga +3).

## Después de 2.6 (correcciones de datos y nudillos, D-390)

Corrida completa (`MATRIZ_REPS=8`, 822 celdas, 58 s en release) después de corregir las
inconsistencias de la guía por clase ([PROGRESION-CLASES.md](PROGRESION-CLASES.md)): claves y
secciones repetidas, Sacro II más fuerte que el I, casco y escudo Sacro IV para Clérigo, Paladín,
Cazador y Asesino, hechizos que nadie podía pagar, vendedores. Novedad del simulador: los
**nudillos** (Hierro 1–5, Plata 3–7 a 13, Oro 5–9 a 25) entran al catálogo y cada clase pelea con
ellos si el golpe promedio de la fórmula del servidor (`ModDañoWrestling`) le gana al de su mejor
arma (`MATRIZ_SIN_NUDILLOS=1` vuelve a sólo armas). Los eligen el Gladiador (×2,1 sin arma contra
×0,85 con arma) y el Bardo (×1,7 contra ×0,75); el resto sigue con armas (el Mago de nivel 1 lleva
los de Hierro en vez de la Daga, pero pelea con hechizos).

% total de la fila sin pociones (con pociones entre paréntesis):

| nivel | Mago | Cler | Guer | Ases | Ladr | Bard | Drui | Glad | Pala | Caza | Merc | Nigr |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 36 (14) | 55 (49) | 60 (72) | 62 (52) | 16 (38) | 74 (79) | 30 (6) | 68 (76) | 46 (62) | 76 (86) | 41 (56) | 38 (9) |
| 15 | 27 (16) | 68 (50) | 65 (77) | 71 (44) | 2 (0) | 65 (57) | 35 (23) | 54 (88) | 72 (81) | 68 (85) | 44 (49) | 32 (27) |
| 30 | 20 (0) | 56 (52) | 71 (66) | 65 (69) | 4 (11) | 67 (72) | 43 (25) | 56 (81) | 75 (84) | 78 (75) | 27 (33) | 40 (26) |
| 40 | 21 (0) | 57 (39) | 72 (77) | 67 (60) | 3 (9) | 60 (62) | 23 (21) | 69 (78) | 74 (80) | 80 (84) | 46 (52) | 27 (29) |
| 50 | 16 (5) | 61 (41) | 66 (72) | 71 (66) | 4 (16) | 61 (65) | 25 (20) | 62 (81) | 73 (73) | 89 (91) | 41 (46) | 27 (28) |

Los mismos datos sin nudillos (`MATRIZ_SIN_NUDILLOS=1 MATRIZ_SIN_RAZAS=1`, 780 celdas):

| nivel | Mago | Cler | Guer | Ases | Ladr | Bard | Drui | Glad | Pala | Caza | Merc | Nigr |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 41 (17) | 62 (57) | 70 (77) | 68 (57) | 20 (50) | 50 (31) | 38 (10) | 47 (64) | 50 (73) | 81 (90) | 45 (67) | 35 (10) |
| 15 | 30 (17) | 75 (69) | 67 (84) | 76 (60) | 2 (0) | 43 (34) | 42 (23) | 32 (40) | 75 (85) | 73 (91) | 49 (65) | 41 (33) |
| 30 | 21 (0) | 59 (67) | 74 (78) | 67 (75) | 4 (11) | 52 (40) | 48 (28) | 34 (46) | 80 (91) | 86 (82) | 31 (46) | 42 (28) |
| 40 | 22 (0) | 65 (49) | 79 (83) | 72 (75) | 4 (9) | 43 (28) | 26 (23) | 40 (52) | 82 (86) | 83 (88) | 53 (64) | 31 (38) |
| 50 | 17 (5) | 67 (52) | 72 (82) | 76 (73) | 4 (16) | 51 (33) | 29 (19) | 30 (50) | 82 (77) | 91 (96) | 47 (60) | 30 (35) |

- **Sin nudillos** las filas quedan como después de 2.5 (±6 puntos, ruido de 8 duelos): los
  arreglos de datos de D-390 no cambian el balance (el Sacro IV nuevo de Paladín y Cazador sólo
  mueve el nivel 50 dentro del ruido).
- **Gladiador con nudillos**: de 30–47 % a 54–69 % sin pociones (76–88 % con pociones), a la altura
  del Guerrero y el Asesino. Es para lo que está hecha la clase (lucha libre ×2,1): **se recomienda
  que use nudillos** y la guía lo dice. Ojo: con los Nudillos de Oro a nivel 40 pega hasta ~310 y a
  veces mata de un golpe a las clases de túnica (como el Cazador con flechas).
- **Bardo con nudillos**: de 43–52 % a 60–74 % (con pociones 62–79 %): pasa al Clérigo y queda
  entre los mejores, siendo además la clase de apoyo con 36 de maná por nivel. Los nudillos no
  tienen restricción de clase (como en V0.9) y el ×1,7 de `Balance.dat` es dato original, así que
  no se tocó: **decisión del dueño** (propuestas: `ModDañoWrestling` del Bardo 1,7 → 1,2, o
  prohibirle los nudillos con `CP` en 1331–1333). Decidido en 2.7: los nudillos paralizan y el
  Bardo más que el resto; su ×1,7 baja a 1,4 (D-411).
- El resto (Clérigo, Guerrero, Druida y Mercenario bajan 3–8 puntos) es el efecto de tener dos
  rivales más fuertes en la tabla, no un cambio propio.

## Después de 2.7 (nudillos que paralizan y Bardo, D-411)

Regla del dueño: *el Bardo con nudillos suele tener probabilidades de paralizar, al igual que
todos, sólo que el Bardo tiene más probabilidades que el resto*. Con `[compat]
nudillos_paralizan` el golpe con nudillos que impacta puede paralizar (fórmula de V0.9
`GolpeParalizaUsuario`/`GolpeParalizaNPC`: `Artes × 0,2 + nivel × 0,66` sobre 500, el Bardo sobre
300; con 100 de Artes a nivel 50, 10,6 % y 17,7 %), 10 s, sin repetir hasta 2 s después. Corridas
completas (`MATRIZ_REPS=8`, 822 celdas, ~30 s en release cada una) con la parálisis prendida.

% total de la fila sin pociones (con pociones entre paréntesis). Con el `ModDañoWrestling` del
Bardo original (1,7):

| nivel | Mago | Cler | Guer | Ases | Ladr | Bard | Drui | Glad | Pala | Caza | Merc | Nigr |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | 35 (11) | 55 (50) | 61 (72) | 65 (50) | 15 (38) | 74 (77) | 28 (10) | 68 (75) | 46 (65) | 76 (86) | 43 (58) | 35 (12) |
| 15 | 28 (16) | 67 (50) | 62 (77) | 70 (46) | 2 (0) | 65 (55) | 38 (24) | 55 (85) | 72 (80) | 70 (88) | 42 (52) | 34 (25) |
| 30 | 21 (0) | 57 (52) | 71 (66) | 64 (68) | 4 (11) | 72 (65) | 44 (23) | 53 (86) | 74 (85) | 78 (76) | 28 (34) | 38 (29) |
| 40 | 21 (0) | 57 (36) | 72 (78) | 67 (62) | 3 (9) | 61 (60) | 22 (21) | 65 (80) | 72 (79) | 79 (84) | 46 (52) | 30 (28) |
| 50 | 16 (5) | 61 (41) | 69 (77) | 66 (65) | 4 (17) | 67 (64) | 25 (18) | 62 (72) | 76 (73) | 88 (93) | 40 (48) | 26 (28) |

La parálisis casi no mueve la tabla (Bardo 61–74 %, igual que en 2.6): en un duelo cuerpo a
cuerpo el paralizado sigue pegando y lanzando; lo que pierde es moverse (huir, perseguir o tomar
distancia). Bardo menos Clérigo: +19, −2, +15, +4, +6 (promedio +8). Con el ×1,7 sigue por encima
del Clérigo, así que se probó bajarlo:

| `ModDañoWrestling` Bardo | Bardo sin pociones (1/15/30/40/50) | con pociones | Bardo − Clérigo | promedio |
|---|---|---|---|---|
| 1,7 (original) | 74 / 65 / 72 / 61 / 67 | 77 / 55 / 65 / 60 / 64 | +19 / −2 / +15 / +4 / +6 | +8,4 |
| **1,4 (queda)** | 73 / 59 / 68 / 54 / 62 | 74 / 43 / 52 / 49 / 53 | +17 / −10 / +10 / −3 / +1 | +3,0 |
| 1,2 | 70 / 51 / 62 / 47 / 56 | 72 / 36 / 46 / 42 / 38 | +13 / −19 / +4 / −13 / −8 | −4,6 |

- **Queda 1,4** (`datos-editados/Dat/Balance.dat`, `[MODDAÑOWRESTLING]`): el Bardo con nudillos
  queda a la altura del Clérigo (a nivel 40–50 ±3 puntos) y sigue eligiendo los nudillos sobre las
  armas (×1,4 contra ×0,75), con la parálisis como rasgo propio. Con 1,2 cae por debajo del Clérigo
  en 15, 40 y 50. El nivel 1 sigue alto para todos los de golpe (se decide en uno o dos golpes).
- El resto de las filas se mueve dentro del ruido de 8 duelos (±5).
- Contra NPCs ya existía la parálisis por Artes Marciales del VB6 (`UsuarioAtacaNpc`,
  `Artes / 4` %, con cualquier arma); la de los nudillos se tira si esa no salió.

## % de victorias por nivel

% de victorias de la fila contra la columna, 20 duelos por celda; entre paréntesis, empates por
tope de 300 s. La diagonal es el espejo (el que figura primero gana ese %).

#### Nivel 1, sin pociones


| fila \ col | Mago | Cler | Guer | Ases | Ladr | Bard | Drui | Glad | Pala | Caza | Merc | Nigr | total |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **Mago** | 45 | 50 | 100 | 45 | 100 | 45 | 75 | 100 | 95 | 55 | 100 | 55 | 72 |
| **Clerigo** | 50 | 60 | 100 | 35 | 100 | 55 | 40 | 100 | 100 | 80 | 100 | 60 | 73 |
| **Guerrero** | 0 | 0 | 70 | 0 | 60 | 0 | 0 | 65 | 45 | 0 | 100 | 5 | 29 |
| **Asesino** | 55 | 65 | 100 | 45 | 100 | 50 | 45 | 95 | 100 | 75 | 100 | 40 | 72 |
| **Ladron** | 0 | 0 | 40 | 0 | 50 | 0 | 0 | 40 | 50 | 5 | 100 | 0 | 24 |
| **Bardo** | 55 | 45 | 100 | 50 | 100 | 80 | 40 | 100 | 100 | 80 | 100 | 65 | 76 |
| **Druida** | 25 | 60 | 100 | 55 | 100 | 60 | 40 | 100 | 95 | 65 | 100 | 60 | 72 |
| **Gladiador** | 0 | 0 | 35 | 5 | 60 | 0 | 0 | 50 | 35 | 15 | 100 | 0 | 25 |
| **Paladin** | 5 | 0 | 55 | 0 | 50 | 0 | 5 | 65 | 60 | 0 | 95 | 5 | 28 |
| **Cazador** | 45 | 20 | 100 | 25 | 95 | 20 | 35 | 85 | 100 | 45 | 100 | 30 | 58 |
| **Mercenario** | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 | 0 | 20 | 0 | 2 |
| **Nigromante** | 45 | 40 | 95 | 60 | 100 | 35 | 40 | 100 | 95 | 70 | 100 | 55 | 70 |

#### Nivel 15, sin pociones


| fila \ col | Mago | Cler | Guer | Ases | Ladr | Bard | Drui | Glad | Pala | Caza | Merc | Nigr | total |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **Mago** | 60 | 10 | 5 | 0 | 100 | 45 | 25 | 45 | 0 | 15 | 100 | 45 | 38 |
| **Clerigo** | 90 | 60 | 45 | 50 | 100 | 90 | 80 | 95 | 30 | 30 | 100 | 90 | 72 |
| **Guerrero** | 95 | 55 | 45 | 60 | 100 | 60 | 75 | 95 | 40 | 45 | 100 | 65 | 70 |
| **Asesino** | 100 | 50 | 40 | 55 | 100 | 85 | 85 | 95 | 30 | 20 | 100 | 60 | 68 |
| **Ladron** | 0 | 0 | 0 | 0 | 45 | 0 | 0 | 0 | 0 | 0 | 100 | 0 | 12 |
| **Bardo** | 55 | 10 | 40 | 15 | 100 | 45 | 20 | 80 | 25 | 15 | 100 | 40 | 45 |
| **Druida** | 75 | 20 | 25 | 15 | 100 | 80 | 40 | 75 | 15 | 15 | 100 | 50 | 51 |
| **Gladiador** | 55 | 5 | 5 | 5 | 100 | 20 | 25 | 25 | 10 | 0 | 100 | 15 | 30 |
| **Paladin** | 100 | 70 | 60 | 70 | 100 | 75 | 85 | 90 | 40 | 40 | 100 | 90 | 77 |
| **Cazador** | 85 | 70 | 55 | 80 | 100 | 85 | 85 | 100 | 60 | 45 | 100 | 75 | 78 |
| **Mercenario** | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 45 | 0 | 4 |
| **Nigromante** | 55 | 10 | 35 | 40 | 100 | 60 | 50 | 85 | 10 | 25 | 100 | 50 | 52 |

#### Nivel 30, sin pociones


| fila \ col | Mago | Cler | Guer | Ases | Ladr | Bard | Drui | Glad | Pala | Caza | Merc | Nigr | total |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **Mago** | 55 | 0 | 0 | 0 | 100 | 20 | 15 | 30 | 0 | 0 | 100 | 40 | 30 |
| **Clerigo** | 100 | 45 | 50 | 80 | 100 | 85 | 90 | 95 | 45 | 60 | 100 | 100 | 79 |
| **Guerrero** | 100 | 50 | 40 | 95 | 100 | 85 | 90 | 95 | 15 | 40 | 100 | 75 | 74 |
| **Asesino** | 100 | 20 | 5 | 55 | 100 | 65 | 70 | 80 | 15 | 10 | 100 | 55 | 56 |
| **Ladron** | 0 | 0 | 0 | 0 | 45 | 0 | 0 | 0 | 0 | 0 | 100 | 0 | 12 |
| **Bardo** | 80 | 15 | 15 | 35 | 100 | 55 | 45 | 75 | 0 | 0 | 100 | 90 | 51 |
| **Druida** | 85 | 10 | 10 | 30 | 100 | 55 | 75 | 65 | 5 | 15 | 100 | 75 | 52 |
| **Gladiador** | 70 | 5 | 5 | 20 | 100 | 25 | 35 | 60 | 5 | 0 | 100 | 25 | 38 |
| **Paladin** | 100 | 55 | 85 | 85 | 100 | 100 | 95 | 95 | 45 | 65 | 100 | 95 | 85 |
| **Cazador** | 100 | 40 | 60 | 90 | 100 | 100 | 85 | 100 | 35 | 65 | 100 | 90 | 80 |
| **Mercenario** | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 45 (3) | 0 | 4 |
| **Nigromante** | 60 | 0 | 25 | 45 | 100 | 10 | 25 | 75 | 5 | 10 | 100 | 55 | 42 |

#### Nivel 40, sin pociones


| fila \ col | Mago | Cler | Guer | Ases | Ladr | Bard | Drui | Glad | Pala | Caza | Merc | Nigr | total |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **Mago** | 35 | 0 | 0 | 0 | 95 | 0 | 30 | 5 | 0 | 0 | 100 | 55 | 27 |
| **Clerigo** | 100 | 40 | 30 | 55 | 100 | 90 | 95 | 95 | 40 | 35 | 100 | 95 | 73 |
| **Guerrero** | 100 | 70 | 65 | 85 | 100 | 95 | 100 | 95 | 35 | 30 | 100 | 95 | 81 |
| **Asesino** | 100 | 45 | 15 | 65 | 100 | 60 | 80 | 80 | 20 | 10 | 100 | 85 | 63 |
| **Ladron** | 5 | 0 | 0 | 0 | 45 | 0 | 0 | 0 | 0 | 0 | 100 | 0 | 12 |
| **Bardo** | 100 | 10 | 5 | 40 | 100 | 60 | 70 | 55 | 5 | 5 | 100 | 75 | 52 |
| **Druida** | 70 | 5 | 0 | 20 | 100 | 30 | 65 | 40 | 0 | 0 | 100 | 60 | 41 |
| **Gladiador** | 95 | 5 | 5 | 20 | 100 | 45 | 60 | 55 | 5 | 0 | 100 | 45 | 45 |
| **Paladin** | 100 | 60 | 65 | 80 | 100 | 95 | 100 | 95 | 55 | 10 | 100 | 100 | 80 |
| **Cazador** | 100 | 65 | 70 | 90 | 100 | 95 | 100 | 100 | 90 | 30 | 100 | 95 | 86 |
| **Mercenario** | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 (18) | 0 | 0 |
| **Nigromante** | 45 | 5 | 5 | 15 | 100 | 25 | 40 | 55 | 0 | 5 | 100 | 45 | 37 |

#### Nivel 50, sin pociones


| fila \ col | Mago | Cler | Guer | Ases | Ladr | Bard | Drui | Glad | Pala | Caza | Merc | Nigr | total |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **Mago** | 50 | 0 | 0 | 0 | 100 | 0 | 25 | 10 | 0 | 0 | 100 | 35 | 27 |
| **Clerigo** | 100 | 50 | 35 | 70 | 100 | 85 | 95 | 95 | 15 | 20 | 100 | 95 | 72 |
| **Guerrero** | 100 | 65 | 50 | 70 | 100 | 85 | 85 | 100 | 60 | 40 | 100 | 85 | 78 |
| **Asesino** | 100 | 30 | 30 | 55 | 100 | 70 | 70 | 85 | 25 | 20 | 100 | 60 | 62 |
| **Ladron** | 0 | 0 | 0 | 0 | 45 | 0 | 0 | 0 | 0 | 0 | 100 | 0 | 12 |
| **Bardo** | 100 | 15 | 15 | 30 | 100 | 60 | 80 | 75 | 0 | 15 | 100 | 90 | 57 |
| **Druida** | 75 | 5 | 15 | 30 | 100 | 20 | 65 | 75 | 0 | 10 | 100 | 85 | 48 |
| **Gladiador** | 90 | 5 | 0 | 15 | 100 | 25 | 25 | 40 | 25 | 5 | 100 | 40 | 39 |
| **Paladin** | 100 | 85 | 40 | 75 | 100 | 100 | 100 | 75 | 50 | 40 | 100 | 100 | 80 |
| **Cazador** | 100 | 80 | 60 | 80 | 100 | 85 | 90 | 95 | 60 | 65 | 100 | 85 | 83 |
| **Mercenario** | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 5 (19) | 0 | 0 |
| **Nigromante** | 65 | 5 | 15 | 40 | 100 | 10 | 15 | 60 | 0 | 15 | 100 | 50 | 40 |

#### Nivel 1, con pociones


| fila \ col | Mago | Cler | Guer | Ases | Ladr | Bard | Drui | Glad | Pala | Caza | Merc | Nigr | total |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **Mago** | 55 | 50 | 95 | 30 | 100 | 55 | 40 | 95 | 95 | 55 | 100 | 60 | 69 |
| **Clerigo** | 50 | 35 | 85 | 70 | 100 | 40 | 30 | 95 | 100 | 55 | 100 | 55 | 68 |
| **Guerrero** | 5 | 15 | 55 | 0 | 70 | 0 | 0 | 65 | 55 | 10 | 100 | 10 | 32 |
| **Asesino** | 70 | 30 | 100 | 65 | 90 | 45 | 50 | 100 | 95 | 50 | 100 | 50 | 70 |
| **Ladron** | 0 | 0 | 30 | 10 | 55 | 0 | 0 | 15 | 20 | 0 | 100 | 0 | 19 |
| **Bardo** | 45 | 60 | 100 | 55 | 100 | 65 | 50 | 85 | 100 | 65 | 100 | 75 | 75 |
| **Druida** | 60 | 70 | 100 | 50 | 100 | 50 | 50 | 95 | 95 | 60 | 100 | 70 | 75 |
| **Gladiador** | 5 | 5 | 35 | 0 | 85 | 15 | 5 | 55 | 35 | 5 | 100 | 0 | 29 |
| **Paladin** | 5 | 0 | 45 | 5 | 80 | 0 | 5 | 65 | 55 | 0 | 100 | 5 | 30 |
| **Cazador** | 45 | 45 | 90 | 50 | 100 | 35 | 40 | 95 | 100 | 40 | 100 | 50 | 66 |
| **Mercenario** | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 (20) | 0 | 0 |
| **Nigromante** | 40 | 45 | 90 | 50 | 100 | 25 | 30 | 100 | 95 | 50 | 100 | 40 | 64 |

#### Nivel 15, con pociones


| fila \ col | Mago | Cler | Guer | Ases | Ladr | Bard | Drui | Glad | Pala | Caza | Merc | Nigr | total |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **Mago** | 45 | 0 | 0 | 5 | 100 | 30 | 15 | 0 | 0 | 0 | 100 | 20 | 26 |
| **Clerigo** | 100 | 65 | 0 | 85 | 100 | 100 | 100 | 85 | 0 | 5 | 100 | 100 | 70 |
| **Guerrero** | 100 | 100 | 55 | 95 | 100 | 100 | 100 | 100 | 80 | 55 | 100 | 100 | 90 |
| **Asesino** | 95 | 15 | 5 | 30 | 100 | 55 | 30 | 10 | 0 | 0 | 100 | 20 | 38 |
| **Ladron** | 0 | 0 | 0 | 0 | 0 (20) | 0 | 0 | 0 | 0 | 0 | 100 | 0 | 8 |
| **Bardo** | 70 | 0 | 0 | 45 | 100 | 80 | 20 | 75 | 0 | 0 | 100 | 5 | 41 |
| **Druida** | 85 | 0 | 0 | 70 | 100 | 80 | 45 | 60 | 0 | 0 | 100 | 45 | 49 |
| **Gladiador** | 100 | 15 | 0 | 90 | 100 | 25 | 40 | 50 | 0 | 0 | 100 | 50 | 48 |
| **Paladin** | 100 | 100 | 20 | 100 | 100 | 100 | 100 | 100 | 55 | 20 | 100 | 100 | 83 |
| **Cazador** | 100 | 95 | 45 | 100 | 100 | 100 | 100 | 100 | 80 | 70 | 100 | 100 | 91 |
| **Mercenario** | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 (20) | 0 | 0 |
| **Nigromante** | 80 | 0 | 0 | 80 | 100 | 95 | 55 | 50 | 0 | 0 | 100 | 60 | 52 |

#### Nivel 30, con pociones


| fila \ col | Mago | Cler | Guer | Ases | Ladr | Bard | Drui | Glad | Pala | Caza | Merc | Nigr | total |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **Mago** | 5 (19) | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 100 | 0 | 9 |
| **Clerigo** | 100 | 45 | 0 | 15 | 100 | 100 | 100 | 100 | 0 | 0 | 100 | 75 | 61 |
| **Guerrero** | 100 | 100 | 50 | 100 | 100 | 100 | 100 | 100 | 40 | 60 | 100 | 100 | 88 |
| **Asesino** | 100 | 85 | 0 | 45 | 100 | 100 | 100 | 100 | 0 | 0 | 100 | 100 | 69 |
| **Ladron** | 100 | 0 | 0 | 0 | 0 (20) | 0 | 0 | 0 | 0 | 0 | 95 (1) | 0 | 16 |
| **Bardo** | 100 | 0 | 0 | 0 | 100 | 65 | 0 | 0 | 0 | 0 | 100 | 0 | 30 |
| **Druida** | 100 | 0 | 0 | 0 | 100 | 100 | 40 | 25 | 0 | 0 | 100 | 0 | 39 |
| **Gladiador** | 100 | 0 | 0 | 0 | 100 | 100 | 75 | 55 | 0 | 0 | 100 | 5 | 45 |
| **Paladin** | 100 | 100 | 60 | 100 | 100 | 100 | 100 | 100 | 55 | 40 | 100 | 100 | 88 |
| **Cazador** | 100 | 100 | 40 | 100 | 100 | 100 | 100 | 100 | 60 | 35 | 100 | 100 | 86 |
| **Mercenario** | 0 | 0 | 0 | 0 | 0 (1) | 0 | 0 | 0 | 0 | 0 | 0 (20) | 0 | 0 |
| **Nigromante** | 100 | 25 | 0 | 0 | 100 | 100 | 100 | 95 | 0 | 0 | 100 | 30 | 54 |

#### Nivel 40, con pociones


| fila \ col | Mago | Cler | Guer | Ases | Ladr | Bard | Drui | Glad | Pala | Caza | Merc | Nigr | total |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **Mago** | 50 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 100 | 0 | 12 |
| **Clerigo** | 100 | 60 | 0 | 0 | 100 | 100 | 100 | 100 | 0 | 0 | 100 | 85 | 62 |
| **Guerrero** | 100 | 100 | 50 | 100 | 100 | 100 | 100 | 100 | 80 | 60 | 100 | 100 | 91 |
| **Asesino** | 100 | 100 | 0 | 60 | 100 | 100 | 100 | 90 | 5 | 0 | 100 | 100 | 71 |
| **Ladron** | 100 | 0 | 0 | 0 | 0 (20) | 0 | 0 | 0 | 0 | 0 | 100 | 0 | 17 |
| **Bardo** | 100 | 0 | 0 | 0 | 100 | 25 | 25 | 0 | 0 | 0 | 100 | 5 | 30 |
| **Druida** | 100 | 0 | 0 | 0 | 100 | 75 | 55 | 30 | 0 | 0 | 100 | 0 | 38 |
| **Gladiador** | 100 | 0 | 0 | 10 | 100 | 100 | 70 | 35 | 0 | 0 | 100 | 10 | 44 |
| **Paladin** | 100 | 100 | 20 | 95 | 100 | 100 | 100 | 100 | 60 | 40 | 100 | 100 | 85 |
| **Cazador** | 100 | 100 | 40 | 100 | 100 | 100 | 100 | 100 | 60 | 65 | 100 | 100 | 89 |
| **Mercenario** | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 (20) | 0 | 0 |
| **Nigromante** | 100 | 15 | 0 | 0 | 100 | 95 | 100 | 90 | 0 | 0 | 100 | 55 | 55 |

#### Nivel 50, con pociones


| fila \ col | Mago | Cler | Guer | Ases | Ladr | Bard | Drui | Glad | Pala | Caza | Merc | Nigr | total |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| **Mago** | 55 | 0 | 0 | 0 | 100 | 0 | 0 | 0 | 0 | 0 | 100 | 0 | 21 |
| **Clerigo** | 100 | 65 | 0 | 30 | 100 | 100 | 100 | 100 | 5 | 5 | 100 | 85 | 66 |
| **Guerrero** | 100 | 100 | 65 | 95 | 100 | 100 | 100 | 100 | 55 | 40 | 100 | 100 | 88 |
| **Asesino** | 100 | 70 | 5 | 50 | 100 | 100 | 100 | 90 | 0 | 0 | 100 | 100 | 68 |
| **Ladron** | 0 | 0 | 0 | 0 | 0 (20) | 0 | 0 | 0 | 0 | 0 | 100 | 0 | 8 |
| **Bardo** | 100 | 0 | 0 | 0 | 100 | 60 | 45 | 40 | 0 | 0 | 100 | 0 | 37 |
| **Druida** | 100 | 0 | 0 | 0 | 100 | 55 | 40 | 60 | 0 | 0 | 100 | 0 | 38 |
| **Gladiador** | 100 | 0 | 0 | 10 | 100 | 60 | 40 | 55 | 0 | 0 | 100 | 20 | 40 |
| **Paladin** | 100 | 95 | 45 | 100 | 100 | 100 | 100 | 100 | 30 | 15 | 100 | 100 | 82 |
| **Cazador** | 100 | 95 | 60 | 100 | 100 | 100 | 100 | 100 | 85 | 45 | 100 | 100 | 90 |
| **Mercenario** | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 (20) | 0 | 0 |
| **Nigromante** | 100 | 15 | 0 | 0 | 100 | 100 | 100 | 80 | 0 | 0 | 100 | 45 | 53 |


## Tiempo para matar y daño por segundo (selección)

TTK = segundos de juego hasta la muerte (promedio de los duelos con muerte; entre paréntesis, el
más corto). Acierto = golpes/flechas que pegaron sobre los que pasaron el intervalo. Todo el
detalle (822 celdas) está en [`MATRIZ-COMBATE-datos.md`](MATRIZ-COMBATE-datos.md).

Sin pociones:

| nivel | A vs B | gana A | TTK s | acierto A / B | DPS A / B | máx. golpe A / B | máx. hechizo A / B | HP A / B |
|---|---|---|---|---|---|---|---|---|
| 30 | Guerrero vs Guerrero | 8/20 | 4,8 (2,0) | 49 % / 59 % | 48 / 65 | 170 / 169 | — | 307 / 302 |
| 30 | Guerrero vs Paladín | 3/20 | 3,5 (2,0) | 62 % / 62 % | 56 / 84 | 165 / 137 | — / 45 | 304 / 290 |
| 30 | Guerrero vs Cazador | 8/20 | 4,8 (2,8) | 56 % / 59 % | 53 / 61 | 171 / 154 | — | 300 / 299 |
| 30 | Mago vs Guerrero | 0/20 | 3,2 (2,6) | — / 83 % | 45 / 100 | 0 / 178 | 91 / — | 215 / 300 |
| 30 | Mago vs Paladín | 0/20 | 2,4 (1,4) | — / 75 % | 56 / 107 | 0 / 142 | 91 / 45 | 214 / 293 |
| 30 | Mago vs Cazador | 0/20 | 2,4 (1,4) | — / 74 % | 53 / 114 | 0 / 157 | 91 / — | 214 / 305 |
| 30 | Mago vs Clérigo | 0/20 | 2,9 (2,6) | — / 67 % | 53 / 80 | 0 / 77 | 91 / 71 | 219 / 261 |
| 30 | Mago vs Mago | 11/20 | 3,8 (2,8) | — | 54 / 52 | — | 91 / 91 | 218 / 218 |
| 30 | Mago vs Ladrón | 20/20 | 4,4 (2,8) | — / 74 % | 54 / 16 | 0 / 53 | 91 / — | 213 / 214 |
| 30 | Clérigo vs Guerrero | 10/20 | 3,9 (2,0) | 52 % / 53 % | 67 / 55 | 73 / 168 | 71 / — | 265 / 300 |
| 30 | Asesino vs Paladín | 3/20 | 2,8 (2,0) | 57 % / 71 % | 63 / 106 | 77 / 139 | 45 / 45 | 261 / 290 |
| 30 | Paladín vs Cazador | 13/20 | 3,8 (2,6) | 56 % / 65 % | 75 / 69 | 137 / 150 | 45 / — | 294 / 298 |
| 30 | Guerrero vs Ladrón | 20/20 | 5,3 (2,0) | 48 % / 40 % | 60 / 3 | 199 / 44 | — | 314 / 217 |
| 50 | Guerrero vs Guerrero | 10/20 | 5,2 (3,6) | 62 % / 56 % | 84 / 76 | 211 / 210 | — | 499 / 497 |
| 50 | Mago vs Guerrero | 0/20 | 2,6 (2,6) | — / 100 % | 51 / 157 | 0 / 224 | 102 / — | 350 / 499 |
| 50 | Mago vs Cazador | 0/20 | 1,7 (1,4) | — / 93 % | 60 / 225 | 0 / 203 | 105 / — | 351 / 495 |
| 50 | Mago vs Mago | 10/20 | 5,9 (5,6) | — | 56 / 54 | — | 105 / 105 | 350 / 348 |
| 50 | Paladín vs Paladín | 10/20 | 4,2 (3,6) | 75 % / 73 % | 111 / 109 | 162 / 165 | 52 / 52 | 478 / 474 |
| 50 | Cazador vs Cazador | 13/20 | 5,0 (2,8) | 56 % / 54 % | 82 / 74 | 193 / 193 | — | 492 / 500 |
| 50 | Clérigo vs Paladín | 3/20 | 4,0 (2,8) | 61 % / 68 % | 89 / 107 | 102 / 161 | 105 / 52 | 428 / 474 |

Con pociones:

| nivel | A vs B | gana A | empates | TTK s | pociones A / B (20 duelos) | sin stamina A / B |
|---|---|---|---|---|---|---|
| 15 | Mago vs Mago | 9/20 | 0 | 128,5 | 3344 / 3340 | 0 / 0 |
| 15 | Ladrón vs Ladrón | 0/20 | 20 | — | 1015 / 1002 | 0 / 0 |
| 30 | Mago vs Mago | 1/20 | 19 | 284,6 | 3872 / 3858 | 19 / 13 |
| 30 | Mago vs Ladrón | 0/20 | 0 | 229,3 | 4000 / 1292 | 206 / 0 |
| 30 | Mago vs Guerrero | 0/20 | 0 | 3,4 | 89 / 40 | 0 / 0 |
| 30 | Guerrero vs Gladiador | 20/20 | 0 | 19,5 | 268 / 521 | 0 / 0 |
| 50 | Ladrón vs Gladiador | 0/20 | 0 | 164,7 | 1801 / 764 | 0 / 0 |
| 50 | Mago vs Ladrón | 20/20 | 0 | 82,8 | 3159 / 2000 | 0 / 0 |

Mediana del TTK promedio de las 66 celdas entre clases de combate (sin Mercenario):

| nivel | sin pociones | celdas < 2 s | con pociones | más lenta con pociones |
|---|---|---|---|---|
| 1 | 0,5 s | 56 de 66 | 0,6 s | Ladrón vs Ladrón 26 s |
| 15 | 3,5 s | 0 | 64 s | Gladiador vs Gladiador 203 s |
| 30 | 3,9 s | 0 | 27 s | Mago vs Mago 285 s (19 empates) |
| 40 | 4,4 s | 0 | 16 s | Ladrón vs Gladiador 181 s |
| 50 | 5,1 s | 1 (Mago vs Cazador 1,7 s) | 15 s | Ladrón vs Gladiador 165 s |

## Razas (nivel 40, sin pociones, contra la misma clase humana)

Victorias de la raza sobre el humano, de 20 (HP de la raza / del humano).

| clase | Elfo | Elfo Oscuro | Gnomo | Enano | Orco |
|---|---|---|---|---|---|
| Guerrero | 10 (360/406) | 8 (382/401) | 6 (343/403) | 7 (436/403) | 8 (426/396) |
| Mago | 7 (242/281) | 8 (265/284) | 4 (222/286) | 13 (321/284) | 11 (302/282) |
| Cazador | 10 (361/403) | 10 (380/397) | 7 (339/399) | 12 (441/398) | 13 (428/396) |
| Paladín | 7 (348/392) | 9 (364/387) | 3 (321/396) | 10 (425/377) | 10 (396/391) |
| Asesino | 6 (305/339) | 13 (346/345) | 6 (304/343) | 11 (378/345) | 13 (382/346) |
| Clérigo | 4 (307/350) | 7 (341/345) | 7 (309/347) | 14 (385/342) | 9 (390/341) |

Con la tirada fija de 18 en el atributo principal, la Constitución de raza decide: Enano y Orco
(más vida) empatan o ganan, Gnomo y Elfo (menos vida) pierden 60–85 %. Un Mago Enano/Orco hace
menos daño por hechizo (máx. 74 contra 94 del humano: con menos maná la IA elige *Descarga
eléctrica* en vez de *Corriente eléctrica*) pero aguanta más. El Paladín Enano/Orco (117–156 de
maná) saca más de *Proyectil mágico*, que cuesta 0, que de 2–3 *Misil mágico* de 40. Es balance del dato (modificadores de raza de
`Balance.dat` y vida por Constitución), no del port.

## Trabajadores (nivel 30, sin pociones)

| clase | vs Guerrero | vs Mago | HP | arma |
|---|---|---|---|---|
| Pescador | 0/20 | 0/20 | 200 | Espada Larga |
| Herrero | 2/20 | 7/20 | 189 | Sica |
| Leñador | 1/20 | 1/20 | 193 | Hacha de Dos Filos |
| Minero | 1/20 | 2/20 | 200 | Hacha de Dos Filos |
| Carpintero | 9/20 | 0/20 | 192 | Hacha Bárbara |
| Sastre | 0/20 | 0/20 | 48 | Daga +3 |

Los trabajadores no son clases de pelea y pierden, como corresponde. Dos rarezas de dato:
*Carpintero* le gana 9/20 al Guerrero (el Guerrero acierta 9 %: `MODEVASION` Carpintero = 10 en
`Balance.dat`, probablemente un error de tipeo por 1,0) y *Sastre* tiene 48 HP a nivel 30 y pega 0
(sin entradas en `Balance.dat`, igual que el Mercenario).

## Anomalías

Clasificación: **dato** = así viene en los `.dat` originales (no es error de la migración; va a
2.2 si se quiere cambiar), **VB6** = el código original hace lo mismo y el port lo copia fiel
(va a 2.1 si se decide arreglar, detrás de `[compat]`), **port** = error de la migración.
No se encontró ninguna anomalía de tipo **port** en la pelea.

| # | Anomalía | Evidencia | Clase |
|---|---|---|---|
| A1 | **Mercenario y Sastre nunca ganan** (0–4 %, 0 % con pociones en los 5 niveles); los demás los matan de un golpe (34+ casos de "one-shot" por nivel); hits de 0–1. | `Balance.dat` (original y `datos-editados`) no tiene `Mercenario` ni `Sastre` en ninguna sección; `LoadBalance` (FileIO.bas:605-630) lee por `ListaClases` y deja 0. ⇒ `ModClase` 0 en `CalcularDaño` (SistemaCombate.bas:209-299), evasión/ataque 0, `MODVIDA` 0 (49 HP a niv 30). Ya anotado en D-310. | dato |
| A2 | **One-shots a nivel 1** (mediana TTK 0,5 s, 56 de 66 celdas < 2 s, muertes en 0,0 s: el primer hechizo del primer tick). | *Proyectil mágico*: `MinHP=30`, `MaxHP=10`, `ManaRequerido=0` (Hechizos.dat:53-65); `RandomNumber(30,10)` da 10–30 contra 16–21 HP de nivel 1, y no gasta maná. | dato |
| A3 | **Proyectil mágico cuesta 0 de maná** y es spameable para siempre a cualquier nivel (al Paladín Enano/Orco de niv 40, con 117–156 de maná, le rinde más que *Misil mágico*). | Hechizos.dat:65 `ManaRequerido=0`. | dato |
| A4 | **Hechizos con mínimo > máximo**: Proyectil mágico 30-10, Apocalipsis 85-80. Funcionan porque `RandomNumber` acepta el rango al revés, pero seguramente es un error de carga. | Hechizos.dat. | dato |
| A5 | **Túnica de Nigromante para todos desde nivel 1**: def. 30–35, sin `MinELV` ni `CP`, 15 500 de oro, la vende *SastreLindos* (NPCs.dat `Obj8=1089-100`). Es la mejor armadura de nivel 1 para cualquier clase y anula a los de golpe en nivel 1 (Guerrero 29 %, Paladín 28 %). Los Magos la usan hasta nivel 50. | obj.dat `[OBJ1089]`, NPCs.dat:994 (original) / :1028 (editado). | dato |
| A6 | **El Mago es la clase de maná más débil desde nivel 15** (27–38 % sin pociones; 0/20 contra Guerrero, Paladín y Cazador desde nivel 30; muere en 1,4–3 s). | `MODEVASION` Mago 0,2 ⇒ lo aciertan 83–100 %; `MODVIDA` 7 ⇒ 214 HP a niv 30; Corriente eléctrica 20–70 + 2 %/nivel (modHechizos, `daño + Porcentaje(daño, 2*ELV)`) ⇒ ~50–55 DPS contra ~100–225 de los de golpe; no hay `StaffDamageBonus` en obj.dat ni hechizos `StaffAffected` de daño, así que el báculo no suma. La IA no paraliza ni se aleja: es una cota inferior. | dato (con la salvedad de la IA) |
| A7 | **Ladrón 12 % en todos los niveles** (sólo le gana al Mercenario). | Mejor arma que acepta: Cimitarra; `MODDAÑOARMAS` 0,8; usa la túnica; DPS 3–8 contra armaduras de placas. | dato |
| A8 | **Empates eternos con pociones**: Ladrón vs Ladrón y Mercenario vs Mercenario 20/20 empates a 300 s en niv 15–50; Mago vs Mago 19/20 a niv 30. | Roja cura 30 (obj.dat) y el servidor permite una cada `IntervaloUserPuedeUsar` = 125 ms (240 HP/s); aun al ritmo del cliente VB6 (450 ms, 66 HP/s) supera el DPS de esas clases. | dato |
| A9 | **El Mago se queda sin energía** en duelos largos con pociones (206 veces "muy cansado" en Mago vs Ladrón niv 30) y pierde contra el Ladrón (0/20) al que le gana 20/20 sin pociones. | *Corriente eléctrica* `StaRequerido=70` (Hechizos.dat:635); la energía no se recupera peleando. | dato |
| A10 | **Desarmar a cualquier clase hasta 40 % de los golpes** ("Tu oponente te ha desarmado!" ×190–790 por clase en la corrida; a niv 50 ~1 desarme por duelo). Cualquier atacante con Artes Marciales 100, con o sin arma; también desarma el arco del Cazador. | SistemaCombate.bas:899 llama `Desarmar` en cada golpe acertado sin mirar clase; Trabajo.bas:1492-1541: `RandomNumber(1, Suerte) <= 2` con `Suerte = 5` en skill 100 (40 %), 35 en skill ≤ 10 (6 %). | VB6 |
| A11 | **Golpes que sacan exactamente 0** (Bardo 88 en un duelo largo de niv 15, Ladrón, Guerrero y Paladín a niv 1, Mercenario siempre). | SistemaCombate.bas:963-964 y :980-981 `daño = daño - absorbido` y `If daño < 0 Then daño = 1`: si la absorción iguala al golpe queda 0 (D-310 lo dejó como el VB6 sin defensa de hechizo). | VB6 |
| A12 | **El maná máximo se hereda del que usó el slot antes**: un Guerrero o Cazador recién creado en un slot que antes tuvo un Mago entra con el maná máximo del Mago. El simulador pone el maná del slot en 0 antes de entrar para no contaminar la matriz. | TCP.bas:386-401 (`ConnectNewUser` sólo fija maná para Mago, Clérigo, Druida, Bardo, Asesino y Nigromante), `ResetBasicUserInfo` TCP.bas:1308-1356 no limpia `MaxMAN`; tcp.rs `reset_user_slot` igual. | VB6 |
| A13 | **Aprender el hechizo número 36 echa al jugador** (error 9 de subíndice ⇒ cierre). El simulador sólo aprende pergaminos de daño. | modHechizos.bas:208-212 (`AgregarHechizo` recorre 1..35 y deja `j = 36`). | VB6 |
| A14 | **Usar un objeto sin respetar el intervalo 20 veces echa al jugador** (lo vimos al aprender pergaminos de corrido). | `intervalo_permite_usar`, igual al VB6; un cliente que use más rápido que 125 ms es expulsado. | VB6 (esperado, anti-cheat) |
| A15 | Mensajes del torneo automático ("Torneo> ¡Se abrió la inscripción…") llegan en medio del duelo. | Sistema de torneos del servidor; no afecta la pelea. | no es error |
| A16 | `UsuarioImpacto` divide 0/0 cuando la víctima tiene escudo y Defensa con escudos y Tácticas en 0 (personaje nuevo con escudo). No apareció en la matriz porque los skills están al tope. | SistemaCombate.bas:861; ya anotado en D-310. | VB6 |

Comprobaciones que **pasaron** en las 16 440 peleas: ninguna clase con 0 % de acierto en 20 o
más intentos; ningún hechizo de daño que quite 0; ningún hechizo que pase el intervalo sin
hacer daño ni avisar (sin pociones los "intentos" que pasaron el intervalo coinciden con los "Le
has quitado N" en todas las celdas; con pociones, en los duelos largos, la diferencia es la de
los avisos de "muy cansado" de A9, p. ej. Mago vs Ladrón niv 30: 198 sin daño y 206 avisos); cada flecha disparada gastó exactamente una (`flechas_gastadas ==
disparos` en todas las celdas del Cazador); la vida perdida por la víctima coincide con el daño
informado salvo curación con pociones y el exceso del último golpe (los casos marcados son todos
contra el Mercenario de 50–70 HP o con pociones); ninguna duración imposible fuera de los empates
por pociones (A8).

## Lo que aprendimos del harness (para otros tests)

- El personaje que se desconecta queda 10 s en el mapa (`CerrarUsuario`) y al irse borra la
  baldosa aunque ya haya otro parado ahí (`EraseUserChar` incondicional): el nuevo queda
  invisible para los clics ("Target inválido"). El simulador fuerza el cierre antes de reusar la
  arena. Pasa igual en el VB6; en el juego real dos jugadores no comparten baldosa, así que no se
  anotó como anomalía.
- Los cascos y escudos de este obj.dat son `ObjType=3` con `SubTipo` 1 y 2.
- `PROYECTILES` actualiza `timer_puede_usar_arco`, no el de golpe.

## Pendiente para la fase 2

- 2.1: decidir si A10–A13 se corrigen detrás de `[compat]`.
- 2.2: los números para proponer balance salen de A1–A9 (Mercenario/Sastre en `Balance.dat`,
  Proyectil mágico, Túnica de Nigromante, Mago, Ladrón, pociones, `MODEVASION` del Carpintero).
- Una variante de IA de Mago que paralice/inmovilice y mantenga distancia daría una cota
  superior para la fila del Mago.

# Repaso del 24/12: todas las clases y razas, solas y en grupo (P-107)

Con el set Astral (D-500) y los arreglos D-501 a D-503. Sale de `tests/matriz_combate.rs`:
las pruebas comunes corren siempre y los informes con `--ignored` (`peleas_en_grupo`,
`clases_contra_criaturas`), un minuto entre los dos.

- **Las 12 clases × 6 razas se visten** con lo mejor de cada escalón y **pueden lanzar lo que
  compran** (o el vendedor avisa, D-502).
- Errores encontrados y corregidos: arma inicial sin marcar, nudillos del Gladiador, nudillos que se
  perdían al reconectar y ataques que se iban contra uno mismo o un fantasma.

## 3 contra 3 (300 peleas por nivel): % de victorias del equipo que lleva esa clase o raza

| Clase | 25 | 40 | 50 |
|---|---|---|---|
| Cazador | 80 % | 71 % | 74 % |
| Gladiador | 73 % | 74 % | 74 % |
| Paladin | 58 % | 56 % | 60 % |
| Guerrero | 55 % | 60 % | 56 % |
| Asesino | 55 % | 60 % | 54 % |
| Clerigo | 46 % | 48 % | 46 % |
| Bardo | 44 % | 38 % | 47 % |
| Mercenario | 44 % | 43 % | 41 % |
| Druida | 41 % | 39 % | 38 % |
| Mago | 40 % | 37 % | 40 % |
| Nigromante | 37 % | 41 % | 32 % |
| Ladron | 24 % | 34 % | 38 % |

| Raza | 25 | 40 | 50 |
|---|---|---|---|
| Humano | 56 % | 49 % | 51 % |
| Enano | 53 % | 51 % | 52 % |
| Orco | 47 % | 52 % | 54 % |
| Elfo | 51 % | 50 % | 47 % |
| Elfo Oscuro | 51 % | 49 % | 47 % |
| Gnomo | 42 % | 50 % | 48 % |

Las razas están parejas. El personaje simulado no escapa ni mantiene distancia, así que las clases de
magia (Mago, Nigromante, Druida) rinden acá menos que en manos de una persona.

## Contra criaturas, nivel 40

| Clase | Le gana a | Mejor presa | s | Rojas | Azules | Exp/min | Min. para subir | Muere contra |
|---|---|---|---|---|---|---|---|---|
| Mago | 24 de 28 | Gladiador (nv 35) | 33 | 0 | 53 | 2310231 | 7 |  |
| Clerigo | 24 de 28 | Medusa (nv 35) | 51 | 0 | 100 | 4428044 | 4 | Draco (34), Crako (39) |
| Guerrero | 26 de 28 | Medusa (nv 35) | 47 | 6 | 0 | 4800000 | 4 | Crako (39) |
| Asesino | 28 de 28 | Momia (nv 39) | 34 | 5 | 20 | 6096257 | 3 |  |
| Ladron | 13 de 28 | Orco brujo (nv 28) | 20 | 0 | 0 | 1538462 | 11 | Draco (34), Crako (39), Gladiador (35) |
| Bardo | 23 de 28 | Medusa (nv 35) | 48 | 0 | 93 | 4735596 | 4 | Draco (34), Beholder (28), Ogro Guerrero (34), Gladiador (35) |
| Druida | 24 de 28 | Gladiador (nv 35) | 33 | 0 | 64 | 2328160 | 7 |  |
| Gladiador | 26 de 28 | Hombre lobo (nv 40) | 47 | 0 | 0 | 4800000 | 4 | Draco (34) |
| Paladin | 27 de 28 | Medusa (nv 35) | 38 | 4 | 24 | 5911330 | 3 | Draco (34) |
| Cazador | 28 de 28 | Medusa (nv 35) | 36 | 0 | 0 | 6166495 | 3 |  |
| Mercenario | 20 de 28 | Protector (nv 23) | 8 | 0 | 0 | 2777778 | 6 | Crako (39) |
| Nigromante | 24 de 28 | Gladiador (nv 35) | 33 | 0 | 62 | 2310231 | 7 |  |

## Contra criaturas, nivel 50

| Clase | Le gana a | Mejor presa | s | Rojas | Azules | Exp/min | Min. para subir | Muere contra |
|---|---|---|---|---|---|---|---|---|
| Mago | 9 de 20 | Gladiador (nv 35) | 21 | 0 | 57 | 3565365 | 44 |  |
| Clerigo | 11 de 20 | Medusa (nv 35) | 36 | 0 | 85 | 6122449 | 26 |  |
| Guerrero | 12 de 20 | Medusa (nv 35) | 41 | 0 | 0 | 5405405 | 29 |  |
| Asesino | 12 de 20 | Medusa (nv 35) | 33 | 0 | 14 | 6593407 | 24 |  |
| Ladron | 2 de 20 | Yuan Ti (nv 30) | 41 | 8 | 0 | 1243243 | 128 | Guerrero Pirata (46), Crako (39) |
| Bardo | 12 de 20 | Medusa (nv 35) | 30 | 1 | 73 | 7228916 | 22 | Guerrero Pirata (46) |
| Druida | 9 de 20 | Crako (nv 39) | 33 | 0 | 86 | 3492239 | 45 |  |
| Gladiador | 12 de 20 | Momia (nv 39) | 34 | 0 | 0 | 6096257 | 26 |  |
| Paladin | 12 de 20 | Medusa (nv 35) | 30 | 0 | 12 | 7228916 | 22 |  |
| Cazador | 12 de 20 | Medusa (nv 35) | 35 | 0 | 0 | 6376196 | 25 | Guerrero Pirata (46) |
| Mercenario | 10 de 20 | Medusa (nv 35) | 56 | 0 | 0 | 4089980 | 39 | Crako (39) |
| Nigromante | 10 de 20 | Medusa (nv 35) | 57 | 0 | 100 | 4002668 | 40 |  |

## Horas de caza sin parar

Con la curva de `Dat/Niveles.dat` (P-118), el daño por clase contra criaturas (`[MODDAÑOCRIATURAS]`, D-511) y, en las
clases sin magia, los manuales de caza de su nivel (D-512). Antes de D-511 el total a 50 iba de 105 horas (Asesino)
a 351 (Ladrón).

| Clase | 1 a 20 | 20 a 30 | 30 a 40 | 40 a 50 | Total a 50 | 50 a 60 |
|---|---|---|---|---|---|---|
| Mago | 22.5 | 31.0 | 38.7 | 49.0 | **141.1** | 54.1 |
| Clerigo | 20.3 | 25.0 | 38.5 | 51.8 | **135.6** | 58.3 |
| Guerrero | 24.7 | 29.8 | 37.2 | 49.7 | **141.4** | 44.0 |
| Asesino | 25.4 | 28.7 | 34.5 | 49.5 | **138.2** | 47.6 |
| Ladron | 27.3 | 38.0 | 35.1 | 47.1 | **147.5** | 41.3 |
| Bardo | 20.7 | 27.8 | 36.5 | 51.1 | **136.0** | 56.1 |
| Druida | 23.0 | 32.3 | 38.5 | 48.9 | **142.7** | 58.2 |
| Gladiador | 33.8 | 28.4 | 33.6 | 43.3 | **139.1** | 35.5 |
| Paladin | 20.5 | 26.7 | 37.4 | 50.1 | **134.8** | 48.7 |
| Cazador | 19.5 | 27.2 | 37.7 | 48.4 | **132.8** | 42.2 |
| Mercenario | 25.5 | 33.3 | 38.7 | 51.6 | **149.1** | 43.1 |
| Nigromante | 23.1 | 31.8 | 42.7 | 48.7 | **146.3** | 56.6 |

Sin contar caminar, comprar ni descansar: en el juego real es bastante más. Las cuentas del oro están en
[PLAN-PROGRESION-LENTA.md](PLAN-PROGRESION-LENTA.md). Las tablas por nivel de más arriba son de antes de D-511.
