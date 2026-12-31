# Plan de progresión lenta (D-432 hechizos, D-433 equipo)

Pedido del dueño: *"siento que le faltan muchos entremedio, la idea es que el juego sea de progreso
lento, que cueste subir de nivel, y eso genera que de level 12 a 40 solo haya 4 spells de mejoras,
por eso pedí que se creen nuevos y se mejore todo"*, y después: *"que las armaduras se tengan que
cambiar cada 3-5 niveles, al igual que los hechizos"*.

La curva de experiencia es propia desde D-506 (ver "Cuánto se tarda y cuánto oro deja", al final).
Además, entre nivel y nivel siempre hay algo cerca para comprar: un hechizo de caza nuevo cada 3–5 niveles y una pieza de equipo nueva por
lugar (cuerpo, cabeza, escudo, arma, flechas) cada 3–5 niveles. Este documento resume las reglas;
las tablas por clase y nivel están en [PROGRESION-CLASES.md](PROGRESION-CLASES.md), el detalle de
la tienda y el Sacro en [PLAN-EQUIPAMIENTO.md](PLAN-EQUIPAMIENTO.md) y el de los hechizos en
[PLAN-HECHIZOS.md](PLAN-HECHIZOS.md).

## Reglas

1. **Cadencia**: cada clase de combate mejora cada lugar del equipo al menos cada 5 niveles (la
   meta es 3–4) de 1 a 40 sólo con lo que se compra en las ciudades, y de 1 a 50 contando lo
   fabricado. Cada clase con maná mejora su hechizo de caza al menos cada 5 niveles de 1 a 50
   (el Paladín, que nace sin maná, desde el 16).
2. **Tienda 1–40, lo mejor de la tienda al 40.** Entre 30 y 40 la tienda sigue dando mejoras
   reales (33, 35, 38, 40): quien no fabrica nunca se queda sin algo que comprar.
3. **Sacro desde el 30, nunca a la venta.** El Sacro barato apenas supera a la tienda del mismo
   nivel; el Sacro sigue la escalera después del 40 y el equipo máximo de cada clase llega al 50.
   Ninguna pieza de tienda supera al Sacro del mismo nivel.
4. **Hechizos de caza** (sólo criaturas, `Target=2`): cada escalón hace más daño que el anterior y
   gasta una parte más grande del maná: 6 % de la reserva de la clase al 16, 12 % al 30 y 19 % al
   47 (D-615; antes 3 %, y se cazaba horas sin gastar una poción). El maná baja de a poco: con la
   reserva llena alcanza para 15 lanzamientos al 16 y 5 al 50, y el resto sale de las pociones
   azules o de meditar. La energía que pide se recupera entre lanzamiento y lanzamiento.
5. **Hechizos de pelea** (también a usuarios, `Target=3`): llegan más despacio (uno por clase,
   25–34), hacen más daño por lanzamiento que Descarga eléctrica pero **vacían el maná** (5
   lanzamientos con el maná lleno o menos): son para rematar en un duelo, no para cazar. Con la
   cuenta de la matriz de combate ninguna clase los prefiere a la Descarga, así que el
   equilibrio medido en `matriz_combate.rs` no se mueve.
6. **Escalones y libro de hechizos** (`Reemplaza=` en `Hechizos.dat`, nuevo): si ya conocés un
   escalón mejor, el viejo no se aprende y el pergamino no se gasta. Desde D-446 (P-70) un
   pergamino que se gasta siempre deja su hechizo en el libro, en el primer lugar libre, y no
   borra ninguno; sólo con los 35 lugares llenos el escalón nuevo ocupa el lugar de uno viejo de
   su escalera (antes, D-432, lo pisaba siempre y borraba el resto de la cadena: el dueño
   compraba hechizos, los usaba y no le aparecían).

## Escalera de caza por arquetipo

| arquetipo | clases | niveles (hechizo) |
|---|---|---|
| Magia pura | Mago, Nigromante, Druida, Clérigo, Bardo | 1 Proyectil mágico · 5 Saeta ígnea · 9 Proyectil eléctrico · 12 Misil mágico · **16** de clase · 20 Descarga eléctrica · **24** y **27** de clase · 30 Ráfaga ígnea · **34** y **38** de clase · **43** Estallido elemental · **47** Furia de los elementos |
| Híbrida (maná) | Asesino | 1 · 5 · 9 · 12 (generales) · **16** Aguijón sombrío · 20 Descarga · **25** Daga espectral · 30 Ráfaga · **35** Corte umbrío · **40** Hoja del vacío · **43** · **47** |
| Híbrida (sin maná al nacer) | Paladín | **16** Golpe de luz · 20 Descarga · **25** Luz justiciera · 30 Ráfaga · **35** Juicio del cruzado · **40** Espada de los cielos · **43** · **47** |
| Cuerpo a cuerpo | Guerrero, Gladiador, Mercenario, Ladrón | sin hechizos de daño: su progresión es el arma (abajo) |
| Cazador | Cazador | sin maná: su progresión es el arco y las flechas (abajo) |
| Trabajadores | Pescador, Herrero, Leñador, Minero, Carpintero | sin cambios: suben con las herramientas y, desde el 30, fabrican el Sacro |

Sabor de cada clase: Mago fuego/hielo/rayo/arcano, Nigromante sombra/hueso/podredumbre, Druida
espinas/insectos/raíces, Clérigo luz sagrada, Bardo sonido y canto, Paladín luz guerrera, Asesino
sombra y filo.

Lanzamientos con el maná lleno (Int 18) al nivel del pergamino:

| clase | 16 | 24/25 | 27 | 34/35 | 38/40 | 43 | 47 |
|---|---|---|---|---|---|---|---|
| Mago | 15 | 10 | 9 | 7 | 6 | 6 | 5 |
| Nigromante | 15 | 10 | 9 | 7 | 6 | 5 | 5 |
| Druida | 16 | 10 | 9 | 7 | 6 | 6 | 5 |
| Clérigo / Bardo | 15 | 10 | 9 | 7 | 6 | 6 | 5 |
| Asesino | 9 | 10 | — | 7 | 6 | 6 | 5 |
| Paladín | 8 | 10 | — | 7 | 6 | 6 | 5 |

## Escalera de equipo por arquetipo

Niveles en los que aparece algo mejor (`imprimir_escaleras` en `equipamiento.rs`, `--ignored`):
primero lo de tienda (1–40), después lo que agrega lo fabricado (Sacro, 30–50).

| arquetipo | lugar | tienda (1–40) | Sacro (30–50) |
|---|---|---|---|
| Magia pura (Mago, Nigromante, Druida, Bardo) | túnica | 1 6 9 12 16 20 23 25 28 30 33 35 38 40 | 30 31 35 38 40 41 43 45 50 (Druida: 30 35 40 45 50) |
| | gorro / casco | 6 9 12 16 18 21 24 27 30 33 35 38 40 | 30 31 35 38 40 41 43 45 46 (Nigromante: 30 33 36 41 46) |
| | báculo (DM) / daga (Bardo) | 6 9 12 16 18 21 24 27 30 33 35 38 40 | báculo 31 35 38 40 41 43 45 46; daga 30 35 40 41 45 46 |
| Clérigo | cuerpo | 1 6 8 12 13 15 18 20 23 25 28 30 33 35 38 40 | 30 34 38 42 45 |
| | casco / escudo | 6 9 12 16 18 21 24 27 30 33 35 38 40 | casco 30 31 33 36 38 40 42 43 45 46 50; escudo 30 31 34 38 41 42 43 47 50 |
| | maza | 1 6 9 12 15 17 20 23 25 28 33 35 38 40 | 30 31 35 40 41 45 46 |
| Cuerpo a cuerpo (Guerrero, Gladiador, Mercenario, Paladín) | cuerpo | 1 6 8 10 13 15 18 20 23 25 28 30 33 35 38 40 | 30 31 34 38 40–46 50 |
| | casco | 6 9 12 16 18 21 24 27 30 33 35 38 40 | 30 31 33 36 38 40 42 43 45 46 50 |
| | escudo | 1 2 6 9 12 16 18 21 24 27 30 33 35 38 40 | 30 31 34 38 41 42 43 44 47 50 |
| | arma | 1 6 9 10 12 15 16 20 23 25 28 30 35 38 40 | 28 30 31 32 35 40 41 43 45 46 |
| Asesino / Ladrón | cuerpo | 1 6 8 10 13 15 18 20 23 25 28 30 33 35 38 40 | 30 31 35 38 40 41 43 45 46 |
| | daga | 1 6 9 12 16 18 21 24 27 30 33 35 38 40 | 30 35 40 41 45 46 |
| Cazador | arco | 1 6 10 13 16 19 22 25 28 31 34 37 40 | 31 36 41 43 46 |
| | flechas | 1 6 9 12 15 18 21 24 | — |

Las armaduras de cuerpo tienen siempre su versión **(Bajos)** con la misma defensa (test
`las_versiones_para_bajos_igualan_a_las_altas`), y enanos y gnomos también cambian de ropa cada
5 niveles como mucho de 1 a 40 (`los_bajos_tambien_mejoran_la_ropa_cada_5_niveles_hasta_40`; por
eso se sumaron las versiones para bajos de la Armadura de Cuero Endurecido, la Túnica Ceremonial
y la Túnica Infernal, que no tenían). El equipo nuevo se vende en cuatro NPCs nuevos que están en
**todas** las ciudades principales: **Armero del Gremio** (armaduras de metal, cascos y gorros),
**Sastre del Gremio** (túnicas y cueros, también para bajos), **Herrero de Armas del Gremio**
(mazas, espadas, hachas, dagas, báculos y escudos) y **Arquero del Gremio** (arcos y flechas).

## Hechizos nuevos

Todos con `MinSkill` igual al skill de magia que se tiene a ese nivel; el pergamino (con `CP` de
clase, `MinELV` = nivel) cuesta lo mismo que dice la tabla.

| ID | Hechizo | Clases | Nivel (skill) | Maná / energía | Daño | Precio | Reemplaza | Vendedor |
|---|---|---|---|---|---|---|---|---|
| 150 | Aguijón sombrío | Asesino | 16 | 32 / 16 | 28–36 | $35.000 | — | Hechizos Generales |
| 140 | Daga espectral | Asesino | 25 | 45 / 26 | 40–52 | $450.000 | 150 | Hechizos Generales |
| 141 | Corte umbrío | Asesino | 35 | 85 / 36 | 55–69 | $1.000.000 | 94 | Hechizos Generales |
| 152 | Hoja del vacío | Asesino | 40 | 110 / 38 | 59–75 | $1.400.000 | 141 | Hechizos Generales |
| 131 | Nota hiriente | Bardo | 16 | 38 / 18 | 33–43 | $40.000 | — | Hechizos de Bardo |
| 132 | Acorde disonante | Bardo | 24 | 80 / 28 | 42–54 | $600.000 | 131 | Hechizos de Bardo |
| 133 | Balada cortante | Bardo | 27 | 105 / 30 | 46–60 | $800.000 | 132 | Hechizos de Bardo |
| 134 | Canto del trueno | Bardo | 34 | 165 / 36 | 57–73 | $1.250.000 | 94 | Hechizos de Bardo |
| 135 | Réquiem atronador | Bardo | 38 | 205 / 40 | 61–79 | $1.700.000 | 134 | Hechizos de Bardo |
| 118 | Luz punitiva | Clérigo | 16 | 38 / 18 | 33–43 | $40.000 | — | Hechizos de Clérigo |
| 119 | Llama bendita | Clérigo | 24 | 80 / 28 | 42–54 | $600.000 | 118 | Hechizos de Clérigo |
| 120 | Destello divino | Clérigo | 27 | 105 / 30 | 46–60 | $800.000 | 119 | Hechizos de Clérigo |
| 129 | Rayo de fe | Clérigo | 34 | 165 / 36 | 57–73 | $1.250.000 | 94 | Hechizos de Clérigo |
| 130 | Sol purificador | Clérigo | 38 | 205 / 40 | 61–79 | $1.700.000 | 129 | Hechizos de Clérigo |
| 113 | Espinas punzantes | Druida | 16 | 40 / 18 | 33–43 | $40.000 | — | Hechizos de Druida |
| 114 | Enjambre de avispas | Druida | 24 | 90 / 28 | 42–54 | $600.000 | 113 | Hechizos de Druida |
| 115 | Raíces asfixiantes | Druida | 27 | 115 / 30 | 46–60 | $800.000 | 114 | Hechizos de Druida |
| 116 | Furia del bosque | Druida | 34 | 185 / 36 | 57–73 | $1.250.000 | 94 | Hechizos de Druida |
| 117 | Ira de Gaia | Druida | 38 | 230 / 40 | 61–79 | $1.700.000 | 116 | Hechizos de Druida |
| 103 | Dardo de escarcha | Mago | 16 | 50 / 18 | 33–43 | $40.000 | — | Hechizos de Mago |
| 104 | Esfera de relámpagos | Mago | 24 | 110 / 28 | 42–54 | $600.000 | 103 | Hechizos de Mago |
| 105 | Llamarada arcana | Mago | 27 | 140 / 30 | 46–60 | $800.000 | 104 | Hechizos de Mago |
| 106 | Cometa de hielo | Mago | 34 | 225 / 36 | 57–73 | $1.250.000 | 94 | Hechizos de Mago |
| 107 | Haz arcano | Mago | 38 | 280 / 40 | 61–79 | $1.700.000 | 106 | Hechizos de Mago |
| 108 | Toque sombrío | Nigromante | 16 | 45 / 18 | 33–43 | $40.000 | — | Hechizos de Nigromante |
| 109 | Dardo de hueso | Nigromante | 24 | 95 / 28 | 42–54 | $600.000 | 108 | Hechizos de Nigromante |
| 110 | Marchitar | Nigromante | 27 | 125 / 30 | 46–60 | $800.000 | 109 | Hechizos de Nigromante |
| 111 | Lanza de sombras | Nigromante | 34 | 200 / 36 | 57–73 | $1.250.000 | 94 | Hechizos de Nigromante |
| 112 | Tormento del abismo | Nigromante | 38 | 245 / 40 | 61–79 | $1.700.000 | 111 | Hechizos de Nigromante |
| 149 | Golpe de luz | Paladín | 16 | 32 / 16 | 28–36 | $35.000 | — | Hechizos de Paladín |
| 138 | Luz justiciera | Paladín | 25 | 43 / 26 | 40–52 | $450.000 | 149 | Hechizos de Paladín |
| 139 | Juicio del cruzado | Paladín | 35 | 85 / 36 | 55–69 | $1.000.000 | 94 | Hechizos de Paladín |
| 151 | Espada de los cielos | Paladín | 40 | 110 / 38 | 59–75 | $1.400.000 | 139 | Hechizos de Paladín |
| 136 | Estallido elemental | todas (Generales) | 43 | 125–350 según la clase / 42 | 66–84 | $2.300.000 | 107, 112, 117, 130, 135, 151, 152 | Hechizos Generales |
| 137 | Furia de los elementos | todas (Generales) | 47 | 160–450 según la clase / 45 | 70–90 | $3.000.000 | 136 | Hechizos Generales |
| 148 | Puñal de las sombras *(PvP)* | Asesino | 34 | 225 / 80 | 54–70 | $1.100.000 | — | Hechizos Generales |
| 146 | Alarido de la sirena *(PvP)* | Bardo | 25 | 457 / 90 | 56–72 | $750.000 | — | Hechizos de Bardo |
| 145 | Ira divina *(PvP)* | Clérigo | 25 | 457 / 90 | 56–72 | $750.000 | — | Hechizos de Clérigo |
| 144 | Zarzas desgarradoras *(PvP)* | Druida | 25 | 505 / 90 | 58–74 | $750.000 | — | Hechizos de Druida |
| 142 | Lanza de hielo *(PvP)* | Mago | 25 | 615 / 90 | 62–78 | $750.000 | — | Hechizos de Mago |
| 143 | Garra de la muerte *(PvP)* | Nigromante | 25 | 541 / 90 | 60–76 | $750.000 | — | Hechizos de Nigromante |
| 147 | Martillo de luz *(PvP)* | Paladín | 26 | 225 / 80 | 52–68 | $650.000 | — | Hechizos de Paladín |

## Habilidades de las clases guerreras (P-292, D-627)

Los hechizos 156 a 177 y sus libros, 2058 a 2079. Son hechizos con `EsperaMs`: se lanzan sobre uno mismo, no gastan maná ni piden Magia y cuestan una
parte de la vida o de la energía máximas.

| Clase | Habilidad | Nivel | Precio | Cuesta | Qué hace | Espera |
|---|---|---|---|---|---|---|
| Guerrero, Mercenario, Gladiador, Cazador, Ladrón | Romper cadenas (156) | 25 | 450,000 | 30 % de vida | quita parálisis, 3 s sin que te paralicen de nuevo, recibís 25 % más de daño, dura 6 s | 60 s |
| Guerrero | Grito de guerra (157) | 16 | 40,000 | 10 % de vida | pegás 40 % más (13 % a criaturas), recibís 15 % más de daño, dura 6 s | 45 s |
| Guerrero | Segundo aliento (158) | 30 | 1,000,000 | 60 % de energía | cura 20 % de tu vida | 60 s |
| Guerrero | Muro de acero (159) | 40 | 1,800,000 | 50 % de energía | recibís 30 % menos de daño, pegás 20 % menos, dura 6 s | 60 s |
| Mercenario | Pulso firme (160) | 20 | 150,000 | 10 % de vida | los próximos 2 ataques no fallan y pegan 15 % menos, recibís 15 % más de daño, dura 6 s | 45 s |
| Mercenario | Vendaje de campaña (161) | 30 | 1,000,000 | 60 % de energía | cura 25 % de tu vida | 60 s |
| Mercenario | Precio de sangre (162) | 40 | 1,800,000 | 15 % de vida | pegás 30 % más (10 % a criaturas), dura 6 s | 60 s |
| Gladiador | Sed de arena (163) | 17 | 40,000 | 50 % de energía | te cura 25 % de lo que pegás, dura 6 s | 45 s |
| Gladiador | Juego de piernas (164) | 33 | 1,000,000 | 50 % de energía | golpes y flechas te aciertan 15 puntos menos, pegás 10 % menos, dura 5 s | 45 s |
| Gladiador | Golpe de arena (165) | 43 | 1,800,000 | 10 % de vida | el próximo ataque no falla y pega 40 % menos, recibís 15 % más de daño, dura 5 s | 60 s |
| Cazador | Hierbas del monte (166) | 16 | 40,000 | 60 % de energía | cura veneno, cura 15 % de tu vida | 60 s |
| Cazador | Ojo de halcón (167) | 24 | 450,000 | 10 % de vida | los próximos 3 ataques no fallan y pegan 10 % menos, recibís 20 % más de daño, dura 6 s | 60 s |
| Cazador | Paso del zorro (168) | 40 | 1,800,000 | 50 % de energía | golpes y flechas te aciertan 20 puntos menos, pegás 15 % menos, dura 5 s | 45 s |
| Paladín | Voto del cruzado (169) | 20 | 150,000 | 10 % de vida | pegás 40 % más (13 % a criaturas), recibís 10 % más de daño, dura 6 s | 45 s |
| Paladín | Égida de la fe (170) | 30 | 1,000,000 | 50 % de energía | recibís 20 % menos de daño, pegás 15 % menos, dura 6 s | 60 s |
| Paladín | Plegaria de batalla (171) | 40 | 1,800,000 | 70 % de energía | cura 20 % de tu vida | 60 s |
| Asesino | Punto débil (172) | 20 | 150,000 | 10 % de vida | el próximo ataque no falla y pega 30 % más (10 % a criaturas), recibís 15 % más de daño, dura 5 s | 45 s |
| Asesino | Paso de sombra (173) | 30 | 1,000,000 | 50 % de energía | golpes y flechas te aciertan 20 puntos menos, recibís 15 % más de daño, dura 5 s | 45 s |
| Asesino | Filo hambriento (174) | 41 | 1,800,000 | 5 % de vida | te cura 40 % de lo que pegás, dura 6 s | 60 s |
| Ladrón | Ensañarse (175) | 16 | 40,000 | 10 % de vida | pegás 60 % más (20 % a criaturas), recibís 15 % más de daño, dura 6 s | 45 s |
| Ladrón | Escurrirse (176) | 22 | 150,000 | 40 % de energía | golpes y flechas te aciertan 30 puntos menos, dura 6 s | 40 s |
| Ladrón | Remiendo apurado (177) | 35 | 1,000,000 | 60 % de energía | cura 30 % de tu vida | 60 s |

Reglas (`habilidades.rs`):

- Entre dos cualesquiera pasan 10 segundos, y ninguna dura más de 6: nunca hay dos juntas. La única que no espera es Romper cadenas, que corta la que estaba.
- Contra jugadores, la suba no lleva un golpe más allá del 85 % de la vida máxima del otro. La puñalada se calcula sobre el golpe sin la suba.
- Contra criaturas la suba vale un tercio.
- Un golpe seguro le gana a la esquiva, y la esquiva no baja la puntería del otro de 10 %.
- No tocan fuerza, agilidad ni los intervalos de ataque.
- Descubren al oculto. No se usan muerto, meditando, descansando, fuera del modo combate ni en la cuenta regresiva del Battle.
- Morir corta el efecto pero no las esperas; salir y volver a entrar tampoco las borra. Al empezar un reto, un duelo, un torneo o una ronda del Battle,
  todos arrancan sin efectos ni esperas. En el deathmatch, donde se entra y se sale cuando se quiere, las esperas siguen.

Medido el 29/12 con `matriz_combate.rs` (`MATRIZ_HABILIDADES=1`, que las usa apenas puede), contra lo mismo sin habilidades:

- Duelos a nivel 20, 35 y 50, con y sin pociones, cambio promedio del porcentaje de peleas ganadas: Paladín +4, Cazador +3, Ladrón +2, Mercenario +1, Gladiador 0,
  Asesino −1, Guerrero −3; las demás clases, entre −3 y +1. La mayor suba en un solo nivel es la del Cazador a 35 sin pociones (de 77 a 90) y la mayor baja, la del
  Guerrero a 20 y a 50 sin pociones (de 66 a 52 y de 75 a 62).
- Subir de nivel cazando (`caza_seguida`, nivel 15 a 50): entre −4 y +3 % de experiencia por hora, que es lo que varía la medición de una corrida a otra.

## Equipo nuevo

Objetos 1615–1718, 1761–1763 y el set Glacial 1764–1766 (D-434; los de tienda, en todas las ciudades principales; los Sacro, sólo fabricados; el precio de un Sacro es el valor de venta al NPC). Pergaminos 1719–1760.

| ID | Objeto | Lugar | Clases | Nivel | Def./golpe | Precio | Dónde |
|---|---|---|---|---|---|---|---|
| 1615 | Túnica de Novicio | cuerpo | Mago, Clérigo, Bardo, Druida, Nigromante | 9 | 13–18 | $9.000 | Sastre del Gremio (todas las ciudades) |
| 1616 | Túnica de Novicio (Bajos) | cuerpo | Mago, Clérigo, Bardo, Druida, Nigromante | 9 | 13–18 | $9.000 | Sastre del Gremio (todas las ciudades) |
| 1617 | Cota de Mallas Reforzada | cuerpo | Clérigo, Guerrero, Asesino, Ladrón, Gladiador, Paladín, Cazador, Mercenario | 13 | 22–26 | $16.000 | Armero del Gremio (todas las ciudades) |
| 1618 | Cota de Mallas Reforzada (Bajos) | cuerpo | Clérigo, Guerrero, Asesino, Ladrón, Gladiador, Paladín, Cazador, Mercenario | 13 | 22–26 | $16.000 | Armero del Gremio (todas las ciudades) |
| 1619 | Cota de Escamas | cuerpo | Clérigo, Guerrero, Asesino, Ladrón, Gladiador, Paladín, Cazador, Mercenario | 18 | 25–28 | $25.000 | Armero del Gremio (todas las ciudades) |
| 1620 | Cota de Escamas (Bajos) | cuerpo | Clérigo, Guerrero, Asesino, Ladrón, Gladiador, Paladín, Cazador, Mercenario | 18 | 25–28 | $25.000 | Armero del Gremio (todas las ciudades) |
| 1621 | Coraza de Hierro | cuerpo | Clérigo, Guerrero, Gladiador, Paladín, Cazador, Mercenario | 23 | 28–33 | $32.000 | Armero del Gremio (todas las ciudades) |
| 1622 | Coraza de Hierro (Bajos) | cuerpo | Clérigo, Guerrero, Gladiador, Paladín, Cazador, Mercenario | 23 | 28–33 | $32.000 | Armero del Gremio (todas las ciudades) |
| 1623 | Armadura de Placas Pavonada | cuerpo | Clérigo, Guerrero, Gladiador, Paladín, Cazador, Mercenario | 28 | 32–36 | $40.000 | Armero del Gremio (todas las ciudades) |
| 1624 | Armadura de Placas Pavonada (Bajos) | cuerpo | Clérigo, Guerrero, Gladiador, Paladín, Cazador, Mercenario | 28 | 32–36 | $40.000 | Armero del Gremio (todas las ciudades) |
| 1625 | Armadura de Placas Templada | cuerpo | Clérigo, Guerrero, Gladiador, Paladín, Cazador, Mercenario | 33 | 35–38 | $47.000 | Armero del Gremio (todas las ciudades) |
| 1626 | Armadura de Placas Templada (Bajos) | cuerpo | Clérigo, Guerrero, Gladiador, Paladín, Cazador, Mercenario | 33 | 35–38 | $47.000 | Armero del Gremio (todas las ciudades) |
| 1627 | Armadura de Placas de la Guardia | cuerpo | Clérigo, Guerrero, Gladiador, Paladín, Cazador, Mercenario | 38 | 36–41 | $55.000 | Armero del Gremio (todas las ciudades) |
| 1628 | Armadura de Placas de la Guardia (Bajos) | cuerpo | Clérigo, Guerrero, Gladiador, Paladín, Cazador, Mercenario | 38 | 36–41 | $55.000 | Armero del Gremio (todas las ciudades) |
| 1629 | Armadura de Cuero Reforzado | cuerpo | Asesino, Ladrón | 23 | 28–32 | $29.000 | Sastre del Gremio (todas las ciudades) |
| 1630 | Armadura de Cuero Reforzado (Bajos) | cuerpo | Asesino, Ladrón | 23 | 28–32 | $29.000 | Sastre del Gremio (todas las ciudades) |
| 1631 | Ropaje del Merodeador | cuerpo | Asesino, Ladrón | 28 | 31–35 | $36.000 | Sastre del Gremio (todas las ciudades) |
| 1632 | Ropaje del Merodeador (Bajos) | cuerpo | Asesino, Ladrón | 28 | 31–35 | $36.000 | Sastre del Gremio (todas las ciudades) |
| 1633 | Ropaje del Acechador | cuerpo | Asesino, Ladrón | 33 | 34–37 | $46.000 | Sastre del Gremio (todas las ciudades) |
| 1634 | Ropaje del Acechador (Bajos) | cuerpo | Asesino, Ladrón | 33 | 34–37 | $46.000 | Sastre del Gremio (todas las ciudades) |
| 1635 | Armadura de Sombras | cuerpo | Asesino, Ladrón | 38 | 36–39 | $52.000 | Sastre del Gremio (todas las ciudades) |
| 1636 | Armadura de Sombras (Bajos) | cuerpo | Asesino, Ladrón | 38 | 36–39 | $52.000 | Sastre del Gremio (todas las ciudades) |
| 1637 | Túnica del Peregrino | cuerpo | Mago, Clérigo, Bardo, Druida, Nigromante | 23 | 23–28 | $20.500 | Sastre del Gremio (todas las ciudades) |
| 1638 | Túnica del Peregrino (Bajos) | cuerpo | Mago, Clérigo, Bardo, Druida, Nigromante | 23 | 23–28 | $20.500 | Sastre del Gremio (todas las ciudades) |
| 1639 | Túnica de Seda Lunar | cuerpo | Mago, Clérigo, Bardo, Druida, Nigromante | 28 | 26–31 | $22.000 | Sastre del Gremio (todas las ciudades) |
| 1640 | Túnica de Seda Lunar (Bajos) | cuerpo | Mago, Clérigo, Bardo, Druida, Nigromante | 28 | 26–31 | $22.000 | Sastre del Gremio (todas las ciudades) |
| 1641 | Túnica del Erudito | cuerpo | Mago, Clérigo, Bardo, Druida, Nigromante | 33 | 28–34 | $24.000 | Sastre del Gremio (todas las ciudades) |
| 1642 | Túnica del Erudito (Bajos) | cuerpo | Mago, Clérigo, Bardo, Druida, Nigromante | 33 | 28–34 | $24.000 | Sastre del Gremio (todas las ciudades) |
| 1643 | Túnica del Sabio | cuerpo | Mago, Clérigo, Bardo, Druida, Nigromante | 38 | 30–36 | $28.000 | Sastre del Gremio (todas las ciudades) |
| 1644 | Túnica del Sabio (Bajos) | cuerpo | Mago, Clérigo, Bardo, Druida, Nigromante | 38 | 30–36 | $28.000 | Sastre del Gremio (todas las ciudades) |
| 1645 | Capacete de Bronce | casco | Clérigo, Guerrero, Asesino, Gladiador, Paladín, Cazador, Nigromante, Mercenario | 9 | 8–12 | $5.000 | Armero del Gremio (todas las ciudades) |
| 1646 | Capacete de Hierro | casco | Clérigo, Guerrero, Asesino, Gladiador, Paladín, Cazador, Nigromante, Mercenario | 16 | 12–17 | $9.000 | Armero del Gremio (todas las ciudades) |
| 1647 | Bacinete | casco | Clérigo, Guerrero, Asesino, Gladiador, Paladín, Cazador, Nigromante, Mercenario | 21 | 18–22 | $20.000 | Armero del Gremio (todas las ciudades) |
| 1648 | Celada de Acero | casco | Clérigo, Guerrero, Asesino, Gladiador, Paladín, Cazador, Nigromante, Mercenario | 27 | 22–25 | $27.000 | Armero del Gremio (todas las ciudades) |
| 1649 | Yelmo Cerrado | casco | Clérigo, Guerrero, Asesino, Gladiador, Paladín, Cazador, Nigromante, Mercenario | 33 | 23–27 | $32.000 | Armero del Gremio (todas las ciudades) |
| 1650 | Yelmo de la Guardia | casco | Clérigo, Guerrero, Asesino, Gladiador, Paladín, Cazador, Nigromante, Mercenario | 38 | 24–29 | $36.000 | Armero del Gremio (todas las ciudades) |
| 1651 | Gorro de Novicio | casco | Mago, Clérigo, Bardo, Druida, Nigromante | 9 | 3–7 | $1.800 | Armero del Gremio (todas las ciudades) |
| 1652 | Gorro de Mago Errante | casco | Mago, Clérigo, Bardo, Druida, Nigromante | 16 | 6–10 | $3.000 | Armero del Gremio (todas las ciudades) |
| 1653 | Capucha del Iniciado | casco | Mago, Clérigo, Bardo, Druida, Nigromante | 21 | 9–13 | $4.200 | Armero del Gremio (todas las ciudades) |
| 1654 | Gorro de Hechicería (Iniciado) | casco | Mago, Clérigo, Bardo, Druida, Nigromante | 27 | 12–16 | $7.500 | Armero del Gremio (todas las ciudades) |
| 1655 | Gorro de Hechicería (Avanzado) | casco | Mago, Clérigo, Bardo, Druida, Nigromante | 33 | 14–18 | $12.000 | Armero del Gremio (todas las ciudades) |
| 1656 | Gorro de Hechicería (Erudito) | casco | Mago, Clérigo, Bardo, Druida, Nigromante | 38 | 16–19 | $17.000 | Armero del Gremio (todas las ciudades) |
| 1657 | Escudo de Hierro Remachado | escudo | Clérigo, Guerrero, Asesino, Gladiador, Paladín, Cazador, Nigromante, Mercenario | 9 | 7–8 | $2.500 | Armaduras (todas las ciudades) |
| 1658 | Rodela de Hierro | escudo | Clérigo, Guerrero, Asesino, Gladiador, Paladín, Cazador, Nigromante, Mercenario | 16 | 7–10 | $3.800 | Armaduras (todas las ciudades) |
| 1659 | Escudo de Hierro Templado | escudo | Clérigo, Guerrero, Asesino, Gladiador, Paladín, Cazador, Nigromante, Mercenario | 21 | 9–11 | $6.000 | Herrero de Armas del Gremio (todas las ciudades) |
| 1660 | Escudo de Infantería | escudo | Clérigo, Guerrero, Asesino, Gladiador, Paladín, Cazador, Nigromante, Mercenario | 27 | 10–13 | $10.000 | Herrero de Armas del Gremio (todas las ciudades) |
| 1661 | Escudo Imperial +2 | escudo | Clérigo, Guerrero, Asesino, Gladiador, Paladín, Cazador, Nigromante, Mercenario | 33 | 11–14 | $15.000 | Herrero de Armas del Gremio (todas las ciudades) |
| 1662 | Escudo Real +1 | escudo | Clérigo, Guerrero, Asesino, Gladiador, Paladín, Cazador, Nigromante, Mercenario | 38 | 12–15 | $24.000 | Herrero de Armas del Gremio (todas las ciudades) |
| 1663 | Maza de Hierro | arma | Clérigo, Guerrero, Gladiador, Paladín, Mercenario | 12 | 9–15 | $5.500 | Herrero de Armas del Gremio (todas las ciudades) |
| 1664 | Maza Pesada | arma | Clérigo, Guerrero, Gladiador, Paladín, Mercenario | 17 | 13–18 | $8.000 | Herrero de Armas del Gremio (todas las ciudades) |
| 1665 | Espada Bastarda | arma | Clérigo, Guerrero, Gladiador, Paladín, Mercenario | 23 | 16–19 | $10.000 | Herrero de Armas del Gremio (todas las ciudades) |
| 1666 | Mandoble de Acero | arma | Clérigo, Guerrero, Gladiador, Paladín, Mercenario | 28 | 17–21 | $11.800 | Herrero de Armas del Gremio (todas las ciudades) |
| 1667 | Hacha de Batalla | arma | Clérigo, Guerrero, Gladiador, Paladín, Mercenario | 33 | 17–22 | $13.200 | Herrero de Armas del Gremio (todas las ciudades) |
| 1668 | Gran Hacha de Guerra | arma | Clérigo, Guerrero, Gladiador, Paladín, Mercenario | 38 | 18–24 | $15.000 | Herrero de Armas del Gremio (todas las ciudades) |
| 1669 | Daga de Bronce | arma | todas | 9 | 4–7 | $6.000 | Herrero de Armas del Gremio (todas las ciudades) |
| 1670 | Daga Afilada | arma | todas | 16 | 5–8 | $8.000 | Herrero de Armas del Gremio (todas las ciudades) |
| 1671 | Daga de Hierro Templado | arma | todas | 21 | 6–9 | $10.000 | Herrero de Armas del Gremio (todas las ciudades) |
| 1672 | Puñal del Cazador | arma | todas | 27 | 7–11 | $12.000 | Herrero de Armas del Gremio (todas las ciudades) |
| 1673 | Daga Dentada | arma | todas | 33 | 9–13 | $14.000 | Herrero de Armas del Gremio (todas las ciudades) |
| 1674 | Estilete de Acero | arma | todas | 38 | 10–14 | $16.500 | Herrero de Armas del Gremio (todas las ciudades) |
| 1675 | Báculo de Avellano | arma | Mago, Druida, Nigromante | 9 | 10–13 | $4.000 | Herrero de Armas del Gremio (todas las ciudades) |
| 1676 | Báculo de Fresno | arma | Mago, Druida, Nigromante | 16 | 13–16 | $5.500 | Herrero de Armas del Gremio (todas las ciudades) |
| 1677 | Báculo de Sauce Blanco | arma | Mago, Druida, Nigromante | 21 | 16–19 | $7.500 | Herrero de Armas del Gremio (todas las ciudades) |
| 1678 | Báculo de Ónix (DM +1) | arma | Mago, Druida, Nigromante | 27 | 16–19 | $10.500 | Herrero de Armas del Gremio (todas las ciudades) |
| 1679 | Báculo de Ámbar (DM +3) | arma | Mago, Druida, Nigromante | 33 | 16–20 | $14.000 | Herrero de Armas del Gremio (todas las ciudades) |
| 1680 | Báculo de Ébano (DM +4) | arma | Mago, Druida, Nigromante | 38 | 17–20 | $19.000 | Herrero de Armas del Gremio (todas las ciudades) |
| 1681 | Arco de Tejo | arma | Cazador | 13 | 10–15 | $3.200 | Arquero del Gremio (todas las ciudades) |
| 1682 | Arco Recurvo | arma | Cazador | 19 | 11–17 | $5.500 | Arquero del Gremio (todas las ciudades) |
| 1683 | Ballesta Pesada | arma | Cazador | 25 | 13–18 | $8.500 | Arquero del Gremio (todas las ciudades) |
| 1684 | Arco de Batalla | arma | Cazador | 31 | 14–20 | $12.000 | Arquero del Gremio (todas las ciudades) |
| 1685 | Arco Largo de Fresno Negro | arma | Cazador | 37 | 15–22 | $16.000 | Arquero del Gremio (todas las ciudades) |
| 1686 | Flecha Afilada | flecha | Clérigo, Guerrero, Asesino, Ladrón, Bardo, Druida, Gladiador, Paladín, Cazador, Nigromante, Mercenario | 9 | 7–9 | $55 | Arquero del Gremio (todas las ciudades) |
| 1687 | Flecha de Acero | flecha | Clérigo, Guerrero, Asesino, Ladrón, Bardo, Druida, Gladiador, Paladín, Cazador, Nigromante, Mercenario | 15 | 9–11 | $65 | Arquero del Gremio (todas las ciudades) |
| 1688 | Flecha de Punta Dentada | flecha | Clérigo, Guerrero, Asesino, Ladrón, Bardo, Druida, Gladiador, Paladín, Cazador, Nigromante, Mercenario | 21 | 10–13 | $80 | Arquero del Gremio (todas las ciudades) |
| 1689 | Daga Ígnea +1 | arma | todas | 35 | 13–17 | $2.300 | Sacro: herrería 93 (300 LingH, 60 LingP) |
| 1690 | Daga de Mithril | arma | todas | 40 | 14–17 | $2.600 | Sacro: herrería 96 (300 LingH, 80 LingP, 30 LingO) |
| 1691 | Maza Sagrada | arma | Clérigo, Guerrero, Gladiador, Paladín, Mercenario | 40 | 20–25 | $3.200 | Sacro: herrería 97 (420 LingH, 380 LingP, 100 LingO) |
| 1692 | Martillo del Juicio | arma | Clérigo, Guerrero, Gladiador, Paladín, Mercenario | 45 | 22–27 | $3.800 | Sacro: herrería 99 (500 LingH, 450 LingP, 300 LingO) |
| 1693 | Báculo de Runas Mayores (DM +11) | arma | Mago, Druida, Nigromante | 40 | 7–13 | $3.000 | Sacro: herrería 70 (600 LingH, 620 LingP, 60 LingO) |
| 1694 | Báculo del Archimago (DM +12) | arma | Mago, Druida, Nigromante | 45 | 8–14 | $3.600 | Sacro: herrería 80 (650 LingH, 680 LingP, 120 LingO) |
| 1695 | Coraza de Escamas de Sierpe | cuerpo | Asesino, Ladrón | 35 | 40–42 | $2.500 | Sacro: herrería 100 (320 LingH, 300 LingP) |
| 1696 | Coraza de Escamas de Sierpe (Bajos) | cuerpo | Asesino, Ladrón | 35 | 40–42 | $2.500 | Sacro: herrería 100 (320 LingH, 300 LingP) |
| 1697 | Armadura de Escamas de Wyvern | cuerpo | Asesino, Ladrón | 40 | 41–44 | $2.900 | Sacro: herrería 100 (300 LingH, 320 LingP, 40 LingO) |
| 1698 | Armadura de Escamas de Wyvern (Bajos) | cuerpo | Asesino, Ladrón | 40 | 41–44 | $2.900 | Sacro: herrería 100 (300 LingH, 320 LingP, 40 LingO) |
| 1699 | Armadura de Placas Consagrada | cuerpo | Clérigo, Guerrero, Gladiador, Paladín, Cazador, Mercenario | 38 | 45–49 | $2.800 | Sacro: herrería 92 (420 LingH, 380 LingP, 120 LingO) |
| 1700 | Armadura de Placas Consagrada (Bajos) | cuerpo | Clérigo, Guerrero, Gladiador, Paladín, Cazador, Mercenario | 38 | 45–49 | $2.800 | Sacro: herrería 92 (420 LingH, 380 LingP, 120 LingO) |
| 1701 | Armadura de Placas Consagrada +1 | cuerpo | Clérigo, Guerrero, Gladiador, Paladín, Cazador, Mercenario | 42 | 46–49 | $3.100 | Sacro: herrería 96 (440 LingH, 400 LingP, 200 LingO) |
| 1702 | Armadura de Placas Consagrada +1 (Bajos) | cuerpo | Clérigo, Guerrero, Gladiador, Paladín, Cazador, Mercenario | 42 | 46–49 | $3.100 | Sacro: herrería 96 (440 LingH, 400 LingP, 200 LingO) |
| 1703 | Túnica de Hechicero | cuerpo | Mago, Clérigo, Bardo, Druida, Nigromante | 35 | 36–39 | $0 | Sacro: sastrería 92 (800 PielLobo, 350 PielOsoPardo, 150 PielOsoPolar) |
| 1704 | Túnica de Hechicero (Bajos) | cuerpo | Mago, Clérigo, Bardo, Druida, Nigromante | 35 | 36–39 | $0 | Sacro: sastrería 92 (800 PielLobo, 350 PielOsoPardo, 150 PielOsoPolar) |
| 1705 | Túnica del Archimago | cuerpo | Mago, Clérigo, Bardo, Druida, Nigromante | 45 | 41–46 | $0 | Sacro: sastrería 98 (1400 PielLobo, 700 PielOsoPardo, 550 PielOsoPolar) |
| 1706 | Túnica del Archimago (Bajos) | cuerpo | Mago, Clérigo, Bardo, Druida, Nigromante | 45 | 41–46 | $0 | Sacro: sastrería 98 (1400 PielLobo, 700 PielOsoPardo, 550 PielOsoPolar) |
| 1707 | Manto del Bosque | cuerpo | Druida | 35 | 40–43 | $0 | Sacro: sastrería 93 (900 PielLobo, 400 PielOsoPardo, 200 PielOsoPolar) |
| 1708 | Manto del Bosque (Bajos) | cuerpo | Druida | 35 | 40–43 | $0 | Sacro: sastrería 93 (900 PielLobo, 400 PielOsoPardo, 200 PielOsoPolar) |
| 1709 | Manto del Bosque Ancestral | cuerpo | Druida | 40 | 42–44 | $0 | Sacro: sastrería 96 (1200 PielLobo, 600 PielOsoPardo, 450 PielOsoPolar) |
| 1710 | Manto del Bosque Ancestral (Bajos) | cuerpo | Druida | 40 | 42–44 | $0 | Sacro: sastrería 96 (1200 PielLobo, 600 PielOsoPardo, 450 PielOsoPolar) |
| 1711 | Casco Pretoriano +1 | casco | Clérigo, Guerrero, Asesino, Gladiador, Paladín, Cazador, Nigromante, Mercenario | 33 | 31–35 | $1.500 | Sacro: herrería 88 (290 LingH, 160 LingP, 30 LingO) |
| 1712 | Yelmo Rúnico | casco | Clérigo, Guerrero, Asesino, Gladiador, Paladín, Cazador, Nigromante, Mercenario | 41 | 38–40 | $2.500 | Sacro: herrería 90 (380 LingH, 220 LingP, 100 LingO) |
| 1713 | Yelmo de las Sombras | casco | Clérigo, Guerrero, Asesino, Gladiador, Paladín, Cazador, Nigromante, Mercenario | 46 | 39–42 | $3.000 | Sacro: herrería 95 (480 LingH, 300 LingP, 160 LingO) |
| 1714 | Gorro Rúnico | casco | Mago, Clérigo, Bardo, Druida, Nigromante | 35 | 20–23 | $0 | Sacro: sastrería 85 (250 PielLobo, 120 PielOsoPardo) |
| 1715 | Escudo de León +2 | escudo | Clérigo, Guerrero, Asesino, Gladiador, Paladín, Cazador, Nigromante, Mercenario | 38 | 16–17 | $2.400 | Sacro: herrería 84 (330 LingH, 90 LingP) |
| 1716 | Escudo de León +3 | escudo | Clérigo, Guerrero, Asesino, Gladiador, Paladín, Cazador, Nigromante, Mercenario | 43 | 17–18 | $2.600 | Sacro: herrería 89 (360 LingH, 110 LingP, 20 LingO) |
| 1717 | Escudo de León +4 | escudo | Clérigo, Guerrero, Asesino, Gladiador, Paladín, Cazador, Nigromante, Mercenario | 48 | 18–19 | $2.800 | Sacro: herrería 94 (400 LingH, 130 LingP, 40 LingO) |
| 1718 | Escudo Bendecido | escudo | Clérigo, Guerrero, Gladiador, Paladín, Cazador, Mercenario | 47 | 22–23 | $2.700 | Sacro: herrería 93 (440 LingH, 170 LingP, 40 LingO) |
| 1764 | Armadura de Escamas Glaciales *(set Glacial, D-434)* | cuerpo | Asesino, Ladrón | 43 | 42–45 | $3.000 | Sacro: sastrería 97 (1000 PielLobo, 500 PielOsoPardo, 700 PielOsoPolar) |
| 1765 | Armadura de Escamas Glaciales (Bajos) *(set Glacial, D-434)* | cuerpo | Asesino, Ladrón | 43 | 42–45 | $3.000 | Sacro: sastrería 97 (1000 PielLobo, 500 PielOsoPardo, 700 PielOsoPolar) |
| 1766 | Espada Glacial *(set Glacial, D-434)* | arma | Guerrero, Asesino, Ladrón, Gladiador, Paladín, Mercenario | 43 | 21–26 | $3.500 | Sacro: herrería 98 (450 LingH, 400 LingP, 200 LingO) |
| 1761 | Armadura de Cuero Endurecido (Bajos) | cuerpo | Clérigo, Guerrero, Asesino, Ladrón, Bardo, Druida, Gladiador, Paladín, Cazador, Nigromante, Mercenario | 6 | 15–15 | $5.000 | Sastre del Gremio (todas las ciudades) |
| 1762 | Túnica Ceremonial (Bajos) | cuerpo | Mago, Clérigo, Bardo, Druida, Nigromante | 12 | 15–21 | $14.000 | Sastre del Gremio (todas las ciudades) |
| 1763 | Túnica Infernal (Bajos) | cuerpo | Mago, Clérigo, Bardo, Druida, Nigromante | 20 | 22–26 | $20.500 | Sastre del Gremio (todas las ciudades) |

## Pruebas

- `auditoria_hechizos.rs`: `escalera_de_caza_cada_5_niveles_hasta_50`,
  `los_escalones_de_caza_nuevos_rinden_y_se_venden`, `los_hechizos_de_pelea_no_cambian_la_matriz`,
  `reemplaza_apunta_a_escalones_peores`.
- `mejora_hechizos.rs`: aprender un escalón reemplaza al anterior en su lugar, no se aprende uno
  peor que uno conocido (el pergamino no se gasta), la cadena es transitiva.
- `equipamiento.rs`: `la_tienda_mejora_cada_5_niveles_hasta_40`,
  `con_lo_fabricado_mejora_cada_5_niveles_hasta_50`,
  `el_equipo_de_la_progresion_lenta_se_compra_o_se_fabrica`, `el_sacro_no_lo_vende_ningun_npc`,
  `los_bajos_tambien_mejoran_la_ropa_cada_5_niveles_hasta_40`,
  y los de antes (`la_tienda_nunca_supera_al_sacro_del_mismo_nivel`,
  `todo_lo_del_plan_se_compra_o_se_fabrica`, …).
- `equipamiento.rs` (D-434): `el_set_glacial_existe_se_fabrica_y_usa_sus_graficos`.

## Set Glacial (D-434)

Los gráficos de la prueba de PixelLab (armadura, espada y efecto de hielo) son ahora un **Sacro
intermedio de nivel 43**, sólo fabricado:

- **Armadura de Escamas Glaciales** (1764, cuerpo 510) y su versión **(Bajos)** (1765, cuerpo 511,
  recoloreo del 254 con la paleta del 510: `graficos_nuevos/glacial_bajos.py`): Asesino y Ladrón,
  defensa 42–45. Entre la Armadura de Escamas de Wyvern (40, 41–44) y la de Cuero Endurecido
  (RM +10) (45, 42–46, que además da resistencia mágica): un escalón más en la escalera fabricada
  (30 35 40 **43** 45). Se cose (sastrería 97) con mucha piel de oso polar.
- **Espada Glacial** (1766, arma 33 en la mano): Guerrero, Gladiador, Paladín y Mercenario (y
  Asesino y Ladrón, para completar el set), golpe 21–26. Entre la Maza Sagrada (40, 20–25) y el
  Martillo del Juicio (45, 22–27): escalón 43 en la escalera fabricada de cuerpo a cuerpo. La
  forja el herrero (herrería 98).
- Ninguna supera al Sacro siguiente ni la vende un NPC; ninguna pieza de tienda las supera.
- El efecto **Estallido Glacial** (FX 55) lo usan **Cometa de hielo** (106, caza del Mago, 34) y
  **Lanza de hielo** (142, PvP del Mago, 25), con el sonido de Dardo de escarcha (WAV 83), en vez de
  la partícula prestada de Tempestad. El balance no cambia.

### El resto del set (D-437)

Pedido del dueño: *"un solo objeto no es un set"*. Se suman siete piezas, también Sacro III de
nivel 43, sólo fabricadas (ninguna la vende un NPC), con gráficos nuevos (PixelLab sobre el
cuerpo original, ver GRAFICOS-NUEVOS.md):

| ID | pieza | clases | stats | entre (Sacro anterior → siguiente) | se fabrica |
|---|---|---|---|---|---|
| 1767 / 1768 | **Armadura de Placas Glaciales** (y Bajos) | Guerrero, Paladín, Gladiador, Mercenario, Cazador | def. 51–55 | Cotas de Bandas Ocre 42 (50–54) / Dragón Verde (Bajos) → Armadura Escarlata 44 (50–57) / Esmeraldas (Bajos) | herrería 94: 400 hierro + 390 plata + 420 oro |
| 1769 / 1770 | **Túnica Glacial** (y Bajos) | Mago, Nigromante, Bardo (Druida y Clérigo la pueden vestir, pero no les mejora) | def. 41–45 | Túnica del Velo Arcano (RM +5) 40 (38–42) → Túnica del Archimago 45 (41–46) | sastrería 97: 1.300 p. lobo + 650 p. oso pardo + 520 p. oso polar |
| 1771 | **Yelmo Glacial** | Guerrero, Paladín, Gladiador, Mercenario, Cazador, Clérigo | def. 40–44 | Casco Legendario 42 (40) → Casco Bifurcado 45 (40–45) | herrería 93: 470 hierro + 300 plata + 150 oro |
| 1772 | **Gorro Glacial** | Mago, Druida, Bardo | def. 22–25 | Gorro Ígneo 40 (21–24) → Gorro Arcano 45 (25) | sastrería 95: 350 p. lobo + 175 p. oso pardo + 60 p. oso polar |
| 1773 | **Escudo Glacial** | Guerrero, Paladín, Gladiador, Mercenario, Cazador, Clérigo | def. 21 | Escudo Dual 42 (20) → Escudo de Torre 44 (22) / Escudo Bendecido 47 (Clérigo, Cazador) | herrería 92: 450 hierro + 175 plata + 20 oro |
| 1774 | **Báculo Glacial (DM +11)** | Mago, Druida, Nigromante | +11 daño mágico, golpe 11–17 | Báculo de Runas Mayores (DM +11) 40 (7–13) → Báculo del Archimago (DM +12) 45 | herrería 75: 620 hierro + 640 plata + 90 oro |
| 1775 | **Arco Glacial** | Cazador | golpe 18–30 | Arco de Guerra 40 (tienda, 16–23) → Arco Cazademonios 45 (20–60) | carpintería 98: 4.500 madera |

- El escalón del báculo es chico a propósito: el daño mágico sube de a uno por tramo (+11 a 40,
  +12 a 45), así que el glacial repite el +11 con más golpe. El Clérigo no tiene túnica ni
  báculo glacial (viste placas Consagradas y su siguiente, la Dorada RM +10, es 46–50: no hay
  lugar para un 43); el Druida puede vestir la túnica pero su Manto del Bosque Ancestral ya da lo
  mismo, así que su pieza del set es el gorro y el báculo. El Asesino y el Ladrón tienen las
  escamas y la espada de D-434.
- Ninguna pasa al Sacro siguiente de ninguna clase que la usa, ni la supera nada de tienda (test
  `equipamiento::el_set_glacial_completo_existe_se_fabrica_y_usa_sus_graficos`).

## Sets temáticos: Silvestre, Volcánico, Celestial y Abisal (D-442)

Pedido del dueño: *"no fabriques solo el set glacial, hacé varios, me gustó mucho la idea y el
nombre"*. Cuatro sets más, repartidos por la escalera fabricada (no amontonados en el 43): cada
pieza es un escalón real, mejor que la tienda y que todo lo fabricado hasta su nivel y por debajo
de la próxima mejora fabricada de cada clase que la usa (test
`equipamiento::los_sets_tematicos_existen_se_fabrican_y_mejoran_la_escalera`). Todo se fabrica
(herrería, sastrería o carpintería) y no lo vende ningún NPC; los cuerpos tienen su versión
(Bajos) gemela. Gráficos: PixelLab sobre el cuerpo original y recoloreos (GRAFICOS-NUEVOS.md).

Dónde entra cada uno: Silvestre en el **31** (entre el Sacro del 30 y los del 33–35), Volcánico
en el **38** (el arco en el 36), Celestial en el **41** (las placas en el 40 y el yelmo en el 42)
y Abisal en el **46**. Hay piezas que no tienen lugar: la espada y la daga entre 32 y 39 (la
escalera de tienda y Sacro sube de a medio punto, no entra nada entre dos escalones), la daga
antes del 40, la túnica y el escudo después del 44 (el Sacro siguiente ya es igual o menor que lo
que hay): esos sets no las traen.

| set | ID | pieza | clases | nivel | stats | se fabrica |
|---|---|---|---|---|---|---|
| Silvestre | 1776 / 1777 | **Armadura de Placas Silvestres** (y Bajos) | Guerrero, Paladín, Gladiador, Mercenario, Cazador | 31 | def. 42–47 | herrería 82: 260 hierro + 220 plata + 180 oro |
| | 1778 / 1779 | **Túnica Silvestre** (y Bajos) | Mago, Nigromante, Bardo | 31 | def. 35–38 | sastrería 85: 800 p. lobo + 400 p. oso pardo + 200 p. oso polar |
| | 1780 / 1781 | **Armadura de Cuero Silvestre** (y Bajos) | Asesino, Ladrón | 31 | def. 39–42 | sastrería 86: 650 + 320 + 300 |
| | 1782 | **Yelmo Silvestre** | Guerrero, Paladín, Gladiador, Mercenario, Cazador, Clérigo | 31 | def. 30–33 | herrería 81: 300 + 180 + 80 |
| | 1783 | **Gorro Silvestre** | Mago, Clérigo, Druida, Bardo | 31 | def. 20–22 | sastrería 84: 220 + 110 + 30 |
| | 1784 | **Escudo Silvestre** | las de casco | 31 | def. 15–16 | herrería 80: 280 + 100 + 10 |
| | 1785 | **Espada Silvestre** | Guerrero, Paladín, Gladiador, Mercenario, Clérigo | 31 | golpe 18–24 | herrería 85: 300 + 250 + 100 |
| | 1786 | **Báculo Silvestre (DM +6)** | Mago, Druida, Nigromante | 31 | +6 DM, golpe 7–11 | herrería 65: 350 + 380 + 40 |
| | 1787 | **Arco Silvestre** | Cazador | 31 | golpe 15–25 | carpintería 85: 2.800 madera |
| Volcánico | 1788 / 1789 | **Armadura de Placas Volcánicas** (y Bajos) | pesadas | 38 | def. 47–51 | herrería 88: 330 + 300 + 300 |
| | 1790 / 1791 | **Túnica Volcánica** (y Bajos) | Mago, Nigromante, Bardo | 38 | def. 37–40 | sastrería 91: 1.050 + 520 + 330 |
| | 1792 / 1793 | **Armadura de Cuero Volcánico** (y Bajos) | Asesino, Ladrón | 38 | def. 40–43 | sastrería 92: 850 + 420 + 480 |
| | 1794 | **Yelmo Volcánico** | las de casco | 38 | def. 37–40 | herrería 88: 400 + 250 + 120 |
| | 1795 | **Gorro Volcánico** | las de gorro | 38 | def. 21–23 | sastrería 90: 290 + 145 + 45 |
| | 1796 | **Escudo Volcánico** | las de casco | 38 | def. 18–20 | herrería 87: 380 + 140 + 15 |
| | 1797 | **Báculo Volcánico (DM +10)** | Mago, Druida, Nigromante | 38 | +10 DM, golpe 12–16 | herrería 72: 520 + 540 + 70 |
| | 1798 | **Arco Volcánico** | Cazador | 36 | golpe 16–26 | carpintería 91: 3.500 madera |
| Celestial | 1799 / 1800 | **Armadura de Placas Celestiales** (y Bajos) | pesadas | 40 | def. 49–53 | herrería 91: 360 + 340 + 380 |
| | 1801 / 1802 | **Túnica Celestial Sagrada** (y Bajos) | Mago, Nigromante, Bardo | 41 | def. 40–43 | sastrería 94: 1.200 + 600 + 420 |
| | 1803 / 1804 | **Armadura de Cuero Celestial** (y Bajos) | Asesino, Ladrón | 41 | def. 42–44 | sastrería 95: 950 + 470 + 600 |
| | 1805 | **Yelmo Celestial** | las de casco | 42 | def. 40–42 | herrería 91: 440 + 280 + 140 |
| | 1806 | **Gorro Celestial** | las de gorro | 41 | def. 22–24 | sastrería 93: 320 + 160 + 55 |
| | 1807 | **Escudo Celestial** | las de casco | 41 | def. 19–20 | herrería 90: 420 + 160 + 20 |
| | 1808 | **Espada Celestial** | Guerrero, Paladín, Gladiador, Mercenario, Clérigo | 41 | golpe 20–26 | herrería 95: 420 + 380 + 180 |
| | 1809 | **Báculo Celestial (DM +11)** | Mago, Druida, Nigromante | 41 | +11 DM, golpe 11–13 | herrería 74: 580 + 600 + 85 |
| | 1810 | **Arco Celestial** | Cazador | 41 | golpe 18–27 | carpintería 95: 4.000 madera |
| | 1811 | **Daga Celestial** | Asesino, Ladrón, Bardo | 41 | golpe 14–18 (apuñala) | herrería 96: 320 + 100 + 60 |
| Abisal | 1812 / 1813 | **Armadura de Placas Abisales** (y Bajos) | pesadas | 46 | def. 54–58 | herrería 97: 450 + 430 + 480 |
| | 1814 / 1815 | **Armadura de Escamas Abisales** (y Bajos) | Asesino, Ladrón | 46 | def. 43–47 | sastrería 98: 1.100 + 550 + 800 |
| | 1816 | **Yelmo Abisal** | las de casco | 46 | def. 43–47 | herrería 95: 500 + 340 + 170 |
| | 1817 | **Gorro Abisal** | las de gorro | 46 | def. 24–28 | sastrería 97: 380 + 190 + 70 |
| | 1818 | **Espada Abisal** | Guerrero, Paladín, Gladiador, Mercenario, Clérigo | 46 | golpe 23–30 | herrería 99: 480 + 440 + 230 |
| | 1819 | **Báculo Abisal (DM +12)** | Mago, Druida, Nigromante | 46 | +12 DM, golpe 15–21 | herrería 78: 660 + 680 + 100 |
| | 1820 | **Arco Abisal** | Cazador | 46 | golpe 34–48 | carpintería 99: 5.000 madera |
| | 1821 | **Daga Abisal** | Asesino, Ladrón, Bardo | 46 | golpe 15–20 (apuñala) | herrería 98: 360 + 120 + 80 |

- Cada set tiene **gorro** para las clases de gorro (pedido del dueño), además del yelmo; el
  Gorro Glacial (1772) queda sólo para ellas (antes también lo podían usar Gladiador y
  Mercenario).
- El arco ahora tiene escalón fabricado cada 5 niveles: 31, 36, 41, 43, 46 (la tienda no puede
  superar al Sacro que la clase ya usa, así que un arco fabricado obliga a seguir la escalera
  fabricada). La espada del Guerrero sigue después del 43 con la Abisal (46).

## Sin huecos en ninguna clase, nombres únicos y armas cazadoras (D-440)

Pedidos del dueño (P-44, P-45, P-46): *"varios tienen el mismo nombre que otro o mismo ícono…
el guerrero después de nivel 42/43 no tiene arma, no tiene que pasar con ninguno eso… la
espada matadragones, arco cazademonios y varios más así, pensalos y replanteá eso"*.

**Regla (P-45)**: para cada una de las 18 clases, de 1 al nivel máximo (50), en cuerpo (alto y
bajos), cabeza, escudo y arma siempre hay algo que se compra, se fabrica o se gana en una misión
que mejora lo anterior cada 5 niveles o menos (`equipamiento::ninguna_clase_se_queda_sin_equipo_hasta_el_nivel_maximo`).
Fuera por diseño: el escudo del Mago y, en las trabajadoras (Pescador, Herrero, Leñador,
Minero, Carpintero, Sastre), la cabeza y el arma (el VB6 les prohíbe cascos y armas de guerra;
el Herrero igual tiene las dos escaleras). Las armas cazadoras no cuentan como escalón.

Qué faltaba y cómo se llenó:

| Clase | Lugar | Hueco | Arreglo |
|---|---|---|---|
| Guerrero | arma | la guía ponía la Espada Mata Dragones (385–430 contra dragones, 1 a todo lo demás) como "la mejor" desde el 35 y no mostraba nada después | la Matadragones es cazadora (no escalón); la escalera queda 32 · 35 · 40 · 43 · 45 (y el set Abisal del 46) |
| Mago, Bardo, Nigromante | cuerpo (bajos) | 35 → 43 | **Túnica del Velo Arcano (RM +5) (Bajos)** (1907, 40, sastrería 95) |
| Asesino, Ladrón | cuerpo (bajos) | 43 → 50 | **Armadura de Cuero de Basilisco (RM +10) (Bajos)** (1908, 45, herrería 100) |
| Ladrón | cabeza | nunca tuvo | puede usar los gorros (los de tela: Aprendiz de Mago 6 … Arcano 45) |
| Bardo, Druida, Ladrón (y trabajadoras) | escudo | 4 → 25 → 50 (sólo madera, tortuga y el Escudo Arcano) | **escudos livianos de madera** cada 4–5 niveles: Broquel de Roble 7, de Fresno 12, Rodela de Mimbre Trenzado 16, Broquel Tachonado 20, de Corteza Élfica 24, Rodela del Trovador 29, Broquel de Ébano 34, Égida del Bosque 39 (Arquero del Gremio, 11 ciudades), Égida de Madera Élfica 44 y del Árbol Ancestral 48 (Sacro, carpintería 90 y 100) — 1909–1918, todas menos el Mago |
| Pescador, Leñador, Minero, Carpintero | cuerpo | 10 → 23 y 43 → 50 | pueden usar la Cota de Mallas Reforzada (13) y la Cota de Escamas (18) con sus versiones para bajos, y la de Cuero de Basilisco (45) |
| Sastre | cuerpo | 20 → 28 | puede usar la Armadura de Cuero Reforzado (23) y el Ropaje del Merodeador (28) |
| Herrero | cuerpo | 42 → 50 | puede usar la Armadura de Placas Dorada (RM +10) (45, y bajos) |
| Minero | escudo | 18 → 39 (usaba tres escudos de hierro y ninguno más) | como las otras trabajadoras, escudos livianos (deja los de hierro) |
| Cazador | arma | 43 → 50 al bajar el Arco Cazademonios a cazador | lo cubre el Arco Abisal (46) del set temático |

**Nombres (P-44)**: no hay dos objetos que se consiguen con el mismo nombre (la versión para
bajos es el mismo nombre más " (Bajos)"); la serie "+1, +2…" sigue siendo la mejora de la misma
pieza. Cambios: Gorro de Aprendiz de Mago (12) → **Gorro del Escriba**, (18) → **Gorro del
Astrólogo**; Báculo Rúnico (DM +11) → **Báculo de Runas Mayores (DM +11)** (había otro Báculo
Rúnico (DM +3)); Baculo Del Deseo → **Báculo del Deseo (DM +10)**; Báculo de Hechicero (DM +20)
(cae de Garveloth) → **Báculo de Garveloth (DM +20)**; Túnica de Absorción Mágica (RM +5) →
**Túnica del Velo Arcano (RM +5)**; Armadura de Cuero Endurecido (RM +10) → **Armadura de Cuero
de Basilisco (RM +10)**; Hacha de Plata +1 (más floja y de menos nivel que la Hacha de Plata) →
**Hacha de Plata Ligera**; Espada Mata Dragones → **Espada Matadragones**; Arco Caza Demonios →
**Arco Cazademonios**; vestimentas y muebles con el color o la posición (Vestimentas de Hombre
(Verdes/Beige/Rojas), de Mujer (Arena/Celestes/Rosas), Tribales (Grises/Rituales/Pardas), de
Bajo (Verdes/Pardas), Cama Simple (de frente), Silla Enfrentada).

**Íconos (P-44)**: cada arma, cuerpo, casco, escudo y flecha que se consigue tiene su ícono; si
dos lo compartían, el primero se lo queda y el otro recibe un recoloreo (125 íconos nuevos para lo que ya
existía, más los de los objetos nuevos; ver GRAFICOS-NUEVOS.md). Lo que se ve en la mano o puesto
(`Anim`, `NumRopaje`) puede seguir compartido. Excepciones documentadas: gemelos "X" / "X
(Bajos)" y armaduras de facción de distintas clases del mismo rango (`equipamiento::nombres_e_iconos_unicos`).

### Armas cazadoras (P-46)

Familias de criaturas (`Familia=` en NPCs.dat): **Dragon** (Draco, Dragón Rojo, Gran Dragón
Negro/Verde/Azul, Dragón Legendario, Rey Dragón), **Demonio** (Demonio, Demonio Abisal, Demonio
Ryghar, Asolador de la Muerte), **NoMuerto** (Zombie, Lord Zombie, Esqueleto, Esqueleto
Guerrero, Liche, Momia, Aparición, Vampiro Trasformado, Alma de Morgolock) y **Gigante** (Ogro,
Ogro Guerrero, Cíclope, Yeti y los gólems). Con `[compat] armas_contra_familias` un arma con
`MataFamilia=` multiplica su golpe por `MultiplicadorFamilia`/100 contra esa familia y un báculo
multiplica el daño de los hechizos; contra lo demás pegan menos que un arma común de su nivel.

| Arma | Familia | Nivel / clases | Golpe | Contra su familia | Cómo se consigue |
|---|---|---|---|---|---|
| Espada Matadragones (402) | dragones | 35 · Guerrero, Paladín, Gladiador, Mercenario | 17–22 (Lazurt +1: 19–25) | × 3 | 6 Escamas de Dragón a Aleroy, o herrería 85 |
| Arco Cazademonios (666) | demonios | 45 · Cazador | 17–27 (Glacial: 18–30) | × 2,5 | 8 Cuernos de Demonio a Aleroy, o carpintería 100 |
| Hacha Rompegigantes (1901) | gigantes y gólems | 38 · Guerrero, Paladín, Gladiador, Mercenario | 16–22 (Gran Hacha de Guerra: 18–24) | × 2,5 | 10 Fragmentos de Titán a Aleroy |
| Daga Exorcista (1902) | no muertos | 30 · Asesino, Ladrón, Bardo | 10–15, apuñala (Daga Ígnea: 12–17) | × 2,5 | 20 Huesos Malditos a Aleroy |
| Báculo Exorcista (1900) | no muertos | 35 · Mago, Druida, Nigromante | DM +7 (Báculo de Hechicero: +10) | hechizos × 1,5 | 25 Huesos Malditos a Aleroy |

Trofeos (1903 Escama de Dragón, 1904 Cuerno de Demonio, 1905 Hueso Maldito, 1906 Fragmento de
Titán): los deja caer cada criatura de la familia (2 % los esqueletos chicos, 5 % las de menos
de 1.500 de vida, 12 % hasta 5.000, 25 % hasta 30.000 y 60 % los jefes; los de más de 100.000
de vida dejan 3). Misiones repetibles 16–20 de Aleroy (Nix y Orac) en `Quests.dat`.

## Niveles 51 a 60 (P-78, D-450)

Con `[compat] nivel_maximo_60` el tope pasa a 60, pero la escalera de equipo y hechizos sigue
terminando en el 50 (Sacro IV): del 51 al 60 no se gana vida, maná, energía, golpe ni
skillpoints, y las fórmulas que crecen con el nivel cuentan 50. El premio es una ventaja leve en
PvP contra los de menor nivel (+1 % de daño hecho y −1 % de daño recibido por nivel por encima del
50, tope 10 %). La curva de experiencia sale de `Dat/Niveles.dat` (D-506). El inframundo pasa a 50–60 por zonas (PLAN-MUNDO M-42).

## Set Astral (nivel 50) y nudillos por escalón (D-500)

| ID | pieza | nivel | stats | se fabrica |
|---|---|---|---|---|
| 1980 / 1981 | **Cota Astral (RM +10)** (y Bajos): Asesino, Ladrón, Bardo | 50 | def. 45–49 | sastrería 100 |
| 1982 / 1983 | **Coraza Astral (RM +10)** (y Bajos): Clérigo, Nigromante | 50 | def. 48–52 | herrería 100 |
| 1984 | **Gorro Astral**: Mago, Clérigo, Druida, Bardo, Ladrón | 50 | def. 26–30 | sastrería 100 |
| 1985 | **Yelmo Astral**: Nigromante | 50 | def. 42–45 | herrería 100 |
| 1986 | **Escudo Astral**: Nigromante | 50 | def. 19–20 | herrería 100 |
| 1987 | **Rodela Astral** (también para armas de dos manos) | 50 | def. 12–13 | carpintería 100 |
| 1988 | **Espada Astral** | 50 | golpe 24–32 | herrería 100 |
| 1989 | **Báculo Astral (DM +13)** | 50 | golpe 16–22 | herrería 82 |
| 1990 | **Arco Astral** | 50 | golpe 21–34 | carpintería 100 |
| 1991 | **Daga Astral** | 50 | golpe 16–21 | herrería 100 |
| 1992 | **Nudillos con Púas** | 19 | golpe 4–8 | se compran |
| 1993 | **Nudillos de Acero** | 31 | golpe 6–10 | se compran |
| 1994 | **Nudillos de Ónix** | 38 | golpe 7–11 | se compran |
| 1995 | **Nudillos de Mithril** | 44 | golpe 8–12 | herrería 96 |
| 1996 | **Nudillos Astrales** | 50 | golpe 9–13 | herrería 100 |

## Cuánto se tarda y cuánto oro deja (D-506, D-532)

Pedido del dueño (25/12): *"la velocidad de level debe ser muy lenta, aún así, se debe subir oro
rápido, no excesivamente necesario sino con el equilibrio justo"*.

- **Curva** (D-532): `Dat/Niveles.dat` dice cuánta experiencia pide cada nivel, la misma para todas las clases y razas. El
  26/12 el dueño la pidió más lenta: *"todavía está muy por encima de lo que busco"*. Ahora son unas **250 horas de caza
  seguida hasta el 50** (antes 136). Arranca corta para enganchar (9 minutos el nivel 1) y crece: 2 h 24 el nivel 10,
  5 h el 20, 6 h 30 el 30, 7 h 30 el 40 y 8 h 24 el 50.
- **Medido, no estimado**: `caza_seguida` pone a cada clase a cazar un rato largo contra lo que más le rinde, con pociones,
  esperas y muertes incluidas.
- **En grupo es más fácil, no más rápido**: un grupo de 2 reparte el 80 % de la experiencia, uno de 3 el 85 %, uno de 4 el
  92 % y uno de 5 toda (`Grupo2` a `Grupo5` en `Niveles.dat`). Los jefes reparten siempre todo.
- **Criaturas muy por encima**: hasta 10 niveles más que el que la mata dan todo; de ahí en más, 4 % menos por nivel, hasta el
  40 %. Es para que nadie suba a un personaje bajo de arrastre.
- **Oro**: `[INIT] MultiplicadorOro=3` (40 en el original). Con más horas por nivel, las criaturas de nivel alto dan menos
  oro por experiencia (D-533), así que el oro hasta el 50 queda casi igual que antes.
- **Para cambiarlo**: la velocidad pareja, con `MultiplicadorExperiencia` de `Server.ini` (10 hoy; 5 es el doble de
  lento y 20 el doble de rápido); un nivel suelto, en `Niveles.dat`; el oro, con `MultiplicadorOro`.
  `server-rs/tools/economia.py` rehace estas cuentas.

Subir `MultiplicadorExperiencia` sin tocar el oro deja menos oro por nivel: conviene mover los dos juntos.

Medido el 28/12 con lo de D-580 a D-582 (menos esquiva, más daño del Asesino).

**Corrección del 29/12 (D-615)**: esta tabla se midió cazando con los hechizos de pelea. Con los de caza, las clases
mágicas tardaban menos: Mago 143 horas, Nigromante 167, Druida 179, Clérigo 203, Bardo 213, Asesino 215 y Paladín 222.

**Corregido el mismo día (D-636)**, a pedido del dueño: baja el daño de las clases mágicas contra criaturas, y no cambia nada entre jugadores. Medido otra vez,
con las hachas en área y la espera entre hechizos de área: Paladín 211, Asesino 213, Clérigo 224, Guerrero 231, Bardo 233, Mercenario 238, Druida 240,
Gladiador 240, Mago 244, Nigromante 244, Cazador 255 y Ladrón 258.
Emparejarlas con las de golpe espera la decisión del dueño (P-293).

Horas de caza seguida (sin contar caminar, comprar, viajar ni charlar: jugando se tarda bastante más):

| Clase | 1 a 10 | 10 a 20 | 20 a 30 | 30 a 40 | 40 a 50 | **1 a 50** | Oro que gana | Equipo | Hechizos o manuales | Pociones | Le queda |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Clérigo | 7 | 31 | 51 | 70 | 85 | **243** | 129,2 M | 1,0 M | 29,6 M | 22,9 M | 75,7 M |
| Mago | 7 | 22 | 47 | 93 | 79 | **248** | 123,1 M | 0,5 M | 43,4 M | 30,6 M | 48,6 M |
| Guerrero | 8 | 35 | 59 | 66 | 57 | **224** | 124,6 M | 1,1 M | 31,1 M | 1,2 M | 91,2 M |
| Asesino | 8 | 35 | 58 | 65 | 69 | **235** | 128,6 M | 1,0 M | 15,5 M | 20,9 M | 91,2 M |
| Ladrón | 9 | 46 | 77 | 73 | 57 | **261** | 117,0 M | 0,8 M | 31,1 M | 1,4 M | 83,8 M |
| Bardo | 8 | 32 | 54 | 69 | 81 | **244** | 130,7 M | 0,6 M | 26,0 M | 22,2 M | 81,8 M |
| Druida | 8 | 46 | 46 | 82 | 84 | **267** | 123,4 M | 0,5 M | 32,1 M | 32,4 M | 58,4 M |
| Gladiador | 8 | 40 | 67 | 73 | 54 | **243** | 121,3 M | 1,1 M | 31,1 M | 1,7 M | 87,4 M |
| Paladín | 7 | 29 | 52 | 67 | 79 | **234** | 126,1 M | 1,1 M | 17,8 M | 21,4 M | 85,9 M |
| Cazador | 7 | 36 | 67 | 69 | 73 | **253** | 126,4 M | 0,9 M | 31,1 M | 31,7 M | 62,8 M |
| Mercenario | 9 | 39 | 65 | 70 | 55 | **237** | 119,7 M | 1,1 M | 31,1 M | 1,4 M | 86,1 M |
| Nigromante | 7 | 39 | 49 | 93 | 80 | **268** | 125,9 M | 0,8 M | 35,0 M | 34,7 M | 55,4 M |

"Le queda" es lo que sobra para el Sacro (entre 7 y 25 M de materiales), clanes y subastas.

Un grupo contra una criatura por vez, contra la clase del medio sola:

| | 1 a 10 | 10 a 20 | 20 a 30 | 30 a 40 | 40 a 50 | **1 a 50** |
|---|---|---|---|---|---|---|
| solo | 9 | 36 | 57 | 70 | 73 | **244** |
| grupo de 2 | 12 | 50 | 84 | 87 | 83 | **315** |
| grupo de 3 | 11 | 40 | 73 | 88 | 86 | **298** |
| grupo de 4 | 12 | 42 | 85 | 96 | 122 | **357** |
| grupo de 5 | 14 | 60 | 105 | 99 | 110 | **386** |

Si cada uno pega a la suya, cerca de los otros, un grupo de 5 va igual que solo y los más chicos, un poco menos.

**Todas las clases tardan parecido** (D-511, ajustado en D-532): entre 230 y 267 horas. Se logra con `[MODDAÑOCRIATURAS]` de `Balance.dat`, un multiplicador por clase que vale sólo contra
criaturas: entre jugadores no cambia nada. Se edita desde el editor de datos (Balance, "Daño contra
criaturas").

**Manuales de caza** (D-512): a las clases que no usan magia les sobraba casi todo el oro. Ahora tienen diez
manuales, uno cada 5 niveles, que son para ellas lo que los pergaminos para las mágicas. Los vende el Maestro
de Caza en las casas de magia de Orac, Suramei, Banderbill y Rinkel.

## Daño en área (P-281): qué hay y cuánto aceleraría

Pregunta del 29/12: si conviene que las hachas (y las flechas eléctricas) peguen un 30–40 % a las criaturas de alrededor. **Aprobado y aplicado el 29/12 (D-635, D-637).** Lo que sigue es el análisis de antes.

**Lo que hay hoy**

- Hachas, espadas y flechas: a una sola criatura. La Flecha Eléctrica sólo cambia el dibujo y el sonido. Lo más parecido es el golpe a 2 casillas de las lanzas y
  alabardas de Guerrero y Mercenario.
- Hechizos: ocho pegan en área, el daño entero a todos y sin enfriamiento propio (`hechizos_v09.rs`): Bomba mágica (dos), Tormenta de fuego, Corriente eléctrica,
  Tormenta ácida, Lamento de la Banshee, Tornado y Terremoto. No apuran el nivel porque son caros: Tormenta de fuego saca 32 por 250 de maná y Descarga
  eléctrica 45 por 45, así que hacen falta unas 8 criaturas juntas para empatar.

**La medición** (`matriz_combate.rs`, `caza_en_area`): cada clase sola, con su mejor equipo de tienda, contra las 8 criaturas que más le rinden, de a 1 a 4 a la vez, con una
onda del 35 % a las pegadas al objetivo. Horas de caza seguida hasta el nivel 50:

| Clase | Hoy | Siempre de a 2 | Siempre de a 3 | Siempre de a 4 | De a 4, con la onda cada 6 s |
|---|---|---|---|---|---|
| Guerrero | 224 | 221 (−1 %) | 201 (−10 %) | 179 (−20 %) | 216 (−3 %) |
| Mercenario | 237 | 233 (−2 %) | 216 (−9 %) | 200 (−16 %) | 228 (−4 %) |
| Gladiador | 243 | 241 (−1 %) | 233 (−4 %) | 223 (−8 %) | 236 (−3 %) |
| Paladín | 234 | 232 (−1 %) | 220 (−6 %) | 201 (−14 %) | 233 (0 %) |
| Cazador | 253 | 238 (−6 %) | 230 (−9 %) | 209 (−17 %) | 248 (−2 %) |
| Asesino | 235 | 232 (−1 %) | 227 (−3 %) | 225 (−4 %) | 235 (0 %) |
| Clérigo | 243 | 242 (−1 %) | 219 (−10 %) | 195 (−20 %) | 239 (−2 %) |
| Mago | 248 | 244 (−2 %) | 243 (−2 %) | 220 (−11 %) | 239 (−4 %) |

- Son topes: suponen encontrar siempre ese grupo junto, y eso pasa poco. Lo esperable es entre −1 % y −10 %.
- Ayuda sobre todo del 30 al 40 (hasta un 40 % más de experiencia por hora con 4 juntas). En el 50 no cambia nada, porque ahí conviene pelear de a una.
- Sin la onda, juntar criaturas rinde igual o menos que ir de a una: hoy nadie tiene motivo para hacerlo.
- No se midió en grupo ni contra jefes, y cada caso se simuló entre 3 y 12 minutos: diferencias de menos del 5 % pueden ser azar.

**Recomendación: se puede hacer y no rompe la curva**, con estos límites:

1. Sólo hachas de Guerrero, Mercenario y Gladiador, y la Flecha Eléctrica del Cazador. Así el hacha se elige para grupos, la lanza para dos en fila y la espada para una sola.
2. El 35 % del golpe, a las criaturas pegadas al objetivo y hasta 3. Nunca a jugadores, mascotas, guardias ni jefes.
3. Sin enfriamiento en las armas: con 6 segundos entre ondas casi no se nota.
4. Magos y clérigos quedan como están. Sus hechizos de área llevan desde D-637 una espera de 5 segundos entre uno y otro.
