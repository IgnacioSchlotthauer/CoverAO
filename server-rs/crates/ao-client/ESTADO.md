# Cliente nuevo (`ao-client`, binario `coverao`) — estado

Plan: `docs-migracion/CLIENTE-RUST.md` (fases F0–F5 de este crate; F6, el actualizador, es
`ao-update`/`ao-publicar`, ya enganchado acá). Guía para jugadores:
`server-rs/deploy/CLIENTE-NUEVO.md`.

Motor: `macroquad` 0.4 (sin las funciones por defecto, con `audio`). ~10.000 líneas en `src/`.

## Interfaz clásica (predeterminada)

Pedido del usuario después de probarlo en Windows: *"La gente que juega esto quiere la UI vieja"*.
El cliente se ve y se maneja como el viejo (VB6, `Cliente/Codigo/Forms/*.frm`, twips/15 = px) y
conserva lo que mejora por debajo (no se cierra al cambiar de ventana, ventana escalable con
barras negras, pantalla completa, ping, actualizador, WASD opcional).
`[juego] interfaz = "clasica" | "nueva"` en `coverao.toml` (también Opciones → Juego →
*Interfaz clásica*); sin la clave es `"clasica"`. Código: `src/clasica.rs`.

Capturas de la primera tanda en `/tmp/claude-0/s/767515141981/scratchpad/cliente-rs/clasica/`:
`principal.png`, `conectar.png`, `crear-personaje.png`, `comercio.png`, `banco.png`,
`mapa-del-mundo.png`, `casa-con-techo.png`.

**Igual al viejo**
- `frmMain`: fondo `Main.jpg`; vista del mundo en (14,137) 544×416; consola negra arriba
  (14,11,544,100) que se llena desde arriba, pestañas Chat/Combate/Global (los golpes van a
  Combate como `RecCombat`); cuadro de chat (16,115); ícono del menú de chat (Global `;`, Gritar
  `-`, Privado `\nick`, Msj GM, Denunciar); nombre, barra de experiencia blanca con % (números al
  pasar el mouse), nivel; pestañas con las imágenes `Inventory.jpg` / `hechizos.jpg` / `Menu.jpg`;
  inventario 5×5 de 32 px en (602,145) con cantidad, "+" rojo en lo equipado, tinte rojo si no se
  puede usar y nombre debajo (`lblInvInfo`); hechizos en lista negra con selección azul,
  *Lanzar*, *Info* y flechas que mandan `MoveSpell`; menú (Party, Estadísticas, Clanes, Quests,
  Torneos, Opciones); barras de vida/maná/energía/hambre/sed en sus lugares con los colores del
  viejo y "min/max"; oro (clic en la bolsa = tirar oro); "Posición: mapa, x, y"; íconos de modo
  combate/seguro sacados de `frmMain.frx` (clic los cambia); FU/AG (naranja si ≥ 35); minimapa;
  11 cuadros de macros abajo con su ícono; reloj/lluvia (`Interfaces/HH.jpg`, `lluvia.jpg`).
- Teclas por defecto = `clsCustomKeys.LoadDefaults` (ver `deploy/CLIENTE-NUEVO.md`): flechas,
  A agarrar, E equipar, U usar, T tirar, C combate, NumPad * seguro, Fin seguro de resurrección,
  O ocultarse, R robar, D domar, N nombres, L actualizar posición (máx. 1 por segundo), M música,
  F4 FPS, F5 opciones, F6 meditar, F8 macro de trabajo, F12 captura, Control ataca (uno por
  apretada y no con Shift, como `Form_KeyUp`), Enter habla, Suprimir habla al clan.
- Macros F1–F11 (`frmBindKey`): clic derecho en un cuadro abre "Asignar acción" (Enviar comando,
  Lanzar hechizo elegido, Usar ítem elegido, Equipar ítem elegido); clic o la tecla F lo
  ejecuta. Se guardan en `[[macros]]` del `coverao.toml`. Si una F no tiene macro hace lo que
  tenga asignado (F4, F5, F6, F8, F11).
- Macro de trabajo (F8, `INT_MACRO_TRABAJO` 900 ms): repite el clic de trabajo en la última
  casilla clickeada (pesca, minería, tala, herrería, fundir) y usa el ítem elegido; se corta al
  atacar o con doble clic. Mensajes "Macro Trabajo ACTIVADO/DESACTIVADO".
- Doble clic en el inventario (`picInv_DblClick`): `EquipItem` + `UseItem` (la Runa, ObjType 38,
  que el servidor sólo trata al equipar; probado: el servidor contesta "deves estar en Zona
  Segura"); si es un mapa (ObjType 36) abre el mapa de la zona.
- Mapa del mundo (`frmMap`): fondo gris, íconos de superficie / inframundo a la izquierda y
  *Salir*, pero la imagen ya no es la del fuente (era la de Imperium AO, no la de Cover AO): se
  arma con los mapas del juego (`src/mapa_mundo.rs`). La grilla es la de
  `Init/mapsworlddata.ini` (`WorldXMaps`×`WorldYMaps` = 30×23 de superficie y
  `UWorldXMaps`×`UWorldYMaps` = 8×8 de inframundo; `[WORLDMAP]` da el mapa de cada casilla).
  Cada mapa se pinta como el minimapa (colores de `minimap.dat`, capas 1, 2 y 4) en 50×50
  píxeles. Se arma en otro hilo al abrir la ventana (~0,5 s acá) y se guarda en
  `mapa-del-mundo.cache` al lado de `coverao.toml` (paleta + tramos, ~5,5 MB); la clave incluye
  el `.ini`, los colores y el tamaño/fecha de cada `.csm`, así que se rearma solo si el
  actualizador cambia algún mapa. Marca el mapa actual (recuadro amarillo) y la posición del
  jugador (punto rojo que titila); pasando el mouse dice el número y el nombre de cada mapa. Si
  el jugador está en un mapa del inframundo se abre en esa capa. Un mapa que no está en la
  grilla (algunos dungeons) lo avisa abajo.
- Comercio (`frmComerciar`, `comerciar.jpg`) y bóveda (`frmBancoObj`, `boveda.jpg`): listas
  blancas con "Nada", detalle con gráfico, nombre (recortado a 195 px como el label), cantidad,
  precio, Max/Min golpe o Defensa, botones de imagen con estados over/down, − / cantidad / +,
  X para cerrar. Probados: comprar una Porción de Tarta a "Comidas" (Nix 49,19) y abrir la bóveda
  del Banquero (Nix 29,42). No se camina con comercio o bóveda abiertos (`If Comerciando`).
- Conectar, cuenta y crear personaje ya usaban `conectar.jpg`, `cuenta.jpg`, `creapj.jpg`.
- Techos: nombre y globo de un personaje en una casilla con techo (triggers 1, 2, 4, 7 o ≥ 20,
  `bTecho`) se desvanecen con el techo; desde afuera no se ven (Pescador, Nix 41,75).

**Resto de las ventanas (segunda tanda)** — `src/clasica_ventanas.rs`, capturas en
`/tmp/claude-0/s/767515141981/scratchpad/cliente-rs/clasica2/`:
- Con imagen, como el viejo: `frmCantidad` (`Cantidad.jpg`, campo vacío al abrir, *Dejar* /
  *Dejar todo* con `dejarover/down`, oro de a 100.000 como máximo) y `frmEstadisticas`
  (`estisticas.jpg`: atributos, clase/género/raza, reputación, criaturas aniquiladas, skills con
  las flechitas, puntos libres en rojo si cambiaron, *Guardar* manda `ModifySkills`; la ventana
  aparte de "Asignar skills" ya no se usa en la clásica).
- Los demás formularios del fuente no tienen imagen: eran ventanas comunes de Windows. Se dibujan
  así (`Ui::windows`: gris, barra azul, botones 3D, listas y campos blancos, `Frame`) con los
  controles en las posiciones del `.frm`: `frmOpciones` (con las opciones de este cliente en los
  lugares del viejo; lo que no existe queda deshabilitado), `frmCustomKeys` (*Configurar
  Teclas*), `frmHerrero`, `frmCarp`, `frmComerciarUsu` (Respuesta / Ofrecer, Objeto u Oro,
  "Esperando respuesta..."), `frmGuildAdm`, `frmGuildLeader` (con *Editar Codex* →
  `ClanCodexUpdate` y *Editar URL* → `frmGuildURL`/`GuildNewWebsite`), `frmGuildFoundation` →
  `frmGuildDetails` (dos pasos), `frmGuildSol`, `frmEntrenador`, `frmPeaceProp` (paz y alianza),
  `frmUserRequest`, `frmBindKey`. Detalles de clan / info de personaje: un cuadro de texto en una
  ventana de Windows (no se copió `frmGuildBrief` campo por campo).
- Party y "¿Querés salir?" no tienen formulario en el fuente: quedan con el estilo de Windows.
  Quests y Torneos tampoco existen en el fuente: siguen diciendo "No disponible en este servidor.".
- Para ver las ventanas sin armar la situación: con `COVERAO_PRUEBAS=1`, el comando
  `/PROBARVENTANA HERRERO|CARPINTERO|COMERCIO|LIDER|FUNDAR|ENTRENADOR|PAZ|INFO|PETICION|BOVEDA|ESTADISTICAS|PARTY|FORO|CORREO|PANELGM|MOTD|PREGUNTA|CONFIRMAR|NOCHE|MONTAR` las abre
  con datos de ejemplo (sólo para desarrollo; los botones mandan paquetes de verdad: el servidor
  corta la conexión si se cierra el comercio de ejemplo sin estar comerciando).

**Macros y auto-usar**
- Los macros se configuran en el juego como en el viejo (`picMacro_MouseUp`): clic derecho en un
  cuadro de abajo, o clic en uno vacío, abre "Asignar acción" (`frmBindKey`); el cuadro muestra el
  gráfico del ítem asignado (usar/equipar), el 609 para hechizos y el 17506 para comandos.
- **Auto-usar (decisión nuestra, el viejo no lo tiene)**: en el fuente los F se atienden en
  `Form_KeyUp` (una vez por apretada) y "Usar" de un macro respeta `UseItemWithU` (450 ms). Como
  los jugadores lo piden, F10 y F11 (hoy cualquier cuadro, ver la cuarta tanda) tienen una opción más: *Auto-usar ítem (mantener)*. Mientras se
  mantiene la tecla (o el botón del mouse sobre el cuadro) se usa el ítem de la casilla elegida.
  El servidor (`intervalo_permite_usar`) acepta un `UseItem` cada `IntervaloUserPuedeUsar` (125 ms
  en `Server.ini`) y **expulsa al 20.º seguido que llega antes de tiempo**. Por eso se manda uno
  cada 150 ms y sólo si el anterior ya tuvo respuesta (`ChangeInventorySlot` de esa casilla); si no
  la tuvo se espera 600 ms. Con la conexión trabada 3 s salen a lo sumo 6 (test
  `ritmo_del_auto_usar`). Probado: 3 s con F10 sobre Manzanas → 20 usadas; 2 s con F11 sobre
  Pociones Rojas → 14 usadas, vida 5 → 56, sin expulsión ni usos rechazados.
- **Tecla de cada macro** (hoy en Opciones → solapa *Macros*, ver la cuarta tanda): "Macro 1" … "Macro 11"
  (por defecto F1…F11, `[teclas] macros` en el `.toml`; un `.toml` viejo sin ese campo toma
  F1…F11). La ventana de asignar acción y la ayuda del cuadro muestran la tecla elegida. Si la
  tecla de un macro con acción coincide con la de otra acción, gana el macro (como ya pasaba con
  F4/F5/F6/F8/F11). Probado: macro 11 en G, mantener G 1,5 s con Pociones Rojas → 46 a 36.
- Campos de texto: en las ventanas grises son blancos con letra negra (`TextBox` de Windows);
  la cantidad de `frmComerciar` y `frmBancoObj` usa el `BackColor` del `.frm` (gris) con letra
  negra (`Ui::campo_colores`); la de `frmCantidad` es negra con letra blanca, como su `.frm`.

**Alineación del HUD (tercera tanda)**: medida contra capturas del `.exe` que usan los
jugadores (en Wine, 800×600 sin escalar; `hud-viejo-vs-nuevo.png` en
`/tmp/claude-0/s/767515141981/scratchpad/cliente-rs/clasica3/`). El `.exe` no coincide del todo
con el fuente: el panel de pestañas (`InvEqu`) está en (572,80) y no en (573,83), el inventario
en (602,145) y el texto de la posición centrado en x = 667 (en el fuente `Label2` centra en
679,5). Se corrigieron eso (y con él los botones de hechizos y del menú, 3 px más arriba), el oro
(2 px más abajo), el nivel, fuerza/agilidad y las pestañas Chat/Combate/Global (1 px). Hoy cada
texto queda a ±1 px del viejo en centro y altura; lo que sigue distinto es el ancho, porque
DejaVu Sans Bold es más ancha que Tahoma Bold (p. ej. "39700" ocupa 28 px contra 24).

**Cuarta tanda: clásica mejorada, Opciones nuevas, macros y descripciones** — capturas en
`/tmp/claude-0/s/767515141981/scratchpad/cliente-rs/clasica4/`.
- `[video] clasica_mejorada` (por defecto `true`; Opciones → Video → *Calidad de la interfaz*:
  "Clásico mejorado (nítido)" / "Clásico exacto (como el viejo)"). Mismo dibujo, lugares y
  colores; cambia cómo se dibuja:
  - Las imágenes de `Interfaces/` se reescalan con Lanczos3 (`src/reescalar.rs`, crate `image`)
    al tamaño exacto en píxeles de la pantalla y se dibujan 1:1 (`Recursos::interfaz_hq`, se
    rehacen 0,25 s después de que el tamaño deja de cambiar). Nada queda borroso al agrandar.
  - El mundo se dibuja a un múltiplo entero (k = ⌈escala⌉, hasta 4) y se achica con filtro lineal
    ("sharp bilinear"): píxeles parejos sin el borroso del estirado.
  - Letra Liberation Sans (métricas de Arial, ancho parecido a Tahoma; licencia OFL en
    `assets/LICENCIA-Liberation.txt`) Regular y Bold incrustada; los textos se ajustan al píxel
    físico. DejaVu sigue para la interfaz "nueva".
  - `Ui::texto_caja`: cada texto del HUD va en el recuadro medido del `Main.jpg` (nombre,
    experiencia, nivel, barras, oro 709,384 71×10, posición, FU/AG, pestañas del chat), centrado
    por la altura de las mayúsculas y achicando la letra si no entra: el oro ya no se sale del
    cuadro con ningún tamaño de ventana ni en pantalla completa. En la mejorada van en negrita con
    sombra (o contorno de 1 px físico sobre las barras); en la exacta, planos.
  - Barras con borde limpio, degradé suave y brillo arriba (`Ui::relleno_barra`).
  - Ventanas sin imagen (`frmOpciones`, herrero, carpintero, comercio entre usuarios, clanes,
    party, macros, info…): en la mejorada, estilo medieval como el launcher (fondo del castillo
    de `Main.jpg` desenfocado y oscurecido, bordes plateados con bisel, título en DejaVu Serif
    Bold dorado, tildes rojas, selección bordó); en la exacta, las grises de Windows de antes.
  - `high_dpi: true`: en Windows con escala 125 %/150 % la ventana se agranda una vez al tamaño
    configurado en puntos y se dibuja con los píxeles reales (antes se veía estirada y borrosa).
    No se pudo probar acá (X11 sin DPI alto en `miniquad`).
- **Opciones (F5)** rehecha en solapas como el cliente de referencia (AO20: Jugabilidad / Audio /
  Video) más Teclas y Macros, 600×420, centrada, marcos con título, etiquetas y controles en
  grilla, misma letra en todo, *Cancelar* / *Aceptar* abajo (los cambios se guardan al aceptar).
  Jugabilidad: interfaz, movimiento (flechas/WASD), servidor, información (mapa, ayuda, web,
  cambiar contraseña, rutas). Audio: deslizadores con %. Video: calidad mejorada/exacta,
  suavizado, pantalla completa, VSync, límite de FPS, tamaño de ventana (5 tamaños). Teclas: dos
  columnas, en rojo las repetidas, Escape cancela y Retroceso borra. Macros: ver abajo.
- **Macros**: solapa Macros con una fila por cuadro: tecla (se cambia con un clic), qué hace y
  *Auto-usar (mantener)*; botones "Teclas F1 a F11" y "Teclas 1 a 0" (como los atajos 1-0 de
  AO20). `[[macros]] auto = true|false` en el `.toml` (sin la clave: sí en los dos últimos
  cuadros, como antes; un `accion = 5` viejo se pasa a "usar" + auto). Auto-usar sirve para
  cualquier cuadro y acción repetible: ítems (150 ms con respuesta del servidor, 600 ms sin), hechizos
  (cuando el anterior terminó, respetando el intervalo de hechizos y no más de uno cada 0,7 s) y
  comandos (uno por segundo). Equipar no se repite. Cada cuadro muestra arriba la tecla en corto
  (como AO20: F1, G, Supr, N1…) y "AUTO" si se repite; borde verde mientras se está repitiendo;
  al pasar el mouse, ayuda con la acción, la tecla y si se auto-usa. "Asignar acción" rehecha
  (acción, comando, *Auto-usar*, *Quitar* / *Cancelar* / *Aceptar*). Probado contra el servidor
  local: mantener G 2 s con Pociones Rojas → 36 a 22; mantener el botón del mouse sobre el cuadro
  1,5 s → 22 a 12; F1 con `/ONLINE` y auto 3,2 s → 4 respuestas; sin expulsión. Los hechizos con
  auto no se probaron jugando (el personaje de prueba no tiene maná).
- **Descripción de los objetos** (`src/info_objetos.rs`): al pasar el mouse por el inventario,
  la bóveda, el comercio o la lista del herrero/carpintero aparece una ayuda como la de AO20
  ("Nombre (cantidad)" y golpe/defensa mín/máx) con lo que trae `Init/coverao-datos.json`
  (`crate::datos_juego`, del otro módulo): tipo, golpe, defensa, efecto, nivel mínimo, clases que
  no lo pueden usar, newbie, valor (o el precio del comerciante, o lo que hace falta para
  construirlo) y la descripción. Se busca por número de objeto (`ChangeInventorySlot`) y si no
  por nombre. Sin el archivo muestra lo que manda el servidor (nombre, cantidad, golpe, defensa,
  precio). El archivo se busca en la carpeta de recursos y, si no, al lado del `.exe`.
- Otros arreglos: campos de texto altos (noticias del clan, descripción) en varias líneas desde
  arriba; listas que cortan con "..." en vez de meterse bajo la barra o el borde; herrero y
  carpintero con ayuda por fila; *Creación de un Clan* con la etiqueta junto a su campo y el foco
  puesto; comercio entre usuarios con casillas del tema y el cuadro del ítem con borde; franja de
  oro de la bóveda en el tema; números de Estadísticas centrados en sus recuadros; Alt+Enter ya no
  abre el chat; `texto_caja` usa los colores del tema (en la exacta, "Dirección"/"Puerto" se
  veían casi blancos sobre gris). `/PROBARVENTANA` ahora también tiene BOVEDA, ESTADISTICAS y
  PARTY.

**Distinto del viejo (a propósito o pendiente)**
- Fuente Liberation Sans (Arial) en vez de Tahoma; textos a la resolución de la pantalla.
- *Quests* y *Torneos* dicen "No disponible en este servidor." (el servidor no los tiene).
- La X de `frmMain` pregunta antes de salir (el viejo cerraba directo); minimizar no hace nada
  (la ventana es del sistema).
- El mapa del mundo es una imagen armada con los mapas (el viejo mostraba un dibujo fijo, de
  otro servidor).
- Clic en el minimapa abre el mapa del mundo (en el viejo teletransportaba a los GM).
- La bóveda tiene abajo una franja gris para depositar/retirar oro (el viejo usaba comandos).
- Ping arriba a la derecha de la vista y aviso de "Estás muerto" (no estaban).
- *Guardar* en Estadísticas guarda sin el cartel de confirmación del viejo; en la lista de clanes
  *Solicitar Ingreso* se ve siempre (en el `.frm` estaba oculto y se mostraba por código).
- `frmOpciones` es otra: solapas Jugabilidad / Audio / Video / Teclas / Macros (ver la cuarta
  tanda), con las opciones de este cliente y el tamaño de la ventana.
- Auto-usar en los macros (ver arriba): el viejo no lo tenía.
- Ayuda con la descripción de los objetos al pasar el mouse (el viejo sólo mostraba el nombre).
- La pantalla de conectar tiene dirección/puerto editables en vez de la lista de servidores.
- Configuraciones viejas (`coverao.toml` sin `version`, con WASD): se pasan solas a las teclas
  del viejo con *WASD también camina* activado y agarrar/domar en Q/Z (`Config::migrar`).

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
  errores: `coverao.log` (rota a `coverao.log.1` pasado 1 MB). Capturas con F12 en `Capturas/`.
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
- **Movimiento** con flechas (WASD opcional), choque con bloqueos, ping visible (09, 14–16).
- **Chat**: hablar (globo sobre la cabeza + consola), comandos `/` (10, 32, 40).
- **Pelea**: equipar arma (clic derecho), modo combate (C), atacar con Control, mensajes de golpe en
  rojo, matar un Gallo Salvaje, subir de nivel con los mensajes del servidor, barra de experiencia
  (17, 18). Recibir golpes de serpiente/murciélago/lobos (54–56).
- **Muerte**: fantasma, ítems caídos, aviso en pantalla, seguro de resurrección (57–59).
- **Inventario**: tirar (con ventana de cantidad si hay más de 1), agarrar (A; Q con WASD), usar con doble clic
  (poción), equipar; tooltips (23, 24). Hechizos: lista y botones (25).
- **Ventanas**: estadísticas con atributos/skills/matados (19), mapa del mundo (20; ahora armado con los mapas del juego), opciones con pestañas Video/Sonido/Teclas/Juego/Servidor y reasignación de teclas (21, 22),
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

- Vender al NPC y retirar/depositar en la bóveda clásica (comprar y abrir sí se probaron),
  comercio entre usuarios, herrería,
  carpintería, trabajo (pesca/minería/tala con clic), clanes (lista, solicitud, líder, fundar),
  party, skills (asignar), hechizos lanzados (el PJ de prueba era guerrero), meditar, resucitar en
  el sacerdote (se llegó como fantasma a Nix pero el sacerdote quedaba fuera de la vista),
  navegación, música (no hay archivos de música en `Cliente/`; se busca `Musica/<n>.ogg|.wav`).
- Pantalla completa (Alt+Enter / F11): está, pero Xvfb sin gestor de ventanas no la muestra.
- Sonido real: el contenedor no tiene placa; la carga y la cola están probadas sólo hasta ahí.

## Qué falta / ideas

- Prueba de varias horas (memoria) y prueba en Windows real por el usuario.
- Borrar personaje: el servidor no tiene el paquete; el botón dice "No habilitado". Cambiar la
  contraseña está en Opciones → *Cuenta* (con un personaje en juego; `ChangePassword`). El
  servidor la guarda en mayúsculas y el login compara exacto, así que después hay que entrar en
  mayúsculas (el cliente avisa); desde la pantalla de la cuenta el servidor no lo atiende.
- Herrería/carpintería/oficios: los materiales en rojo/blanco cuentan sólo el inventario; falta
  sumar la bóveda (C-170, `taller::materiales_disponibles`).
- La vista previa de la cuenta no dibuja arma/escudo (el `AddPJ` los manda; falta usarlos).
- Iluminación: se dibuja con luz blanca (sin el ciclo día/noche de luces por vértice).
- Música MIDI: no hay sintetizador; si aparecen `.mid` habría que convertirlos a `.ogg`.
- `debug = 1` del perfil release del workspace deja el `.exe` en ~40 MB; para distribuir se puede
  quitar la información de depuración (`strip`) sin tocar el código.

## Decisiones

- Interfaz dibujada sobre un lienzo virtual 800×600 (las coordenadas de los formularios viejos)
  escalado con barras; el mundo se dibuja en un render target de 544×416 y se escala, y los textos
  (nombres, globos) se dibujan a la resolución de la pantalla, recortados a la vista.
- Fuentes incluidas en el ejecutable (`assets/`): DejaVu Sans y DejaVu Serif Bold (licencia en
  `LICENCIA-DejaVu.txt`) y Liberation Sans Regular/Bold para la clásica (OFL,
  `LICENCIA-Liberation.txt`).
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

`main.rs` (bucle, ventana, F12/F11/Alt+Enter), `app.rs` (estado), `red.rs` (TCP sin bloqueo),
`juego.rs` (paquetes del servidor), `comandos.rs` (comandos `/` del cliente viejo),
`pantallas.rs` (conectar/cuenta/crear PJ), `hud.rs` (juego: vista, consola, panel, inventario),
`ventanas.rs` (comercio, banco, clanes, opciones...), `atajos.rs` (barra de atajos 1-0), `fabricar.rs` (fabricar N), `taller.rs` (herrería, carpintería y oficios con dos grillas), `grilla.rs` (casilleros tipo inventario), `cuenta.rs` (cambio de
contraseña), `cursores.rs` (cursores por acción), `sonda.rs` (estado del servidor en la pantalla
de conectar), `clasica.rs` (interfaz clásica: frmMain,
frmComerciar, frmBancoObj, frmMap, frmBindKey, macros, auto-usar), `mapa_mundo.rs` (mapa del mundo armado con los mapas), `clasica_ventanas.rs` (el resto de
los formularios del viejo), `mundo.rs` (mapa, personajes, FX),
`recursos.rs` (texturas e índices, imágenes reescaladas), `reescalar.rs` (Lanczos y
desenfoque), `info_objetos.rs` (ayuda de los objetos), `datos_juego.rs` (lee
`Init/coverao-datos.json`), `particulas.rs`, `sonido.rs`, `teclas.rs`, `ui.rs` (controles,
estilos Windows y medieval, `texto_caja`), `config.rs`, `registro.rs`, `actualizar.rs`,
`build.rs` (ALSA en Linux).

## C-003 — faltantes de REFERENCIA-IMPERIUM (cliente)

Detalle en `MIGRATION_LOG.md` (C-003). Resumen: `gm.rs` (`frmPanelGm`, `frmCambiaMotd`, preguntas
y confirmaciones), `foro.rs` (`frmForo` con publicar, `frmCorreo`, `frmMessageTxt`, `frmtip`),
`zonas.rs` (aviso de ciudad segura / enemiga), `pantalla.rs` (modos de pantalla, versión del
parche, enlaces). Montura (`LegalPos`), noche (`SendNight`) y partículas de mapa en `mundo.rs` /
`juego.rs`. Opciones → Video tiene tres modos: ventana, pantalla completa y pantalla completa sin
bordes (no probado en un Windows real). Capturas en
`/tmp/claude-0/s/767515141981/scratchpad/c070/`.
