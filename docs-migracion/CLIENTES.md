# Clientes de CoverAO: qué hay, qué falla y qué camino seguir

Fecha: 2026-12-11. Planes 34, 38, 39 y 40 de `PLANES.md`.

## Resumen (para decidir)

1. **Recomendación: hacer un cliente nuevo en Rust (opción c)**, que use el protocolo y los lectores de
   mapas/gráficos que ya existen en `server-rs/`. Trae WASD, pantalla completa y FPS altos de fábrica.
2. Esfuerzo honesto: **3 a 5 semanas** de trabajo para uno jugable (cuenta, personaje, caminar, pelear,
   hechizos, inventario, chat) y **2 a 3 meses** para tener todas las ventanas del viejo (bancos, comercio,
   clanes, herrería, panel de GM).
3. Mientras tanto se sigue usando el `Cover AO.exe` de siempre. Desde este cambio el ZIP **ya no se cierra
   al destildar "Sonido habilitado"** y trae el **mapa del mundo como imágenes** (el botón no tiene código).
4. Al `.exe` actual no se le puede poner WASD ni pantalla completa de verdad: eso pide recompilar el código
   VB6, y para eso hace falta Windows y Visual Basic 6. El código y los cambios exactos quedan escritos más abajo
   por si alguien con Windows quiere hacerlo.
5. Ningún cliente libre de Argentum habla el protocolo de este servidor. Los más cercanos son ao-libre
   (VB6), Godot (0.13.3) y Java/LWJGL3 (0.13.0). Adaptar cualquiera cuesta tanto como hacer uno nuevo, y además
   habría que convertir mapas y gráficos.

---

## 1. El cliente actual, con análisis estático

### 1.1 Qué ejecutable es

Hay **tres** `.exe` en el repo. Ninguno es de 2015: la fecha de compilación figura en la cabecera PE del archivo.

| Archivo | Compilado | Qué es |
|---|---|---|
| `Cliente/Codigo/CODIGO/Forms/Hunter AO.exe` (4 141 056 B) | 2012-03-26 | **El que se distribuye** (`armar-cliente.py`, `cliente-wine.sh`). Tiene cuentas (`frmCrearCuenta`, `frmPanelAccount`), DirectX 8 y `clsSoundEngine`. |
| `Cliente/Codigo/CODIGO/Modules/Hunter AO.exe` | 2012-03-25 | Mismo proyecto, un día antes. |
| `Cliente/Codigo/Forms/Hunter AO.exe` (1 306 624 B) | 2013-06-13 | Otro cliente (0.12, sin cuentas, DirectDraw). No sirve para este servidor. |

El fuente que compila `Cliente/Cliente.vbp` es el de `Cliente/Codigo/{Forms,Modules,Class Modules}` (las
rutas `CODIGO\...` del `.vbp` caen ahí en Windows, porque Windows no distingue mayúsculas de minúsculas).
`Cliente/Codigo/CODIGO/` es otra copia del fuente, distinta. Ese fuente es **más nuevo** que el `.exe`
distribuido: tiene el paquete `Hogar` (D-064), el formulario `Mapa` y la pregunta de resolución al arrancar.
El `.exe` no tiene ninguna de las tres cosas.

Para ver qué hay adentro del `.exe` se leyó la tabla de objetos de VB6: los formularios, sus controles y la
tabla de eventos de cada control. Después se desensamblaron los manejadores de eventos, anotando las
importaciones de `MSVBVM60` y los textos. Los scripts quedaron en el scratchpad de la sesión (no en el repo):
`vbparse.py`, `vbdis.py` y `fileopen.py`.

### 1.2 Botón "Mapa del Juego" (plan 34)

- En el `.exe`, el botón `frmOpciones.cmdViewMap` ("Mapa del Juego") **no tiene evento Click**. Su tabla
  de eventos (VA `0x4165e8`) está toda en cero. Los demás botones del mismo formulario sí tienen evento
  (`cmdManual`, `cmdChangePassword`, `Command2`, `cmdCustomKeys`, `Check1`, `Check2`, `MapName`, `Slider1`).
  Tampoco existen los formularios `Mapa`, `frmMap` ni `frmMapa`: la lista de 67 objetos del `.exe` no los
  incluye. Por eso **el botón no hace nada, y ningún archivo que falte lo puede arreglar**.
- En el fuente, el botón hace `Mapa.Show`. El formulario `Mapa` (`Cliente/Codigo/Mapa.frm`) guarda las imágenes
  adentro de `Mapa.frx`, así que no necesita `mapsworlddata.ini` ni otros archivos. `Init/mapsworlddata.ini`
  existe y no lo usa nadie (ni el `.exe` ni el fuente lo nombran).
- El "Subscript out of range" (error 9) no sale de este botón en el `.exe`, porque el botón no ejecuta nada.
  Otros errores 9 que conocemos:
  - los `.ini` con fin de línea LF (ya resuelto en el ZIP);
  - el reporte puede venir de otra versión del cliente.
  Si se repite, hace falta saber qué se tocó justo antes.
- Arreglo posible sin recompilar: el ZIP ahora trae `Mapa del mundo/` con tres imágenes que ya estaban en el
  repo:
  - `Cover AO.jpg`: `Cliente/Codigo/CODIGO/Forms/Mapa.jpg`, 500×402, con el logo de Cover AO;
  - `Superficie.jpg` y `Inframundo.jpg`: sacadas de `Cliente/Codigo/Mapa.frx`, 798×600, con el logo de
    Imperium.

  El `LEEME.txt` lo avisa. Que el botón abra la imagen pediría agregar código nativo al `.exe`: una "thunk" de
  evento nueva con el desplazamiento del control y una llamada a `ShellExecute`. No se hizo, porque no se puede
  probar sin Windows.

### 1.3 Sonido que cierra el juego (plan 35)

Hay una causa **segura y estática**, además de la música que falta (los MIDIs mudos ya van en el ZIP):

- `frmOpciones.Check1_Click`, caso 1 (destildar **"Sonido habilitado"**), hace `Slider1(1).Enabled = False`
  (`Cliente/Codigo/Forms/frmOpciones.frm:432`). En el `.exe`, el arreglo de controles `Slider1` sólo tiene
  los índices **0 y 2**. Se ve en los datos del formulario compilado (`80 11 00 00 … Slider1` y
  `80 11 02 00 … Slider1`). El fuente es igual: `Index = 0` e `Index = 2`.
- En el código nativo (VA `0x76df06`) se ve `Me.Slider1.Item(1)` (`push 1` y `call [eax+40h]`) y después
  `.Enabled = False` (`call [edx+7Ch]`). El índice 1 no existe, así que salta el **error 340**. El evento no tiene
  `On Error` (no llama a `__vbaOnError`) y **el juego se cierra**.
- **Arreglado en el ZIP**: `armar-cliente.py` cambia ese `push 1` por `push 2`. Es un solo byte, en el
  offset de archivo `0x36df20`, y se busca con una firma de 34 bytes que aparece una sola vez. `Slider1(2)` es el
  volumen de sonidos, justo el control que había que deshabilitar. Falta probarlo en Windows.
- Ya revisado, sin problema: `Form_Load` pone `Slider1(0)` en −5000..5000, y la música (`Check1(0)`) usa
  `Slider1(0)`, que sí existe. `PlayMIDI` tiene `On Error`, así que un MIDI que falta no lo cierra.

### 1.4 Cambiar de ventana cierra el juego

`clsEngineDX8.Render` y `DrawInv` llaman a `D3DDevice.Present` **sin `TestCooperativeLevel` ni `Reset`**
(`Cliente/Codigo/Class Modules/clsEngineDX8.cls:360-388` y `:1271-1283`), y sin `On Error`. Cuando Windows
le quita el dispositivo Direct3D, el próximo `Present` falla y el programa se cierra. Pasa con: Ctrl+Alt+Supr,
el aviso de UAC, el bloqueo de pantalla, el monitor que se apaga, o abrir un juego en pantalla completa.
Un Alt+Tab común entre ventanas normales no debería cerrarlo, y por eso pasa "a veces". Sin recompilar no
tiene arreglo dentro del `.exe`. Algo para **probar** en Windows (no va en el ZIP): poner el `d3d8.dll` de
dgVoodoo2 al lado del `.exe`. Traduce DirectX 8 a DirectX 11 y no pierde el dispositivo. Antes de repartirlo
hay que revisar su licencia.

### 1.5 Pantalla completa y ventana (plan 40)

- El `.exe` **no tiene pantalla completa**:
  - no pregunta nada al arrancar (el texto "¿Desea cambiar la Resolucion…" no está en el `.exe`);
  - la declaración de `ChangeDisplaySettingsA` existe (stub en `0x42ee80`), pero **ningún código la llama**;
  - el `frmLauncher` tiene un combo "800x600 @ 16/32" que sólo es decorativo.
- Ni `Init/*.ini` ni `config.tao` (16 bytes) tienen opción de video. El `.exe` no lee `Init/BindKeys.bin`: la
  ruta está como texto pero ninguna llamada a `__vbaFileOpen` la usa. Las únicas aperturas de archivo son mapas
  `.csm`, los `.ind`/`.dat` de `Init` y los `.iao`.
- En el fuente, `Main` pregunta "¿Desea cambiar la Resolucion a pantalla completa?" y `SetResolution`
  cambia la pantalla a 800×600 **a 16 bits**. La constante se llama `CDS_TEST = &H4`, pero &H4 es en realidad
  `CDS_FULLSCREEN`. En Windows 10/11 casi nunca hay modos de 16 bits, así que en la práctica sólo maximiza la
  ventana.
- Qué puede hacer hoy un jugador para ver más grande: las opciones de Windows (Propiedades del `.exe` >
  Compatibilidad > "Invalidar el comportamiento de escalado de PPP alto: Sistema", que se nota con la escala de
  pantalla en 125–150 %), o un programa que agrande ventanas (Lossless Scaling, que es pago, o DxWnd, que es
  libre). Ninguna de esas da pantalla completa de verdad.

### 1.6 FPS

El bucle principal (`General.bas: Main`, `Do While prgRun … DoEvents`) no tiene límite. `Present` no usa
vsync (ventana con `D3DSWAPEFFECT_COPY`) y se crea con `D3DCREATE_SOFTWARE_VERTEXPROCESSING`, que manda el
trabajo de los vértices al procesador. Además dibuja cuadro por cuadro con `DrawPrimitiveUP`. De ahí salen los
~700 FPS. Los clientes que llegan a 1800 juntan todo en lotes (`clsBatch` en ao-libre) y procesan en la placa de
video. El movimiento se calcula con el tiempo de cada cuadro (`timerTicksPerFrame`), así que más FPS no hace
caminar más rápido. Arriba de la frecuencia del monitor (60/144 Hz) **no se ve diferencia**: sólo calienta la PC.
Lo que conviene es vsync o un tope configurable.

---

## 2. Clientes de código abierto (plan 38)

Cómo se buscó:
- `gh api search/repositories` con "argentum online client", "argentum online", "argentumonline",
  "imperiumao", "hunterao", "coverao", "iao clon", "argentum godot" y "argentum rust";
- clones superficiales en `/tmp/claude-0/s/767515141981/scratchpad/aoclientes/` para leer el código.

Fechas: último commit en la rama principal.

| Candidato | Lenguaje | Licencia | Última actividad | WASD | Pantalla completa | FPS | Protocolo | Distancia a este servidor |
|---|---|---|---|---|---|---|---|---|
| [DazedNConfused-/CoverAO](https://github.com/DazedNConfused-/CoverAO) | VB6 | ninguna | 2017-02-03 | no | no | sin tope | **el mismo** | **Es este repo.** `diff -rq` de `Cliente/` y `Servidor/` contra el repo da vacío. No hay una versión más nueva. |
| [mermass/coverao](https://github.com/mermass/coverao) | — | AGPL-3.0 | 2022-07-21 | — | — | — | — | Vacío: sólo `LICENSE` y `README`. |
| [Ayrton09/AO-2027](https://github.com/Ayrton09/AO-2027) (**se llama CoverAO adentro**: `CoverAO.slnx`, `CoverAO-Setup.exe`) | C# .NET 10 (servidor), TypeScript, Canvas y Electron (cliente) | AGPL-3.0 | 2026-12-09 | sí | sí | con opciones | Propio por WebSocket, basado en **"CoverAO-2021"** (Alkon 0.13 dx7→dx8, de Comunidad-Winter) | **Otro CoverAO, no éste.** Su `ClientPacketId` empieza con `Walk=0` (el nuestro con `ConnectAccount=0`). También tiene un enum "IAO" generado del GameServer de IAO: comparte 231 de 248 nombres con el nuestro, pero sólo 15 en la misma posición (agrega `Yell`). Muy activo, y es la misma idea que la nuestra (servidor nuevo y cliente web). Sirve de referencia, pero no como cliente para nosotros. |
| [Comunidad-Winter/IAO-Clon](https://github.com/Comunidad-Winter/IAO-Clon) | VB6 | ninguna | 2021-11-15 | no | no | sin tope | IAO 1.3/1.4 sin cuentas (`LoginExistingChar=0`) | Es el origen (CoverAO ← HunterAO ← IAO Clon). Más viejo que el nuestro. |
| [ao-libre/ao-cliente](https://github.com/ao-libre/ao-cliente) | VB6 | AGPL-3.0 | 2025-09-22 | **sí** (`BIND_KEYS=Alternative`) | **sí** (`[VIDEO] FullScreen`) | tope opcional, reset del dispositivo | 0.13.x de ao-libre, con cuentas | Misma familia, con otros números: 156 paquetes del cliente y 123 del servidor; 109 y 79 nombres en común con los nuestros. Mapas `.map`/`.inf` (los nuestros son `.csm`) y gráficos `.ind`/`.ini` distintos. **Es el mejor lugar para copiar el código de WASD y pantalla completa** si se va por la opción (a). |
| [ao-org/argentum-online-client-classic](https://github.com/ao-org/argentum-online-client-classic) | VB6 | AGPL-3.0 | 2026-12-11 | sí | sí | sí | AO20 | El cliente VB6 está **abandonado** (lo dice el README). Su protocolo es AO20, muy distinto. |
| [arielcamus/AO-Web-Client](https://github.com/arielcamus/AO-Web-Client) | TypeScript (navegador) | AGPL-3.0 | 2026-11-29 | teclas configurables | navegador | navegador | AO20 "classic" (`PacketId.bas`, 513 paquetes), con un puente WebSocket↔TCP | Arquitectura muy buena (puente, códecs con tests), pero el protocolo y los recursos son de AO20. Habría que rehacer todos los códecs y lectores. |
| [gasti-jm/argentum-online-lwjgl3](https://github.com/gasti-jm/argentum-online-lwjgl3) | Java 17, LWJGL3, ImGui | **sin archivo de licencia** (el README dice GPL) | 2026-11-25 | **sí, de fábrica** (`resources/keys.properties`: UP=W, LEFT=A, DOWN=S, RIGHT=D) | **sí** (`Options.fullscreen`) | vsync opcional | 0.13.0 (129 de salida y 104 de entrada), **sin cuentas** | Haría falta: cuentas, renumerar todo, mapas `.csm` y gráficos IAO. Sin licencia clara no conviene usarlo como base. |
| [brian-christopher/ArgentumOnlineGodot](https://github.com/brian-christopher/ArgentumOnlineGodot) (+ fork [scorpio21](https://github.com/scorpio21/ArgentumOnlineGodot)) | GDScript (Godot 4.4) | MIT | 2025-09-29 / 2025-11-17 | teclas en el mapa de entradas de Godot (hoy flechas; cambiarlo es trivial) | trivial en Godot (`stretch canvas_items` 800×600) | libre o vsync | 0.13.3 (cliente de Shak) | El camino de adaptación más corto: MIT y Godot. Igual faltan cuentas, renumerar unos 250 IDs, revisar cuerpos de paquete, lector `.csm`/`graficos.ind`/`.iao` y las ventanas de CoverAO. Calculo 6 a 10 semanas. |
| [jonathanhecl/Argentum](https://github.com/jonathanhecl/Argentum) | GDScript | ninguna | 2024-06-24 | — | — | — | 0.12.1 | Más viejo que el de Godot de arriba. |
| [xenzhe/ao_rs](https://github.com/xenzhe/ao_rs) | Rust + macroquad | ninguna | 2026-11-18 | sí | sí (resolución libre) | alto | **Propio** (`ao-protocol` de ese repo) | No sirve como cliente, pero es la **prueba de que Rust + macroquad con mapas `.csm` anda bien**. Sin licencia: se mira, no se copia. |
| [francollamas/ArgentumOnline-Mobile](https://github.com/francollamas/ArgentumOnline-Mobile) | Java + libGDX | ninguna | 2020-05-24 | — | — | — | 0.13 | Abandonado. |
| [dcatanzaro/argentumonlineweb-cliente](https://github.com/dcatanzaro/argentumonlineweb-cliente) | JavaScript | ninguna | 2019-11-01 | — | navegador | — | Propio (AO Web) | Otro juego. |
| [godker/Client.AO](https://github.com/godker/Client.AO) | C++ | ninguna | 2023-12-18 | — | — | — | 0.13.3 | 28 archivos: un esbozo. |

**Conclusión:** no hay otro CoverAO más nuevo que el del repo con este protocolo. AO-2027 es otro CoverAO,
con otro protocolo. Ningún cliente libre habla el protocolo de `docs-migracion/PROTOCOLO.md`: cuentas con
`ConnectAccount=0`, la numeración de IAO más `Hogar` y los paquetes propios de CoverAO.

---

## 3. Las tres opciones (plan 39)

### (a) Compilar el VB6 de `Cliente/Codigo/` con WASD, pantalla completa y FPS

- **A favor:** el protocolo coincide exactamente con el servidor (PROTOCOLO.md se verificó contra este
  `Protocol.bas`) y el aspecto sigue igual. Los cambios son chicos y están escritos en la sección 4.
- **En contra:**
  - Hace falta **Visual Basic 6** (con SP6) en **Windows**. Es un producto discontinuado y pago; la licencia
    la tiene que poner el usuario.
  - En Linux: hay intentos de correr el IDE de VB6 con Wine (por ejemplo la imagen
    [docker-vb6](https://github.com/andreluiskg/docker-vb6), que pide los discos de instalación propios),
    pero hay reportes de que el IDE no carga bien MSVBVM60 en Wine 9
    ([foro de WineHQ](https://forum.winehq.org/viewtopic.php?p=144039)). No hay una receta confiable para
    compilar sin Windows.
  - [twinBASIC](https://nolongerset.com/twinbasic-update-september-8-2026/) compila proyectos VB6, pero
    corre en Windows, todavía tiene diferencias de comportamiento y es pago (suscripción).
  - El fuente **no es el del `.exe`** que se juega. Nunca se compiló en este repo: puede tener errores, y
    cambia la numeración (`[compat] cliente_sin_hogar` pasaría a `false`).
  - Faltan `SYSINFO.OCX` (viene con VB6) e `ieframe.dll` (viene con Windows).
  - El motor sigue siendo DirectX 8 de 2005 con GDI en una ventana fija de 800×600. "Pantalla completa"
    quiere decir cambiar el monitor a 800×600, no tener más resolución.
  - Cada prueba depende de que alguien compile en su PC. Claude no puede compilar ni probar acá.
- No hay forks de este código con WASD. ao-libre sí lo tiene en su VB6 (0.13), y de ahí se toma la idea de
  "la última tecla apretada gana".
- **Esfuerzo:** preparar VB6 y lograr que el fuente compile, 2 a 5 días. Aplicar la sección 4, 1 a 2 días.
  Probar en Windows, 2 a 3 días. **Total 1 a 2 semanas**, si hay alguien con Windows y VB6 dispuesto.

### (b) Adaptar un cliente libre

La mejor base es **Godot (brian-christopher, MIT, 0.13.3)**. La alternativa es ao-libre, pero ése es VB6 y
tiene los mismos problemas de compilación que (a). Lo que habría que hacer:
- renumerar unos 250 paquetes y revisar el cuerpo de cada uno (cuentas, `AddPJ`, paquetes propios de
  CoverAO);
- leer mapas `.csm` de IAO en lugar de `.map`;
- leer `graficos.ind` de IAO, `Graficos.iao` o los `.bmp`, y los `.ind` de cuerpos y cabezas;
- rehacer las ventanas propias de CoverAO.

**Esfuerzo: 6 a 10 semanas.** En la práctica se reescriben la red y los recursos, y se conserva la parte de
dibujar.

### (c) Cliente propio (Rust + macroquad) — **recomendado**

- **Lo que ya existe en `server-rs/`:**
  - `crates/ao-protocol` tiene **los dos sentidos**: `ClientPacket::encode`, `ServerPacket::decode`,
    los tipos de `clsByteQueue` y la compatibilidad sin `Hogar`. Es el protocolo exacto del servidor, ya
    probado.
  - `crates/ao-editor/src/csm.rs` lee y escribe los mapas `.csm`.
  - `crates/ao-editor/src/recursos.rs` lee `graficos.ind`, `personajes.ind`, `cabezas.ind` y
    `particulas.ini`.
  - `tools/iao.py` documenta `Graficos.iao`, aunque también se pueden leer directo los `.bmp` de
    `Cliente/Graficos/`.
  - `docs-migracion/FORMATOS.md` documenta los formatos.
- Lo que da macroquad sin trabajo: ventana con resolución libre y **pantalla completa** (`fullscreen`),
  vsync o tope de FPS configurable, **WASD y flechas**, OpenGL en Windows, Linux y Mac. No hay dispositivo que
  "se pierda" al cambiar de ventana.
- Se puede compilar para Windows desde acá (`x86_64-pc-windows-gnu`) y **probar automáticamente contra el
  servidor Rust** en la misma máquina, sin depender de que alguien tenga Windows para cada cambio.
- **Fases y esfuerzo:**
  1. Ventana, carga de recursos y dibujo de un mapa: 1 semana.
  2. Login de cuenta, lista de personajes, entrar, caminar con WASD, otros personajes y NPCs, chat: 1 a 2
     semanas.
  3. Combate, hechizos, inventario, oro, barra de estado, sonidos WAV y MIDI: 1 a 2 semanas.
  4. Ventanas secundarias (comercio, banco, herrería, carpintería, clanes, party, opciones, panel de GM):
     4 a 8 semanas.

  **Jugable en 3 a 5 semanas; igual al viejo en 2 a 3 meses.**
- Riesgo: se pierde el aspecto exacto de las ventanas de VB6. Se pueden reusar las imágenes de `Interfaces/`
  para que se vea parecido.
- El `.exe` viejo puede seguir funcionando con el servidor todo el tiempo que haga falta: no se rompe nada.

---

## 4. Cambios propuestos al fuente VB6 (por si alguien compila)

Rutas relativas a `Cliente/Codigo/`. No se aplicaron, porque `Cliente/` no se toca y no se pueden compilar.

### 4.1 WASD (y flechas) sin mover al personaje mientras se escribe

`Class Modules/clsCustomKeys.cls`, `LoadDefaults`. W, A, S y D pasan a mover. Agarrar pasa a la Q y domar a
la Y, que no están usadas.

```diff
-    mappedKeys(eKeyType.mKeyUp) = KeyCodeConstants.vbKeyUp
-    mappedKeys(eKeyType.mKeyDown) = KeyCodeConstants.vbKeyDown
-    mappedKeys(eKeyType.mKeyLeft) = KeyCodeConstants.vbKeyLeft
-    mappedKeys(eKeyType.mKeyRight) = KeyCodeConstants.vbKeyRight
+    mappedKeys(eKeyType.mKeyUp) = KeyCodeConstants.vbKeyW
+    mappedKeys(eKeyType.mKeyDown) = KeyCodeConstants.vbKeyS
+    mappedKeys(eKeyType.mKeyLeft) = KeyCodeConstants.vbKeyA
+    mappedKeys(eKeyType.mKeyRight) = KeyCodeConstants.vbKeyD
@@
-    mappedKeys(eKeyType.mKeyGetObject) = KeyCodeConstants.vbKeyA
+    mappedKeys(eKeyType.mKeyGetObject) = KeyCodeConstants.vbKeyQ
@@
-    mappedKeys(eKeyType.mKeyTamAnimal) = KeyCodeConstants.vbKeyD
+    mappedKeys(eKeyType.mKeyTamAnimal) = KeyCodeConstants.vbKeyY
```

(Aparte: `mKeyTakeScreenShot` y `mKeyExitGame` están las dos en F12. Conviene pasar la salida a otra tecla.)

`Modules/General.bas`, `CheckKeys`. Hoy se mueve con `GetKeyState(...)` y **no mira si el chat está
abierto**. Con letras, escribir "hola" haría caminar al personaje. Las flechas siguen andando siempre, aunque
el chat esté abierto.

```diff
+'Con el chat (o cualquier cuadro de texto) activo, las letras escriben: sólo mueven las flechas.
+Private Function EscribiendoTexto() As Boolean
+    On Error Resume Next
+    EscribiendoTexto = frmMain.SendTxt.Visible
+    If Not EscribiendoTexto Then EscribiendoTexto = (TypeOf Screen.ActiveControl Is TextBox)
+End Function
+
+Private Function TeclaMover(ByVal Tecla As eKeyType, ByVal Flecha As Integer) As Boolean
+    If GetKeyState(Flecha) < 0 Then TeclaMover = True: Exit Function
+    If EscribiendoTexto() Then Exit Function
+    TeclaMover = (GetKeyState(CustomKeys.BindedKey(Tecla)) < 0)
+End Function
+
 Private Sub CheckKeys()
@@
-            If GetKeyState(CustomKeys.BindedKey(eKeyType.mKeyUp)) < 0 Then
+            If TeclaMover(eKeyType.mKeyUp, vbKeyUp) Then
                 Call MoveTo(NORTH)
@@
-            If GetKeyState(CustomKeys.BindedKey(eKeyType.mKeyRight)) < 0 Then
+            If TeclaMover(eKeyType.mKeyRight, vbKeyRight) Then
                 Call MoveTo(EAST)
@@
-            If GetKeyState(CustomKeys.BindedKey(eKeyType.mKeyDown)) < 0 Then
+            If TeclaMover(eKeyType.mKeyDown, vbKeyDown) Then
                 Call MoveTo(SOUTH)
@@
-            If GetKeyState(CustomKeys.BindedKey(eKeyType.mKeyLeft)) < 0 Then
+            If TeclaMover(eKeyType.mKeyLeft, vbKeyLeft) Then
                 Call MoveTo(WEST)
@@
-            kp = (GetKeyState(CustomKeys.BindedKey(eKeyType.mKeyUp)) < 0) Or _
-                GetKeyState(CustomKeys.BindedKey(eKeyType.mKeyRight)) < 0 Or _
-                GetKeyState(CustomKeys.BindedKey(eKeyType.mKeyDown)) < 0 Or _
-                GetKeyState(CustomKeys.BindedKey(eKeyType.mKeyLeft)) < 0
+            kp = TeclaMover(eKeyType.mKeyUp, vbKeyUp) Or TeclaMover(eKeyType.mKeyRight, vbKeyRight) Or _
+                 TeclaMover(eKeyType.mKeyDown, vbKeyDown) Or TeclaMover(eKeyType.mKeyLeft, vbKeyLeft)
```

Las acciones con letras de `frmMain.Form_KeyUp` ya están dentro de `If (Not SendTxt.Visible)`. Para que
las teclas cambiadas en "Configurar teclas" queden guardadas, hay que descomentar en `LoadCustomKeys` y
`SaveCustomKeys` el `Open`/`Get`/`Put`. Conviene usar un archivo nuevo (`init\Teclas.bin`, 52 bytes = 26
`Integer`): el `Init/BindKeys.bin` del repo tiene 40 bytes y es de otra versión. Opcional, para que se sienta
"moderno": que gane la última tecla apretada, como hace `keysMovementPressedQueue` en
`ao-libre/ao-cliente/CODIGO/General.bas`.

### 4.2 Pantalla completa (a 800×600, sin preguntar cada vez)

`Modules/mod_Resolucion.bas`:

```diff
-Private Const CDS_TEST As Long = &H4
+Private Const CDS_FULLSCREEN As Long = &H4      'el nombre CDS_TEST era incorrecto (CDS_TEST = &H2)
+Private Const DISP_CHANGE_SUCCESSFUL As Long = 0
+Private Declare Function GetPrivateProfileString Lib "kernel32" Alias "GetPrivateProfileStringA" _
+    (ByVal sec As String, ByVal key As String, ByVal def As String, ByVal buf As String, _
+     ByVal size As Long, ByVal file As String) As Long
+
+Public Function QuierePantallaCompleta() As Boolean
+    Dim b As String * 8
+    GetPrivateProfileString "VIDEO", "PantallaCompleta", "0", b, 8, App.Path & "\Init\Opciones.ini"
+    QuierePantallaCompleta = (Val(b) = 1)
+End Function
@@ SetResolution
-            .dmBitsPerPel = 16
+            .dmBitsPerPel = 32                  'Windows 10/11 casi no tiene modos de 16 bits
         End With
-        lRes = ChangeDisplaySettings(MidevM, CDS_TEST)
+        lRes = ChangeDisplaySettings(MidevM, CDS_FULLSCREEN)
+        If lRes <> DISP_CHANGE_SUCCESSFUL Then bNoResChange = True: Exit Sub
+        frmMain.Move 0, 0
     Else
         bNoResChange = True
-        MidevM.dmFields = DM_BITSPERPEL
-        MidevM.dmBitsPerPel = 16
-        lRes = ChangeDisplaySettings(MidevM, CDS_TEST)
         frmMain.WindowState = vbNormal
@@ ResetResolution
-    If Not bNoResChange Then
-        ... (todo el bloque)
-    Else
-        ... (todo el bloque)
-    End If
+    If Not bNoResChange Then Call ChangeDisplaySettings(ByVal 0&, 0)   'vuelve al modo del registro
```

`Modules/General.bas`, `Main`:

```diff
-    If MsgBox("CoverAO Desea cambiar la Resolucion a cantalla completa? ", vbYesNo, "Resolucion") = vbYes Then
-Call Resolution.SetResolution
-End If
+    If Resolution.QuierePantallaCompleta() Then Call Resolution.SetResolution
```

Y en `frmOpciones` iría una casilla "Pantalla completa (al reiniciar)" que escriba `[VIDEO]
PantallaCompleta=1` en `Init\Opciones.ini`. **Antes hay que hacer 4.3**: el cambio de modo hace perder el
dispositivo Direct3D.

### 4.3 Que no se cierre al cambiar de ventana (dispositivo perdido)

`Class Modules/clsEngineDX8.cls`:

```diff
+Private Const D3DERR_DEVICELOST As Long = &H88760868
+Private Const D3DERR_DEVICENOTRESET As Long = &H88760869
+Private D3DPP As D3DPRESENT_PARAMETERS        'se guarda para Reset
@@ Init
-    With D3DWindow
+    With D3DPP
         .Windowed = True
-        .SwapEffect = D3DSWAPEFFECT_COPY
+        .SwapEffect = D3DSWAPEFFECT_DISCARD
@@
-   Set D3DDevice = D3D.CreateDevice(D3DADAPTER_DEFAULT, D3DDEVTYPE_HAL, frmMain.hwnd, D3DCREATE_SOFTWARE_VERTEXPROCESSING, _
-                                                            D3DWindow)
+    On Error Resume Next
+    Set D3DDevice = D3D.CreateDevice(D3DADAPTER_DEFAULT, D3DDEVTYPE_HAL, frmMain.hwnd, _
+                                     D3DCREATE_HARDWARE_VERTEXPROCESSING, D3DPP)
+    If D3DDevice Is Nothing Then Set D3DDevice = D3D.CreateDevice(D3DADAPTER_DEFAULT, D3DDEVTYPE_HAL, _
+                                     frmMain.hwnd, D3DCREATE_SOFTWARE_VERTEXPROCESSING, D3DPP)
+    On Error GoTo 0
-    D3DDevice.SetVertexShader FVF
-    ... (los SetRenderState / SetTextureStageState de Init)
+    Call AplicarEstados
@@
+Private Sub AplicarEstados()
+    D3DDevice.SetVertexShader FVF
+    D3DDevice.SetRenderState D3DRS_LIGHTING, False
+    D3DDevice.SetRenderState D3DRS_SRCBLEND, D3DBLEND_SRCALPHA
+    D3DDevice.SetRenderState D3DRS_DESTBLEND, D3DBLEND_INVSRCALPHA
+    D3DDevice.SetRenderState D3DRS_ALPHABLENDENABLE, True
+    D3DDevice.SetRenderState D3DRS_POINTSIZE, FToDW(2)
+    D3DDevice.SetTextureStageState 0, D3DTSS_ALPHAOP, D3DTOP_MODULATE
+    D3DDevice.SetRenderState D3DRS_POINTSPRITE_ENABLE, 1
+    D3DDevice.SetRenderState D3DRS_POINTSCALE_ENABLE, 0
+End Sub
+
+'True si se puede dibujar este cuadro.
+Private Function DispositivoListo() As Boolean
+    Select Case D3DDevice.TestCooperativeLevel
+        Case 0: DispositivoListo = True
+        Case D3DERR_DEVICENOTRESET
+            On Error Resume Next
+            D3DDevice.Reset D3DPP                     'texturas en D3DPOOL_MANAGED: sobreviven
+            If Err.Number = 0 Then Call AplicarEstados: DispositivoListo = True
+        Case Else                                     'D3DERR_DEVICELOST: esperar
+    End Select
+End Function
@@ Render
 If UserCharIndex = 0 Then Exit Sub
+If Not DispositivoListo() Then Exit Sub
+On Error GoTo Perdido
 ...
 D3DDevice.Present ByVal 0, ByVal 0, 0, ByVal 0
 ...
+Exit Sub
+Perdido:                                              'Present falló: se reintenta el próximo cuadro
 End Sub
@@ DrawInv
+    If Not DispositivoListo() Then Exit Sub
+    On Error Resume Next
```

Hay que revisar `Engine_Font_Initialize`: si crea recursos en `D3DPOOL_DEFAULT`, hay que liberarlos antes
del `Reset` y volver a crearlos después. Las texturas de `clsTexManager` usan `D3DPOOL_MANAGED`
(`clsTexManager.cls:133`), así que no hay que hacer nada con ellas. ao-libre hace lo mismo en
`CODIGO/Motor/mDx8_Engine.bas` (`TestCooperativeLevel = D3DERR_DEVICENOTRESET` → reinit).

### 4.4 FPS

Con 4.3 ya se usa la placa de video para los vértices y `DISCARD`, y los FPS suben. Para no gastar la CPU,
en `Main` se puede agregar un tope configurable (`[VIDEO] TopeFPS=144`): esperar con `Sleep 1` mientras
`GetTickCount - ultimoCuadro < 1000 \ TopeFPS`. También se puede activar vsync con
`D3DPP.SwapEffect = D3DSWAPEFFECT_COPY_VSYNC`. Pasar de ~700 a 1800 FPS exige juntar todo en lotes, como
`clsBatch` de ao-libre. No vale la pena: el monitor no lo muestra.

### 4.5 Arreglos de paso

- `frmOpciones.Check1_Click`: `Slider1(1)` → `Slider1(2)` (es lo mismo que el parche binario de 1.3).
- `cmdViewMap_Click` ya hace `Mapa.Show` en el fuente.

---

## 5. Cambios hechos en `server-rs/tools/armar-cliente.py`

1. **`PARCHE_SONIDO`**: un byte en la copia de `Cover AO.exe` (offset `0x36df20`, `6a 01` → `6a 02`), con
   firma única de 34 bytes. Si la firma no está o aparece dos veces, el script se detiene. Destildar "Sonido
   habilitado" ya no cierra el juego (sección 1.3). Se verificó que el `.exe` armado difiere del original
   sólo en ese byte, más los cambios de IP y de noticias que ya estaban. **Falta probarlo en Windows.**
2. **`Mapa del mundo/`** en el ZIP: `Cover AO.jpg`, `Superficie.jpg` e `Inframundo.jpg`. Las dos últimas
   salen de `Cliente/Codigo/Mapa.frx` (formato `.frx`: u32 largo, `lt\0\0`, u32 largo, datos), y el
   script comprueba que sean JPEG. El `LEEME.txt` explica que el botón no hace nada.
3. Se probó armando el cliente en una carpeta temporal (`--ip 10.0.0.1`): se arma completo, con las 3
   imágenes y el `.exe` parcheado.

No se puede regenerar nada para el botón del mapa ni para la pantalla completa: al `.exe` le falta código, no
archivos.
