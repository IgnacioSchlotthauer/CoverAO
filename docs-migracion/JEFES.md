# Jefes: qué grupo hace falta para cada uno (P-131, P-132, D-524)

Un jefe es cualquier criatura con `ReapareceMin` en `NPCs.dat`. Las cuentas salen de peleas simuladas con las
reglas del servidor: personajes de nivel 50 con el mejor equipo de tienda y pociones, contra el jefe solo.

    cd server-rs && cargo test -p ao-server --test matriz_combate -- --ignored jefes_en_grupo --nocapture

| Jefe | Dónde | Vida | Golpe | Grupo mínimo | Cuánto tarda | Experiencia | Oro |
|---|---|---|---|---|---|---|---|
| Rata Madre (644) | mapa 52, Minas Dorck | 1.500 | 18–28 | 1 de nivel 9 | 1 min | 5.000 | 1.800 |
| Bruja de Huesos (646) | mapa 850, Bosque Nÿmphaer | 14.000 | 80–105 | 2 o 3 de nivel 20 | 1 min y medio a 3 | 44.000 | 12.000 |
| Tejedora (648) | mapa 205, Minas Thôrdore | 26.000 | 130–165 | 2 o 3 de nivel 27 | 2 a 4 min | 89.000 | 24.000 |
| Centurión Maldito (650) | mapa 752, Mazmorra de Orac | 55.000 | 205–245 | 5 de nivel 36 | 3 min | 290.000 | 56.000 |
| Heraldo de la Ceniza (652) | mapa 748, Fuerte Krip-Bhûrz | 110.000 | 260–320 | 5 de nivel 49 | 4 min | 520.000 | 110.000 |
| Gran Dragón Verde (570) | mapa 48 | 90.000 | 300–370 | 5 de nivel 45 | 2 min | 590.000 | 120.000 |
| Conde Varkhul (633) | mapa 855 | 130.000 | 285–345 | 3 de nivel 45: guerrero, clérigo y mago | 5 a 7 min | 530.000 | 110.000 |
| Coloso de Zafiro (641) | mapa 858 | 140.000 | 290–360 | 3 de nivel 48: guerrero, clérigo y mago | 6 min | 570.000 | 120.000 |
| Gran Hechicero Garveloth (614) | mapa 833 | 150.000 | 280–340 | 3: guerrero, clérigo y mago | 6 min | 600.000 | 120.000 |
| Draco (547) | mapa 828 | 120.000 | 320–390 | 3: guerrero, clérigo y mago | 6 min | 600.000 | 120.000 |
| Señor de la Oscuridad (626) | mapa 746 | 160.000 | 300–380 | 3: guerrero, clérigo y mago | 6 min y medio | 650.000 | 140.000 |
| Gran Dragón Azul (582) | mapa 201 | 200.000 | 320–400 | 5: guerrero, clérigo y tres de daño | 6 min | 950.000 | 200.000 |
| Rey Dragón (597) | mapa 826 | 350.000 | 340–420 | 5: guerrero, clérigo y tres de daño | 9 min | 1.500.000 | 310.000 |
| Gran Dragón Negro (542) | mapa 211 | 380.000 | 330–420 | 8: guerrero, 2 clérigos y cinco de daño | 11 min | 2.400.000 | 500.000 |
| Dragón Legendario (511) | mapa 760 | 440.000 | 340–420 | 8: guerrero, 2 clérigos y cinco de daño, y mueren uno o dos | 10 min | 2.200.000 | 470.000 |
| Rey Dragón (590) | mapa 250 | 460.000 | 340–420 | 8: guerrero, 2 clérigos y cinco de daño, y mueren uno o dos | 10 min | 3.200.000 | 660.000 |

Experiencia y oro antes de los multiplicadores de `Server.ini` (10 y 3). Nadie le gana solo a
ninguno, salvo a la Rata Madre, que está hecha para uno.

A cada uno del grupo mínimo le toca la experiencia de 1,2 veces lo que cazaría en ese rato y el oro de 1,5 veces
(D-533, `server-rs/tools/nivelar_criaturas.py`). El equipo que sólo tiran ellos cae entre 1 % y 5 % cada pieza, la mitad que
antes; las gemas y el Pendiente del Sacrificio siguen igual.

## Qué cambió (`[compat] jefes_para_grupos`)

- Los golpes, las boleadoras y los familiares no los dejan quietos. En el original cada golpe los frenaba unos 3 minutos
  con probabilidad Artes Marciales / 4 %: un guerrero solo los mataba sin recibir un golpe.
- Paralizar, Inmovilizar y la Flecha Paralizante (D-649) los frenan 3 segundos, y recién un minuto después se puede otra
  vez, sea quien sea (`jefes_se_paralizan`, D-593). Alcanza para curar o levantar a uno; el resto de la pelea alguien aguanta los golpes.
  Mientras resisten, el hechizo no gasta maná y dice cuántos segundos faltan.
- Ven a los invisibles, así que el Anillo de Invisibilidad no sirve contra ellos.
- No los afectan la Orbe Acuática (paraliza), la Orbe de la Ponzoña (envenena) ni la Orbe de Inhibición.
- Atacan al primero que les pegó hasta que muere o sale de su vista (D-621); después, al que más daño les hizo. Lo hecho pegado al jefe pesa el triple y cada golpe suma aunque falle: el guerrero lo
  retiene mientras los demás tiran de lejos.
- Alternan golpes y hechizos: pegado, 25 de cada 100 turnos tira un hechizo. El Gran Dragón Azul también, desde D-646: se lo podía atacar desde el agua sin que llegara.
- El oro se reparte en partes iguales entre los que lo pelearon (5 % de la amenaza o más) y sus compañeros de party cerca,
  aunque hayan muerto. Antes iba entero al del último golpe.
- Los golpes de los dragones bajaron: iban de 500 hasta 6.100 y un guerrero de nivel 50 tiene unos 490 de vida. Ahora
  ninguno mata de un golpe.

## Jefes que llaman criaturas (`[compat] jefes_que_invocan`, D-535)

La idea es del dueño: una bruja que llama esqueletos y a la que no se le puede pegar hasta matarlos. Las reglas
están en `ao-game/src/invocadores.rs` y se cambian por criatura en `NPCs.dat` (claves `Invoca…`, también en el
editor de datos). Siete jefes las usan, y no todos igual:

| Jefe | A quién llama | Cuándo | Qué hay que hacer |
|---|---|---|---|
| Rata Madre | 3 Crías de Rata | al empezar y 20 s después de matar a la última | nada especial: enseña que los jefes llaman ayuda |
| Bruja de Huesos | 3 Esqueletos Alzados | ídem, 25 s | mientras quede uno no le entra nada; cada 12 s los suelta si están paralizados; pelea de lejos |
| Tejedora | 4 Crías de Tejedora | ídem, 20 s | cada una le devuelve 0,3 % de la vida por segundo: matarlas primero |
| Centurión Maldito | 2 Legionarios Caídos | al bajar a 75, 50 y 25 % de vida | repartirse; los suelta cada 10 s |
| Heraldo de la Ceniza | 4 Llamas Oscuras | al empezar y 30 s después de la última | como la bruja; las llamas tiran hechizos y las suelta cada 15 s |
| Conde Varkhul | 2 Siervas del Conde | al bajar a 75, 50 y 25 % | lo curan 0,2 % por segundo cada una |
| Garveloth | 3 Fuegos Arcanos | al empezar y 40 s después de la última | lo protegen; pelea de lejos |

- Con 30 % de vida o menos llaman a una más.
- Las que llaman se pueden paralizar, no dan experiencia, oro ni objetos, y se van con el jefe. Pegarles cuenta
  como pelear con el jefe para repartir el oro. Si se alejan más de 11 casillas vuelven a su lado.
- Los jefes nuevos, sus números y dónde están: `server-rs/tools/jefes_nuevos.py`.

## Las monturas que dejan (D-659)

Garveloth deja el Unicornio (2 %, para altos o para enanos y gnomos, cada uno por su cuenta) y el Gran Dragón Negro, el Dragón Legendario y el Rey Dragón del mapa 250,
el Guiverno (1 %). Qué da cada montura: `MONTURAS.md`.

## Los fragmentos (D-663)

Los que piden grupo, del Centurión Maldito en adelante, dan 2, 3 o 5 fragmentos a cada uno que cobra su oro, hasta 6 por día por cuenta. El que cobra sin haber hecho el 5 % de la
amenaza (el que cura) los recibe desde el nivel 40. Se cambian por las armas del Cofre de la Legión. Cuánto da cada uno está en `[FRAGMENTOS] Jefes` de `Dat/Cofres.dat`; un jefe nuevo se suma ahí.

## Cómo caminan (`[compat] caminan_bien`, D-655)

Vale para los jefes y para todas las criaturas. Buscan el camino más corto hasta quedar al lado del objetivo, rodean paredes y a las otras criaturas y se reparten
alrededor. En cada turno (380 ms) caminan o pegan, y miran al que le pegan. Las que guardan distancia retroceden hacia donde hay lugar. Lo que está encerrado o
del otro lado del agua se acerca lo que puede y espera ahí. Para dar la vuelta a una pared pueden perderte de vista unos segundos: no se olvidan.

## Ataques en el piso (`[compat] jefes_ataques_zona`, D-536)

Todos los jefes marcan el piso y un par de segundos después cae algo ahí. El que sale a tiempo no pierde nada. Se cambia por criatura en
`NPCs.dat` (claves `Zona…`, también en el editor de datos) o en `server-rs/tools/criaturas_astutas.py`.

| Jefe | Qué cae | Dónde | Cada cuánto | Daño (% de vida) |
|---|---|---|---|---|
| Rata Madre | veneno | a los pies del que ataca | 14 s | 6 |
| Bruja de Huesos | ceguera | a los pies del que ataca | 16 s | 8 |
| Tejedora | veneno, el charco queda 3 s | a los pies del que ataca | 20 s | 8 |
| Centurión Maldito | temblor | en franja | 20 s | 10 |
| Gran Dragón Verde | veneno, 2 s | en franja | 22 s | 6 |
| Heraldo de la Ceniza | fuego, 4 s | a los pies de cada uno | 14 s | 15 |
| Conde Varkhul | ceguera | a su alrededor | 15 s | 12 |
| Coloso de Zafiro | temblor | a su alrededor | 17 s | 15 |
| Garveloth | ceguera | a los pies de cada uno | 26 s | 8 |
| Draco | fuego, 3 s | en franja | 12 s | 15 |
| Gran Dragón Azul | ceguera | en franja | 12 s | 14 |
| Señor de la Oscuridad | ceguera | a los pies del que ataca | 13 s | 14 |
| Rey Dragón (los dos) | fuego, 2 s | en franja ancha | 20 s | 12 |
| Gran Dragón Negro | veneno | a los pies de cada uno | 28 s | 8 |
| Dragón Legendario | fuego | a los pies de cada uno | 28 s | 10 |

- El fuego vuelve a quemar un tercio de ese daño por cada segundo que se siga parado ahí.
- Con poca vida (entre 20 y 40 %) se enfurecen y lo hacen más seguido (la Rata Madre no).
- Paralizado o inmovilizado se recibe la mitad.
- Los grupos mínimos de la primera tabla siguen alcanzando, con las peleas algo más largas.
