# Plan del modo Battlemap (PvP a nivel máximo, P-81)

Pedido del dueño (18/12/2026): *"Me gustaría también ir planificando un battlemap donde se armen
personajes, todos serían de mayor nivel. Tendrían equipación de tienda y al entrar a mapas de pvp y
matar sumarían coins, que estos los utilizarían para comprar equipaciones sacro. Sería un progreso
todo en lvl máximo. Planificalo bien, agregale cosas si precisás, estadísticas de quién mató más lo
que vos creas."*

**Estado: plan para revisar. No se tocó código ni datos.** Las decisiones que necesito están
marcadas con **[D1]…[D14]** y juntas al final (sección 9), cada una con lo que recomiendo: si estás
de acuerdo con todo, alcanza con contestar "todo como recomendás" y arranco la fase 1.

Lo que se reutiliza (ya existe): retos 1v1 y torneos (`retos.rs`, `torneos.rs`, D-178, D-195),
salas de duelo y deathmatch (D-095), el reparto por versión del saludo de los paquetes nuevos
(`ao-protocol/src/extra.rs`), las opciones de `server.toml`, cuentas y charfiles
(`ao-data/src/accounts.rs`, `charfile.rs`), la creación de personajes (`tcp.rs`
`connect_new_user`), el panel de GM (C-204), el panel de estado (D-449), la escalera de equipo
(PLAN-EQUIPAMIENTO, PLAN-PROGRESION-LENTA) y el nivel máximo 60 con el plus por diferencia de
nivel (P-78, en curso).

---

## 1. Concepto y decisiones de fondo

**Qué es:** un "Battle" aparte del mundo normal. Entrás con tu misma cuenta, te armás un personaje
de batalla **ya en nivel máximo**, con el equipo de tienda del 40 y todos los hechizos de su clase,
y aparecés en una ciudad-base segura con tienda, banco y sacerdote. Desde ahí saltás a mapas de
PvP: todos contra todos, equipos, arenas rankeadas y eventos. Cada muerte que hacés suma
**monedas de batalla**, y con esas monedas comprás el equipo **Sacro I → IV** y los sets temáticos
(Silvestre, Volcánico, Celestial, Glacial, Abisal). El progreso es sólo de equipo (y de ranking y
títulos), todo a nivel máximo. No hay criaturas, ni oficios, ni experiencia.

### 1.1 ¿Personajes aparte o un modo para los personajes que ya existen? → **[D1] aparte**

| opción | a favor | en contra |
|---|---|---|
| **Personajes aparte (recomendado)** | Nadie pierde nada de su personaje del mundo; todos arrancan parejo; el Sacro comprado con monedas no rompe la economía del mundo (allá se fabrica y vale mucho) | Hay que hacer la creación especial |
| Modo para los personajes existentes | No hay creación nueva | El que no es nivel máximo no puede entrar; el Sacro comprado acá saldría al mundo y mataría a los herreros/sastres; habría que "congelar" el inventario al entrar y devolverlo al salir |

### 1.2 ¿Otro servidor o el mismo mundo con mapas especiales? → **[D2] otro proceso del mismo programa**

| opción | a favor | en contra |
|---|---|---|
| **Otro proceso (recomendado)**: el mismo `ao-server` corriendo con `battle.toml`, otro puerto (7667), su propia carpeta de guardado (`/var/lib/coverao-battle`: `Charfile/`, `Cuentas/`, `logs/`) y los mismos datos del juego | **Separación total por construcción**: un personaje de batalla no puede pisar el mundo, ni mandar correo, ni subastar, ni pasar un objeto, porque está en otro programa. Si el battle se cae o lo reiniciamos, el mundo sigue. Puede usar **cualquier mapa** del juego (por ejemplo uno del inframundo sin criaturas) sin afectar al mundo. Las opciones del mundo (facciones, alineación, invasiones, torneos con oro) se apagan en `battle.toml` sin tocar el mundo | Hay que cambiar de servidor desde la pantalla de entrada (un selector "Mundo / Battle" en el cliente nuevo). El chat global y los amigos no se ven entre los dos |
| Mismo mundo, mapas especiales | Un solo proceso; chat común | Hay que poner un control en **cada** sistema (correo, subasta, comercio, banco, clan, misiones, runa, pasajes, guardado, drop) para que nada cruce; cualquier olvido es un agujero de duplicación |

El costo de CPU y memoria de un segundo proceso es chico (la medición de carga de 200 jugadores
está en `server-rs/deploy/medicion-carga-200.txt`); los mapas de batalla sin criaturas casi no
cuestan nada.

### 1.3 Cómo se entra y se sale

- **Entrar**: en la pantalla de entrada del cliente nuevo, selector **Mundo / Battle** (dos
  direcciones en la configuración; el battle es el mismo IP con el puerto 7667). Usuario y
  contraseña **de la misma cuenta** del mundo (ver 2.6). En el panel de cuenta del battle se ven
  sólo los personajes de batalla y el botón "Crear personaje de batalla".
- **Salir**: `/SALIR` o Escape como siempre, vuelve al panel de cuenta del battle; desde ahí
  "Cambiar de mundo" desconecta y vuelve a la pantalla de entrada.
- **Dentro del battle**: la base (zona segura) tiene un portal o un NPC "Guía de batalla" por cada
  modo; los modos con cola (arenas, equipos) se anotan desde la base con una ventana o con
  `/BATALLA` y te llevan solos cuando arranca la partida; al terminar volvés a la base.
- **Cliente viejo (`.exe` de 2015)**: **[D3] no entra al battle** (recomendado). Le faltan las
  ventanas (marcador, ranking, cola) y el texto "monedas"; el battle lo rechaza en el saludo con un
  mensaje "El Battle se juega con el cliente nuevo".

### 1.4 ¿Un personaje de batalla puede pasar al mundo? → **[D4] nunca**

Ni el personaje, ni sus objetos, ni sus monedas. Lo único que comparten es la cuenta (contraseña).
Si más adelante querés un premio que se vea en el mundo (por ejemplo un título "Campeón del Battle
T1" en el `/INFO` del personaje principal), que sea **sólo cosmético** y se decide aparte
([D13]).

---

## 2. Creación del personaje de batalla

### 2.1 Qué elegís

Nombre, clase, raza, género y cabeza (la misma ventana de creación del cliente nuevo, sin dados,
sin ciudad de hogar; los atributos se reparten, ver 2.2). Elección del familiar como hoy (C-195) si la clase
tiene ([D9] decide si se usan).

**Clases**: las de combate — Mago, Clérigo, Bardo, Druida, Nigromante, Asesino, Ladrón, Guerrero,
Paladín, Gladiador, Cazador, Mercenario. **Las trabajadoras no** (Pescador, Herrero, Leñador,
Minero, Carpintero, Sastre): en el battle no hay oficios. El Ladrón entra, con Robar y Hurtar
apagados en el battle.

### 2.2 Cómo nace (todo parejo)

- **Nivel máximo** (`World::nivel_maximo()`: 60 con `[compat] nivel_maximo_60`, D-450; la
  constante `STAT_MAXELV` sigue en 50, el tope del VB6; el battle usa la función, no un número fijo).
- **Atributos a elección** **[D5]**: se reparten 40 puntos como en la creación normal (de 6 a 18
  cada uno) + el modificador de la raza. El rombo marca los tres recomendados para la clase y
  "Repartir por mí" los pone. Hasta el 28/12 eran fijos, 18 en todo; se cambió por pedido del dueño
  (P-218, D-571).
- **Ritmo de pelea** (D-570, 28/12): golpe cada 1100 ms, hechizo y flecha cada 1050, antes de contar la
  velocidad de la clase. Es más rápido que en el mundo (1400, 1300 y 1300). Se cambia en `[RITMO]` de
  `Battle.dat`.
- **Vida, maná y energía**: se calcula la subida de cada nivel con el **promedio** de la tirada,
  no al azar (misma fórmula de `niveles.rs`, con la vida mínima de D-067 y Constitución mínima 16
  de D-076). Todos los de la misma clase y raza tienen la misma vida. Del 51 al 60 no suma stats
  (regla de P-78).
- **Skills**: 100 en todos los que sirven para pelear (Combate con armas, Combate sin armas,
  Apuñalar, Tácticas de combate, Defensa con escudos, Magia, Resistencia mágica, Armas de
  proyectiles, Meditar, Ocultarse); los de oficios y Domar quedan en 0. Sin puntos libres.
- **Hechizos**: **[D6] todos los de su clase, aprendidos de entrada** (los de caza también, aunque en
  PvP no sirvan: no molestan). Comprarlos con monedas suena a progreso pero en la práctica es
  castigar al nuevo con no tener Paralizar o Remover Parálisis, que en PvP son obligatorios.
- **Equipo inicial ("kit de tienda") según la clase**, lo mejor de la tienda al 40
  (PLAN-EQUIPAMIENTO, "Tienda máxima" y la escalera de D-433):

| arquetipo | cuerpo | cabeza | escudo | arma |
|---|---|---|---|---|
| Guerrero, Paladín, Mercenario | Armadura de Placas Roja (497) | Yelmo (601) | Escudo de Plata +2 (999) | Espada de Hielo (905) |
| Gladiador | Placas Roja (497) | Yelmo (601) | Plata +2 (999) | Hacha de Piedra +1 (1247) |
| Cazador | Placas Roja (497) | Yelmo (601) | Plata +2 (999) | Arco de Guerra (1613) + 1.000 Flecha Explosiva (1082) |
| Clérigo | Placas Roja (497) | Yelmo (601) | Plata +2 (999) | Espada de Hielo (905) |
| Asesino | Armadura de Asesino (237) | Yelmo (601) | Plata +2 (999) | Daga Curva (1608) |
| Ladrón | Armadura de Asesino (237) | — | — | Daga Curva (1608) |
| Mago, Druida | Túnica de Druida (357) | Gorro de Hechicería (Maestro) (991) | — | Báculo de Cristal (DM +5) (1611) |
| Nigromante | Túnica de Druida (357) | Yelmo (601) | Plata +2 (999) | Báculo de Cristal (DM +5) (1611) |
| Bardo | Túnica de Druida (357) | Gorro (Maestro) (991) | — | Daga Curva (1608) |

  Los números son los de hoy; la tabla real se genera de `obj.dat` con las mismas reglas que usa el
  juego para equipar (`ClasePuedeUsarItem`, raza, bajos) y el test 8.3 controla que cada
  combinación clase/raza/género reciba algo que pueda usar (los bajos reciben la versión (Bajos)).
  Las piezas de D-433 al 38 (por ejemplo la Armadura de la Guardia) entran si quedan mejores que
  la del 40 para esa clase: lo decide el generador, no la tabla de arriba.
- **Pociones**: ver 4.6.
- **Oro**: 0. Las monedas de batalla arrancan en 0 (ver 4.1).

### 2.3 ¿Reacomodar gratis?

Sí: en la base, con Estadísticas → Cambiar atributos (o `/ATRIBUTOS`), las veces que se quiera. No
cuesta monedas: probar otra manera de jugar es parte de la gracia.

### 2.4 Nombres

- Mismas reglas que el mundo (largo, caracteres, nombres prohibidos).
- **No puede ser el nombre de un personaje del mundo de otra cuenta** (para que nadie se haga pasar
  por un jugador conocido). Sí puede ser el nombre de un personaje tuyo del mundo. El battle lee la
  carpeta `Charfile/` del mundo sólo para mirar si el nombre existe y de qué cuenta es.
- Del otro lado, al crear un personaje en el mundo con un nombre que ya existe en el battle de otra
  cuenta, también se rechaza (el mundo mira la carpeta del battle). Las dos lecturas son sólo de
  "¿existe?" y no escriben nada.

### 2.5 Cuántos

Hasta **3 personajes de batalla por cuenta** (opción `battle.max_personajes`), aparte de los del
mundo. Borrar uno usa lo mismo que hoy (D-207).

### 2.6 Cuenta

- El battle **no crea cuentas**: "Creá la cuenta en el mundo". Para entrar lee el `.cnt` de la
  cuenta del mundo (`battle.cuentas_mundo = "/var/lib/coverao/Cuentas"`) sólo para verificar la
  contraseña. Cambiar o recuperar la contraseña se hace en el mundo y vale en los dos al momento.
- La lista de personajes de batalla de la cuenta vive en el `Cuentas/` propio del battle.
- Una sola sesión de batalla por cuenta a la vez; se puede estar en el mundo y en el battle al
  mismo tiempo con la misma cuenta **[D12]** (recomendado: sí, se puede; ver 4.4 por los abusos).

---

## 3. Mapas y modos

### 3.1 La base (zona segura)

Ciudad sin PvP: aparecés acá al entrar y al morir en los modos libres. Tiene:

- **Intendente de batalla** (tienda de equipo por monedas, sección 4.5), uno por tipo (armas,
  armaduras y cascos, túnicas y gorros, arcos y flechas) o uno solo con tienda de 50 (D-441).
- **Boticario**: repone las pociones (4.6).
- **Banquero**: bóveda propia del battle (para guardar el equipo que no usás).
- **Sacerdote**: resucita y cura.
- **Guía de batalla**: un portal o NPC por modo, y el tablero de ranking (abre la ventana 5.3).

Candidatas: **846 Barrios Bajos** (ciudad sin entrada, sin uso) o **851 Zona de Inicio** (sin
uso). Hay que mirarlas con el editor de mapas antes de elegir (tarea 0.2). Como el battle es otro
proceso, también se puede usar una ciudad del mundo vaciada (por ejemplo Arghâl) sin afectar al
mundo **[D8]**.

### 3.2 Modos

| modo | jugadores | cómo funciona | cuándo | mapas candidatos |
|---|---|---|---|---|
| **Todos contra todos (Coliseo)** | libre | Se entra y sale cuando querés desde la base. Al morir volvés a la base | siempre abierto | uno grande abierto: 118/119 Mapa de La Gloria (par conectado) o un mapa del inframundo **sin sus criaturas**; 245/246 Mapa Desconocido como segundo |
| **Coliseo de novatos** | libre | Igual, pero sólo con **poder de equipo** (4.3) 1,5 o menos. Para que el recién creado tenga dónde sumar sin que lo pise un Sacro IV | siempre abierto | 248 Jardín Secreto o 290 |
| **Equipos (todos contra todos por equipos)** | 4v4 a 8v8 | Cola desde la base; equipos armados por el servidor parejos en poder de equipo y clases. Gana el primero en 50 muertes o el que más tenga a los 10 minutos. Al morir, reaparecés en tu punto en 5 s | cada vez que la cola junta 8 | 745 Arena del Caos |
| **Arenas rankeadas 1v1 y 2v2** | 2 o 4 | Cola con Elo (6.3). Al mejor de 3 rondas, cada ronda hasta que uno (o una pareja) muera, 3 minutos por ronda (a los 3 gana la más vida en proporción, como el torneo). Sin reaparecer | siempre | 842, 843, 750, 751, 845 (arenas sin uso) y 840/841 (en el battle no se usan para `/DUELO`) |
| **Captura la bandera** | 5v5 a 10v10 | Evento con hora fija o lanzado por un GM. Cada equipo tiene una bandera en su base; llevar la enemiga a la propia suma un punto; gana el primero en 3 o el que más tenga a los 15 minutos. El portador no puede usar la runa ni hacerse invisible y se mueve normal | 2 veces por día (horario fijo, [D11]) | **848 Captura Bleytta** (es justamente un mapa de bandera de Imperium; InmortalAO tiene `CapturaLaBandera.bas` de referencia, REFERENCIA-IMPERIUM 3.10) |
| **Rey de la colina** | libre o equipos | Una zona marcada en el centro del mapa (casillas con un trigger nuevo). Quien la ocupa **sin enemigos adentro** suma 1 punto cada 5 s y monedas; gana el primero en 120 puntos. Encaja bien en AO porque es "pararse y pelear", no hace falta nada nuevo en el cliente salvo el marcador | evento, alterna con la bandera | 745 o el mapa grande del Coliseo |
| **Cabeza con precio** | — | No es un mapa: en el Coliseo, el que llega a racha de 10 queda marcado (aviso a todos y un ícono sobre su nombre); quien lo mata cobra la recompensa (4.2) | siempre | — |
| **Guerra de bandos** (fase 5) | grande | Equipos fijos de la temporada (cada personaje elige bando una vez por temporada); se suma por bando y el bando ganador de la semana recibe un plus de monedas | semanal | a definir |

No va: retos por oro (en el battle no hay oro), torneos con inscripción de oro (se pueden hacer
torneos con inscripción en monedas en la fase 5).

### 3.3 Aparecer y reaparecer

- Cada mapa tiene **varios puntos de aparición** en `Battle.dat`. En el Coliseo se elige el punto
  más lejos de los enemigos vivos; en equipos, el de tu equipo.
- **Protección al aparecer**: 3 s sin recibir daño, se corta apenas atacás o lanzás un hechizo.
  Matar a alguien con protección no se puede; matar a alguien que apareció hace menos de 15 s da
  la mitad de monedas (contra el "camping" del punto de aparición).
- Al entrar a un mapa de pelea: vida, maná y energía llenas; sin estados (veneno, parálisis,
  ceguera) heredados de la base.

### 3.4 Muerte

- **No se cae nada nunca** (ni objetos, ni monedas, ni oro). No hay penalidades de alineación,
  facción ni "ciudadano asesinado": en el battle eso está apagado (`alineacion = false` y facciones
  apagadas en `battle.toml`).
- En los modos libres quedás fantasma 5 s y reaparecés vivo en la base (sin sacerdote). En equipos
  reaparecés en tu punto a los 5 s. En las arenas rankeadas, morir es perder la ronda.
- Revivir en el lugar (hechizo Resucitar) **[D10]**: sí en equipos y bandera (le da un papel al
  Clérigo), no en el Coliseo (ahí volvés a la base).

### 3.5 Qué se apaga en el battle

Comercio entre jugadores, correo, casa de subastas, clanes (al menos hasta la fase 5), misiones,
oficios, pesca/minería/tala, monturas **[D9]**, mascotas domadas, invocaciones fuera de las arenas
de equipo **[D9]**, runa de hogar (en su lugar `/BASE` con 10 s sin combate, como D-425), pasajes,
robar y hurtar, el Centinela, los torneos y retos por oro, invasiones. Todo con las opciones que ya
existen en `server.toml` (`casa_subastas = false`, etc.) más unas pocas nuevas. Las **partys sí**
(sirven para equipos, 2v2 y asistencias).

---

## 4. Economía: monedas de batalla

### 4.1 Qué son por dentro

**Las monedas son el oro del personaje dentro del proceso del battle** (`stats.gld`), mostradas
como "Monedas de batalla" en el cliente nuevo cuando está conectado al battle. Así funcionan sin
código nuevo la tienda de NPC, la bóveda, la cantidad en la pantalla y el guardado. En el battle
no entra oro por ningún otro lado: no hay criaturas, no se vende al NPC salvo a la tienda de
batalla (4.5), no hay comercio ni correo. Como el battle es otro proceso, este "oro" nunca toca la
economía del mundo.

### 4.2 Cuánto da cada muerte

`monedas = base × modificador_de_equipo × rendimiento_contra_la_misma_víctima + extras`, redondeado,
con un mínimo de 1 si la muerte "cuenta" (4.4).

| concepto | monedas | detalle |
|---|---|---|
| **Base por muerte** | **10** | al que dio el golpe final |
| **Asistencia** | 4 | cada jugador que le hizo al menos el 20 % del daño en los últimos 15 s, o que **curó o le sacó la parálisis** al que mató en los últimos 10 s (le da monedas al Clérigo, Druida y Bardo) |
| Primera sangre | +15 | la primera muerte de cada partida (equipos, bandera) o del día en el Coliseo |
| Racha | +5 a las 3, +10 a las 5, +20 a las 10, +30 a las 15, +50 a las 20 | se anuncia en el mapa ("X lleva 10 seguidas") |
| Cortar una racha | +2 por cada muerte de la racha cortada (5 o más), hasta +40 | el que mata a un marcado de "cabeza con precio" cobra esto |
| Venganza | +5 | matar al último que te mató, dentro de los 5 minutos |
| **Diferencia de equipo** | ×1,10 por cada punto de poder de equipo que la víctima tenga **más** que vos (hasta ×1,5); ×0,90 por cada punto que tenga **menos** (hasta ×0,5) | premia al que pelea contra mejor equipado y achica el farmeo de novatos |
| Nivel | — | todos son nivel máximo: no aplica |
| Equipos: ganar / perder | +40 / +15 | a cada uno que estuvo al menos el 50 % de la partida |
| Bandera: capturar / devolver la propia | +30 / +10 | más el resultado de la partida (+50 / +20) |
| Rey de la colina | +1 cada 10 s en la zona sin enemigos | más ganar +40 |
| Arena 1v1 / 2v2 rankeada | ganar +25, perder +5 | cuenta sólo si la partida duró 30 s o más |
| Primera victoria del día en cada modo con cola | +30 | invita a probar todos los modos |

Ejemplo: un jugador con poder de equipo 1 mata a uno con 3 que llevaba 6 seguidas:
10 × 1,2 = 12, +12 por cortar la racha = **24 monedas**.

**Ritmo esperado** (para fijar precios): un jugador promedio en el Coliseo mata unas 10–15 veces
por hora y asiste otras tantas → **unas 150–250 monedas por hora**, más con modos de objetivo.

### 4.3 Poder de equipo (PE)

Un número de 0 a 4 por personaje: el promedio del "escalón" de cada pieza puesta (cuerpo, arma,
cabeza, escudo; el que no usa escudo, sobre 3 piezas). Escalones: tienda 0, Sacro I / Silvestre /
Sacro intermedio de 30–36 = 1, Sacro II / Volcánico / Celestial (38–42) = 2, Sacro III / Glacial /
Abisal (43–46) = 3, Sacro IV (50) = 4. Se calcula del nivel mínimo del objeto (`MinELV`) y si es
fabricado, con una tabla en `Battle.dat`, así un set nuevo entra solo. Se usa para el modificador
de monedas, el Coliseo de novatos, armar equipos parejos y se ve en el `/INFO` y en el ranking.

### 4.4 Contra el farmeo y el abuso

| regla | qué hace |
|---|---|
| **Misma víctima** | La 1.ª muerte de la misma persona en 30 minutos paga 100 %, la 2.ª 50 %, la 3.ª 25 %, desde la 4.ª **0** (pero suma a las estadísticas). Es lo que hacía el sistema de honor de WoW: corta el "matame 100 veces" entre amigos |
| **Misma IP o misma cuenta** | Matar a alguien de tu misma IP o cuenta: **0 monedas y no cuenta** para ranking. Se registra en `Battle-Sospechas.log`. Opción `battle.misma_ip_cuenta = false` para la casa de un GM o un ciber conocido (lista blanca) |
| **Víctima pasiva** | Si la víctima no se movió ni atacó en los 60 s anteriores, o si murió sin haber recibido curas ni pegado nada y el asesino no recibió daño de ella en toda la vida, la muerte paga 0 (señal de "dejarse matar") |
| **Intercambio de muertes** | Si dos personajes se mataron entre sí más de 6 veces en una hora alternando y con poco daño de por medio, quedan marcados: 0 monedas entre ellos el resto del día y aviso a los GMs |
| **Personaje nuevo** | Las primeras 2 horas de juego de un personaje, matarlo paga la mitad (que nadie se haga personajes descartables para alimentar a otro) |
| **Ausente (AFK)** | 3 minutos sin acciones en un mapa de pelea → vuelve a la base. En equipos/bandera, el ausente no cobra el resultado y queda 15 minutos sin poder anotarse |
| **Tope diario suave** | Hasta 1.500 monedas por día cobra todo; después, el 25 %. Los extras de objetivo no tienen tope. Reinicio a las 6 de la mañana |
| **Un personaje de batalla por cuenta e IP a la vez** | Opción, prendida por defecto |
| **Arenas rankeadas** | Contra la misma persona o pareja, como mucho 3 partidas por día cuentan para Elo y monedas |
| **Mundo y battle a la vez** | Permitido, pero matar a alguien en el battle con tu propia IP ya está cubierto arriba |

Todas las cifras están en `Battle.dat` (sección `[MONEDAS]` y `[ABUSO]`) para ajustarlas sin
compilar.

### 4.5 Tienda de equipo (lo que gasta las monedas)

El precio depende del **nivel del objeto** y del lugar: cuerpos y armas cuestan
`300 × 2^((nivel − 30) / 6,2)` redondeado a 50; cabeza y escudo, la mitad. El arquero paga las
flechas aparte (4.6). Queda así:

| escalón | ejemplos | nivel | cuerpo / arma | cabeza / escudo |
|---|---|---|---|---|
| 1 — Sacro I, Silvestre, Sacro intermedio | Placas Completa +1, Armadura de Pieles, Pretoriano, León, set Silvestre | 30–36 | 300–600 | 150–300 |
| 2 — Sacro II, Volcánico, Celestial | Dragón Rojo, Mithril, Nórdico, Mediano, Dual, sets Volcánico y Celestial | 38–42 | 750–1.150 | 400–600 |
| 3 — Sacro III, Glacial, Abisal | Dragón Azul/Negro/Blanco, Bifurcado, Torre, sets Glacial y Abisal | 43–46 | 1.300–1.800 | 650–900 |
| 4 — Sacro IV | Armadura Legendaria, Túnica Dorada, Casco Vikingo, Torre +1 | 50 | **2.800** | **1.400** |

Equipo completo de escalón 4: **8.400 monedas** (7.000 para las clases sin escudo) → unas 35–50
horas de juego si vas directo; pasando por los escalones intermedios, el primer salto (escalón 1
completo, ~1.200) llega en 5–8 horas. Es "progreso lento" como el resto del juego, pero se nota
desde la primera noche.

- **Recompra**: el intendente te compra cualquier pieza al **25 %** de lo que costó (para cambiar
  de set o de personaje sin perder todo). Sirve de gasto de monedas.
- **Todo lo comprado queda "de batalla"**: no hay forma de sacarlo (es otro proceso).
- **No hay arreglos ni desgaste**: el servidor no tiene durabilidad de objetos (ni el mundo ni
  el VB6); no se agrega.
- **Huecos del Sacro IV**: livianas (Asesino, Ladrón) y gorro no tienen pieza de nivel 50
  (PLAN-EQUIPAMIENTO, apéndice C). En el battle esas clases se quedan con el mejor escalón 3 hasta
  que se dibujen. **Esto deja al Asesino, al Ladrón y a las clases de gorro un escalón abajo**:
  conviene diseñarlas antes de abrir el battle al público (tarea 0.4, con PixelLab como el
  Glacial) **[D7]**.

Otros gastos (para que las monedas sigan sirviendo con el equipo completo):

| gasto | precio | fase |
|---|---|---|
| Títulos (se ven bajo el nombre): "Verdugo", "Inquebrantable", "Cazador de cabezas"… además de los que se ganan | 500–2.000 | 4 |
| Color del nombre en el battle (de una lista) | 1.500 | 4 |
| Cambiar el nombre | 3.000 | 4 |
| Inscripción a torneos de monedas (el pozo va al ganador, la casa se queda 10 %) | variable | 5 |
| Cambiar de bando en la Guerra de bandos antes de fin de temporada | 1.000 | 5 |

### 4.6 Pociones y flechas

**[D10] Gratis con tope** (recomendado): el boticario de la base te repone al tocarlo, sin cargo,
hasta 1.000 Pociones Rojas, 1.000 Azules, 200 Amarillas, 200 Verdes y 50 Violetas; el carpintero
repone hasta 1.000 flechas del mejor tipo que podés usar. Ventaja: nadie pierde una pelea por
"pobre", y en PvP de AO las pociones son la mitad de la pelea. Se siguen tomando cada 300 ms
(D-419) y el tope evita juntar miles para una pelea larga.

Alternativa: que cuesten monedas (1 moneda cada 10 pociones), como gasto chico.

---

## 5. Estadísticas y ranking

### 5.1 Qué se cuenta por personaje

Por **total**, **temporada**, **semana** y **día**:

- Muertes hechas, muertes recibidas, asistencias, K/D y KDA ((muertes + asistencias) / muertes
  recibidas).
- Racha más larga y racha actual; primeras sangres; rachas cortadas; cabezas con precio cobradas.
- Daño hecho, daño recibido, **curación hecha** (vida curada a otros y parálisis/veneno sacados).
- Partidas jugadas y ganadas por modo (equipos, bandera, colina, 1v1, 2v2); banderas capturadas y
  devueltas; tiempo en la zona de la colina.
- Elo 1v1 y 2v2 (actual y el más alto de la temporada).
- Monedas ganadas y gastadas.
- Tiempo jugado en mapas de pelea.
- Contra qué clases ganó y perdió (alimenta el reporte de balance, 6.2).

### 5.2 Tablas (leaderboards)

| tabla | período | filtro |
|---|---|---|
| Más muertes | día, semana, temporada, total | general y por clase |
| Mejor K/D (mínimo 50 muertes en el período) | semana, temporada | general y por clase |
| Racha más larga | semana, temporada | general |
| Más curación | semana, temporada | general |
| Elo 1v1 y 2v2 | temporada (mínimo 10 partidas) | general y por clase |
| Más banderas / más victorias por equipo | temporada | general |
| Más monedas ganadas | semana | general |

### 5.3 Dónde se ve

- **En el juego** (cliente nuevo): ventana **Ranking** desde el tablero de la base, el botón del
  menú o `/RANKING`, con pestañas por tabla, período y clase, y tu posición aunque no estés en el
  top 20. **Marcador** con Tab durante una partida (muertes, muertes recibidas, asistencias,
  puntos por equipo, tiempo). **Avisos de muertes** arriba a la derecha ("Ana mató a Beto +24").
  **Barra de batalla**: monedas, racha actual y K/D de la sesión.
- **En la web**: página pública `/ranking` (y `/ranking.json`) servida por el HTTP del puerto del
  battle, como el panel de estado de D-449 pero **sin token** (sólo datos públicos: nombre, clase,
  números). Sirve para compartir en el grupo del juego.
- `/INFO nick` en el battle muestra sus números de la temporada.

### 5.4 Temporadas

- **Duración: 8 semanas** **[D13]**. Al cerrar: se guarda la foto final (`Battle/temporadas/T1.json`,
  el "salón de la fama"), los primeros reciben sus títulos y se reinician las estadísticas de
  temporada, semana y día.
- **Qué se conserva**: el personaje, el equipo, las monedas y las estadísticas totales. El Elo baja
  a mitad de camino hacia 1.500 (si tenías 1.900 arrancás en 1.700).
- Alternativa "borrón total" (todos vuelven al kit de tienda cada temporada): más justo para el
  que llega tarde, pero quema al que juega mucho. No la recomiendo.

### 5.5 Premios de temporada (sólo cosméticos)

- Top 1 / 2 / 3 general de muertes y de cada Elo: título permanente ("Campeón 1v1 — T1", "Verdugo
  de la T1", ...) y color de nombre exclusivo durante la temporada siguiente.
- Top 1 de cada clase: título "Mejor Mago de la T1".
- Si después hay gráficos, un aura o un estandarte para el top 3 (pedido de gráficos aparte;
  ImperiumAO-Battle tiene auras, REFERENCIA-IMPERIUM fuente 8).

---

## 6. Equilibrio

### 6.1 Plus por diferencia de nivel (P-78)

Todos los personajes de batalla están en el nivel máximo, así que el plus de daño y defensa por
nivel de diferencia nunca se activa. Igual se apaga en `battle.toml` (`ventaja_nivel_pct = 0`, D-450)
para que no aparezca por un error.

### 6.2 Balance de clases con datos

- Cada muerte se registra con clase, raza, poder de equipo y modo del asesino y la víctima
  (`logs/Battle-Muertes.csv`). El servidor (`ao-server balance`, D-518) arma el cuadro
  **clase contra clase** (porcentaje de victorias en 1v1 rankeado, K/D en el Coliseo, daño y
  curación por minuto) separando por poder de equipo, y el panel de estado del battle lo muestra
  por semana.
- `Battle.dat` admite **multiplicadores por clase sólo para el battle** (`[BALANCE] Mago.Daño=100`,
  `.Defensa`, `.Curación`) que arrancan todos en 100. La regla: **no se toca nada las primeras 2
  semanas** (hay que juntar datos); después, cambios de 5 % como mucho por semana y anotados en el
  MIGRATION_LOG.
- Las arenas rankeadas son la fuente más limpia (pelea pareja, mismos números); el Coliseo sirve
  para ver qué clase se queda sin jugadores.

### 6.3 Emparejamiento y Elo de las arenas

- Elo simple (cada uno arranca en 1.500; K = 40 las primeras 10 partidas, después 24). En 2v2, el
  Elo de la pareja es el promedio y cada uno sube o baja lo mismo.
- La cola busca rivales a ±100 de Elo y abre el rango 50 más cada 20 s de espera (hasta ±400). Con
  poca gente, a los 2 minutos empareja con cualquiera pero la partida mueve la mitad de Elo.
- 2v2: se anota la party de 2, o solo y la cola te arma pareja.
- **[D14] Equipo en las rankeadas**: tu propio equipo (recomendado: el progreso es la gracia), y el
  emparejamiento también mira el poder de equipo (no cruza a uno de PE 0 con uno de 4 si hay otra
  opción). Alternativa: "arena igualada" donde todos pelean con el mismo equipo de escalón 2 —
  la más justa, se puede agregar en la fase 4 como cola aparte.

---

## 7. Moderación y trampas

- **Registros** (en `/var/lib/coverao-battle/logs/`): `Battle-Muertes.csv` (fecha, asesino,
  víctima, clases, PE, mapa, modo, monedas y por qué), `Battle-Monedas.log` (todo movimiento de
  monedas con su origen: muerte, objetivo, compra, recompra, GM), `Battle-Ranked.log` (cada
  partida con Elo antes y después), `Battle-Sospechas.log` (misma IP, víctima pasiva, intercambio
  de muertes, AFK repetido). Rotan con el `coverao.logrotate` que ya hay.
- **Comandos de GM** (`/BATTLE ...` y una pestaña "Battle" en el panel de `/MOD`, C-204):
  - `INFO nick`: monedas, PE, estadísticas, IP, sospechas recientes.
  - `MONEDAS nick ±n motivo` (queda en el log con el GM y el motivo).
  - `CONGELAR nick`: sigue jugando pero no gana monedas ni puntos de ranking.
  - `SACAR nick`: a la base. `BANRANKED nick días`.
  - `RESETSTATS nick temporada`: borra las estadísticas de la temporada (por abuso).
  - `EVENTO BANDERA|COLINA|EQUIPOS`: lanza un evento ahora. `TEMPORADA CERRAR`: cierre manual.
  - Mirar sin ser visto: el `/INVISIBLE` de GM que ya existe; los GMs no aparecen en rankings ni
    pueden anotarse a colas.
- **Denuncias**: `/DENUNCIAR nick motivo` (máximo 3 por hora por jugador): aviso a los GMs
  conectados, se guarda en `Battle-Denuncias.log` y aparece en el panel de GM con las últimas 20
  muertes entre los dos.
- **Trampas de cliente**: el servidor sigue siendo el que manda (intervalos de golpe, hechizo y
  poción, velocidad de caminata, distancia de golpe): esos controles ya existen y valen igual.
  Encima, el reporte semanal marca a los que tengan números fuera de lo normal (K/D mayor a 8 con
  muchas víctimas repetidas, hechizos por minuto al límite durante horas) para que un GM los
  mire; nada se banea solo.

---

## 8. Plan técnico

### 8.1 Dónde vive cada cosa

| pieza | lugar |
|---|---|
| Opciones del proceso | `battle.toml` (copia de `server.toml` con `port = 7667`, `save_dir = "/var/lib/coverao-battle"` y una sección **`[battle]`**: `activo = true`, `cuentas_mundo`, `charfile_mundo`, `max_personajes`, `misma_ip_cuenta`, `cliente_minimo`) más las opciones del mundo apagadas (`alineacion`, facciones, `casa_subastas`, `torneos`, `retos`, invasiones, centinela). `[battle] activo = false` en el mundo: el mundo no cambia en nada salvo la lectura de nombres de 2.4 (`[compat] nombres_battle`) |
| Datos del battle | `datos-editados/Dat/Battle.dat`: `[MAPAS]` (número, modo, puntos de aparición, zona de colina, banderas), `[BASE]`, `[MONEDAS]`, `[ABUSO]`, `[ESCALONES]` (nivel → escalón de PE), `[PRECIOS]` (fórmula y excepciones por objeto), `[KIT]` (generado, se puede corregir a mano), `[POCIONES]`, `[BALANCE]`, `[TEMPORADA]`. Editable con `ao-dateditor` |
| NPCs del battle | NPCs nuevos en `NPCs.dat` (Intendente, Boticario, Guía de batalla) con `SoloBattle=1`; los pone el battle al arrancar según `[BASE]` (no están en ningún mapa del mundo). El test `el_sacro_no_lo_vende_ningun_npc` pasa a ignorar los `SoloBattle` |
| Código del servidor | `ao-game/src/battle/`: `mod.rs` (estado y opciones), `creacion.rs` (personaje al nivel máximo, kit, skills, hechizos), `monedas.rs` (cálculo **puro**, sin `World`, para probarlo fácil), `abuso.rs`, `poder.rs` (PE), `coliseo.rs`, `equipos.rs`, `arenas.rs` (cola + Elo), `bandera.rs`, `colina.rs`, `stats.rs`, `ranking.rs`, `temporada.rs`, `gm.rs`. `ao-data/src/battle.rs`: lectura de `Battle.dat` y de las estadísticas |
| Ganchos en lo existente | `muerte.rs` (`user_die`/`contar_muerte`: sin drop, reaparecer, monedas y estadísticas), `combate.rs` y `hechizos.rs` (daño y curación para asistencias y estadísticas, protección al aparecer), `tcp.rs` (creación y entrada: lista de personajes de batalla, cuenta del mundo), `comercio.rs` (precios de `[PRECIOS]` en las tiendas `SoloBattle`, recompra al 25 %), `niveles.rs` (vida promedio por nivel), `usercmds.rs` (`/BATALLA`, `/RANKING`, `/BASE`, `/DENUNCIAR`, `/BATTLE`) |
| Paquetes nuevos (`ao-protocol/src/extra.rs`) con la próxima versión del saludo (hoy la última es 12) | Servidor → cliente: `ModoBattle` (avisa que es el battle: textos "monedas", ventanas), `BattleBarra { monedas, racha, muertes, muertes_recibidas }`, `BattleAviso { asesino, victima, monedas, motivo }`, `BattleMarcador { modo, tiempo, equipos, filas }`, `BattleRanking { tabla, periodo, clase, filas, propia }`, `BattleCola { modo, estado, espera_s }`. Cliente → servidor: `BattleAnotarse { modo }`, `BattleSalirCola`, `BattlePedirRanking { tabla, periodo, clase }` |
| Cliente nuevo (`ao-client`) | Selector Mundo/Battle en la entrada (dos servidores en `config.rs`), creación sin dados, barra de batalla, avisos de muertes, marcador (Tab), ventana de Ranking, ventana de colas, "monedas" en vez de "oro" con `ModoBattle` |
| Web | `/ranking` y `/ranking.json` en `ao-server/src/http.rs` del battle, sin token, sólo lectura de una foto que el juego arma una vez por minuto (como `estado.rs`) |
| Guardado | Charfiles en `/var/lib/coverao-battle/Charfile/` (formato normal más secciones `[BATTLE]` total, `[BATTLE_T<n>]` temporada, `[BATTLE_SEMANA]` y `[BATTLE_DIA]` con su fecha). El ranking se arma en memoria al arrancar leyendo esos charfiles (son pocos) y se actualiza con cada muerte. Fotos de cierre en `Battle/temporadas/` |
| Despliegue | `coverao-battle.service` (el mismo binario con `battle.toml`), puerto 7667 en `FIREWALL.md` y `coverao-puerto.sh`, la carpeta del battle en `coverao-backup.sh`, y `coverao-deploy.sh` reinicia los dos. El panel de estado (D-449) del battle con su token |

### 8.2 Decisiones técnicas chicas (ya tomadas, se pueden discutir)

- Monedas = oro dentro del battle (4.1): ahorra tienda, guardado y bóveda.
- Cálculo de monedas y de abuso como funciones puras con una "historia" de daño por víctima (los
  últimos 15–20 s), para testearlas sin levantar el mundo.
- Las estadísticas se guardan con el personaje (no en otro archivo) para que el guardado y el
  respaldo sean los de siempre.

### 8.3 Pruebas a escribir

- `monedas.rs` (unidad): base, cada extra, modificador de PE con sus topes, misma víctima (100 /
  50 / 25 / 0), misma IP o cuenta (0 y no cuenta), víctima pasiva, personaje nuevo, tope diario,
  mínimo 1.
- `poder.rs`: cada objeto del kit es escalón 0; cada pieza Sacro y de set cae en su escalón; un
  objeto nuevo fabricado de nivel 47 cae en el 3 sin tocar la tabla.
- `creacion` (`ao-server/tests/battle.rs`): para **cada clase de combate × raza × género**, el
  personaje nace en el nivel máximo, con la vida esperada, skills al 100, todos los hechizos de la
  clase y un kit que puede equipar (mismas reglas que `equipamiento.rs`); las trabajadoras se
  rechazan; nombre de otra cuenta en el mundo se rechaza, el propio se acepta.
- Integración con dos o tres clientes falsos (`fake_client.rs`): matar en el Coliseo da monedas,
  no se cae nada, se reaparece en la base, el tope diario corta, la 4.ª muerte seguida de la misma
  víctima no paga; comprar Sacro con monedas y recomprar al 25 %; no hay forma de salir de los
  mapas del battle (portales, runa, pasajes); correo, subasta y comercio rechazados.
- Arenas: Elo sube y baja lo esperado; cola amplía el rango con el tiempo; mejor de 3; abandono =
  derrota; tope de 3 partidas por día contra el mismo rival.
- Bandera y colina: captura, devolución, puntos por tiempo, fin por tiempo.
- Temporada: el cierre guarda la foto, reparte títulos, reinicia lo de temporada y baja el Elo a
  mitad de camino; lo total se conserva.
- Datos: `Battle.dat` válido (mapas existen, puntos de aparición pisables, cada pieza vendible
  tiene precio), ningún NPC `SoloBattle` en un mapa del mundo, el mundo con `[battle] activo =
  false` se comporta igual que antes (los tests de siempre pasan).
- Protocolo: los paquetes nuevos de ida y vuelta (`auditoria_paquetes.rs`), y un cliente con
  versión vieja no los recibe ni entra al battle.

### 8.4 Fases y tareas

Cada fase deja algo jugable. Tamaño: S (un día o menos), M (2–4 días), L (una semana).

**Fase 0 — Preparación (antes de programar)**

- [x] 0.1 Respuestas del dueño a la sección 9. *Hecho cuando*: las decisiones están anotadas acá.
  **Decidido el 24/12/2026: todo como se recomienda en la sección 9 (D1 a D14).**
- [x] 0.2 Elegir la base y el mapa del Coliseo mirándolos en el editor (846, 851, 118/119,
  245/246, uno del inframundo); marcar puntos de aparición. (S) *Hecho cuando*: capturas al dueño
  y `Battle.dat` con los mapas. → Base 851, Coliseo 118 (D-480); capturas en `battlemap/`.
- [x] 0.3 Generador del kit por clase/raza/género y de la tabla de precios desde `obj.dat`. (S)
  *Hecho cuando*: la tabla de 2.2 y 4.5 sale del generador y el dueño la revisa.
  → `server-rs/tools/battle_datos.py` (D-481); con `--md` imprime las tablas para revisar.
- [ ] 0.4 (si [D7] = sí) Diseñar las piezas de nivel 50 que faltan (cuerpo liviano y gorro). (M)
  *Hecho cuando*: existen, se fabrican en el mundo y entran al escalón 4.

**Fase 1 — Battle jugable: crear, pelear en el Coliseo, ganar monedas y comprar Sacro**

- [x] 1.1 Segundo proceso: `battle.toml`, `[battle]`, carpeta propia, servicio, puerto, respaldo.
  (S) *Hecho cuando*: el battle arranca en 7667 en el VPS y el mundo no cambió. → D-482. Falta que
  el dueño corra el comando de `server-rs/deploy/BATTLE.md` en el VPS.
- [x] 1.2 Entrada con la cuenta del mundo, lista propia de personajes, rechazo del cliente viejo.
  (M) *Hecho cuando*: con una cuenta del mundo se entra al battle y se ve el panel vacío. → D-483.
- [x] 1.3 Creación al nivel máximo (atributos, vida promedio, skills, hechizos, kit, nombres).
  (M) *Hecho cuando*: los tests de creación pasan para todas las combinaciones. → D-484.
- [x] 1.4 Base (NPCs `SoloBattle`, banquero, sacerdote, boticario con reposición gratis) y
  `/BASE`. (S) *Hecho cuando*: se aparece en la base y se reponen las pociones. → D-485.
- [x] 1.5 Coliseo: entrar por el portal, puntos de aparición, protección de 3 s, muerte sin drop,
  reaparecer en la base, apagar lo que no va (3.5). (M) *Hecho cuando*: dos jugadores se matan sin
  perder nada y no hay forma de salir del battle. → D-486.
- [x] 1.6 Monedas: base, asistencias, rachas, PE, misma víctima, misma IP/cuenta, tope diario,
  registros `Battle-Muertes.csv` y `Battle-Monedas.log`. (M) *Hecho cuando*: los tests de
  `monedas.rs` y la integración pasan. → D-487.
- [x] 1.7 Tienda de Sacro por monedas con precios de `[PRECIOS]` y recompra al 25 %. (S)
  *Hecho cuando*: se compra un Sacro IV con monedas y se recompra. → D-488.
- [x] 1.8 Cliente: selector Mundo/Battle, creación sin dados, "monedas", barra de batalla y avisos
  de muertes. (M) *Hecho cuando*: se juega la fase entera desde el cliente nuevo.
  → D-489, C-220 a C-223.
- [ ] 1.9 MIGRATION_LOG, guía corta para jugadores, prueba con 2–3 personas. *Hecho cuando*: el
  dueño lo probó.
  → Registro (D-480 a D-490, C-220 a C-223) y guía ([GUIA-BATTLE.md](GUIA-BATTLE.md)) hechos; falta la
  prueba con gente.

**Fase 2 — Estadísticas, ranking y moderación**

- [x] 2.1 Estadísticas por personaje (total, temporada, semana, día) con daño y curación. (M)
  → D-491.
- [x] 2.2 Ranking en memoria, `/RANKING`, ventana de Ranking en el cliente. (M) → D-492, C-224.
- [x] 2.3 Página pública `/ranking` y `/ranking.json`. (S) → D-493.
- [x] 2.4 Abuso completo: víctima pasiva, intercambio de muertes, personaje nuevo, AFK,
  `Battle-Sospechas.log`. (M) → D-495.
- [x] 2.5 `/BATTLE` de GM, pestaña en el panel de `/MOD`, `/DENUNCIAR`. (M) → D-496, C-226.
- [x] 2.6 Coliseo de novatos (PE ≤ 1,5) y "cabeza con precio". (S) → D-494, C-225.
  Con el Coliseo vacío se avisa, y siempre está a la vista cómo volver a la base (D-567, C-260).
  *Hecho cuando* (fase): el ranking del día se ve en el juego y en la web, y un GM puede
  investigar y congelar a un abusador con los comandos.

**Fase 3 — Arenas rankeadas y equipos**

- [x] 3.1 Cola, emparejamiento por Elo y PE, ventana de colas. (M) → D-510, C-228.
- [x] 3.2 Arenas 1v1 y 2v2 al mejor de 3, Elo, registro (`Battle-Partidas.log`, también los equipos). (M) → D-510.
- [x] 3.3 Equipos 4v4–8v8 con marcador (Tab), reaparición por equipo, armado parejo; invocar y resucitar. (L) → D-510.
  *Hecho cuando*: se juegan partidas rankeadas y de equipo de punta a punta y el Elo aparece en
  el ranking.

**Fase 4 — Temporadas, títulos y eventos**

- [x] 4.1 Temporadas: cierre automático, foto, títulos, Elo a mitad de camino. (M)
- [x] 4.2 Títulos y colores de nombre (ganados y comprados), cambio de nombre. (M)
- [x] 4.3 Captura la bandera en 848 y Rey de la colina, con horario y `/BATTLE EVENTO`. (L)
- [x] 4.4 Reporte de balance (`ao-server balance` y vista en el panel de estado) y
  multiplicadores `[BALANCE]`. (M) → D-518.
- [ ] 4.5 (opcional) Arena igualada. (S)
  *Hecho cuando*: cierra la primera temporada con sus premios y hay un reporte de clases.

**Fase 5 — Extras (si el battle prende)**

- [x] 5.1 Guerra de bandos semanal (D-521). (L)
- [x] 5.2 Torneos con inscripción en monedas (D-519; no reutiliza `torneos.rs`: usa las partidas de las arenas). (M)
- [x] 5.3 Clanes del battle (D-522). (L)
- [x] 5.4 Auras del top 3 y de la semana (D-520; con gráficos que ya tenía el juego). (M)

#### Reglas de la fase 5 (25/12/2026)

Los números van en `Battle.dat`; acá está el porqué.

**5.2 Torneos.** Todos los días a las 20, entre los dos eventos, o cuando lo lanza un GM. La
inscripción se abre 10 minutos antes, sale 100 monedas y hay 16 lugares; con menos de 4 anotados se
suspende y se devuelve. Son peleas de 1 contra 1 al mejor de tres rondas en las salas de las arenas,
todas las de una ronda a la vez, sin Elo ni premio por pelea. El campeón se lleva el pozo menos el
10 %, que no va a nadie (saca monedas del juego). Entre peleas cada uno hace lo que quiere, pero no
puede anotarse en una cola. Al que no está listo se lo espera un minuto y pierde. Si el servidor se
reinicia con un torneo abierto o en juego, la inscripción de los que seguían adentro se devuelve.

**5.4 Auras.** No se venden: se ganan. Los tres primeros de cada tabla con premio de la temporada
llevan un aura (oro, plata, bronce) durante la siguiente, y los tres con más muertes de la semana, el
aura de la semana hasta el lunes siguiente: así se ve alguna desde la primera semana. Se puede
apagar en Títulos. Como la insignia de facción, no delata a un invisible.

**5.1 Guerra de bandos.** Dos bandos, **Alba** y **Ocaso** (azul y rojo ya son los lados de una
partida). Se elige una vez por temporada; cambiarse sale 1.000 monedas y se empieza de cero. No se
puede entrar al que ya tiene 3 más que el otro, contando a los que jugaron en la última semana. Suman
las muertes pagas a uno del otro bando y las partidas ganadas contra alguien del otro, con un tope
por persona y por día para que no la gane el que más horas tiene. Los sábados a las 21 hay una
batalla de bandos (equipos por bando, en Bleytta), que vale mucho. El lunes se cierra la semana: los
del bando ganador que aportaron un mínimo cobran, aunque no estén conectados. El que ganó más semanas
en la temporada le da un título a los suyos.

**5.3 Clanes.** Propios del battle, sin nada del sistema del mundo (elecciones, alineación,
propuestas): un líder, hasta 3 oficiales y 15 miembros. Fundarlo sale 1.500 monedas. Tienen chat,
puntos (lo mismo que suma para el bando, contra cualquiera que no sea del clan), tabla de clanes y
desafíos de clan contra clan, de 2 contra 2 a 8 contra 8, con Elo de clan. El mejor de la temporada
les da un título a los que aportaron.

---

## 9. Preguntas para el dueño (con lo que recomiendo)

Contestá sólo las que querés distinto; el resto queda como está en negrita.

| # | pregunta | recomiendo |
|---|---|---|
| D1 | ¿Personajes aparte o un modo para los personajes que ya existen? | **Aparte** |
| D2 | ¿Otro servidor (mismo programa, otro puerto) o el mismo mundo con mapas especiales? | **Otro proceso**, cuenta compartida |
| D3 | ¿El cliente viejo puede entrar al battle? | **No**, sólo el cliente nuevo |
| D4 | ¿Algo del battle pasa al mundo (personaje, objetos, monedas)? | **Nada** |
| D5 | Atributos: ¿fijos al máximo (todos iguales) o repartir 40 puntos? | ~~Fijos al máximo~~ **A elección, con recomendados** (28/12, P-218) |
| D6 | Hechizos: ¿todos los de la clase de entrada o comprarlos con monedas? | **Todos de entrada** |
| D7 | Asesino, Ladrón y clases de gorro no tienen pieza de nivel 50: ¿las diseñamos antes de abrir? | **Sí**, antes de abrir al público |
| D8 | Base: ¿mapa sin uso (846 Barrios Bajos / 851 Zona de Inicio) o una ciudad conocida vaciada? | **Mapa sin uso**, te mando capturas para elegir |
| D9 | Monturas, familiares e invocaciones en el battle | **Sin monturas**; familiares e invocaciones **sólo en equipos y bandera**, no en rankeadas ni Coliseo |
| D10 | Pociones: ¿gratis con tope o cuestan monedas? ¿Resucitar en el lugar? | **Gratis con tope**; Resucitar **sólo en equipos y bandera** |
| D11 | Horario de los eventos (bandera / colina) | **2 por día: 19 y 22 h** (Argentina) |
| D12 | ¿Se puede estar en el mundo y en el battle a la vez con la misma cuenta? | **Sí** (las reglas de misma IP/cuenta tapan el abuso) |
| D13 | Temporadas: ¿cada cuánto, qué se reinicia? ¿Algún premio cosmético se ve en el mundo? | **8 semanas**, se conservan equipo y monedas, Elo a mitad de camino; **ningún premio en el mundo** por ahora |
| D14 | Rankeadas: ¿con tu equipo o con equipo igualado? | **Con tu equipo** (PE en el emparejamiento); "arena igualada" como cola aparte en la fase 4 |

Y dos números para mirar, por si te parecen mucho o poco: **10 monedas por muerte** y **8.400
monedas el equipo completo de nivel 50** (unas 35–50 horas de juego yendo directo).
