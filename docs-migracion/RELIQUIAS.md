# Las reliquias: armas que sólo salen de un cofre (P-319, D-644)

El **Cofre de Reliquias** (objeto 2090) aparece cazando, muy de vez en cuando, y trae un arma que no se vende, no se fabrica y no tira nadie. Son 28, con dibujo y efecto de
fondo propios, y cada una tiene **un** potenciador.

## El cofre

- **Cuántos salen**: `[RELIQUIAS] PorHora=0.04` en `Dat/DropGlobal.dat`, uno cada 25 horas de caza seguida a cualquier nivel: unos diez en las 240 horas que lleva llegar a 50.
  La cuenta es la del Cofre de Pociones (`ACCESORIOS-Y-BOTIN.md`), y en grupo cada uno tiene su propia suerte.
- **Qué trae**: un arma que la clase del que lo abre puede usar, del escalón más alto que alcanza su nivel (30, 40 o 50). Si no llega a 30 no lo gasta: le dice que lo guarde.
  Las clases de trabajo no pelean y no lo pueden abrir, pero lo pueden vender.
- El cofre y las armas se comercian y se subastan. Los vendedores no los compran (D-664). Cuando alguien abre uno, se enteran todos.
- Encontrarlo suma además 10 fragmentos a la cuenta, para las armas del Cofre de la Legión (D-663, `PLAN-COFRE-CREDITOS.md`). Comprárselo a otro, no.

## Los potenciadores

`Potenciador=nombre,cuánto` en `obj.dat` (`ao-game/src/potenciadores.rs`):

| Nombre | Qué hace |
|---|---|
| `Velocidad` | El golpe sale más seguido; con un arco, la flecha; con un báculo, el hechizo. |
| `RoboVida` | Cura esa parte del daño del golpe, contra jugadores y criaturas. Contra jefes, no. |
| `Perfora` | Esa parte de la armadura del otro no cuenta. |
| `Cazadora` | Más daño a las criaturas. Contra jefes, no. |
| `AhorraMana` | Los hechizos cuestan menos. |
| `Paraliza` | Cuántos golpes de cada 100 dejan quieto al otro 4 segundos. A los jefes, no. Ninguna reliquia lo tiene: es del Invierno Quieto, del Cofre de la Legión (D-664). |

## Las armas

El golpe es el de las mejores de su escalón o apenas menos, porque el potenciador va aparte. "Duelos" es cuántos de cada 100 gana contra otro de la misma clase, raza y nivel
con la mejor arma que se compra o se fabrica, con 20 pociones de cada una; con las dos armas iguales sería 50. "Caza" es cuánto menos tarda en matar criaturas.

| Arma | Nivel | Golpe | Potenciador | Duelos | Caza |
|---|---|---|---|---|---|
| Arco del Halcón (2101) | 30 | 15/24 | Velocidad 8 % | Cazador 62 | 14 % |
| Báculo del Manantial (DM +6) (2105) | 30 | 14/18 | Maná −8 % | Mago 53, Druida 88, Nigromante 28 | 5 % |
| Colmillo de Víbora (2097) | 30 | 11/16 | Velocidad 8 % | Asesino 50, Ladrón 51 | 5 % |
| Espina de Hiedra (2117) | 30 | 11/16 | Criaturas +12 % | Asesino 48, Ladrón 38 | 9 % |
| Filo del Vendaval (2091) | 30 | 17/24 | Velocidad 8 % | Clérigo 65, Guerrero 55, Paladín 58, Mercenario 70 | 4 % |
| Espada del Centinela (2115) | 30 | 18/24 | Perfora 12 % | Clérigo 57, Guerrero 60, Paladín 60, Mercenario 65 | 2 % |
| Zarpas del Lobo Gris (2111) | 30 | 5/9 | Velocidad 8 % | Bardo 55, Gladiador 65 | 4 % |
| Arco del Gran Ciervo (2102) | 40 | 18/27 | Criaturas +12 % | Cazador 38 | 15 % |
| Arco de la Luna Plateada (2116) | 40 | 18/27 | Velocidad 8 % | Cazador 58 | 12 % |
| Báculo del Torbellino (DM +10) (2106) | 40 | 11/16 | Velocidad 4 % | Mago 67, Druida 60, Nigromante 63 | 4 % |
| Báculo del Búho Sabio (DM +10) (2114) | 40 | 11/16 | Maná −8 % | Mago 65, Druida 58, Nigromante 53 | −1 % |
| Aguijón de Escorpión (2098) | 40 | 13/18 | Perfora 15 % | Asesino 58 | −2 % |
| Lengua de Dragón (2118) | 40 | 13/18 | Robo de vida 4 % | Asesino 53, Ladrón 59 | 3 % |
| Sanguinaria (2092) | 40 | 20/25 | Robo de vida 4 % | Clérigo 60, Guerrero 50, Paladín 55, Mercenario 58 | 0 % |
| Hacha del Montaraz (2095) | 40 | 18/25 | Criaturas +12 % | Guerrero 55, Mercenario 53 | 12 % |
| Garras del Tigre (2109) | 40 | 7/12 | Velocidad 8 % | Bardo 47, Gladiador 53 | 7 % |
| Arco de la Tormenta (2103) | 50 | 19/32 | Velocidad 10 % | Cazador 47 | 9 % |
| Arco del Asedio (2104) | 50 | 20/33 | Perfora 22 % | Cazador 51 | 0 % |
| Báculo del Abismo Marino (DM +12) (2107) | 50 | 15/21 | Maná −5 % | Mago 60, Druida 77, Nigromante 65 | 0 % |
| Báculo del Domador (DM +12) (2108) | 50 | 15/21 | Criaturas +10 % | Mago 47, Druida 47, Nigromante 42 | 10 % |
| Susurro de la Noche (2099) | 50 | 15/20 | Velocidad 10 % | Asesino 53 | 8 % |
| Beso de Sangre (2100) | 50 | 15/21 | Robo de vida 5 % | Asesino 49 | 2 % |
| Quebrantacorazas (2093) | 50 | 23/31 | Perfora 20 % | Clérigo 60, Guerrero 49, Paladín 55, Mercenario 61 | 1 % |
| Hoja del Relámpago (2094) | 50 | 22/29 | Velocidad 10 % | Clérigo 52, Guerrero 65, Paladín 55, Mercenario 53 | 7 % |
| Hacha del Verdugo Carmesí (2096) | 50 | 23/31 | Robo de vida 5 % | Guerrero 45, Mercenario 60 | −1 % |
| Puños del Titán (2110) | 50 | 9/13 | Perfora 22 % | Bardo 52, Gladiador 48 | −2 % |
| Manoplas del Berserker (2112) | 50 | 8/13 | Velocidad 10 % | Bardo 52, Gladiador 48 | 8 % |
| Sable del Corsario (2113) | 50 | 21/27 | Robo de vida 4 % | Ladrón 55 | 3 % |

- Casi todas quedan entre 45 y 65: se nota tenerla y no decide la pelea sola. Con 60 a 100 duelos por renglón, la medida puede errar unos 5 o 6 puntos.
- El Báculo del Abismo Marino se midió con 6 %: como al Druida le daba 77, quedó en 5 %.
- El Báculo del Manantial sale del rango porque a nivel 30 el Mago, el Druida y el Nigromante todavía usan uno de tienda; al 31 ya hay uno fabricado con el mismo daño mágico.
- Las que suman daño a criaturas son para cazar: en un duelo rinden igual o menos que las otras.
- El Gladiador y el Bardo reciben nudillos y no espadas ni dagas, porque con nudillos pegan mucho más. El Ladrón de nivel 50 recibe un sable por lo mismo.
- Se mide con `reliquias_contra_lo_mejor`, en `ao-server/tests/matriz_combate.rs`:
  `MATRIZ_POCIONES=20 MATRIZ_REPS=60 cargo test -p ao-server --test matriz_combate -- --ignored --nocapture reliquias_contra_lo_mejor`. `RELIQUIAS=2091,2092` mide sólo ésas.

## Cambiar o sumar una

La lista es `server-rs/tools/graficos_nuevos/reliquias.json`. Después de tocarla se corre `reliquias.py`, `armas_propias.py` y `brillo_armas.py`, en ese orden, y cada una con
`--revisar`. Los dibujos nuevos los pide `reliquias_pl.py`. Las armas de siempre también pueden llevar `Potenciador`: el campo está en el editor de datos.
