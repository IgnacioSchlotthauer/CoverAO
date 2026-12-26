# Jefes: qué grupo hace falta para cada uno (P-131, P-132, D-524)

Un jefe es cualquier criatura con `ReapareceMin` en `NPCs.dat`. Las cuentas salen de peleas simuladas con las
reglas del servidor: personajes de nivel 50 con el mejor equipo de tienda y pociones, contra el jefe solo.

    cd server-rs && cargo test -p ao-server --test matriz_combate -- --ignored jefes_en_grupo --nocapture

| Jefe | Dónde | Vida | Golpe | Grupo mínimo | Cuánto tarda | Experiencia | Oro |
|---|---|---|---|---|---|---|---|
| Gran Dragón Verde (570) | mapa 48 | 50.000 | 300–370 | 5 de nivel 40, o 3 de nivel 50 | 2 a 3 min | 330.000 | 66.000 |
| Conde Varkhul (633) | mapa 855 | 130.000 | 285–345 | 3 de nivel 45: guerrero, clérigo y mago | 5 a 7 min | 530.000 | 110.000 |
| Coloso de Zafiro (641) | mapa 858 | 140.000 | 290–360 | 3 de nivel 48: guerrero, clérigo y mago | 6 min | 570.000 | 120.000 |
| Gran Hechicero Garveloth (614) | mapa 833 | 150.000 | 280–340 | 3: guerrero, clérigo y mago | 6 min | 600.000 | 120.000 |
| Draco (547) | mapa 828 | 120.000 | 320–390 | 3: guerrero, clérigo y mago | 6 min | 600.000 | 120.000 |
| Señor de la Oscuridad (626) | mapa 746 | 160.000 | 300–380 | 3: guerrero, clérigo y mago | 6 min y medio | 650.000 | 140.000 |
| Gran Dragón Azul (582) | mapa 201 | 140.000 | 320–400 | 5: guerrero, clérigo y tres de daño | 4 min | 670.000 | 140.000 |
| Rey Dragón (597) | mapa 826 | 350.000 | 340–420 | 5: guerrero, clérigo y tres de daño | 9 min | 1.500.000 | 310.000 |
| Gran Dragón Negro (542) | mapa 211 | 380.000 | 330–420 | 8: guerrero, 2 clérigos y cinco de daño | 9 min | 2.400.000 | 500.000 |
| Dragón Legendario (511) | mapa 760 | 420.000 | 340–420 | 8: guerrero, 2 clérigos y cinco de daño | 8 min | 2.100.000 | 440.000 |
| Rey Dragón (590) | mapa 250 | 420.000 | 340–420 | 8, y mueren cuatro o cinco | 11 min | 2.900.000 | 610.000 |

Experiencia y oro antes de los multiplicadores de `Server.ini` (10 y 3). Nadie le gana solo a ninguno.

A cada uno del grupo mínimo le toca la experiencia de 1,2 veces lo que cazaría en ese rato y el oro de 1,5 veces
(D-533, `server-rs/tools/nivelar_criaturas.py`). El equipo que sólo tiran ellos cae entre 1 % y 5 % cada pieza, la mitad que
antes; las gemas y el Pendiente del Sacrificio siguen igual.

## Qué cambió (`[compat] jefes_para_grupos`)

- No se paralizan ni se inmovilizan por ningún camino. En el original cada golpe los dejaba quietos unos 3 minutos con
  probabilidad Artes Marciales / 4 %: un guerrero solo los mataba sin recibir un golpe.
- Ven a los invisibles, así que el Anillo de Invisibilidad no sirve contra ellos.
- No los afectan la Orbe Acuática (paraliza), la Orbe de la Ponzoña (envenena) ni la Orbe de Inhibición.
- Atacan al que más daño les hizo. Lo hecho pegado al jefe pesa el triple y cada golpe suma aunque falle: el guerrero lo
  retiene mientras los demás tiran de lejos.
- Alternan golpes y hechizos: pegado, 25 de cada 100 turnos tira un hechizo.
- El oro se reparte en partes iguales entre los que lo pelearon (5 % de la amenaza o más) y sus compañeros de party cerca,
  aunque hayan muerto. Antes iba entero al del último golpe.
- Los golpes de los dragones bajaron: iban de 500 hasta 6.100 y un guerrero de nivel 50 tiene unos 490 de vida. Ahora
  ninguno mata de un golpe.
