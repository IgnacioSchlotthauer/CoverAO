# LegionAO — cliente nuevo: guía para jugadores

El cliente nuevo reemplaza al `Cover AO.exe` de siempre. Usa los mismos gráficos, mapas y sonidos,
pero funciona en Windows actuales sin instalar nada raro (no necesita DirectX 8 ni los `.ocx`),
se puede agrandar la ventana o jugar en pantalla completa, y se actualiza solo.

## Instalar

1. Bajá el ZIP del juego y descomprimilo en una carpeta tuya (por ejemplo `Documentos\LegionAO`).
   No hace falta instalar nada más.
2. Abrí `LegionAO.exe` (`CoverAO.exe` si lo bajaste antes del 27/12/2026: es el mismo).
3. La primera vez se crea el archivo `coverao.toml` con tus opciones, al lado del `.exe`.
4. Se abre el lanzador: muestra las novedades y abajo qué está bajando. Cuando dice *El juego está al
   día*, tocá **Jugar** (o Enter). Con *Entrar solo si está al día* se saltea ese paso la próxima vez.
   Desde ahí también se crea la cuenta y se reparan los archivos. Si el servidor no responde, deja
   entrar igual con la versión que tengas.

Si Windows muestra "Windows protegió su PC", tocá **Más información → Ejecutar de todas formas**
(pasa con cualquier programa nuevo que no está firmado por una empresa).

### Actualizaciones

Cada vez que abrís el juego busca si hay una versión nueva y, si la hay, la baja e instala sola
(vas a ver una barra de progreso). Si el juego se tiene que reiniciar, lo hace solo. Si no hay
internet o el servidor no responde, podés jugar igual con la versión que tenés.

## Entrar a jugar

- **Conectar**: escribí tu cuenta y contraseña y tocá *Conectar* (o Enter; Tab pasa de un
  campo al otro). El ojito al lado de la contraseña la muestra u oculta. *Recordar cuenta*
  guarda el nombre (nunca la contraseña). Si algo sale mal (contraseña incorrecta, servidor
  apagado...) el aviso aparece en rojo arriba de las noticias. En la caja *Servidor* se ve si el
  servidor está **en línea** y cuánto tarda en responder (el ícono de arriba lo vuelve a
  comprobar).
- **¿No tenés cuenta?**: completá nombre, contraseña (dos veces), correo, pregunta y respuesta
  secreta. Al terminar aparece "La cuenta ha sido creada con exito." y ya podés entrar.
- **Tus personajes**: hacé clic en uno y *Conectar* (o doble clic). *Crear personaje* abre la
  pantalla de creación: nombre (sólo letras y espacios), clase, género, raza, cabeza (la primera es la
  de tu clase; con las flechas están las demás de tu raza), y repartí
  los puntos de atributos y los 10 puntos de skills con las flechitas. Los modificadores de cada
  raza son los del servidor (`Balance.dat`; llegan con las actualizaciones).
- **Borrar un personaje**: en la pantalla de tus personajes elegí uno y tocá *Borrar*. Hay que
  escribir el nombre del personaje y la contraseña de la cuenta. No puede estar en un clan. Se
  guarda una copia: si te equivocaste, pedíselo a un administrador.
- **¿Olvidaste la contraseña?**: en la pantalla de conectar tocá *¿Olvidaste la contraseña?*,
  escribí el nombre de la cuenta y *Ver mi pregunta*: aparece la pregunta secreta que elegiste al
  crearla. Contestala, escribí la contraseña nueva dos veces y *Cambiar la contraseña*. Después de
  5 intentos fallidos hay que esperar 15 minutos. Si tu cuenta no tiene respuesta guardada,
  hablá con un GM.
- Al salir de la pantalla de tus personajes la contraseña se borra del campo (*Recordar cuenta*
  sólo guarda el nombre).
- **Servidor**: en la pantalla de conectar está la dirección y el puerto. *Por defecto* vuelve al
  servidor oficial (`153.76.114.208`, puerto `7666`).

## Cómo se ve

Por defecto el juego se ve **como el Cover AO de siempre**: la misma pantalla principal, el mismo
inventario, las mismas barras, la misma consola y las mismas ventanas de comercio, bóveda y mapa.
Las demás ventanas (estadísticas, clanes, herrero, carpintero, comercio entre usuarios,
cantidad) también son las del viejo. Si preferís la interfaz nueva: Opciones (F5) → sacá *Interfaz clásica* (o poné
`interfaz = "nueva"` en la sección `[juego]` del `coverao.toml`).

**Clásico mejorado** (lo que viene puesto): el mismo dibujo, los mismos lugares y colores, pero
nítido. Las imágenes se reescalan con buena calidad al tamaño de tu pantalla (no se ven borrosas
al agrandar la ventana ni en pantalla completa), los textos usan una letra en negrita con sombra
y cada número queda dentro de su recuadro (el oro, la vida, el nivel...), las barras tienen borde
limpio y un degradé suave, y las ventanas que en el viejo eran grises de Windows (opciones,
herrero, clanes, party...) tienen el estilo medieval del juego. Si lo querés exactamente como el
viejo: Opciones → *Video* → **Clásico exacto (como el viejo)** (o `clasica_mejorada = false` en
la sección `[video]` del `coverao.toml`). En Windows con la escala en 125 % o 150 % el juego se
ve con los píxeles reales de la pantalla, sin estirarse.

**Qué hace cada objeto**: dejá el mouse sobre un objeto del inventario, de la bóveda, del
comerciante o de la grilla del herrero/carpintero y aparece su descripción: tipo, golpe o
defensa, qué hace, nivel mínimo, qué clases no lo pueden usar, valor o precio (o los materiales
para construirlo) y el texto del objeto.

## Teclas (las del cliente viejo; se cambian en Opciones → *Controles*)

| Acción | Tecla |
|---|---|
| Caminar | Flechas (y W A S D si activás *WASD también camina*) |
| Atacar | Control (un golpe por cada vez que la apretás) |
| Agarrar del piso | A (Q si usás WASD) |
| Tirar el objeto elegido | T |
| Usar el objeto elegido | U (o doble clic en el inventario) |
| Equipar el objeto elegido | E (o clic derecho en el inventario) |
| Modo combate | C |
| Seguro (no atacar ciudadanos) | * del teclado numérico |
| Seguro de resurrección | Fin |
| Meditar | F6 |
| Ocultarse / Robar / Domar | O / R / D (Z si usás WASD) |
| Hablar | Enter |
| Hablar al clan | Suprimir |
| Hablar por voz | V (mantener; con Mayús se grita y con Alt se susurra) |
| Hablar por voz al clan / al grupo | B / G (mantener) |
| Cambiar a quién le escribís | Tab, con el chat abierto |
| Mostrar nombres | N |
| Actualizar posición | L |
| Mostrar FPS | F4 |
| Opciones | F5 |
| Trabajar o parar, sin el mouse | F8 |
| Macros | F1 a F11 (ver abajo) |
| Captura de pantalla | F12 (se guarda en la carpeta `Capturas`) |
| Pantalla completa | Alt+Enter (o F11 si no le pusiste un macro) |
| Mensajes predefinidos | Alt+Mayús+1 … Alt+Mayús+0 (se escriben con `/MENSAJES`) |
| Música sí/no | M |

Si venías usando el cliente nuevo con WASD, al abrir esta versión tus teclas pasan solas a las del
viejo con *WASD también camina* activado, así seguís caminando igual.

### Macros (F1 a F11, o las teclas que elijas)

Abajo de la pantalla hay 11 cuadros, uno por tecla. Clic derecho en un cuadro (o clic en uno
vacío) abre *Asignar acción*: **Enviar comando** (por ejemplo `MEDITAR`), **Lanzar hechizo
elegido**, **Usar ítem elegido** o **Equipar ítem elegido** (toma el hechizo o el ítem que tengas
marcado en ese momento). Después, la tecla o un clic en el cuadro lo hace. Si una F no tiene
macro, hace lo de la tabla de arriba (F4, F5, F6, F8, F11). Cada cuadro muestra arriba su tecla
y, si pasás el mouse, qué hace.

La tecla de cada cuadro se cambia en Opciones (F5) → solapa **Macros**: una fila por macro con
su tecla (clic en la tecla y apretá la nueva), lo que hace y la casilla **Auto-usar**. Los botones
*Teclas F1 a F11* y *Teclas 1 a 0* ponen todas de una vez.

**Auto-usar (mantener apretado)**: con la casilla marcada (en la solapa Macros o en *Asignar
acción*), mientras mantengas apretada la tecla (o el botón del mouse sobre el cuadro) la acción
se repite sola. Viene marcada en los dos últimos cuadros (F10 y F11), y el cuadro dice "AUTO".
- **Usar ítem** (pociones, comida): unas 6 o 7 veces por segundo, lo más rápido que acepta el
  servidor, así nunca te rechaza un uso ni te saca por "modificación de intervalos".
- **Lanzar hechizo**: lo vuelve a lanzar cuando el anterior terminó, respetando el tiempo entre
  hechizos.
- **Enviar comando**: uno por segundo.
- **Equipar** no se repite.
Se corta al soltar, si se acaba el objeto, si morís o si abrís el chat o una ventana. El cuadro
se marca en verde mientras se está repitiendo.

**Trabajar y pegar con un clic (C-289)**: con la herramienta equipada, un clic en el agua, el árbol o
la mina y el personaje sigue solo hasta que camina, ataca o se queda sin energía. En modo combate, un
clic derecho sobre una criatura que está al lado le pega hasta que alguno se mueva. Las dos se apagan
en Opciones → Mouse. F8 empieza o corta el trabajo sin usar el mouse.

## En el juego

- **Hablar**: Enter, escribís y Enter. `-texto` grita, `\nombre texto` le habla en privado a un
  jugador, `;texto` es el susurro global. Los comandos empiezan con `/` y son los de siempre
  (`/SALIR`, `/MEDITAR`, `/COMERCIAR`, `/BOVEDA`, `/RESUCITAR`, `/ONLINE`, `/PARTY`, `/CMSG`,
  `/PMSG`, `/AYUDA`...). Con ↑ y ↓ repetís lo último que escribiste.
- **A quién le escribís**: el selector al lado del chat dice *Normal*, *Gritar*, *Global*, *Clan*, *Grupo* o
  *Facción*. Se cambia con un clic, o con Tab mientras escribís, y queda elegido. Lo que empieza con
  `-`, `\`, `;` o `/` va siempre a donde dice ese signo.
- **Consola**: arriba. En *Todo* se ve junto; *Chat / Combate / Global / Clan / Grupo / Facción* muestran una
  sola cosa. La ruedita del mouse la sube y la baja.
- **Mouse en el mapa**: clic izquierdo mira lo que hay (y elige a un NPC o jugador para comerciar,
  entrenar, etc.); doble clic habla/abre (puertas, carteles, NPCs). Con un hechizo o una
  herramienta elegidos, el clic apunta.
- **Panel de la derecha**: nombre, nivel y experiencia (pasá el mouse por la barra para ver los
  números), inventario o hechizos, vida, maná, energía, hambre, sed y oro. Clic en el oro para
  tirar monedas.
- **Hechizos**: elegí uno de la lista, *Lanzar* y hacé clic en el objetivo. *Info* muestra la
  descripción y las flechas lo cambian de lugar.
- **Inventario / Conjuros / Menú**: las tres pestañas del panel. En *Menú* están *Party*,
  *Estadísticas*, *Clanes* y *Opciones*.
- **Abajo a la derecha**: tu posición, los íconos de modo combate y seguro (clic para
  cambiarlos), fuerza y agilidad, y el minimapa: clic en el minimapa abre el **mapa del mundo**.
  Arriba de la vista, a la derecha, el ping.
- **Barra de atajos (teclas 1 a 0)**: abajo a la derecha de la vista hay 10 cuadros, en dos filas
  (1 a 5 arriba, 6 a 0 abajo). Arrastrá un objeto del
  inventario o un hechizo de la lista a un cuadro (o elegilo y apretá Shift + número) y después
  la tecla lo usa: las pociones se toman, armas, armaduras, escudos, cascos, anillos y flechas se
  equipan, y los hechizos se preparan para lanzar. Clic derecho en un cuadro lo vacía. Se guardan
  por personaje en `coverao.toml`. Opciones → *Jugabilidad* → *Barra de atajos* la oculta.
- **Herrería, carpintería, alquimia y sastrería**: la ventana tiene dos cuadros como el
  inventario. A la izquierda, lo que podés construir (un casillero por objeto; pasá el mouse para
  ver el nombre y qué es; la ruedita baja la lista). Elegí uno con un clic (doble clic fabrica
  uno) y a la derecha aparecen los materiales que cuesta, cada uno con su ícono y la cantidad:
  **en blanco** si la tenés en el inventario, **en rojo** si no te alcanza (pasá el mouse para
  ver cuántos tenés y cuántos faltan). Por ahora cuenta sólo el inventario, no la bóveda.
- **Fabricar varios**: al lado de *Construir* hay un campo *Cant.*; los materiales de la
  derecha se muestran para esa cantidad. Con más de 1 el juego manda un pedido cada 0,9 s (el
  ritmo del macro de trabajo) y se ve "Fabricando X de N" arriba de la ventana. *Detener* lo
  corta; también se corta solo si te quedás sin materiales o sin energía, o si morís.
- **Colores de los nombres**: renegados en gris, imperiales (ciudadanos y Armada Real) en azul,
  milicianos y republicanos en naranja, Fuerzas del Caos en rojo y el staff en amarillo.
- **Cursores**: el guantelete del viejo para moverte; una mira celeste de precisión al lanzar un
  hechizo, una mira roja con arco y flechas, una mira dorada con la herramienta al trabajar
  (pescar, talar, minar, herrería, carpintería), y el guantelete con un globo sobre un NPC, con un
  brillo sobre un objeto del piso, con monedas al robar o con una huella al domar. Opciones →
  *Video* → *Cursor* vuelve a la flecha del sistema.
- **Doble clic en un objeto**: lo equipa y lo usa, como antes (así funcionan las runas). Si es un
  mapa, lo abre.
- **Morir**: quedás como fantasma; buscá un sacerdote, hacé clic sobre él y escribí `/RESUCITAR`.
- **Salir**: la X de arriba a la derecha: *Volver a la cuenta* (espera la cuenta regresiva del
  servidor y vuelve a tus personajes) o *Cerrar el juego*.
- **Comerciar / bóveda**: clic en el NPC y `/COMERCIAR` o `/BOVEDA` (o doble clic en él). Mientras
  la ventana está abierta no se camina, como antes. La bóveda muestra el oro depositado y se
  actualiza al depositar o retirar.

## Chat global, correo, retos y subastas

Sólo con este cliente (el viejo no tiene cómo mandarlos).

- **Chat global**: `/GLOBAL texto` le escribe a todo el servidor; sale en la pestaña *Global* de la
  consola. También con el selector en *Global*. Hay que
  ser nivel 5 y esperar 10 segundos entre mensajes, y no se repite el mismo mensaje.
- **Chat de tu ejército**: `/FMSG texto` (Armada Real, Legión Oscura o Milicia), o el
  selector en *Facción*.
- **Transferir oro**: hacé clic en un banquero y escribí `/TRANSFERIR nombre cantidad`. Pasa oro
  de tu cuenta del banco a la del otro personaje, aunque no esté conectado; el juego te pregunta
  antes de hacerlo y al otro le llega una carta del banco.
- **Correo**: hacé clic en un banquero y escribí `/CORREO` para abrir la ventana de correo (no te
  alejes más de 3 pasos mientras la usás). Arriba están tus cartas (`*` sin
  leer, `+` con algo adjunto): elegí una para leerla, *Guardar Item* retira el objeto y el oro que
  trae y *Borrar* la tira (primero hay que retirar lo adjunto). Abajo escribís una carta nueva:
  destinatario, mensaje y, si querés, un objeto del inventario con su cantidad y oro. Mandar una
  carta cuesta 1750 monedas; cada personaje guarda hasta 10. Llega aunque el otro no esté
  conectado y al entrar al juego te avisa si tenés cartas nuevas. Si el servidor rechaza la carta
  (por ejemplo, un objeto que no se puede mandar), el borrador queda para corregirlo. Lejos del banco, `/CORREO` sólo dice cuántas
  tenés.
- **Reto 1 contra 1**: `/RETAR nombre` (o `/RETAR nombre 5000` para apostar oro). El otro acepta
  escribiendo `/RETAR tunombre` antes de un minuto. Los dos tienen que estar en una ciudad (zona
  segura), vivos y con el oro de la apuesta encima. Van a la sala de duelos; el que gana se lleva
  todo y los dos vuelven a donde estaban (el que pierde, muerto pero sin perder nada). Salir del
  juego es rendirse; a los 5 minutos es empate y se devuelve la apuesta.
- **Subastas**: `/SUBASTA`, desde donde estés, o un clic derecho en un Subastador abre la casa de subastas: ahí se busca, se
  oferta y se compra. Para vender tenés que estar al lado del Subastador y ser nivel 10: elegís el objeto, el precio inicial, si
  querés un precio para comprarlo ya, y cuánto dura (6, 12, 24 o 48 horas). También podés elegir el objeto en el inventario y
  escribir `/SUBASTAR precio` (o `/SUBASTAR precio cantidad`), que lo publica por 12 horas. Publicar cuesta del 1 al 5 % del precio
  inicial según la duración, y de la venta se descuenta un 5 %. Cada oferta tiene que superar a la anterior en un 5 %; si te
  superan, tu oro vuelve por correo. Al terminar, el objeto le llega por correo al ganador y el oro al vendedor.
- **GMs**: `/MUTEGLOBAL nombre minutos` silencia a alguien del global y de `/FMSG` (0 minutos lo
  vuelve a habilitar) y `/ACTIVARGLOBAL` prende o apaga el global. `/MUTEVOZ nombre minutos` hace lo mismo con la voz.

## Chat de voz

Mantené **V** y hablá: te oyen los que están cerca, más fuerte cuanto más cerca. Con Mayús+V te oyen
de más lejos y con Alt+V sólo los de al lado. Con **B** le hablás a tu clan y con **G** a tu grupo, estén
donde estén: ellos ven tu nombre abajo a la izquierda y los que tenés al lado no te oyen. En *Opciones → Voz* elegís el micrófono y los volúmenes,
y con *Probar el micrófono* te escuchás a vos mismo. `/VOZ` (o *Voz* en el menú de la pluma, arriba del
mapa) muestra quiénes hablaron, para bajarle el volumen o silenciar a cada uno. Más detalle:
[VOZ.md](VOZ.md).

## Misiones y torneos

Sólo con este cliente.

- **Misiones**: los gobernadores y capitanes de las ciudades (Markman en Ullathorpe, Aleroy en Nix,
  Namatuflê, Johnson...) tienen trabajos para vos. Hacé doble clic sobre ellos y se abre la ventana
  de misiones: a la izquierda las que te ofrecen, a la derecha qué hay que hacer, el premio y los
  requisitos (nivel, ejército, haber terminado otra antes). *Aceptar* la anota en tu diario (hasta 5
  a la vez). Mientras cazás, la consola te va diciendo cuántas te faltan ("Misión «Lobos»: Lobo
  3/10."). Cuando dice *¡Lista!*, volvé al NPC que te la dio (o al que diga "Se entrega a") y tocá
  *Entregar*: te da el oro, la experiencia y los objetos, y se lleva los objetos que pedía.
  *Abandonar* la borra del diario (perdés lo que llevabas). El botón *Misiones* (o *Quests* en la
  interfaz clásica) o `/QUEST` muestran tu diario desde cualquier lado. El avance se guarda en el
  personaje.
- **Torneos**: cuando se abre uno, sale en la consola ("Torneo> ..."): cupos, inscripción, premio y
  nivel. `/PARTICIPAR` te anota (paga la inscripción), `/SALIRTORNEO` te borra (antes de que empiece
  te devuelve el oro) y `/TORNEO` (o el botón *Torneo*/*Torneos*) dice cómo va. Son peleas 1 contra
  1 en la sala de duelos: cuando te toca, te avisa, a los 10 segundos te lleva curado a la sala y el
  que muere queda afuera (sin perder nada). Si a los 3 minutos nadie ganó, pasa el que tenga más
  vida. Tenés que estar conectado y vivo cuando te llaman; salir del juego es abandonar. El campeón
  se lleva el premio más todas las inscripciones. Cada 4 horas sin torneo se abre uno automático
  (nivel 15, 1.000 de inscripción, 25.000 de premio).
- **GMs**: `/TORNEO CREAR cupos [inscripción] [premio] [nivelmin] [nivelmax]`, `/TORNEO EMPEZAR`
  y `/TORNEO CANCELAR` (devuelve las inscripciones).

## Amigos y casamiento

Sólo con este cliente.

- **Amigos**: `/ADDAMIGO nombre` le pide amistad (tiene 2 minutos para aceptar con
  `/ADDAMIGO tunombre`, o desde la ventana). `/AMIGOS` (o el botón *Amigos*; en la interfaz
  clásica, en el menú del chat) abre la ventana: con ● los que están conectados, con el mapa y
  el nivel; *Susurrar*, *Quitar* y los pedidos para *Aceptar* o *Rechazar*. `/DELAMIGO nombre`
  lo quita de las dos listas. `/AMSG texto` les escribe a todos tus amigos conectados. Hasta 5
  amigos; cuando uno entra o sale del juego te avisa.
- **Casamiento**: los dos novios, vivos, uno al lado del otro y cerca de un sacerdote (el que
  resucita). Hacé clic en el sacerdote y escribí `/CASAR nombre`; al otro le aparece la pregunta
  (o escribe `/ACEPTO tunombre`). Se entera todo el servidor. Casados no se pueden atacar entre
  ellos y al hacer clic se ve "<Casado con ...>". `/DIVORCIO` desde cualquier lado.

## Mapa del mundo

Se abre con clic en el minimapa (o Opciones → *Mapa del juego*). Arriba hay pestañas:
- **Superficie** e **Inframundo**: los mapas del juego dibujados como el minimapa, con el nombre
  de cada ciudad (el cuadradito es el color de su facción: azul la Sagrada Orden, naranja la
  Milicia, rojo el Caos, claro las neutrales). El recuadro amarillo con *Estás acá* es donde
  estás y el punto rojo, vos. Pasá el mouse por un mapa para ver su nombre, cuántas criaturas
  tiene y el nivel aproximado; clic para ver la lista de sus criaturas (nombre y cuántas hay).
  Clic en una criatura abre su **ficha**: cómo es (su dibujo del juego), una tabla con vida,
  experiencia, oro, golpe, defensa, poder de ataque, evasión y si es hostil, y los objetos que
  suelta en casilleros como los del inventario (la cantidad arriba a la izquierda y el porcentaje
  de que caiga en la esquina de abajo; pasá el mouse para ver el nombre). *Volver* (o Escape)
  vuelve a la lista.
- **Dungeons**: todos los dungeons (también los que no están en la grilla del mundo), agrupados
  por nombre con sus pisos, del más fácil al más difícil. El nivel es una estimación hecha con la
  vida de sus criaturas. Clic en un piso para ver el mismo panel de criaturas y sus fichas.
- **Otros lugares**: mapas que no están en el mapa del mundo (pisos de ciudades, zonas
  especiales, eventos).
La pestaña donde estás tiene un cuadradito amarillo. Escape cierra.

Si estás en un grupo (party: `/CREARPARTY`, `/PARTY` clickeando al líder, `/ACCEPTPARTY nombre`),
tus compañeros aparecen como un punto verde en el minimapa (pasá el mouse para ver el nombre) y
con su nombre en el mapa del mundo; los que están en otra pestaña se listan arriba.

## Trabajar (pescar, talar, minar...)

Equipate la herramienta (caña o red de pesca, hacha de leñador, piquete de minero), usala (doble
clic o U) y aparece el cursor de trabajo: hacé clic en el agua, el árbol o el yacimiento, parado
al lado. Si falta algo el juego te dice qué (herramienta sin equipar, herramienta equivocada).
Con el martillo de herrero se hace clic en el yunque (armas, herramientas, armaduras, cascos y
escudos) y con el serrucho se abre la carpintería (arcos, flechas, cañas, barcas...); sólo se
listan las cosas que tu skill ya te deja fabricar.

- **Botánica**: con las **tijeras** equipadas, usalas y hacé clic en un árbol (fuera de las
  ciudades) para juntar **raíces**. Los druidas juntan más.
- **Alquimia**: equipate la **olla** y usala: se abre la ventana con las pociones que sabés
  preparar, los materiales (raíces) y la cantidad. Elegí una y **Construir**.
- **Sastrería**: lo mismo con el **costurero**: ropa hecha con pieles de lobo, oso pardo y oso
  polar (las tiran esas criaturas y las vende el Vendedor general).
- Las tijeras y la olla las vende el Alquimista; el costurero, el Vendedor general.
- **Dagas arrojadizas**: equipá la pila de dagas, usala (doble clic o U) y hacé clic en el
  blanco, como con el arco. Cada tiro gasta una daga y sube la skill Armas arrojadizas.

## Estadísticas

La ventana de siempre: atributos, reputación y skills. Si tenés puntos libres, las flechitas al
lado de cada skill suman o restan (se iluminan al pasar el mouse; con **Shift** van de a 10);
**Guardar** (se marca cuando hay skills repartidos) los asigna (cerrar sin guardar los descarta).

**Escape** cierra la ventana de arriba (la última que abriste o la última en la que hiciste clic;
un clic en una ventana la trae al frente), aunque tengas el cursor en uno de sus campos: con varias
abiertas, apretalo una vez por ventana. En el comercio, la bóveda y el comercio entre usuarios es
como tocar *Salir*. Mientras hay un cartel (consejo, pregunta, cantidad) las teclas no llegan al
juego; Enter acepta el consejo.

## Opciones (F5)

Una ventana con las secciones en una columna, a la izquierda (C-276):
- **Jugabilidad**: a la izquierda la *Interfaz* (interfaz clásica, nombres de los personajes,
  **nombre del mapa al entrar** —aparece arriba unos segundos al cambiar de mapa—, barra de
  atajos, mostrar FPS, consejo al entrar) y a la derecha lo *General* (preguntar la cantidad al
  tirar, recordar la cuenta, buscar actualizaciones, *Las flechas caminan* y *WASD también
  camina*); abajo los botones **Mapa del juego**, *Ayuda*, *Página web*, *Cambiar contraseña*, *Mensajes predefinidos* y *Ver un consejo*. Al
  pasar el mouse por "Los cambios se guardan al aceptar" se ven las carpetas del juego.
- **Cuenta**: cambiar la contraseña (actual, nueva y repetirla), el código por mail y la dirección
  y el puerto del servidor. La contraseña, sólo con un personaje en juego.
  ⚠ Por ahora el servidor guarda la contraseña nueva **en mayúsculas**: después de cambiarla
  entrá escribiéndola en mayúsculas (el juego te lo recuerda).
- **Sonido**: efectos y música, cada uno con su volumen; **Efecto de navegación** (el ruido del
  agua al andar en barco, como en el viejo) y *Probar un efecto* para oír el volumen elegido.
  Con los efectos prendidos suenan también la lluvia (distinta bajo techo) y las fogatas cercanas.
  Cada ciudad y cada tipo de zona tiene su música. En `Musica/pistas.txt` se cambia cuál suena en cada mapa.
- **Video**: *Clásico mejorado* o *Clásico exacto*, suavizado del mundo, pantalla completa,
  sincronización vertical, límite de FPS, el tamaño de la ventana y el cursor.
- **Controles**: qué hace cada clic del mouse y las teclas. Clic en una acción y apretá la tecla nueva (Escape cancela, Retroceso la borra). En
  rojo las que están repetidas. *Controles por defecto* vuelve a las del cliente viejo.
- **Macros**: la tecla y el *Auto-usar* de cada cuadro de macro (ver arriba); clic en la acción
  abre *Asignar acción* de ese macro.
- **Consola**: qué mensajes se muestran y el tamaño de la letra.
- **Voz**: a quiénes escuchás, los volúmenes y el micrófono.

Abajo, **Aceptar** guarda todo y **Cancelar** (o la X, o Escape) deja todo como estaba, también
el tamaño de la ventana si probaste otro.

Con la interfaz nueva es la misma ventana. La ventana se puede agrandar arrastrando el borde.

Todo se guarda en `coverao.toml`. Se puede editar con el Bloc de notas con el juego cerrado; si
algo queda mal escrito, el juego usa los valores por defecto para eso y sigue andando.

## Si algo falla

- **"No se encontraron los archivos del juego"**: el `.exe` tiene que estar en la carpeta del
  juego, junto a `Graficos`, `Init`, `Recursos` e `Interfaces`.
- **No conecta**: revisá en la pantalla de conectar que la dirección y el puerto sean los del
  servidor (*Por defecto*).
- **No se escucha nada**: revisá Opciones → Sonido. Si la PC no tiene salida de audio, el juego
  anda igual, sin sonido.
- **Para pedir ayuda**: mandá el archivo `coverao.log` que está al lado del `.exe`; ahí queda
  anotado lo que pasó.

## Compartir pantalla (Discord, Meet)

La pantalla completa es **sin bordes** de fábrica (Opciones (F5) → Video → *Completa sin bordes*):
una ventana sin marco del tamaño del monitor, así que la captura funciona y nunca se cambia la
resolución del monitor. Alt+Enter alterna entre ese modo y la ventana común. Si alguna vez elegiste
*Pantalla completa* y al compartirla los demás la ven congelada, volvé a *Completa sin bordes*.

## ¿Qué parche tengo?

En el lanzador y en la pantalla de conexión, abajo a la izquierda, dice `Cliente v… · Parche <fecha y código>`. Es la
versión que instaló el actualizador: sirve para saber si estás al día.
