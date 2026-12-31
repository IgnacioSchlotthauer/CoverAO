# Plan: Cofre de la Legión (P-336)

Pedido del dueño del 30/12/2026: un cofre que se compra con créditos y trae cosas al azar. Los colgantes salen de ahí, 5 % cada uno, y dejan de venderse
sueltos. Un 2 % trae un arma de las más altas del juego, una por clase, con 1 a 3 de daño más que el resto. Un 1 %, las mejores del juego, para varias clases, con un
poco más de velocidad de ataque o 15 % de paralizar.

**Estado: programado el 31/12/2026 (D-663, D-664 y C-316)**, con las seis respuestas recomendadas de la sección 9. Se paga sólo con créditos de regalo
(`cofres_solo_regalo` en `server.toml`) hasta hablar con un abogado.

Cambia dos cosas del `PLAN-PREMIUM.md`: la 2.8 decía que no se venden cajas sorpresa ni equipo con estadísticas.

## 1. Cómo es

**250 créditos.** Se compra y se abre desde la Tienda Legión, en una solapa propia. No es un objeto: no ocupa lugar ni se comercia. Antes de comprar se elige para qué
clase son las armas; viene marcada la del personaje.

| Premio | % | |
|---|---|---|
| Colgante del Vampiro, de la Luna Azul, de Midas y del Buscador | 5 cada uno | para toda la cuenta |
| Arma de tu clase | 2 | sección 2 |
| Arma legendaria | 1 | sección 3, entre las que usa la clase elegida |
| 5 fragmentos de reliquia | 25 | sección 5 |
| 2 Cofres de Pociones | 20 | unos 14.000 de oro en pociones |
| Un color para una skin | 15 | vale entre 50 y 125 créditos |
| 300.000 de oro | 10 | media hora de caza en el nivel 40 |
| Una skin de arma sencilla que no tengas | 5 | para toda la cuenta |
| Pendiente del Sacrificio | 2 | |

- Un colgante que ya tenés no vuelve a salir: ese 20 % se reparte entre los que te faltan. Con los cuatro, da 10 fragmentos.
- Los cuatro colgantes salen, en promedio, 18 cofres: 4.460 créditos, casi lo mismo que hoy sueltos (4.400).
- **Garantías**, por cuenta y a la vista: si en 9 cofres no salió un colgante, el décimo lo trae; si en 49 no salió un arma, el 50 trae la del 2 %. En promedio, un arma
  cada 26 cofres (6.500 créditos).
- **Tope**: 10 por día y 30 por mes por cuenta. Las cuentas del staff no abren.

## 2. Las armas del 2 %

Una por clase, nivel 50, sin potenciador. La cuenta es 2 más de golpe que la mejor que ya puede usar esa clase, salga de donde salga. El Ladrón, 1: con 2 ganaba 66 de cada 100.

| Clase | Nombre | La mejor de hoy | Ésta |
|---|---|---|---|
| Guerrero | Juramento del León | Espada Astral 24/32 | 26/34 |
| Paladín | Alba del Justo | Espada Astral 24/32 | 26/34 |
| Clérigo | Voto de Plata | Espada Astral 24/32 | 26/34 |
| Mercenario | Paga de Sangre | Espada Astral 24/32 | 26/34 |
| Gladiador | Puños del Coliseo | Nudillos Astrales 9/13 | 11/15 |
| Bardo | Acorde Final | Nudillos Astrales 9/13 | 11/15 |
| Cazador | Ojo del Cernícalo | Arco Astral 21/34 | 23/36 |
| Asesino | Última Palabra | Daga Astral 16/21 | 18/23 |
| Ladrón | Ganzúa del Rey | Espada Argentum 25/29 | 26/30 |
| Mago | Báculo del Primer Mago | Garveloth, DM +20 | DM +21 |
| Druida | Báculo de la Raíz Madre | Báculo Astral, DM +13 | DM +16 |
| Nigromante | Báculo del Último Aliento | Báculo Astral, DM +13 | DM +16 |

Es entre 2 y 7 % más de daño por golpe; en el Mago, menos del 1 %.

## 3. Las legendarias del 1 %

| Nombre | Clases | Golpe | Además |
|---|---|---|---|
| Filo de la Tormenta Blanca (espada) | Guerrero, Paladín, Clérigo, Mercenario | 25/33 | 5 % más rápida |
| Invierno Quieto (espada) | las mismas | 24/32 | paraliza el 15 % de los golpes, 4 segundos |
| Trueno en las Manos (nudillos) | Gladiador, Bardo | 10/14 | 5 % más rápidos |
| Báculo de las Horas | Druida, Nigromante | DM +15 | 4 % más rápido |
| Báculo del Alba Eterna | Mago | DM +20 | 4 % más rápido |
| Dos Lunas (daga) | Asesino | 17/22 | 5 % más rápida |
| Sable del Almirante Negro | Ladrón | 25/30 | 3 % más rápido |
| Arco del Primer Viento | Cazador | 22/35 | 5 % más rápido |

- **Paralizar** (`Paraliza=15`, potenciador nuevo): 4 segundos y no los 10 de los nudillos, con la pausa de 5 segundos entre jugadores y el anillo antiparálisis de
  siempre. No anda contra jefes ni se suma a la Orbe Acuática. Hoy la duración está fija en `nudillos_paralizan_usuario` y `nudillos_paralizan_npc` (`combate.rs`): hay
  que devolverla desde `golpe_nudillos_paraliza` y corregir el texto. Contra criaturas la pausa es de 2 segundos, así que quedarían quietas cerca de un 26 % del tiempo:
  se mide también cazando.
- **Antes de subirlas se miden** en duelos (`reliquias_contra_lo_mejor`): las del 2 % tienen que ganar entre 52 y 60 de cada 100 contra la misma clase con lo mejor de hoy, y
  las del 1 %, 65 como mucho. Si se pasan, se les baja la velocidad y después el golpe.
- **Medidas el 31/12**: de clase, Guerrero 58, Paladín 52, Clérigo 60, Mercenario 59, Gladiador 48, Bardo 51, Cazador 54, Asesino 53, Ladrón 60, Mago 60, Druida 53 y
  Nigromante 58. Legendarias, entre 47 (Báculo del Alba Eterna) y 64 (Filo de la Tormenta Blanca en el Mercenario). Los Puños del Coliseo y el Acorde Final quedan apenas por
  debajo de lo buscado porque en esas clases manda la suerte de paralizar, no el golpe.
- Son 20 dibujos nuevos, cada uno con su efecto de fondo, y los objetos 2124 a 2143.

## 4. Qué se puede hacer con lo que sale

| | En el juego, por oro | En el Mercado web, por plata |
|---|---|---|
| Armas del 2 y del 1 % | sí | no |
| Colgantes, skins, colores y fragmentos | no, son de la cuenta | no |
| Oro, pociones y Pendiente | sí | como hoy |

- Que se vendan por oro es lo que las hace "muy caras a nivel del juego", y deja que cualquiera llegue a una.
- El freno de la web es un dato nuevo (`SinMercado=1`) que también mira la venta de personajes: inventario y bóveda.
- **No se caen al morir.** Perder en una muerte algo que costó 6.500 créditos es un reclamo seguro. `NoSeCae` no sirve porque además impide subastarlas: va un dato aparte.

## 5. También jugando: los fragmentos

Un contador de la cuenta. No es un objeto: no se cae, no se duplica y no se vende.

| De dónde | Fragmentos |
|---|---|
| Jefe de grupo de 3, 5 u 8, si hiciste el 5 % de la amenaza (o sos compañero de uno que la hizo, desde el nivel 40) | 2, 3 o 5, y 6 por día como mucho |
| Un Cofre de Reliquias que encontró tu cuenta | 10 |

Con 240 se cambia por el arma del 2 % de tu clase y con 480 por la del 1 % que elijas: con dos jefes por día, 48 y 96 días. Quien paga gana tiempo, no algo que los
demás no puedan tener. Los cofres comprados a otro no dan fragmentos: si no, se llegaría a estas armas comprando cofres por plata en la web.

## 6. Los porcentajes, a la vista

- En la ventana, al lado del botón: la tabla entera con los números reales de esa cuenta, las armas con su golpe, los dos contadores y "no se devuelve".
- La misma tabla en la wiki. Las dos salen de `Dat/Cofres.dat`: nunca dos listas.
- Sin ruleta ni "casi", y sin anunciarlo a todo el servidor.

## 7. Cómo se hace

1. El cliente manda el pedido, el precio que vio y la clase. Nunca un resultado.
2. En una sola transacción del libro de créditos: cobra, sortea con `getrandom`, calcula el premio y lo anota. Si se corta, o está todo o no hay nada.
3. La tabla `tiradas` no se edita ni se borra: cuenta, personaje, versión de los porcentajes, número sorteado, premio y contadores.
4. Un pedido repetido devuelve el mismo premio, sin cobrar de nuevo.
5. Los objetos quedan "para retirar" y entran cuando hay lugar, con la marca que ya usa el Mercado para no duplicar.
6. Un cofre abierto no se devuelve, tampoco por el staff (`no_se_devuelve`): si algo falló, `/DARCREDITOS`.
7. Pruebas: que la tabla sume 100, un millón de tiradas, el pedido repetido, el corte a mitad, las garantías y los topes.
8. Interruptores en `[premium]`: `cofres` y `cofres_solo_regalo`, prendido de fábrica (sección 8). Con ése, se cobra mirando sólo el bolsillo de regalo.
9. Los colgantes sueltos: aviso en Novedades una semana antes y `Hasta=` en los productos 26 a 29. Quien ya tiene uno lo conserva.

## 8. Los dos riesgos

**Que pagar dé ventaja.** Hasta hoy lo que se vende sólo mejora contra criaturas. Estas armas también pegan más entre jugadores: poco, pero es la primera vez. Lo compensan
los fragmentos, que se vendan por oro y el tope de los duelos.

**Lo legal** (búsqueda del 30/12/2026; no es asesoramiento).

- **Argentina**: la Ley 27.834, publicada el 21/12/2026, prohíbe a las plataformas de apuestas en línea las cajas de botín con probabilidades poco claras (art. 13), con multas mayores
  si hay menores (art. 41). Está escrita para sitios de apuestas y falta la reglamentación: **no puedo afirmar si alcanza a un juego como éste**. Lo tiene que contestar un abogado.
  [Boletín Oficial](https://www.boletinoficial.gob.ar/detalleAviso/primera/352069/20261221), [copia de la edición](https://eduardogerman.com/wp-content/uploads/2026/12/boletin-oficial-36055-21-12-2026-ley-27834-ludopatia.pdf).
- **Brasil**: la [Ley 15.211/2025](https://www.planalto.gov.br/ccivil_03/_ato2023-2026/2025/lei/L15211.htm) prohíbe las cajas pagas en juegos a los que es probable que entren menores.
- **Google Play** pide [mostrar los porcentajes](https://support.google.com/googleplay/android-developer/answer/9858738?hl=en) justo antes de la compra.

Por eso el cofre saldría pagándose **sólo con créditos de regalo** hasta tener esa respuesta. Hoy no cambia nada, porque todavía nadie compra créditos con plata.

## 9. Lo que decide el dueño

| # | Pregunta | Recomiendo |
|---|---|---|
| 1 | ¿Las armas del cofre también se consiguen jugando, con fragmentos? | Sí |
| 2 | ¿Se venden entre jugadores? | Por oro sí; por plata en la web, no |
| 3 | ¿Cuánto sale el cofre? | 250 créditos |
| 4 | ¿Se caen al morir? | No |
| 5 | ¿Trae oro? | Sí, 300.000 al 10 %. Si no querés dar oro por créditos, ese 10 % pasa a fragmentos |
| 6 | ¿Se puede pagar con créditos comprados con plata? | No, hasta hablar con un abogado |
