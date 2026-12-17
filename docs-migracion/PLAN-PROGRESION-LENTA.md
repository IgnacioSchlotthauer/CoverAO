# Plan de progresión lenta (D-432 hechizos, D-433 equipo)

Pedido del dueño: *"siento que le faltan muchos entremedio, la idea es que el juego sea de progreso
lento, que cueste subir de nivel, y eso genera que de level 12 a 40 solo haya 4 spells de mejoras,
por eso pedí que se creen nuevos y se mejore todo"*, y después: *"que las armaduras se tengan que
cambiar cada 3-5 niveles, al igual que los hechizos"*.

La curva de experiencia **no cambia**. Lo que cambia es que entre nivel y nivel siempre hay algo
cerca para comprar: un hechizo de caza nuevo cada 3–5 niveles y una pieza de equipo nueva por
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
4. **Hechizos de caza** (sólo criaturas, `Target=2`): cada escalón hace más daño y rinde igual o
   más por punto de maná que el anterior, y a su nivel alcanza para **15 lanzamientos o más con
   el maná lleno** en las clases de magia (8 o más en las híbridas), con la energía que pide
   recuperada entre lanzamiento y lanzamiento. Con 15 lanzamientos un mago caza un grupo de
   criaturas de su nivel (3–5 lanzamientos por criatura) y descansa una vez por grupo: no se
   queda sin maná cazando. Las híbridas pelean también con el arma, por eso les alcanza con 8.
5. **Hechizos de pelea** (también a usuarios, `Target=3`): llegan más despacio (uno por clase,
   25–34), hacen más daño por lanzamiento que Descarga eléctrica pero **vacían el maná** (5
   lanzamientos con el maná lleno o menos): son para rematar en un duelo, no para cazar. Con la
   cuenta de la matriz de combate ninguna clase los prefiere a la Descarga, así que el
   equilibrio medido en `matriz_combate.rs` no se mueve.
6. **Un hechizo nuevo ocupa el lugar del viejo** (`Reemplaza=` en `Hechizos.dat`, nuevo): al
   aprender un escalón se reemplaza en el mismo lugar del libro el escalón anterior de la misma
   escalera (en cadena); si ya conocés uno mejor, no se aprende y el pergamino no se gasta. Así
   el libro de hechizos (35 lugares) no se llena de escalones viejos.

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
| Mago | 20 | 25 | 27 | 28 | 30 | 33 | 34 |
| Nigromante | 18 | 22 | 23 | 25 | 26 | 29 | 30 |
| Druida | 17 | 21 | 22 | 23 | 25 | 27 | 28 |
| Clérigo / Bardo | 15 | 19 | 20 | 21 | 22 | 24 | 25 |
| Asesino | 9 | 10 | — | 11 | 12 | 12 | 12 |
| Paladín | 8 | 10 | — | 10 | 11 | 12 | 12 |

## Escalera de equipo por arquetipo

Niveles en los que aparece algo mejor (`imprimir_escaleras` en `equipamiento.rs`, `--ignored`):
primero lo de tienda (1–40), después lo que agrega lo fabricado (Sacro, 30–50).

| arquetipo | lugar | tienda (1–40) | Sacro (30–50) |
|---|---|---|---|
| Magia pura (Mago, Nigromante, Druida, Bardo) | túnica | 1 6 9 12 16 20 23 25 28 30 33 35 38 40 | 30 35 40 45 50 |
| | gorro / casco | 6 9 12 16 18 21 24 27 30 33 35 38 40 | 30 35 40 45 |
| | báculo (DM) / daga (Bardo) | 6 9 12 16 18 21 24 27 30 33 35 38 40 | 35 40 45 |
| Clérigo | cuerpo | 1 6 8 12 13 15 18 20 23 25 28 30 33 35 38 40 | 30 34 38 42 45 |
| | casco / escudo | 6 9 12 16 18 21 24 27 30 33 35 38 40 | 30 33 36 40 42 45 50 |
| | maza | 1 6 9 12 15 17 20 23 25 28 33 35 38 40 | 30 35 40 45 |
| Cuerpo a cuerpo (Guerrero, Gladiador, Mercenario, Paladín) | cuerpo | 1 6 8 10 13 15 18 20 23 25 28 30 33 35 38 40 | 30 34 38 40–46 50 |
| | casco | 6 9 12 16 18 21 24 27 30 33 35 38 40 | 30 33 36 40 42 45 50 |
| | escudo | 1 2 6 9 12 16 18 21 24 27 30 33 35 38 40 | 30 34 38 42 44 47 50 |
| | arma | 1 6 9 10 12 15 16 20 23 25 28 30 35 38 40 | 28 30 32 35 40 43 45 |
| Asesino / Ladrón | cuerpo | 1 6 8 10 13 15 18 20 23 25 28 30 33 35 38 40 | 30 35 40 43 45 |
| | daga | 1 6 9 12 16 18 21 24 27 30 33 35 38 40 | 30 35 40 45 |
| Cazador | arco | 1 6 10 13 16 19 22 25 28 31 34 37 40 | 45 |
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
| 140 | Daga espectral | Asesino | 25 | 43 / 26 | 40–52 | $450.000 | 150 | Hechizos Generales |
| 141 | Corte umbrío | Asesino | 35 | 56 / 36 | 55–69 | $1.000.000 | 94 | Hechizos Generales |
| 152 | Hoja del vacío | Asesino | 40 | 59 / 38 | 59–75 | $1.400.000 | 141 | Hechizos Generales |
| 131 | Nota hiriente | Bardo | 16 | 38 / 18 | 33–43 | $40.000 | — | Hechizos de Bardo |
| 132 | Acorde disonante | Bardo | 24 | 46 / 28 | 42–54 | $600.000 | 131 | Hechizos de Bardo |
| 133 | Balada cortante | Bardo | 27 | 49 / 30 | 46–60 | $800.000 | 132 | Hechizos de Bardo |
| 134 | Canto del trueno | Bardo | 34 | 58 / 36 | 57–73 | $1.250.000 | 94 | Hechizos de Bardo |
| 135 | Réquiem atronador | Bardo | 38 | 61 / 40 | 61–79 | $1.700.000 | 134 | Hechizos de Bardo |
| 118 | Luz punitiva | Clérigo | 16 | 38 / 18 | 33–43 | $40.000 | — | Hechizos de Clérigo |
| 119 | Llama bendita | Clérigo | 24 | 46 / 28 | 42–54 | $600.000 | 118 | Hechizos de Clérigo |
| 120 | Destello divino | Clérigo | 27 | 49 / 30 | 46–60 | $800.000 | 119 | Hechizos de Clérigo |
| 129 | Rayo de fe | Clérigo | 34 | 58 / 36 | 57–73 | $1.250.000 | 94 | Hechizos de Clérigo |
| 130 | Sol purificador | Clérigo | 38 | 61 / 40 | 61–79 | $1.700.000 | 129 | Hechizos de Clérigo |
| 113 | Espinas punzantes | Druida | 16 | 38 / 18 | 33–43 | $40.000 | — | Hechizos de Druida |
| 114 | Enjambre de avispas | Druida | 24 | 46 / 28 | 42–54 | $600.000 | 113 | Hechizos de Druida |
| 115 | Raíces asfixiantes | Druida | 27 | 49 / 30 | 46–60 | $800.000 | 114 | Hechizos de Druida |
| 116 | Furia del bosque | Druida | 34 | 58 / 36 | 57–73 | $1.250.000 | 94 | Hechizos de Druida |
| 117 | Ira de Gaia | Druida | 38 | 61 / 40 | 61–79 | $1.700.000 | 116 | Hechizos de Druida |
| 103 | Dardo de escarcha | Mago | 16 | 38 / 18 | 33–43 | $40.000 | — | Hechizos de Mago |
| 104 | Esfera de relámpagos | Mago | 24 | 46 / 28 | 42–54 | $600.000 | 103 | Hechizos de Mago |
| 105 | Llamarada arcana | Mago | 27 | 49 / 30 | 46–60 | $800.000 | 104 | Hechizos de Mago |
| 106 | Cometa de hielo | Mago | 34 | 58 / 36 | 57–73 | $1.250.000 | 94 | Hechizos de Mago |
| 107 | Haz arcano | Mago | 38 | 61 / 40 | 61–79 | $1.700.000 | 106 | Hechizos de Mago |
| 108 | Toque sombrío | Nigromante | 16 | 38 / 18 | 33–43 | $40.000 | — | Hechizos de Nigromante |
| 109 | Dardo de hueso | Nigromante | 24 | 46 / 28 | 42–54 | $600.000 | 108 | Hechizos de Nigromante |
| 110 | Marchitar | Nigromante | 27 | 49 / 30 | 46–60 | $800.000 | 109 | Hechizos de Nigromante |
| 111 | Lanza de sombras | Nigromante | 34 | 58 / 36 | 57–73 | $1.250.000 | 94 | Hechizos de Nigromante |
| 112 | Tormento del abismo | Nigromante | 38 | 61 / 40 | 61–79 | $1.700.000 | 111 | Hechizos de Nigromante |
| 149 | Golpe de luz | Paladín | 16 | 32 / 16 | 28–36 | $35.000 | — | Hechizos de Paladín |
| 138 | Luz justiciera | Paladín | 25 | 43 / 26 | 40–52 | $450.000 | 149 | Hechizos de Paladín |
| 139 | Juicio del cruzado | Paladín | 35 | 56 / 36 | 55–69 | $1.000.000 | 94 | Hechizos de Paladín |
| 151 | Espada de los cielos | Paladín | 40 | 59 / 38 | 59–75 | $1.400.000 | 139 | Hechizos de Paladín |
| 136 | Estallido elemental | todas (Generales) | 43 | 63 / 42 | 66–84 | $2.300.000 | 107, 112, 117, 130, 135, 151, 152 | Hechizos Generales |
| 137 | Furia de los elementos | todas (Generales) | 47 | 66 / 45 | 70–90 | $3.000.000 | 136 | Hechizos Generales |
| 148 | Puñal de las sombras *(PvP)* | Asesino | 34 | 225 / 80 | 54–70 | $1.100.000 | — | Hechizos Generales |
| 146 | Alarido de la sirena *(PvP)* | Bardo | 25 | 457 / 90 | 56–72 | $750.000 | — | Hechizos de Bardo |
| 145 | Ira divina *(PvP)* | Clérigo | 25 | 457 / 90 | 56–72 | $750.000 | — | Hechizos de Clérigo |
| 144 | Zarzas desgarradoras *(PvP)* | Druida | 25 | 505 / 90 | 58–74 | $750.000 | — | Hechizos de Druida |
| 142 | Lanza de hielo *(PvP)* | Mago | 25 | 615 / 90 | 62–78 | $750.000 | — | Hechizos de Mago |
| 143 | Garra de la muerte *(PvP)* | Nigromante | 25 | 541 / 90 | 60–76 | $750.000 | — | Hechizos de Nigromante |
| 147 | Martillo de luz *(PvP)* | Paladín | 26 | 225 / 80 | 52–68 | $650.000 | — | Hechizos de Paladín |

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
| 1657 | Escudo de Hierro Remachado | escudo | Clérigo, Guerrero, Asesino, Gladiador, Paladín, Cazador, Nigromante, Mercenario | 9 | 7–8 | $2.500 | Herrero de Armas del Gremio (todas las ciudades) |
| 1658 | Rodela de Hierro | escudo | Clérigo, Guerrero, Asesino, Gladiador, Paladín, Cazador, Nigromante, Mercenario | 16 | 7–10 | $3.800 | Herrero de Armas del Gremio (todas las ciudades) |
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
| 1693 | Báculo Rúnico (DM +11) | arma | Mago, Druida, Nigromante | 40 | 7–13 | $3.000 | Sacro: herrería 70 (600 LingH, 620 LingP, 60 LingO) |
| 1694 | Báculo del Archimago (DM +12) | arma | Mago, Druida, Nigromante | 45 | 8–14 | $3.600 | Sacro: herrería 80 (650 LingH, 680 LingP, 120 LingO) |
| 1695 | Coraza de Escamas de Sierpe | cuerpo | Asesino, Ladrón | 35 | 40–42 | $2.500 | Sacro: herrería 100 (320 LingH, 300 LingP) |
| 1696 | Coraza de Escamas de Sierpe (Bajos) | cuerpo | Asesino, Ladrón | 35 | 40–42 | $2.500 | Sacro: herrería 100 (320 LingH, 300 LingP) |
| 1697 | Armadura de Cuero de Wyvern | cuerpo | Asesino, Ladrón | 40 | 41–44 | $2.900 | Sacro: herrería 100 (300 LingH, 320 LingP, 40 LingO) |
| 1698 | Armadura de Cuero de Wyvern (Bajos) | cuerpo | Asesino, Ladrón | 40 | 41–44 | $2.900 | Sacro: herrería 100 (300 LingH, 320 LingP, 40 LingO) |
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
  defensa 42–45. Entre la Armadura de Cuero de Wyvern (40, 41–44) y la de Cuero Endurecido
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
