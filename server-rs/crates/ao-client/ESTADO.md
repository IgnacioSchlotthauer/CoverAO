# Cliente nuevo (`ao-client`, binario `coverao`) — estado

Plan: `docs-migracion/CLIENTE-RUST.md` (fases F0–F5 de este crate; F6, el actualizador, es
`ao-update`/`ao-publicar`, ya enganchado acá). Guía para jugadores:
`server-rs/deploy/CLIENTE-NUEVO.md`.

Motor: `macroquad` 0.4 (sin las funciones por defecto, con `audio`). ~8.200 líneas en `src/`.

## Cómo compilar y probar

```bash
cd server-rs
cargo build --release -p ao-client                                  # Linux: target/release/coverao
cargo build --release --target x86_64-pc-windows-gnu -p ao-client   # Windows: coverao.exe
```

- Linux necesita ALSA para enlazar (`quad-snd`). Si sólo está `libasound.so.2` (sin el paquete
  `-dev`), `build.rs` crea un enlace `libasound.so` en `OUT_DIR`; si no hay ninguno avisa con un
  `cargo:warning`. En Windows no hace falta nada.
- El ejecutable busca los recursos (`Graficos/`, `Init/`, `Recursos/`, `Interfaces/`): en
  `[juego] carpeta_recursos` del `coverao.toml`, junto al ejecutable, en `./Cliente/` y subiendo
  carpetas. Al desarrollar desde el repo encuentra `Cliente/` solo.
- Configuración: `coverao.toml` junto al ejecutable (se crea al primer arranque). Registro de
  errores: `coverao.log` (rota a `coverao.log.1` pasado 1 MB). Capturas con F2 en `Capturas/`.
- Servidor por defecto: `153.76.114.208:7666` (cambiable en la pantalla de conectar o en el toml).

## Detección del cliente nuevo en el servidor (saludo)

El cliente nuevo usa la numeración de paquetes del **fuente** (la normal). El `.exe` viejo
distribuido no tiene `/HOGAR` y corre los IDs ≥ 74 (`cliente_sin_hogar`, D-064). Para que los dos
convivan sin tocar la configuración del servidor:

- Al conectar, el cliente nuevo manda primero `[250, 1]` (`ao_protocol::hola_cliente_nuevo()`,
  `ID_HOLA_CLIENTE_NUEVO = 250`, versión 1). 250 no es un ID válido del cliente viejo (llegan
  hasta 247), así que ningún cliente viejo lo manda.
- El servidor (`ao-game/src/protocol.rs`) lo consume en silencio, marca
  `User::cliente_nuevo = true` (se limpia al aceptar la conexión, `world.rs`) y desde ahí:
  - no aplica el corrimiento `cliente_sin_hogar` a esa conexión
    (`sin_hogar = opts.cliente_sin_hogar && !cliente_nuevo`);
  - manda `CharParticleCreate` en la forma de 2 enteros del fuente (`send.rs`), que es la que el
    cliente nuevo decodifica sin ambigüedad.
- El `.exe` viejo no cambia nada: sigue igual con `cliente_sin_hogar = true`.

## Qué funciona — probado jugando

Servidor local (`ao-server` en el puerto 7700, `data_dir = Servidor/`), cliente bajo Xvfb manejado
con `xdotool`. Capturas en
`/tmp/claude-0/s/767515141981/scratchpad/cliente-rs/shots/` (números entre paréntesis).

- **Conectar / cuenta**: pantalla de conectar con los fondos del cliente viejo y servidor editable
  (01); crear cuenta con validaciones → "La cuenta ha sido creada con exito." (02, 03); entrar a la
  cuenta (04); lista de personajes con vista previa, nivel, mapa y clase (27).
- **Crear personaje**: clase, género, raza, cabeza, atributos y skills con las flechitas del
  fondo `creapj.jpg`, mensajes del servidor/viejo ("Asigne los skillpoints del personaje.") (05–07);
  entra al juego (08).
- **Mundo**: mapa en 4 capas con gráficos reales, árboles/techos, NPCs y objetos, nombres,
  minimapa, cambio de mapa (Nix → Costas de Nix → Bosques de Nix) con el nombre correcto (12, 53).
  Techos que tapan y se ocultan al entrar, textos recortados a la vista (39, 54).
- **Movimiento** con WASD (y flechas), choque con bloqueos, ping visible (09, 14–16).
- **Chat**: hablar (globo sobre la cabeza + consola), comandos `/` (10, 32, 40).
- **Pelea**: equipar arma (clic derecho), modo combate (C), atacar con Control, mensajes de golpe en
  rojo, matar un Gallo Salvaje, subir de nivel con los mensajes del servidor, barra de experiencia
  (17, 18). Recibir golpes de serpiente/murciélago/lobos (54–56).
- **Muerte**: fantasma, ítems caídos, aviso en pantalla, seguro de resurrección (57–59).
- **Inventario**: tirar (con ventana de cantidad si hay más de 1), agarrar (Q), usar con doble clic
  (poción), equipar; tooltips (23, 24). Hechizos: lista y botones (25).
- **Ventanas**: estadísticas con atributos/skills/matados (19), mapa del mundo con la posición
  (20), opciones con pestañas Video/Sonido/Teclas/Juego/Servidor y reasignación de teclas (21, 22),
  banco: depositar ítems y oro (40–43), salir (26).
- **Salir y volver**: "Volver a la cuenta" con la cuenta regresiva del servidor vuelve al panel por
  la misma conexión (27) y se vuelve a entrar (28); "Cerrar el juego" manda `/SALIR` y cierra.
- **Ventana**: redimensionable con barras negras (63), sobrevive a minimizar (64).
- **Windows**: `coverao.exe` cruzado con mingw, probado con Wine (usuario `wtest3`): arranca, entra
  a la cuenta, camina (50–52). Sin placa de sonido sigue sin sonido (queda en el log).
- **Actualizador** (`ao-update`): con un ejecutable compilado con `COVERAO_CLAVE_PUBLICA` y el
  servidor sirviendo una carpeta armada con `ao-publicar armar`, al abrir descarga e instala los
  archivos nuevos, avisa "Se instaló la versión …" (66) y la vez siguiente dice "Tu cliente está
  actualizado." en el log.

## Implementado pero NO probado jugando

- Comercio con NPC (no se llegó a un vendedor a distancia ≤ 3 en Nix: están detrás de mostradores;
  el comando y la ventana están, sólo faltó el vendedor), comercio entre usuarios, herrería,
  carpintería, trabajo (pesca/minería/tala con clic), clanes (lista, solicitud, líder, fundar),
  party, skills (asignar), hechizos lanzados (el PJ de prueba era guerrero), meditar, resucitar en
  el sacerdote (se llegó como fantasma a Nix pero el sacerdote quedaba fuera de la vista),
  navegación, música (no hay archivos de música en `Cliente/`; se busca `Musica/<n>.ogg|.wav`).
- Pantalla completa (Alt+Enter / F11): está, pero Xvfb sin gestor de ventanas no la muestra.
- Sonido real: el contenedor no tiene placa; la carga y la cola están probadas sólo hasta ahí.

## Qué falta / ideas

- Prueba de varias horas (memoria) y prueba en Windows real por el usuario.
- Borrar personaje y cambiar contraseña: el servidor actual no tiene esos paquetes; los botones
  dicen "No habilitado" (como estaba).
- Mapa del mundo: el cliente viejo no tiene coordenadas de cada mapa en `mapa.jpg`; se muestra el
  minimapa grande con la posición parpadeando y el número/nombre del mapa.
- La vista previa de la cuenta no dibuja arma/escudo (el `AddPJ` los manda; falta usarlos).
- Iluminación: se dibuja con luz blanca (sin el ciclo día/noche de luces por vértice).
- Música MIDI: no hay sintetizador; si aparecen `.mid` habría que convertirlos a `.ogg`.
- `debug = 1` del perfil release del workspace deja el `.exe` en ~40 MB; para distribuir se puede
  quitar la información de depuración (`strip`) sin tocar el código.

## Decisiones

- Interfaz dibujada sobre un lienzo virtual 800×600 (las coordenadas de los formularios viejos)
  escalado con barras; el mundo se dibuja en un render target de 544×416 y se escala, y los textos
  (nombres, globos) se dibujan a la resolución de la pantalla, recortados a la vista.
- Fuente DejaVu Sans incluida en el ejecutable (`assets/`, licencia libre en `LICENCIA-DejaVu.txt`).
- Si el hilo de audio no puede abrir el dispositivo (PC sin placa, Wine sin audio), el panic del
  hilo se registra y `sonido::AUDIO_ROTO` desactiva el sonido; un `.wav` dañado tampoco cierra el
  juego (`cargar_seguro`).
- Un aviso modal (mensajes del servidor) toma toda la entrada del cuadro: el clic o el Enter que lo
  cierra no llega a la pantalla de abajo.
- `Disconnect` del servidor (fin de `/SALIR`) no cierra el socket: el panel de la cuenta llega por
  la misma conexión (también con `cuenta_diferida_al_salir`). Si el servidor cierra, se reconecta.
- Actualizaciones: sólo con ejecutable firmado (clave embebida) y recursos en la carpeta del
  ejecutable; `[juego] actualizar_al_iniciar = false` lo apaga. Nunca impide jugar.

## Archivos

`main.rs` (bucle, ventana, F2/F11), `app.rs` (estado), `red.rs` (TCP sin bloqueo),
`juego.rs` (paquetes del servidor), `comandos.rs` (comandos `/` del cliente viejo),
`pantallas.rs` (conectar/cuenta/crear PJ), `hud.rs` (juego: vista, consola, panel, inventario),
`ventanas.rs` (comercio, banco, clanes, opciones...), `mundo.rs` (mapa, personajes, FX),
`recursos.rs` (texturas e índices), `particulas.rs`, `sonido.rs`, `teclas.rs`, `ui.rs`,
`config.rs`, `registro.rs`, `actualizar.rs`, `build.rs` (ALSA en Linux).
