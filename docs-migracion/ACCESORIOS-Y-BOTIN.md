# Accesorios y equipo que tiran las criaturas (D-505, D-509)

Todos van en el mismo lugar (el del anillo), así que se lleva **uno por vez**: elegir cuál es parte
del juego. Se consiguen matando criaturas; los de nivel 35 en adelante se caen al morir.

## Los de nivel 35 a 55

| Nivel | Accesorio | Qué hace | Quién lo tira |
|---|---|---|---|
| 35 | Colgante del Oso | +10 de vida | Hombre Lobo, Ogro Guerrero, Gladiador |
| 35 | Pendiente de Zafiro | +60 de maná | Medusa, Sirena |
| 38 | Anillo de Granito | cada golpe te hace 3 menos | Golem de Piedra, de Plata y del Aire, Hombre Lagarto |
| 40 | Anillo de la Furia | +2 a cada golpe o flecha | Demonio, Guerrero Pirata, Demonio Ryghar |
| 40 | Orbe de Brasas | +3 al daño de cada hechizo | Hechicero de Fuego, Medusa Matriarca, Bruja |
| 42 | Amuleto de la Guarda Arcana | los hechizos te hacen 12 % menos | Profeta Arcano |
| 45 | Colgante del Coloso | +20 de vida | Golem de Bronce y de Oro, Guardián |
| 45 | Pendiente Lunar | +100 de maná | Hechiceros de Agua y de Viento |
| 48 | Anillo de Escamas | cada golpe te hace 5 menos | Gran Dragón Verde y Azul |
| 50 | **Anillo de Invisibilidad** | ver abajo | sólo el Señor de la Oscuridad (3 %) |
| 50 | Sello del Verdugo | +4 a cada golpe o flecha | Castigador, Dark Greco |
| 50 | Orbe del Vacío | +5 al daño de cada hechizo | Vampiro Transformado, Garveloth |
| 55 | Corazón de Titán | +30 de vida | Golems del Fuego, Infernal y de Hielo, Gran Dragón Negro |
| 55 | Lágrima del Abismo | +150 de maná | Draco, Garveloth |
| 55 | Amuleto del Archimago | los hechizos te hacen 15 % menos | Reyes Dragón, Dragón Legendario |

Los de maná y de daño mágico no los pueden usar las clases sin magia. Medido con 360 peleas de 3
contra 3 por nivel: el equipo que los lleva no gana más que antes (±2 %) y el orden de las clases no
cambia.

## El Anillo de Invisibilidad

Puesto, el anillo solo no hace nada: **sostiene** la invisibilidad que ya tenés (hechizo o poción).

| | Sin el anillo | Con el anillo |
|---|---|---|
| Invisibilidad común | 25 s; se corta al lanzar o golpear | no se termina; se corta al lanzar, golpear o trabajar |
| Invisibilidad arcana (mago) | 50 s; se puede lanzar sin que se corte | los primeros 50 s igual que siempre; después la sostiene el anillo y lanzar la corta |
| Ocultarse (cazador, ladrón…) | hasta 24 s | no cambia: ocultarse es una habilidad, no una invisibilidad |

- **A favor**: sirve para viajar, escapar, explorar y elegir cuándo empezar la pelea.
- **En contra**: ocupa el lugar de un accesorio que suma vida, golpe o defensa; no da nada una vez
  empezada la pelea; hay que tener cómo hacerse invisible; y se cae al morir.
- **Al sacárselo**, si ya pasó el tiempo normal, se vuelve a ser visible en el momento.
- **Por qué la arcana se corta** pasados los 50 s: si no, un mago con el anillo lanzaría hechizos
  invisible para siempre.

## El Señor de la Oscuridad

Jefe nuevo (criatura 626) al fondo de Umbral Negro (mapa 746). 160.000 de vida, golpea 300 a 380,
lanza Apocalipsis, Paralizar y Lamento de la Banshee. Vuelve a los 30 minutos y se avisa a todos.
Tira el anillo (3 %), la Daga Infernal, la Armadura de Nigromante y equipo Sacro III.

Al Umbral Negro se entra por tres portales, uno por facción: Avanzada Imperial (770), Avanzada
Republicana (815) y Ruinas Caóticas (793).

## Las gemas para fundar un clan

Fundar pide una Gema Lunar, una Naranja, una Dorada y una Gris, más 30.000.000 de oro (D-652), nivel 40 (D-650) y 90 de
Liderazgo (`Dat/Clanes.dat`).

Cada jefe suelta una sola, muy raro:

| Gema | De qué jefes (probabilidad por muerte) |
|---|---|
| Lunar | Gran Dragón Verde 1 %, Rey Dragón (826) 3 %, Rey Dragón (250) 5 % |
| Naranja | Conde Varkhul 1 %, Gran Dragón Negro 5 % |
| Dorada | Coloso de Zafiro y Garveloth 1 %, Dragón Legendario 5 % |
| Gris | Señor de la Oscuridad y Draco 1 %, Gran Dragón Azul 3 % |

Se pueden comerciar y subastar.

## Drop global

Lo que puede soltar cualquier criatura de nivel 10 o más, si no tiene más de 15 niveles menos que quien la
mata (`Dat/DropGlobal.dat`). Al que le toca se le avisa.

| Objeto | Una cada | Hasta el nivel 50 (unas 21.600 criaturas) |
|---|---|---|
| Una gema de clan, cualquiera de las cuatro | 1.300.000 | le toca a 1 de cada 60 personajes |
| Pendiente del Sacrificio | 10.000 | unos 2 por personaje |

El Pendiente vale 300.000 (antes 5.000.000): los mercaderes pagan la tercera parte y con el valor de antes
sería la mejor forma de hacer oro.

## Cofres de pociones (D-641, P-317)

Las pociones sueltas (roja, azul, amarilla y verde) que tiraban 98 criaturas eran unas 100 por hora de caza: nada, contra las 300 a 1300 rojas y
las 1500 a 7000 azules que se gastan. En su lugar, cada tanto queda un **Cofre de Pociones** (objeto 2089) con entre 100 y 500.
La poción violeta sigue suelta en los bichos que envenenan.

- **Cuántos caen**: `[COFRE] PorHora=2` en `Dat/DropGlobal.dat`. La chance de cada criatura es la parte de una hora de caza que vale
  su experiencia para quien la mata, así que da igual a qué nivel se cace y con qué bicho: uno cada 200 criaturas al nivel 1, cada 45 al 21, cada 35 al
  40 y cada 9 al 50. Con lo que caza cada clase en las pruebas (D-635) salen de 1,8 a 2,8 por hora. Matar criaturas muy por debajo del nivel propio no conviene, porque
  dan menos experiencia.
- **Qué trae**, según quien lo abre: con maná, 67 azules y 33 rojas de cada 100; sin maná, 90 rojas, 5 amarillas y 5 verdes. Está en el objeto (`ConMana` y `SinMana`).
- **Comprar sigue valiendo la pena**: un cofre promedio vale 7.000 de oro (11.000 sin maná). Dos por hora son 400 azules, entre el 6 y el 28 % de las que
  gasta una clase mágica desde el nivel 5. A las clases sin maná les cubre buena parte de las rojas cazando, que para ellas siempre fue el gasto más chico.
- **En grupo**: cada uno de los que cobran la experiencia tiene su propio sorteo, con la chance dividida entre todos. Nadie le saca el cofre a nadie.
- Va al inventario; si no entra, queda en el piso. Se puede comerciar y subastar. El Colgante del Buscador suma su 5 %.
- No lo dejan los guardias, las criaturas de los entrenadores, las que no atacan ni las del Battle.

## Cofre de Reliquias (D-644, P-319)

Cae con la misma cuenta, uno cada 25 horas de caza (`[RELIQUIAS] PorHora=0.04`), y trae un arma que no sale de otro lado. Está todo en `RELIQUIAS.md`.

## Jefes que vuelven solos

Cuatro jefes no volvían hasta reiniciar el servidor y los otros volvían en el momento. Ahora cada
uno tiene su espera, en minutos (`ReapareceMin` en `NPCs.dat`): Garveloth 20; Draco, Gran Dragón
Verde y Señor de la Oscuridad 30; Grandes Dragones Azul y Negro 45; Rey Dragón (826) y Dragón
Legendario 60; Rey Dragón (250) 90.

## Equipo en lo que tiran

- Unas 80 criaturas tiran armas, armaduras, cascos o escudos **de su nivel** (nunca de más de 3
  niveles por encima): 2 % el equipo de tienda, 1 % el Sacro I y II.
- El inframundo tira equipo de nivel 38 a 46; los jefes, de 43 a 50 (1 a 5 %).
- El Sacro IV y los sets Abisal y Astral **no** los tira nadie: siguen siendo de los oficios.
- Los animales comunes no tiran equipo.
- La prueba `el_equipo_que_tiran_es_del_nivel_de_la_criatura` controla estas reglas.
