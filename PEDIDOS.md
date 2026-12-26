# Pedidos del dueño

Registro de **cada pedido**, partido en tareas, con su estado. Se actualiza con cada mensaje,
antes de empezar a trabajar, para que nada se pierda ni haya que repetirlo.

Estados: ⬜ pendiente · 🔄 en curso · ✅ hecho y desplegado · ⏸️ esperando decisión del dueño.

## Interfaz e inventario

| # | Pedido | Tareas | Estado |
|---|---|---|---|
| P-01 | Inventario más grande, 6×6 | Servidor: 36 casillas para el cliente nuevo (el `.exe` viejo sigue viendo 25), guardado compatible; cliente: grilla 6×6 (D-439) | ✅ D-439 (desplegado 4e5452e) |
| P-02 | Casillas de equipo que no ocupen inventario | 4 de equipo (arma, armadura, casco, escudo), 1 barca, 1 montura, 1 runa; al equipar algo, lo anterior vuelve al inventario (D-439) | ✅ D-439 (desplegado 4e5452e) |
| P-03 | Botón "1000" de cantidad rápida muestra "000" | El campo de cantidad tiene que mostrar el número entero (ancho o desplazamiento del texto) (D-439) | ✅ D-439 (desplegado 4e5452e) |
| P-04 | Flechas ↑/↓ y Enter en mercaderes, cantidades 10/100/1000, arrastrar objetos, bóveda como inventario grande | — | ✅ |
| P-05 | Familiar como botón del desplegable MENÚ | — | ✅ |
| P-12 | Pirata del puerto: comprar pasaje o viajar directo | En la ventana del pirata, "Comprar pasaje" (como hoy) y "Viajar ya" (paga y viaja en el momento, sin ocupar inventario); el servidor valida igual que al usar el pasaje | ✅ D-438 (desplegado 4e5452e) |
| P-13 | Salir con Escape; directo en zona segura propia, 10 s afuera | Escape abre la pregunta de salir; el servidor no hace esperar en la ciudad segura para tu facción ni en zona segura | ✅  (desplegado 4e5452e) |
| P-14 | Mercaderes duplicados en las ciudades (los del Gremio) | Sacar los 4 vendedores del Gremio de las 11 ciudades y pasar lo que vendían al herrero, sastre y carpintero de cada una (tiendas de hasta 50) | ✅ D-441 (desplegado 4e5452e) |
| P-15 | Un solo NPC de cada tipo en cada ciudad (también los repetidos del original: 2 Banqueros, 2 Markman, 2 Namatuflê) | Dejar uno solo; tiendas mostradas como grilla de casilleros, como el inventario | ✅ D-441: también 1 Sacerdote en Banderbill, 1 Subastador y 1 Pescador en Lindos; tienda en casillas en el estilo clásico (desplegado 4e5452e) |
| P-16 | Ventana (HUD) para la subasta | Todas las funciones: publicar con precio y duración, buscar/filtrar, ofertar, comprar ya, mis subastas, cobrar, historial; con el estilo clásico | ✅  (desplegado 4e5452e) |
| P-17 | Panel de GM al escribir `/MOD` | Desplegables para todo; ir a mapas mostrando qué mapa es; dar objetos buscando por nombre o número con la vista previa del objeto | ✅  (desplegado 4e5452e) |
| P-18 | FPS bajos | Medir y optimizar el dibujado del cliente | ✅ C-206: gráficos juntos en un atlas, de ~590 a ~36 llamadas de dibujo por cuadro en Rinkel (desplegado 4e5452e) |
| P-19 | Nombres detrás de estructuras | Ocultar el nombre cuando el personaje queda tapado por techos o paredes | ✅ C-206: nombre y clan tapados por techos, paredes o árboles; el propio se ve siempre (desplegado 4e5452e) |

## Sonido

| # | Pedido | Tareas | Estado |
|---|---|---|---|
| P-10 | Sonidos propios de hechizos con ElevenLabs | Reemplazar los repetidos o que no corresponden (Curar veneno, hielo, curaciones, invocaciones…); sonidos nuevos por parche | ✅ 28 hechizos (desplegado 4e5452e) |
| P-11 | La montura perdió el sonido al andar | Cascos de caballo al andar montado (nunca silencio) | ✅  (desplegado 4e5452e) |

## Gráficos (PixelLab, Tier 1)

| # | Pedido | Tareas | Estado |
|---|---|---|---|
| P-20 | Set Glacial: nombre, estadísticas y todo | Armadura Asesino/Ladrón + Bajos, Espada, efecto de hielo | ✅ |
| P-21 | Set Glacial completo | Pesada, túnica, liviana, casco, **gorro** para clases mágicas, escudo, báculo/arco; Bajos; íconos | ✅ D-434/D-440/D-442 (desplegado 4e5452e) |
| P-22 | Varios sets temáticos más, no solo Glacial | 4–5 sets (Ígneo, Sombrío, Celestial, Tormenta, Silvestre…), cada uno en su escalón de nivel 30–50, mismas piezas que el Glacial | ✅ D-434/D-440/D-442 (desplegado 4e5452e) |
| P-23 | Íconos rotos | Gorro de Hechicería (cuadrado azul) y otros | ✅ D-434/D-440/D-442 (desplegado 4e5452e) |

## Combate, mascotas e invocaciones

| # | Pedido | Tareas | Estado |
|---|---|---|---|
| P-30 | Familiar ataca al objetivo correcto, Apocalipsis a un solo bicho | — | ✅ |
| P-31 | Tiempos de invocación: familiar 5 s, invocaciones 3 s, duran 60 s, 15 s de espera si mueren | — | ✅ |
| P-32 | Bichos que pegaban 2 veces seguidas | — | ✅ |

## Progresión y equipo

| # | Pedido | Tareas | Estado |
|---|---|---|---|
| P-40 | Progresión lenta: armaduras y hechizos nuevos cada 3–5 niveles | — | ✅ |
| P-41 | Tienda hasta 40, Sacro desde 30 | — | ✅ |
| P-42 | Rangos de facción por muertes de otras facciones | El dueño lo va a planificar | ✅ 24/12: hecho con lo recomendado de P-80 (D-465); desplegado (01adba7) |
| P-43 | Hechizos de Paladín 90/91 sin vendedor | Venderlos en Hechizos de Paladín en su nivel. Las clases trabajadoras siguen sin casco ni arma (decidido el 18/12) | ✅ D-446 (desplegado d225c75) |
| P-44 | Nombres e íconos únicos | Ningún objeto con el mismo nombre ni el mismo ícono que otro (báculos y demás); íconos nuevos recoloreados | ✅  (desplegado 4e5452e) |
| P-45 | Sin huecos de equipo en ninguna clase | Guerrero sin arma después del 42/43 y todos los casos parecidos: arma, armadura, casco/gorro y escudo cada 3–5 niveles hasta el nivel máximo | ✅  (desplegado 4e5452e) |
| P-46 | Armas contra dragones y jefes | Matadragones, Cazademonios y otras: mucho más daño contra su familia de criaturas y menos contra el resto; báculos que potencian hechizos contra esa familia; cómo se consiguen | ✅  (desplegado 4e5452e) |

## Errores reportados el 18/12

| # | Pedido | Tareas | Estado |
|---|---|---|---|
| P-70 | Hechizos nuevos comprados y usados no aparecen en la lista de hechizos | Reproducir con cada hechizo nuevo; revisar que el servidor los agregue y que el cliente los muestre | ✅ D-446 (desplegado d225c75) |
| P-71 | Los mercaderes de hechizos venden equipo de mago | Solo hechizos en las tiendas de magia; el equipo va al herrero o al sastre | ✅ D-446 (desplegado d225c75) |
| P-72 | Todos los objetos se ven en rojo (como si no fueran para mi clase o raza) | En tiendas, inventario y bóveda; rojo solo si de verdad no lo podés usar | ✅ D-446, C-207 (desplegado d225c75) |
| P-73 | Objetos nuevos que son copias de otros con otro color | Ej.: escudo de tortuga repetido N veces. Dibujos propios para cada objeto nuevo, con su estilo | ✅ D-447 (desplegado d225c75) |
| P-74 | Ver los sets en capturas | Mandadas el 18/12 | ✅ |
| P-76 | Sonidos sin repetir | Paquete de sonido ampliado para el cliente nuevo (más de 255); sonido propio para cada hechizo y criatura que hoy repite, salvo casos puntuales | ✅ D-448 (desplegado d225c75) |
| P-77 | Administración | Panel de estado del servidor, botón "publicar" en los editores, editor de personajes guardados | ✅ D-449 (desplegado d225c75) |
| P-78 | Niveles 51 a 60 e inframundo 50–60 | Nivel máximo 60. Del 51 al 60 no se suben stats (vida, maná, golpe…); en cambio, contra alguien de menor nivel tenés un extra muy leve de daño y defensa por cada nivel de diferencia. Criaturas del inframundo escalonadas de 50 a 60 | ✅ D-450 (desplegado d225c75) |
| P-79 | Puertos y mercaderes mal configurados | Cartel y pirata de Orac como los demás; revisar en todos los mapas piratas con destinos equivocados y mercaderes con nombres erróneos | ✅ D-451 (desplegado d225c75) |
| P-80 | Propuesta de rangos de facción | Tabla de rangos, muertes de la facción enemiga, nivel y recompensas, para que el dueño la ajuste | ✅ 24/12: aplicada con las respuestas recomendadas (D-465): 10 rangos, méritos, recompensas y 24 objetos de facción con dibujo propio; desplegado (01adba7) |
| P-81 | Plan del modo Battlemap (PvP a nivel máximo) | Personajes aparte creados directo en nivel máximo con equipo de tienda; mapas de PvP donde matar da monedas para comprar equipo Sacro; estadísticas (quién mató más, rachas, ranking) y lo que haga falta. Primero el plan para revisar | 🔄 25/12: fases 1 a 5 programadas y probadas (P-124, P-125). Falta que el dueño lo active en el VPS (deploy/BATTLE.md) y lo pruebe con gente. |
| P-82 | Puerta cerrada con alguien parado en ella | No se puede cerrar una puerta si hay alguien en sus baldosas (en el VB6 sí, y el que quedaba adentro salía igual) | ✅ D-452 (desplegado d225c75) |
| P-83 | Tope de atributos en hechizos igual que en pociones | Celeridad, Fuerza y los de Paladín topean en el doble del valor base (como las pociones, máx. 35) | ✅ D-453 (desplegado d225c75) |
| P-84 | Paladín: Prevención del mal con defensa y resistencia | Sin agilidad; defensa +15 y resistencia mágica +10 mientras dura | ✅ D-453 (desplegado d225c75) |
| P-85 | Vendedor de caballos con túnicas y gorros | Eran casillas viejas de la tienda grande anterior en el cliente nuevo | ✅ C-208 (desplegado d225c75) |
| P-86 | Macros de pociones dejan de andar al terminarse la pila | Usar otra casilla con el mismo objeto sin reasignar el macro | ✅ C-209 (desplegado d225c75) |
| P-87 | ¿Báculo del mago contra dragones? | Hoy no hay: solo la Espada Matadragones. Propuesta: Báculo Matadragones (hechizos x1,5 contra dragones) | ⏸️ 24/12: no lo eligió; no se hace por ahora |
| P-88 | Textos de golpes, daño y hechizos con animación | Que aparezcan suave, subiendo desde abajo, en vez de aparecer de golpe (daño, golpes, palabras mágicas, avisos sobre la cabeza) | ✅ animación de textos, opción en Opciones (desplegado d225c75) |
| P-89 | Tiempo de parálisis sobre las criaturas | Mostrar sobre cada criatura paralizada o inmovilizada cuánto le queda | ✅ D-454 y casilla en Opciones → Jugabilidad (desplegado 24/12, 7104853) |
| P-90 | Chat y combate a la vez | Pestaña "Todo" que junte chat, combate y el resto en una sola vista (y que sea la de fábrica) | ✅ C-211: pestaña "Todo", la de fábrica (desplegado 24/12, 7104853) |
| P-91 | Demasiados mensajes en la consola | Revisar los mensajes repetitivos o innecesarios; agruparlos, acortarlos o dejar elegir cuáles ver | ✅ C-211: los repetidos se juntan "(x3)", y en Opciones → Consola se elige qué ver (desplegado 24/12, 7104853) |
| P-92 | Pociones, hechizos y golpes más rápidos | Pociones cada 0,25 s (antes 0,3); hechizos 1,4 → 1,3 s y golpes 1,5 → 1,4 s; el cliente nuevo con los mismos tiempos | ✅ D-457 (desplegado 24/12, 7104853) |
| P-93 | Tiempos distintos por clase | El dueño: "El mago creo que suele tener 1.025, dependiendo la clase y varían muy poco". Multiplicador leve por clase para golpe y hechizo (mago ~1,025), detrás de una opción `[compat]` | ✅ D-457: mago golpe 1,436 s y hechizo 1,268 s; se ajusta en `Balance.dat` `[MODVEL*]` (desplegado 24/12, 7104853) |
| P-94 | Escudo ancestral visto de espaldas | Mirando hacia arriba (de espaldas) el escudo se dibuja tapando la espalda; tiene que quedar detrás del cuerpo o al costado como los demás escudos | ✅ D-458 (desplegado 24/12, 7104853) |
| P-95 | Arcos y flechas que se ven como espada; íconos que no se entienden | Algunos arcos con dibujo nuevo (D-447 o los sets temáticos) muestran en el personaje la animación de una espada, y algunas flechas tienen ícono de espada. El Báculo Exorcista, la Ballesta Pesada y la Daga Arrojadiza tienen íconos que no se entienden. Revisar todos los arcos, ballestas, flechas y báculos con dibujo nuevo: ícono acorde y animación de arco o de báculo en la mano | ✅ (D-455) |
| P-96 | Carteles que se ven como un guantelete | En el mapa el cartel (ej. OBJ33 Sastrería, GrhIndex 530) se dibuja como un guantelete, y al leerlo la ventana muestra el guantelete encima de la tabla de madera. Pasó al convertir los carteles a ObjType 8 (D-451). Revisar qué gráfico usaba el original para cada cartel, que en el mapa se vea el cartel y que la ventana muestre solo la tabla (VGrande) con el texto | ✅ carteles visibles en D-455; la ventana, en C-211 (desplegado 24/12, 7104853) |
| P-97 | Ícono propio para la Daga Arrojadiza común | La común y la de newbies usan el ícono original (tres cuchillas en abanico), que no se entiende | ✅ D-456 (desplegado 24/12, 7104853) |
| P-98 | "Revisá pedidos y continuá avanzando" (24/12) | Terminar lo cortado (P-90 a P-94, P-96, opción de P-89), revisar los planes y listas de faltantes por cosas sin hacer y seguir con ellas | ✅ desplegado 24/12, 7104853 |
| P-99 | ¿Armas de dos manos sin escudo? | En los datos, arcos, ballestas, lanzas y la Espada Matadragones son "de dos manos", pero el servidor no lo aplica: se puede usar arco con escudo. En CoverAO V0.9 no se podía. Aplicarlo baja la defensa de cazadores y arqueros | ✅ 24/12 (89b5dd6, D-464): los escudos para dos manos defienden la mitad y evaden igual |
| P-100 | ¿Música para el juego? | El juego no tiene música: los archivos originales no vienen en el repositorio ni en el cliente V0.9. Se puede hacer con ElevenLabs (ciudad, campo, dungeon, combate); la música suele pedir un plan pago | ✅ 24/12: 23 pistas **aprobadas por el dueño** ("muy buenos"): una por ciudad (11), bosque, llanura, mar, desierto, nieve, fuertes, dungeon, catacumbas, inframundo, jefes, arena e inicio. Volumen muy por debajo de los efectos. C-214; desplegado (01adba7) |
| P-101 | Carteles en las entradas de los dungeons (M-50 del plan del mundo) | Un cartel en cada entrada con el nombre del lugar y el nivel recomendado, para que se entienda el progreso entre dungeons | ✅ desplegado 24/12, 786d8f4 |
| P-102 | Ciudades enemigas: nadie te atiende | 24/12, el dueño: "eso tiene que pasar entre todas las facciones, si estas en nix y sos caos, no podes usar los mercaderes de ahi ni curas ni veterinario". Comerciantes, sacerdotes y veterinario de una ciudad de facción no atienden a sus enemigos | ✅ 24/12 (89b5dd6, D-463) |
| P-103 | Pasajes sólo a ciudades propias o neutrales | 24/12: "si sos imperial solo podes viajar a ciudades imperiales o neutrales", y Orac sólo para el Caos. Vale para todas las facciones, al comprar, al viajar en el momento y al usar el pasaje | ✅ 24/12 (89b5dd6, D-463) |
| P-106 | El mago de nivel 50 desbloquea un solo objeto | Revisar qué se desbloquea en cada nivel, clase por clase y raza por raza (altos y bajos), y completar los huecos con armas, ropa, gorros y escudos nuevos con dibujo propio | ✅ 24/12: set Astral de nivel 50 (12 piezas con dibujo propio) y 5 nudillos nuevos (niveles 19, 31, 38, 44 y 50); el Mago pasa de 1 a 3 mejoras en el 50 (D-500). Ninguna clase de pelea tiene más de 6 niveles seguidos sin mejora antes del 40. (desplegado 29ca340) |
| P-107 | Probar todas las clases y razas, solas y en conjunto | Pruebas de equipo, hechizos y peleas de todas las combinaciones: clase contra clase, contra criaturas y en grupo; corregir lo que salga raro | ✅ 24/12: 12 clases × 6 razas vestidas y lanzando sus hechizos, 900 peleas de 3 contra 3 y caza contra criaturas (MATRIZ-COMBATE.md). Corregido: arma inicial sin equipar, nudillos del Gladiador, nudillos que se perdían al reconectar, pergaminos imposibles de usar y ataques que iban contra uno mismo o un fantasma (D-501 a D-503). (desplegado 29ca340) |
| P-108 | Seguir con lo que falte | "Continua con cosas que falten, test, creacion de armas, revisiones" | ✅ 25/12: lo que estaba anotado quedó hecho en P-120 a P-123 (Ladrón, oro de las clases sin magia, mascotas, Hechicero de Fuego) |
| P-109 | Anillos, orbes y pendientes: que se consigan a su nivel y que hagan algo | Encontrado en la revisión (P-108): 23 anillos, pendientes, orbes y botas con efecto. Corrección: no era que nadie los soltaba (eso anoté primero y estaba mal), sino que casi todos caían sólo de criaturas de nivel 40 a 60, los de skill subían la skill equivocada y diez no hacían nada | ✅ 24/12: caen de criaturas de su nivel (1 a 4 %), cada uno sube la skill de su nombre y los diez que no hacían nada andan: regeneración, maná, veneno, fuego, parálisis, sombras, inhibición, defensa mágica, experto y sortija (D-505). (desplegado 1a4c76b) |
| P-110 | Velocidad para subir de nivel | Medido el 24/12: cazando sin parar, del 1 al 50 son entre 1,7 y 7 horas según la clase, y del 1 al 20 minutos; el dueño pidió progreso lento. Ya se puede cambiar con un número en `Server.ini` (D-504); las criaturas del inframundo además dan poca experiencia para lo que cuestan | ✅ 25/12 (D-506): curva propia por nivel. Cazando sin parar, del 1 al 50 pasó de 2–7 h a 36–83 h según la clase (Ladrón 138); del 50 al 60, 18–51 h más. Se acelera o frena con `MultiplicadorExperiencia` de `Server.ini` o nivel por nivel en `Niveles.dat` |
| P-112 | Oro rápido con progreso lento | "se debe subir oro rápido, no excesivamente necesario sino con el equilibrio justo que consideres, debido a que acortamos los tramos entre equipamientos y hechizos": que lo que se gana cazando en cada nivel alcance para el equipo, los hechizos y las pociones de ese nivel, sin que sobre de más | ✅ 25/12 (D-506): el oro que deja cazar alcanza para el equipo, los hechizos y las pociones de cada nivel; un mago gasta cerca del 60 % y el resto es para el Sacro. Los que no usan hechizos juntan de más. Se cambia con `MultiplicadorOro` |
| P-111 | Tres escudos de nivel 45 que nadie da | Encontrado en la revisión (P-108): Escudo Legendario, Escudo del Caballero y Escudo CoverAO existen pero no se consiguen. Idea: que los tiren los dragones más fuertes (hoy tiran casi sólo pociones), con dibujo propio y precio de venta normal (hoy valen 60 millones) | ✅ 25/12 (D-507): los tiran los dragones más fuertes, en tres escalones (45, 47 y 50), con ícono propio y precio normal. |
| P-118 | Todos los niveles más lentos, y la misma experiencia para todos | 25/12: "La velocidad de nivel tiene que ser en cantidad de experiencia igual en todas las razas y clases, del lvl 1 al 20 está muy rápido, la idea es que la gente se enganche y cueste progresar, tener usuarios que tengan un motivo para seguir jugando". Después agregó: "E incluso el resto de los niveles también está muy rápido" | ✅ 25/12 (d73cce7). Del 1 al 20 unas 25 h de caza sin parar (eran 4,5), al 30 56 h, al 40 97 h, al 50 150 h y otras 60 hasta el 60. La tabla de experiencia es una sola para todas las clases y razas (D-508) |
| P-119 | Pelea en niveles bajos | 25/12, idea del dueño para más tarde: "Nuestro gran desafío es como hacer que los usuarios se enganchen a cortos niveles donde es solo subir nivel, pero yo pensaba diseñar más tarde una forma en la cual ya haya pelea nivel bajo y se pueda progresar" | ⏸️ 25/12: "Sí, armá la propuesta de pelea en niveles bajos". Propuesta lista en `docs-migracion/PROPUESTA-PVP-BAJO.md`: arena de reclutas igualada (niveles 5 a 24), protección afuera y 12 preguntas con opción recomendada. 26/12: el dueño aclara que la idea no son los duelos: la arena queda para después de P-126 |
| P-120 | Balance del Mundo: el Ladrón caza muy lento | 25/12: "Con ambos, anda haciendo en orden, como te quede más comodo" (balance del Mundo y fase 4 del Battle). Medir por qué tarda unas 3 veces más que el resto y emparejarlo sin que gane más peleas entre jugadores | ✅ 25/12: desplegado (01567a8). Contra criaturas, cada clase pega distinto y de 1 a 50 todas tardan entre 133 y 149 horas; entre jugadores no cambió nada |
| P-121 | Balance del Mundo: a las clases sin magia les sobra oro | Medir cuánto juntan y en qué lo pueden gastar; darles en qué usarlo o emparejar | ✅ 25/12: desplegado (01567a8). Maestro de Caza en cuatro ciudades: diez manuales, de 15.000 a 9.000.000 de oro, +2 % de daño contra criaturas cada uno |
| P-122 | Balance del Mundo: nivel de las mascotas con la curva lenta | Que la mascota acompañe al nivel del dueño ahora que se sube más lento | ✅ 25/12: desplegado (01567a8). Suben cinco veces más lento y nunca pasan el nivel del dueño |
| P-123 | Balance del Mundo: Hechicero de Fuego | Da 25.000 de experiencia y sus hermanos 92.000 | ✅ 25/12: desplegado (01567a8). Da lo mismo que los otros hechiceros |
| P-124 | Battle, fase 4 | Temporadas con cierre automático y premios, títulos y colores de nombre, captura la bandera y rey de la colina con horario, y reporte de balance por clase (PLAN-BATTLEMAP 4.1 a 4.4) | ✅ 25/12: temporadas, títulos, colores, cambio de nombre, eventos (bandera y colina) y reporte de balance por clase (D-515 a D-518) |
| P-125 | Battle, fase 5 | 25/12: "Seguí con la fase 5". Guerra de bandos semanal (5.1), torneos con inscripción en monedas (5.2), clanes del battle (5.3) y auras o estandartes de los tres mejores (5.4) | ✅ 25/12: torneos (D-519), auras de los mejores (D-520), guerra de bandos (D-521) y clanes (D-522), desplegado 14199db |
| P-126 | Parálisis e inmovilizar desde niveles bajos | 26/12: "La idea no es los due[l]os, sino por ejemplo entrar en un dungeon donde es neutral a level 5, aparece un lvl 25 y lo paraliza y se acabó, como podemos hacer con el paralizar e inmovilizar para que se use desde temprano o de que formas?" | ✅ 26/12: relevado y propuesto en la parte A de `docs-migracion/PROPUESTA-PVP-BAJO.md` (6 preguntas con opción recomendada). Un 25 mata a un 5 en 1 s aun sin paralizarlo, así que se propone: límite de 5 niveles para atacar hasta el 24, hechizos cortos y boleadoras desde el 5, duración por diferencia de nivel, pausa entre parálisis, poción a la venta y experiencia por matar. **Aprobado 26/12** ("me gustó bastante el sistema") con cambios: (a) "Si son nivel menor a 25 que exista un remover parálisis en poción para clases guerreras"; (b) "el remover parálisis debería aparecer en nivel 5 también de otra forma"; (c) "El paralizar hoy en día se utiliza para npc únicamente, por eso se puede superponer, para usuarios se usa inmovilizar". Hecho 26/12 (D-523), desplegado (2823e3e) |
| P-127 | Chat de voz por cercanía | 26/12: "Se puede planificar un chat de voz por cercania? Que costo tendría? Arruinaría mucho los fps? Que sea configurable x tiles para que te escuchen y volumen." | ✅ 26/12: hecho en P-144. Plan en `docs-migracion/PLAN-VOZ.md` (≈45 GB por mes con 50 jugadores, 2 a 6 % de un núcleo en la PC), con las respuestas recomendadas |
| P-128 | Diseño de las ventanas de Estadísticas y Crear personaje | 26/12: "Hay modals que los diseños son feos, no me refiero quizás a la distribución, no tanto ya, sino los diseños. Tanto el de estadísticas como el de crear personaje no me gustan." | ✅ 26/12 (C-236, 9434a02): las dos ventanas con madera, marcos dorados y letra legible, con la misma distribución |
| P-129 | Habilidades recomendadas al crear personaje | 26/12: "En crear personaje debería decir según clase y raza las habilidades recomendadas para mejorar." | ✅ 26/12 (C-236, 9434a02): rombo dorado en las recomendadas para la clase y la raza, el motivo al pasar el mouse y el botón "Repartir por mí". También en Estadísticas |
| P-130 | Progresión de los dungeons | 26/12: "Cómo viene el tema dungeons, hay dungeons nuevos a medida que pasas niveles? Están bien establecidos y equilibrados los niveles en dungeons." | ✅ 26/12 (D-526, c785c29): tabla por nivel en `docs-migracion/DUNGEONS.md`. Dos dungeons nuevos de tres pisos, Cripta de los Olvidados (37 a 45) y Cavernas del Coloso (38 a 48), cada uno con su jefe; el Fuerte Krip-Bhûrz (47) poblado con demonios; Fóltherg y Veriil corregidos; carteles con el nivel en las entradas |
| P-131 | Dificultad de los jefes | 26/12: "Calculaste dificultades para derrotar jefes? Por ejemplo siempre se equipa una clase guerrera, 1 clérigo o 2 clérigos o que curen varios para tanquear el jefe." | ✅ 26/12 (D-524): simulado grupo por grupo, tabla en `docs-migracion/JEFES.md`. Nadie le gana solo a un jefe; hacen falta grupos de 3, 5 u 8. Atacan al que más daño les hizo (el guerrero los retiene), los golpes de los dragones ya no matan de uno, el oro se reparte y la recompensa sigue al tamaño del grupo |
| P-132 | Amuletos y anillos contra jefes | 26/12: "Algunos amuletos o anillos no hacen efectos contra jefes para no hacerlos tan fácil." | ✅ 26/12 (D-524): contra los jefes no sirven las orbes que paralizan, envenenan o frenan hechizos ni la invisibilidad, y el objeto lo dice |
| P-133 | Las boleadoras parecen espadas | 26/12: "Las boleadoras parecen espadas, está mal." | ✅ 26/12 (D-525): los dos dibujos rehechos, tres bolas colgando de sogas trenzadas |
| P-134 | Los dungeons en el mapa: un mapa, no una lista | 26/12: "Los mapas de dungeons son una lista. Debería ser un mapa." | ✅ 26/12 (C-235, 9434a02): cada dungeon dibujado con sus pisos unidos y ordenados por nivel; las entradas se marcan en el mapa de la superficie |
| P-135 | Que los límites de los jefes no dejen botín inalcanzable | 26/12: "Acordate que algunos dungeons con jefes importantes no podes limitarnos porque sino no se podría conseguir lo que droppean, ya fuera una gema o lo que se. Lo tuviste en cuenta?" | ✅ 26/12: revisados los 11 jefes: ninguno pide nivel ni facción. Se corrige: la Gema Lunar (para fundar clan) no la tiraba nadie y ahora sale de los jefes; Pendiente del Sacrificio y Escudo Legendario también del Rey Dragón que pide 5; el Caos tiene entrada propia al Umbral Negro (único lugar del Anillo de Invisibilidad) (D-527, 5376926) |
| P-136 | Porcentajes de experiencia y oro de hoy | 26/12: "Que porcentajes de xp y oro tiene hoy el servidor?" | ✅ 26/12: experiencia ×10 (200 en el original) y oro ×3 (40 en el original), con curva propia: unas 150 h de caza hasta el 50 (`Server.ini`, D-506) |
| P-137 | Qué jefes sueltan las gemas y drop global muy bajo | 26/12: "Que jefes sueltan las gemas? Normalmente hay drops globales en los que aparecen las gemas pero son extremadamente bajos." | ✅ 26/12: drop global hecho (una gema cada 1.000 criaturas de nivel 50, menos en las débiles) y la Lunar de los jefes baja a 2–20 % (D-528, 97e4fef) |
| P-138 | Fundar clan más caro | 26/12: "Las gemas siguen funcionando para fundar clan? Cuántas se requieren? Si es solo la Lunar es muy fácil se me hace, hay que requerirle un par más y dinero" | ✅ 26/12: 4 gemas (Lunar, Naranja, Dorada y Gris, como CoverAO V0.9) y 5.000.000 de oro (D-528, 97e4fef). El nivel sigue en 25 |
| P-139 | Diseñar funciones de clan | 26/12: "me gustaría diseñar funciones de clan, bóveda de clan, depósito de oro del clan, roles de clan, las funciones que puede realizar cada uno." | ✅ 26/12: aprobado ("el diseño de clanes me gustó bastante, procede"). Programado y probado (D-530, C-237); desplegado el 26/12 (52cabb7) |
| P-140 | Gemas mucho más difíciles y Pendiente del Sacrificio global | 26/12: "Que opina de dificultar un poco más el drop de gemas, me pareció bastante siendo drop global"; "Pensa que a 1 de cada 60 jugadores subiendo a nivel 50 podría tocarle 1 gema en drop global, aprox. Quizás algún pendiente del sacrificio si, con un drop global de 1 de cada 2000 bichos que mates o algo así"; "Es que tiene que ser algo muy afortunado, no una estadística tan probable" | ✅ 26/12: gema global una cada 1.900.000 criaturas, Pendiente una cada 2.000, y cada jefe con su gema al 1–5 % (D-529, cc090e5) |
| P-141 | Pendiente del Sacrificio 1 cada 10.000 | 26/12: "1 casa 10.000 está bien" | ✅ hecho (D-530); desplegado el 26/12 (52cabb7) |
| P-142 | Mercader de clanes | 26/12: "Seguro haya que colocar un mercader que sea el de clanes y donde se acceda a todo" | ✅ Maestre de Clanes en 13 ciudades, al lado del banquero: abre la ventana con todo (D-530); desplegado el 26/12 (52cabb7) |
| P-143 | Lugar de reunión del clan | 26/12: "También me interesa buscar un método de tener una sección donde se reuna el clan" | ✅ sede: un salón privado por clan, con Maestre, banquero y subastador; se entra desde el Maestre (D-530); desplegado el 26/12 (52cabb7) |
| P-144 | Chat de voz por cercanía | 26/12: "procede de momento con el chat de voz, vamos a mejorar el servidor si se requiere después" | ✅ desplegado el 26/12 (cf471c9; D-531, C-238). Para que se oiga, el dueño tiene que abrir el puerto UDP una vez con `instalar-voz.sh` (`server-rs/deploy/VOZ.md`) |
| P-145 | Canal de voz de clan | 26/12: "Agrega la voz, después no sé si le queda algo" (respuesta a si agregaba un canal de voz para el clan sin importar la distancia) Hecho: B le habla al clan y G al grupo, en cualquier mapa (D-534, C-240). | ✅ |
| P-146 | Unificar los chats | 26/12: "Probá los chats faccionarios, chat de clan, unifica todo, pon un selector si es necesario" Hecho: selector de canal, Tab para cambiar y 7 solapas; probados clan y facción con el cliente (C-239). | ✅ |
| P-147 | Revisar que todos los dungeons estén nivelados | 26/12: "Revisa todos los [dungeons] que estén nivelados, creo que ya los revisamos, pero no sé. Tema jefes y los drops, oro, experiencia." Hecho: criaturas, 9 pisos de dungeon, jefes y drops nivelados (D-533). | ✅ |
| P-148 | Experiencia mucho más lenta, medida en horas | 26/12: "Creo que todavía está muy por encima de lo que busco, la experiencia, la curva de progreso. Así que debería ser menos y probar cuántas horas requeriría subir de nivel" Hecho: unas 250 horas de caza seguida hasta el 50; eran 136 (D-532). 26/12: "Está bien creo, déjame investigarlo y te digo": queda así hasta que el dueño avise. | ✅ |
| P-149 | En grupo más fácil, pero no más rápido | 26/12: "muchas veces se sube de nivel en grupos de 5, 4 o 5, que son los límites máximos de grupo, y se hace más fácil, que es la idea, que sea más fácil en grupo, pero que no se haga más rápido" Hecho: un grupo empata con ir solo en el mejor nivel y va más lento en los demás (D-532). | ✅ |
| P-150 | Movimiento de las criaturas en pelea | 26/12: "Y que opinas de hacer un sistema de movimiento de los npc para cuando vas a matarlo? Que algunos tiren más de un hechizo, se remuevan parálisis, quizás los jefes algun envenenamiento o ceguera zonal". Propuesta: los que tiran de lejos guardan distancia, los de cuerpo a cuerpo rodean, las manadas se avisan y algunos huyen con poca vida. | ⏸️ |
| P-151 | Criaturas con más de un hechizo | Mismo mensaje. Propuesta: desde nivel 20, según el nivel; algunas curan a otras. | ⏸️ |
| P-152 | Criaturas que se quitan la parálisis | Mismo mensaje. Propuesta: sólo algunas de nivel 30 o más, con aviso; volver a medir las horas por clase, porque los magos cazan paralizando. | ⏸️ |
| P-153 | Jefes con veneno o ceguera por zona | Mismo mensaje. Propuesta: el piso se marca antes para poder salir, un ataque propio por jefe y fases según la vida. Primero de los cuatro. | ⏸️ |
| P-154 | Detalles del mapa de dungeons y salto de Dungeon Cristal | Encontrado el 26/12 al revisarlo: "Salida" y "Compañero de grupo" son dos verdes casi iguales, los nombres largos de jefe salen cortados, y Cristal pasa de 39 a 60 entre el segundo y el tercer piso. | ⏸️ |
| P-113 | Battle, fase 3 | 25/12: "Seguí con la fase 3": cola con emparejamiento por puntaje, arenas 1 contra 1 y 2 contra 2 al mejor de 3, y equipos de 4 a 8 con marcador (PLAN-BATTLEMAP 3.1 a 3.3) | ✅ 25/12 (versión 078124e; D-510, C-228): arenas de 1 y de 2 con Elo, equipos de 4 a 8, marcador, ranking y guía. Probada con dos clientes reales la arena de 1; la de 2 y los equipos, sólo con pruebas automáticas |
| P-114 | Inframundo para nivel 50 a 60 | 25/12: "La idea mía era dejar el Inframundo para lvl 50-60". Revisar que sus criaturas, jefes, carteles y lo que tiran sean de ese rango y que sea donde conviene cazar del 50 al 60 | ✅ 25/12 (versión 292386f). Las criaturas ya van de 50 a 60 por zonas y tiran equipo de nivel 38 a 46; jefe nuevo en Umbral Negro; la Medusa (nivel 35) daba tanta experiencia que convenía más que el inframundo: bajada un 25 %. Solo rinde a las clases que aguantan; a las de magia les conviene ir en grupo (D-509) |
| P-115 | Equipo y armas en lo que tiran los jefes y criaturas | 25/12: "que repartas progresivamente algunos ítems en drops de BOSS u otras criaturas, algunos ítems de equipación y armas, no los más complicados, pero según el nivel del dungeon algunos que estén acuerdo a eso" | ✅ 25/12 (versión 292386f). Unas 80 criaturas tiran equipo de su nivel (1 a 3 %) y los jefes entre 6 y 10 %; los jefes ahora vuelven solos cada 20 a 90 minutos y se avisa. Sacro IV, Abisal y Astral no los tira nadie. Detalle: docs-migracion/ACCESORIOS-Y-BOTIN.md (D-509) |
| P-116 | Repaso de colgantes, anillos, pendientes y orbes | 25/12: "No sé cómo venimos con temas colgantes, anillos, pendientes, orbes para mejoras de estadísticas": revisar todos, qué hacen, de quién caen y si faltan | ✅ 25/12 (versión 292386f). Había 25 accesorios y casi todos hasta nivel 30; se sumaron 14 de nivel 35 a 55 (vida, maná, defensa, golpe, daño de hechizos y resistencia mágica) con ícono propio. Se arregló que cualquier anillo hacía paralizar y robar al golpear (D-509) |
| P-117 | Anillo de invisibilidad | 25/12: lo tira el Señor de la Oscuridad; con el anillo puesto, si te hacés invisible no volvés a ser visible hasta que lances un hechizo, pegues o trabajes. "hay que contemplar pros y contras y lo que conviene, teniendo en cuenta las distintas invisibilidades y el ocultar" | ✅ 25/12 (versión 292386f). Lo tira sólo el Señor de la Oscuridad (jefe nuevo, Umbral Negro, 5 %). Pros y contras en docs-migracion/ACCESORIOS-Y-BOTIN.md (D-509) |
| P-105 | Armaduras pesadas de 2.ª jerarquía (Armada y Milicia) con pedazos sueltos | De costado y de espaldas se veían trozos de la capa y las botas del cuadro de al lado, también en los guardias imperiales. Encontrado al armar el equipo de facción. | ✅ 24/12: corregido (D-466); desplegado (01adba7) |
| P-104 | Sonido de navegación | Muy invasivo y muy largo; al bajar de la barca seguía sonando un rato. Hacerlo suave y corto, y que se corte al bajar | ✅ 24/12: hecho (C-215); desplegado (01adba7) |
| P-75 | ¿Precargar todos los mapas al iniciar? | Respondido: los mapas ya están en la PC del jugador; se cargan del disco al cambiar de mapa | ✅ |

## Mundo

| # | Pedido | Tareas | Estado |
|---|---|---|---|
| P-50 | Inframundo todo de nivel 50–55 | Pasa a 50–60 (ver P-78) | ✅ D-450 (desplegado d225c75) |
| P-51 | Cartel y pirata del puerto de Orac | Igual que los otros puertos (ver P-79) | ✅ D-451 (desplegado d225c75) |

## Otros

| # | Pedido | Tareas | Estado |
|---|---|---|---|
| P-60 | Cliente para Ubuntu y versión web | Lo dejamos para otro día | ⏸️ |
| P-61 | Administración: backup diario fuera del VPS, panel de estado, botón "publicar" en el editor, editor de personajes | ✅ panel, publicar y editor de personajes (P-77); el backup fuera del VPS queda para más adelante (X-06) |

## Decisiones pendientes del dueño

| # | Decisión | Opciones / qué hace falta | Estado |
|---|---|---|---|
| X-01 | Rangos de facción (P-42) | Decidido el 24/12: aplicar lo recomendado de la propuesta (P-80) | ✅ decidido |
| X-02 | Inframundo (P-50) | Decidido el 18/12: inframundo de 50 a 60, con niveles 51–60 sin mejoras de stats (P-78) | ✅ decidido |
| X-03 | Sonidos ampliados | Decidido el 18/12: sí. Ningún sonido repetido salvo casos puntuales (P-76) | ✅ decidido |
| X-04 | Árboles tapan nombres | Decidido el 18/12: sí, también árboles (como está) | ✅ decidido |
| X-05 | Puerto de Orac (P-51) | Decidido el 18/12: igual que los otros puertos; revisar todos los piratas y mercaderes (P-79) | ✅ decidido |
| X-06 | Administración (P-61) | Decidido el 18/12: backup más adelante; ahora panel de estado, botón "publicar" del editor y editor de personajes (P-77) | ✅ decidido |
| X-07 | Hechizos de Paladín 90/91 (P-43) | Decidido el 18/12: venderlos en Hechizos de Paladín | ✅ decidido |
| X-08 | Cliente Ubuntu y web (P-60) | Pospuesto por el dueño | ⏸️ |
| X-09 | Trabajadores con casco y arma | Decidido el 18/12: no, como en el original | ✅ |
| X-10 | Battlemap (P-81) | Decidido el 24/12: arrancar con las respuestas recomendadas, fase 1 primero | ✅ decidido |
| X-11 | Armas de dos manos (P-99) | Decidido el 24/12: sólo con escudos para dos manos (evaden igual, defienden mucho menos) | ✅ decidido |
| X-12 | Orac y ciudades enemigas (P-102, P-103) | Decidido el 24/12: ninguna ciudad atiende a sus enemigos y los piratas sólo llevan a ciudades propias o neutrales | ✅ decidido |
| X-13 | Báculo Matadragones (P-87) | 24/12: no por ahora | ⏸️ |
| X-14 | Música (P-100) | Decidido el 24/12: probar una pista de ciudad | ✅ decidido |
