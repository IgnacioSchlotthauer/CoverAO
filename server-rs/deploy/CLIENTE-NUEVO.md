# CoverAO — cliente nuevo: guía para jugadores

El cliente nuevo reemplaza al `Cover AO.exe` de siempre. Usa los mismos gráficos, mapas y sonidos,
pero funciona en Windows actuales sin instalar nada raro (no necesita DirectX 8 ni los `.ocx`),
se puede agrandar la ventana o jugar en pantalla completa, y se actualiza solo.

## Instalar

1. Bajá el ZIP del juego y descomprimilo en una carpeta tuya (por ejemplo `Documentos\CoverAO`).
   No hace falta instalar nada más.
2. Abrí `CoverAO.exe` (o `coverao.exe`).
3. La primera vez se crea el archivo `coverao.toml` con tus opciones, al lado del `.exe`.

Si Windows muestra "Windows protegió su PC", tocá **Más información → Ejecutar de todas formas**
(pasa con cualquier programa nuevo que no está firmado por una empresa).

### Actualizaciones

Cada vez que abrís el juego busca si hay una versión nueva y, si la hay, la baja e instala sola
(vas a ver una barra de progreso). Si el juego se tiene que reiniciar, lo hace solo. Si no hay
internet o el servidor no responde, podés jugar igual con la versión que tenés.

## Entrar a jugar

- **Conectar**: escribí tu cuenta y contraseña y tocá *Conectar* (o Enter). *Recordar cuenta*
  guarda el nombre (nunca la contraseña).
- **¿No tenés cuenta?**: completá nombre, contraseña (dos veces), correo, pregunta y respuesta
  secreta. Al terminar aparece "La cuenta ha sido creada con exito." y ya podés entrar.
- **Tus personajes**: hacé clic en uno y *Conectar* (o doble clic). *Crear personaje* abre la
  pantalla de creación: nombre (sólo letras y espacios), clase, género, raza, cabeza, y repartí
  los puntos de atributos y los 10 puntos de skills con las flechitas.
- **Servidor**: en la pantalla de conectar está la dirección y el puerto. *Por defecto* vuelve al
  servidor oficial (`153.76.114.208`, puerto `7666`).

## Teclas (se cambian en Opciones → Teclas)

| Acción | Tecla |
|---|---|
| Caminar | W A S D (y también las flechas) |
| Atacar | Control |
| Agarrar del piso | Q |
| Tirar el objeto elegido | T |
| Usar el objeto elegido | U (o doble clic en el inventario) |
| Equipar el objeto elegido | E (o clic derecho en el inventario) |
| Modo combate | C |
| Seguro (no atacar ciudadanos) | X |
| Seguro de resurrección | Fin |
| Meditar | F6 |
| Ocultarse / Robar / Domar | O / R / Z |
| Hablar | Enter |
| Hablar al clan | Suprimir |
| Mostrar nombres | N |
| Actualizar posición | L |
| Mostrar FPS | F4 |
| Opciones | F5 |
| Captura de pantalla | F2 (se guarda en la carpeta `Capturas`) |
| Pantalla completa | F11 o Alt+Enter |
| Música sí/no | M |
| Salir | F10 |

## En el juego

- **Hablar**: Enter, escribís y Enter. `-texto` grita, `\nombre texto` le habla en privado a un
  jugador, `;texto` es el susurro global. Los comandos empiezan con `/` y son los de siempre
  (`/SALIR`, `/MEDITAR`, `/COMERCIAR`, `/BOVEDA`, `/RESUCITAR`, `/ONLINE`, `/PARTY`, `/CMSG`,
  `/PMSG`, `/AYUDA`...). Con ↑ y ↓ repetís lo último que escribiste.
- **Consola**: arriba. Las pestañas *Todo / Chat / Combate / Global* filtran los mensajes; la ruedita
  del mouse la sube y la baja.
- **Mouse en el mapa**: clic izquierdo mira lo que hay (y elige a un NPC o jugador para comerciar,
  entrenar, etc.); doble clic habla/abre (puertas, carteles, NPCs). Con un hechizo o una
  herramienta elegidos, el clic apunta.
- **Panel de la derecha**: nombre, nivel y experiencia (pasá el mouse por la barra para ver los
  números), inventario o hechizos, vida, maná, energía, hambre, sed y oro. Clic en el oro para
  tirar monedas.
- **Hechizos**: elegí uno de la lista, *Lanzar* y hacé clic en el objetivo. *Info* muestra la
  descripción y las flechas lo cambian de lugar.
- **Abajo**: mapa y posición, ping (verde = bien, rojo = lento) y los botones *Seguro*, *Resu* y
  *Combate*.
- **Botones**: *Estadísticas* (atributos, skills, asignar skills libres), *Clanes*, *Party*,
  *Mapa* (mapa del mundo con tu posición), *Opciones*, *Salir*.
- **Morir**: quedás como fantasma; buscá un sacerdote, hacé clic sobre él y escribí `/RESUCITAR`.
- **Salir**: *Volver a la cuenta* (espera la cuenta regresiva del servidor y vuelve a tus
  personajes) o *Cerrar el juego*.

## Opciones (F5)

- **Video**: pantalla completa, sincronización vertical, suavizado, mostrar FPS, límite de FPS
  (libre, 30, 60, 120, 144, 240) y tamaño de la ventana al abrir. La ventana se puede agrandar
  arrastrando el borde.
- **Sonido**: efectos y música, cada uno con su volumen.
- **Teclas**: clic en una acción y apretá la tecla nueva. *Volver a las de fábrica* restablece todo.
- **Juego** y **Servidor**: opciones generales y dirección del servidor.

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
