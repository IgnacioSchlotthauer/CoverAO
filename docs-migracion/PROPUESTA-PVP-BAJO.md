# Propuesta: pelea en niveles bajos (P-119)

Estado: la **parte A está aprobada y programada** (26/12/2026, D-523). La arena (§0 en adelante) queda como segundo paso:
sus preguntas siguen esperando decisión.

El dueño la aprobó con estos cambios, que valen sobre lo que dice abajo:

- **Soltarse** se aprende al nivel **5** (no al 10) y sirve hasta el 24.
- La **poción** es para las clases sin maná y sólo **hasta el nivel 24**.
- **Paralizar** es sólo para criaturas, y se puede repetir sin espera. Contra usuarios se usa Inmovilizar.

Lo que pidió el dueño:

- *"Nuestro gran desafío es cómo hacer que los usuarios se enganchen a cortos niveles donde es solo subir nivel, pero
  yo pensaba diseñar más tarde una forma en la cual ya haya pelea nivel bajo y se pueda progresar."*
- *"La velocidad de nivel tiene que ser en cantidad de experiencia igual en todas las razas y clases […] la idea es que
  la gente se enganche y cueste progresar, tener usuarios que tengan un motivo para seguir jugando."*

**Para decidir sobre la arena:** leé el resumen (§0) y contestá §4. Cada pregunta trae una opción recomendada (★): si no
decís nada, va esa. Las que cambian todo lo demás son la 1, la 2 y la 4.

---

## A. Pelea en dungeons y parálisis desde niveles bajos (P-126)

Lo que pidió el dueño (26/12): *"La idea no es los due[l]os, sino por ejemplo entrar en un dungeon donde es neutral a level
5, aparece un lvl 25 y lo paraliza y se acabó, como podemos hacer con el paralizar e inmovilizar para que se use desde
temprano o de que formas?"*

### A.1 Qué pasa hoy en ese encuentro

| | nivel 25 | nivel 5 |
|---|---|---|
| Paralizar (nivel 24) e Inmovilizar (22) | los tiene | no |
| Remover Parálisis (nivel 18) | lo tiene | no |
| Poción de Remover Parálisis | existe en los datos, pero **nadie la vende ni se puede fabricar** | igual |
| Duración | 20 segundos, sin importar la diferencia de nivel | |
| Al terminar | lo puede paralizar otra vez en el acto, sin límite | |

**Guerrero, Cazador, Gladiador, Mercenario y Ladrón no tienen forma de sacarse la parálisis en ningún nivel**, porque no
tienen maná para el hechizo.

Pero la parálisis no es lo que lo mata. Duelos simulados **sin que nadie paralice**, con 20 pociones de cada una:

| pelea | gana el de más nivel | dura |
|---|---|---|
| 5 contra 25 | 100 % | **1 segundo** |
| 5 contra 15 | 100 % | 3 segundos |
| 5 contra 10 | 96 % | 14 segundos |
| 12 contra 22 | 96 % | 9 segundos |
| 12 contra 17 | 83 % | 13 segundos |
| 20 contra 25 | 76 % | 10 segundos |

Darle parálisis al nivel 5 no lo salva de un 25: no llega a usarla. Hacen falta las dos cosas: **que lo ataque gente
contra la que tenga tiempo de reaccionar, y herramientas para hacerlo**.

### A.2 La propuesta

**1. Quién te puede atacar.** Hasta nivel 24, sólo quien te lleve **5 niveles o menos**. Al nivel 5 lo ataca hasta un 10; al
15, hasta un 20. Si atacás vos primero, o curás a alguien que está peleando, perdés la protección contra esa persona. El
25 puede entrar al dungeon, pero no tocarte. (Antes yo había propuesto 10 niveles: la tabla muestra que es demasiado.)

**2. Control desde el nivel 5, corto al principio.** Los hechizos cortos se suman a los de siempre, que no cambian de nivel:

| nivel | con maná | sin maná | qué hace |
|---|---|---|---|
| 5 | **Enredar** (40 de maná) | **Boleadoras** (se arrojan) | inmoviliza 3 segundos |
| 10 | **Soltarse** (60 de maná) | poción | saca Enredar, Traba y boleadoras |
| 15 | **Traba** (120 de maná) | **Boleadoras reforzadas** | inmoviliza 6 segundos |
| 18 | Remover Parálisis | poción | como hoy |
| 22 / 24 | Inmovilizar / Paralizar | — | como hoy |

Sirven para escapar, para que no se te escapen y para frenar a una criatura. El inmovilizado puede pegar, lanzar y tomar
pociones: sólo no camina.

**3. La parálisis dura según la diferencia de nivel.** Entre iguales, 20 segundos como hoy. Por cada nivel que te lleve el
que la tira, 2 segundos menos, hasta un mínimo de 1,5. De un 50 a un 30 duraría 1,5. Al revés no se acorta: si el de abajo
le acierta al de arriba, dura entera.

**4. No te pueden encadenar.** Cuando termina, 5 segundos sin que te puedan volver a paralizar ni inmovilizar.

**5. Todos se pueden soltar.** El alquimista vende la Poción de Remover Parálisis a 250 de oro, con 20 segundos de espera
entre una y otra. Y una regla que ya tenía el CoverAO V0.9 (también ao-libre e Imperium Clásico) y a esta versión le
falta: a las clases sin maná la parálisis se les corta si el que la tiró muere, y baja a 1,5 segundos si lo pierden de
vista.

**6. Un motivo para pelear.** Matar a alguien que te puede pelear da la experiencia de **5 minutos de caza** (hoy, matar a
un nivel 10 da 20 puntos). La misma víctima no vuelve a pagar por 6 horas, ni paga la misma conexión o cuenta.

### A.3 El mismo encuentro, después

- **Aparece un 25:** no te puede atacar. Seguís cazando.
- **Aparece un 9:** te tira Enredar y te pega. Tomás una poción roja, le tirás el tuyo y te alejás, o le das pelea. Sigue
  siendo el favorito, pero tenés unos 14 segundos y algo para hacer.
- **Aparece otro 5:** pelea pareja, y el que gana avanza como si hubiera cazado 5 minutos.

### A.4 Otras formas que evalué

| opción | por qué no la recomiendo |
|---|---|
| Sólo dar Paralizar antes | el nivel 5 muere en 1 segundo; y entre iguales, 20 segundos sin poder soltarse es peor que hoy |
| Que el 25 pelee "como un 10" en dungeons bajos | mantiene el peligro, pero es confuso: tu daño cambia según a quién le pegás. Es la alternativa si no te gusta que el 25 no pueda atacar |
| Cerrar dungeons por nivel | ya existe para los de newbies; en los demás dejaría afuera a quien va por una misión o a ayudar a un amigo |
| Bajar la parálisis para todos | cambia la pelea de niveles altos, que hoy funciona |

### A.5 Preguntas

| # | pregunta | opciones |
|---|---|---|
| **A1** | ¿Quién puede atacar a los menores de 25? | ★ **Hasta 5 niveles más** · hasta 10 · cualquiera, pero peleando rebajado al nivel de la víctima |
| **A2** | ¿Control desde el nivel 5? | ★ **Hechizos cortos y boleadoras** (tabla A.2) · bajar Inmovilizar y Paralizar a nivel 10–12 |
| A3 | ¿Duración según la diferencia de nivel? | ★ **Sí, 2 segundos menos por nivel** · siempre 20 |
| A4 | ¿Pausa de 5 segundos entre parálisis? | ★ **Para todos los niveles** · sólo hasta 24 |
| A5 | ¿Vender la poción de remover parálisis? | ★ **Sí, 250 de oro, una cada 20 segundos** · que sólo se fabrique |
| A6 | ¿Experiencia por matar? | ★ **5 minutos de caza, con límites** · como hoy |

### A.6 Qué lleva

Tamaño M en total, detrás de opciones de `server.toml` para poder apagarlo. Las reglas (1, 3, 4, 5 y 6) tocan
`combate.rs` (`puede_atacar`), `hechizos.rs`, `efectos.rs`, `inv.rs` y `muerte.rs`, y la pausa tiene que valer también para
los nudillos y la Orbe Acuática. El punto 2 son tres hechizos y dos armas arrojadizas nuevas con sus gráficos, sonidos y
lugar en las tiendas. **Es un cambio respecto del original**: en el VB6 no hay límite de nivel ni pausa.

**Lo que no pude medir:** el personaje simulado no camina, así que no sé cuánto ayuda Enredar a escapar. Los 3 y 6 segundos
son un punto de partida para probar jugando.

---

## 0. Resumen

1. **Arena de reclutas**, en el Mundo y con tu mismo personaje, para niveles **5 a 24**. Te anotás desde una ciudad con
   `/ARENA` o un botón, y al terminar volvés a donde estabas.
2. **Todos pelean igualados, como nivel 20**, con equipo, hechizos y pociones prestados. Un nivel 6 puede ganarle a un 23,
   y de paso prueba lo que va a tener más adelante.
3. **Equipos de 3 contra 3**, porque de a uno las clases están muy desparejas en estos niveles (§1.3). Si falta gente,
   baja a 2 contra 2 o 1 contra 1.
4. **Pelear también sube de nivel, pero nunca más rápido que cazar**: el que gana cobra la experiencia que habría hecho
   cazando esos minutos, y el que pierde la mitad. Hay un tope por día.
5. **No se pierde nada** al morir en la arena: ni objetos, ni pociones, ni experiencia.
6. **Afuera de la arena** valen las reglas de la parte A.

---

## 1. Cómo es hoy

### 1.1 Pelear en nivel bajo sólo tiene desventajas

| | hoy |
|---|---|
| Quién te puede atacar | cualquiera, de cualquier nivel, fuera de una ciudad que te proteja (igual que en el VB6: `SistemaCombate.bas:1110`) |
| Qué perdés | hasta nivel 12, todo lo que no sea de newbie; desde el 13, todo lo que se cae, más el oro que llevás |
| Qué gana el que mata | experiencia = nivel de la víctima × 2: matar a un nivel 10 da 20 puntos, y pasar de 10 a 11 pide 1.390.000 |
| Facción | las muertes de newbies no cuentan, y al ejército se entra recién en nivel 40 (D-651) |
| Torneo automático | cada 4 horas, desde nivel 15 y **sin máximo**: un 15 puede cruzarse con un 50 |
| Duelos y retos | `/DUELO` desde nivel 20; `/RETAR` no empareja por nivel |

### 1.2 Cuánto dura ese tramo

Horas de caza seguida, iguales para todas las clases:

| llegar a nivel | 5 | 8 | 12 | 13 | 20 | 25 |
|---|---|---|---|---|---|---|
| horas | 0,9 | 3 | 8,5 | 10 | 25 | 39 |

Son **unas 38 horas entre el nivel 5 y el 25** en las que lo único que hay es cazar y hacer misiones. Ahí es donde se va
la gente.

### 1.3 Qué pasa si pelean de verdad: unos 45.000 duelos simulados

Las 12 clases de combate, todas contra todas, con el código real del servidor (`matriz_combate.rs`, `niveles_bajos`).

**El nivel pesa muchísimo.** Con qué frecuencia gana el de más nivel (el rango va de sin pociones a 100 de cada una):

| el de abajo es | +1 nivel | +3 | +5 | +10 |
|---|---|---|---|---|
| nivel 5 | 67–74 % | 80–85 % | 94–98 % | 100 % |
| nivel 8 | 65–76 % | 79–85 % | 90–95 % | 98–100 % |
| nivel 12 | 61–63 % | 67–76 % | 80–86 % | 93–97 % |
| nivel 15 | 59–64 % | 67–73 % | 81–86 % | 93–94 % |
| nivel 20 | 53–58 % | 64–66 % | 73–79 % | 86–93 % |

**El equipo también.** A igual nivel, el que tiene equipo y hechizos de 3 niveles antes pierde entre el 52 y el 72 % de
las veces; con lo de 6 niveles antes, entre el 59 y el 80 % (niveles 8 a 20).

**Las clases están desparejas.** Victorias a igual nivel, con 100 pociones de cada una:

| clase | nivel 5 | nivel 12 | nivel 20 |
|---|---|---|---|
| Cazador | 95 % | 95 % | 95 % |
| Gladiador | 95 % | 89 % | 95 % |
| Guerrero | 77 % | 82 % | 75 % |
| Paladín | 59 % | 73 % | 75 % |
| Asesino | 55 % | 41 % | 64 % |
| Bardo | 64 % | 48 % | 59 % |
| Clérigo | 9 % | 45 % | 45 % |
| Nigromante | 0 % | 27 % | 32 % |
| Mago | 0 % | 25 % | 23 % |
| Druida | 0 % | 11 % | 18 % |
| Mercenario | 32 % | 64 % | 18 % |
| Ladrón | 11 % | 0 % | 0 % |

**Las pociones hacen la pelea.** En nivel 20 un duelo dura 3 segundos sin pociones, 11 con 20 de cada una y 35 con 100.

El personaje simulado no escapa ni mantiene distancia, así que Mago, Druida y Nigromante rinden peor acá que con una
persona jugando. La diferencia entre clases real tiene que ser menor, pero no va a desaparecer.

### 1.4 Qué conclusión sale

- **Dividir por niveles no alcanza.** Con franjas de 10 niveles el de abajo pierde casi siempre. Para que sea parejo
  tendrían que ser de 1 o 2 niveles, y no habría gente para llenarlas. **Hay que igualar.**
- **De a uno no es justo** en estos niveles: conviene pelear en equipo y ajustar las clases.
- **Hacen falta pociones** (prestadas): sin ellas nadie llega a reaccionar.

---

## 2. La propuesta

### 2.1 Arena de reclutas

- **Quién:** niveles 5 a 24. Al llegar a 25 se entra a la pelea de siempre; al ejército, a los 40 (D-651).
- **Cómo se entra:** `/ARENA` o el botón, desde una zona segura. Podés seguir cazando mientras esperás; cuando hay rivales
  aparece un aviso con 20 segundos para aceptar.
- **Dónde:** el mapa 238, un predio de arenas que ya existe en el juego y al que hoy no se puede llegar. Tiene dos ruedos
  grandes (21×16) y cuatro chicos (15×11): seis partidas a la vez.
- **Partida:** al mejor de 3 rondas. Vida, maná y pociones completas en cada ronda.
- **Con qué peleás:** nivel 20 prestado: vida, maná y skills de ese nivel, equipo de tienda, los hechizos de tu clase y
  100 pociones de cada una. Lo tuyo queda guardado y vuelve igual al salir.

Una sola cola para todos, en vez de varias por nivel, porque lo más difícil va a ser juntar gente. A World of Warcraft le
pasó de los dos lados: [achicó sus franjas de 10 niveles a 5](https://www.pcgamer.com/uk/world-of-warcraft-update-makes-battlegrounds-fairer)
para que fuera más justo, y [los jugadores avisan que dividir de más deja colas vacías](https://us.forums.blizzard.com/en/wow/t/dont-split-lower-pvp-brackets/1820137/8).
Igualando a todos se evitan los dos problemas.

### 2.2 Cuánto se progresa

Se paga por minuto de partida, con la velocidad de caza de tu nivel. Ganador, todo; perdedor, la mitad. Hasta 60 minutos
pagos por día. Es igual para todas las clases.

| tu nivel | ganar una partida de 5 min | en % del nivel | perderla | tope del día, en % del nivel |
|---|---|---|---|---|
| 5 | 42.700 | 15 % | 7,5 % | 180 % |
| 8 | 46.000 | 7,2 % | 3,6 % | 86 % |
| 12 | 115.000 | 5,0 % | 2,5 % | 61 % |
| 16 | 211.000 | 3,9 % | 2,0 % | 47 % |
| 20 | 356.000 | 3,2 % | 1,6 % | 39 % |
| 24 | 497.000 | 2,8 % | 1,4 % | 33 % |

Contando la espera y las derrotas siempre rinde menos que cazar. Se pelea porque divierte, y no se siente tiempo perdido.

Además cada partida da **medallas** (3 al ganar, 1 al perder), que se cambian por cosas de aspecto y consumibles: título,
color de nick en la arena, pociones, pasajes. **Nada que dé ventaja** ni que se pueda vender. Oro no da: cazar ya da oro,
y pagarlo invita a armar personajes para perder a propósito.

### 2.3 Afuera de la arena

Reemplazado por la parte A (26/12): el límite pasa de 10 niveles a 5.

### 2.4 Que haya con quién pelear

- **La hora de la arena:** dos veces por día, anunciada, con medallas dobles, para que la gente coincida.
- **Gladiadores:** si en 2 minutos no aparece nadie, podés pelear contra gladiadores manejados por el juego, por la mitad
  de la paga.
- **Misiones que llevan a la arena:** jugar tu primera partida (nivel 5), ganar 3 (nivel 10) y ganar 10 (nivel 15).
- **Torneo de reclutas:** uno de cada dos torneos automáticos pasa a ser sólo para niveles 5 a 24, igualado.
- **Camino a la facción:** hasta 5 victorias cuentan dentro de las 15 muertes que pide enlistarse (nivel 40, D-651).

### 2.5 Contra las trampas

Se reusa lo del Battle: no se cruzan dos personajes de la misma conexión o cuenta, sólo pagan 3 partidas por día contra el
mismo rival, no cobra el que no pelea, y abandonar te deja 5 minutos sin poder anotarte.

---

## 3. Otras formas que evalué

| opción | a favor | en contra |
|---|---|---|
| **A. Arena igualada (★)** | justa entre niveles, funciona con poca gente, sin riesgo | tu equipo no cuenta adentro |
| B. Mapa abierto sólo para niveles bajos | se siente más AO, pelea espontánea | gana siempre el de más nivel (§1.3); vacío si hay poca gente |
| C. Arena por franjas, con tu propio equipo | premia el progreso | hacen falta franjas de 1 o 2 niveles, y se llena de [personajes frenados y sobreequipados](https://us.forums.blizzard.com/en/wow/t/twinks-ruin-leveling-seriously/54616/45) que echan a los nuevos |
| D. Mandarlos al Battle | ya está hecho | es otro personaje: no hace progresar al del Mundo |
| E. Sólo la protección y el torneo por nivel | es lo más chico | no resuelve el enganche |

---

## 4. Preguntas para el dueño

| # | pregunta | opciones |
|---|---|---|
| **P1** | ¿Qué forma le damos? | ★ **Arena igualada** (A) · mapa abierto (B) · franjas con tu equipo (C) · sólo protección y torneo (E) |
| **P2** | ¿Cómo se iguala? | ★ **Una sola cola 5–24, todos como nivel 20** · dos colas: 5–12 como nivel 12 y 13–24 como nivel 24 |
| P3 | ¿De a cuántos? | ★ **3 contra 3, y baja a 2 o 1 si falta gente** · siempre 1 contra 1 · todos contra todos |
| **P4** | ¿Qué se gana? | ★ **Experiencia como cazando (el que pierde, la mitad) y medallas** · sólo medallas · también oro |
| P5 | ¿Tope de experiencia por día? | ★ **60 minutos pagos** · 30 · sin tope |
| P6 | ¿Se pierde algo al morir? | ★ **Nada** · apuesta de oro opcional entre los dos equipos |
| **P7** | ¿Protección afuera de la arena? | se contesta en A1 |
| P8 | ¿Gladiadores del juego si no hay gente? | ★ **Sí, por la mitad de la paga** · no, sólo jugadores |
| P9 | ¿Hora de la arena? | ★ **Dos por día, 19 y 22 h** · otros horarios · no |
| P10 | ¿Torneo de reclutas? | ★ **Uno de cada dos torneos automáticos** · no |
| P11 | ¿Las victorias ayudan a enlistarse? | ★ **Hasta 5 de las 15 muertes** · no |
| P12 | ¿Ajustamos las clases dentro de la arena? | ★ **Sí, sólo ahí**: arranca con un ajuste chico y se corrige con peleas reales · no, como en el resto del juego |

---

## Apéndice A. En qué orden se haría

Tamaños: S chico, M mediano, L grande. Cada fase se puede jugar sola y se prende o apaga desde la configuración.

| fase | qué trae | tamaño |
|---|---|---|
| 0 | parte A y torneo de reclutas por nivel (todavía sin igualar) | M |
| 1 | arena igualada: cola, predio, equipo prestado, rondas, experiencia, botón y `/ARENA` | L |
| 2 | medallas y su tienda, misiones, hora de la arena, victorias para enlistarse, ajuste de clases | M |
| 3 | gladiadores del juego, torneo igualado y ranking semanal de reclutas | M |

## Apéndice B. Qué habría que cambiar

- **Reusar del Battle** (`ao-game/src/battle/`): cola, emparejamiento, partidas por rondas, controles de abuso y ajuste por
  clase. Hoy sólo funcionan en el proceso del Battle, así que hay que separarlos para usarlos también en el Mundo.
- **Lo más delicado es el equipo prestado.** Nunca puede guardarse como propio ni pisar lo del jugador, aunque se
  desconecte o se caiga el servidor en plena partida. Lleva pruebas de cada caso antes de prenderse.
- `combate.rs` (`puede_atacar`): protección por diferencia de nivel (parte A). Tiene que valer también para hechizos,
  mascotas, trampas y robo.
- `torneos.rs`: el nivel máximo ya existe; falta que el torneo automático lo use (`AUTO_NIVEL_MIN = 15`, sin máximo).
- `facciones.rs`: sumar las victorias al enlistarse. `Quests.dat`: tres misiones y su objetivo nuevo.
- Mapa 238: revisar que no se pueda salir de los ruedos y sacar los comerciantes que hoy están ahí.
- Cliente: ventana de la arena con el estilo del juego, y su parche.

## Apéndice C. Cómo saber si funcionó

A las dos semanas de prenderla: qué parte de los niveles 5 a 24 jugó al menos una partida, cuánto se espera para pelear,
cuántos vuelven al día siguiente y a la semana, y cuánto gana cada clase. Si la espera pasa de 3 minutos, se concentra todo
en la hora de la arena.

**Lo que no sé:** cuánta gente de nivel bajo hay conectada a la vez. De eso depende que sean suficientes los horarios o que
haya que adelantar los gladiadores a la fase 1.

## Apéndice D. Fuentes

- Código: `combate.rs` (`puede_atacar`), `muerte.rs` (`contar_muerte`), `torneos.rs`, `retos.rs`, `facciones.rs`,
  `ao-data/src/consts.rs` (`LIMITE_NEWBIE = 12`); VB6 `Servidor/Codigo/SistemaCombate.bas:1110`.
- Mediciones: `ao-server/tests/matriz_combate.rs`, prueba `niveles_bajos` con 0, 5, 20 y 100 pociones
  (`MATRIZ_POCIONES`), 11.232 duelos cada una; ritmo de caza en `PLAN-PROGRESION-LENTA.md`.
- Otras versiones de AO: el cliente de AO20 tiene salas con nivel mínimo y máximo, tamaño de equipo e inscripción
  (`ProtocolCmdParse.bas`); InmortalAO tiene arenas, captura de bandera y torneos; Imperium Clásico, retos. En las que
  revisé quién puede atacar a quién (ao-libre, Imperium Clásico y CoverAO V0.9) no hay protección para niveles bajos
  fuera de los mapas newbie.
- Otros juegos: los enlaces de §2.1 y §3. Salvo el de PC Gamer, son opiniones de foro.
