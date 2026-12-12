# Editor de mapas

`ao-editor` es un programa que abre una página web **en tu propia PC** para ver y editar los
mapas del juego (`mapaN.csm`). No hace falta internet ni instalar nada más que Rust para
compilarlo. Funciona igual en Windows y en Linux.

Lo que se puede hacer:

- ver cualquier mapa con los gráficos reales del juego (capas 1 a 4, NPCs, objetos), con zoom,
  grilla y mostrando u ocultando cada capa;
- pintar gráficos en cualquier capa, borrar, deshacer y rehacer;
- poner y sacar bloqueos, triggers, salidas (teleports), luces y partículas;
- poner y sacar NPCs y objetos buscándolos por nombre;
- cambiar las propiedades del mapa (nombre, música, zona, terreno, seguro, etc.);
- crear un mapa nuevo vacío o duplicar uno existente con otro número;
- guardar.

**Por defecto el editor no toca los mapas originales**: guarda lo que hacés en
`datos-editados/Maps/` del repo. Con un push, el despliegue los pone en el servidor y en el
parche del cliente (ver "Llevar los cambios al juego").

## 1. Compilar y abrir

Necesitás Rust (una sola vez):

- **Windows:** bajá `rustup-init.exe` de https://rustup.rs, elegí la opción por defecto
  (`stable-x86_64-pc-windows-msvc`) y aceptá instalar las "Build Tools for Visual Studio".
- **Linux:** `curl https://sh.rustup.rs -sSf | sh`.

Después, en una consola (en Windows: `cmd` o PowerShell) parado en la carpeta `server-rs` del
repo:

```sh
cargo run --release -p ao-editor -- --datos ..
```

(`--datos` es la carpeta del repo, la que tiene `Servidor/` y `Cliente/`; desde `server-rs` es
`..`.) La primera vez tarda un par de minutos en compilar. Cuando dice
`Editor listo en http://127.0.0.1:8765/` se abre solo el navegador; si no, abrí esa dirección a
mano (Chrome, Edge o Firefox).

Para cerrar el editor: **Ctrl+C** en la consola (o cerrar la ventana). Lo que no guardaste se
pierde; la página avisa si intentás cerrarla con cambios sin guardar.

Una vez compilado también podés ejecutar directamente el programa:
`server-rs\target\release\ao-editor.exe --datos ..` (Windows) o
`server-rs/target/release/ao-editor --datos ..` (Linux).

### Opciones

| Opción | Qué hace |
|---|---|
| `--datos CARPETA` | Carpeta del repo. Si no la ponés, la busca desde la carpeta actual hacia arriba. |
| `--salida CARPETA` | Dónde se guardan los mapas editados. Por defecto `datos-editados/Maps/` del repo. |
| `--escribir-en-repo` | Guarda **directamente** en `Servidor/Maps/` y `Cliente/Recursos/` (ver más abajo). |
| `--puerto N` | Puerto de la página (por defecto 8765). Usalo si dice "no pude escuchar". |
| `--host IP` | Por defecto `127.0.0.1` (sólo tu PC). No lo cambies salvo que sepas lo que hacés: el editor no tiene contraseña. |
| `--no-abrir` | No abre el navegador solo. |
| `--ayuda` | Muestra la ayuda. |

Ejemplo con todo: `cargo run --release -p ao-editor -- --datos .. --salida C:\mis-mapas --puerto 9000`.

## 2. Usar el editor

### Abrir un mapa

Arriba a la izquierda escribí el número de mapa y apretá **Abrir** (o Enter). El desplegable de
al lado elige de dónde leerlo:

- **Abrir: editado o original** (lo normal): si ya guardaste ese mapa en la carpeta de salida,
  abre tu versión; si no, el original del servidor.
- **original del servidor** / **original del cliente**: el archivo del repo, ignorando lo
  editado.
- **editado (salida)**: sólo tu versión guardada.

Arriba a la derecha se ve el número, el nombre, de dónde salió y si hay cambios sin guardar
(●). Abajo a la derecha, el archivo que se abrió.

Si aparece el aviso **"Este mapa es DISTINTO en el cliente y en el servidor"**: hay 23 mapas en el
repo que no coinciden entre `Cliente/Recursos` y `Servidor/Maps` (por ejemplo el 16, 20, 41,
112 y 852). El editor abre la versión del servidor; cuando los guardes y los lleves al juego,
quedan iguales en los dos lados.

### Moverse

- **Rueda del mouse:** acercar / alejar (o los botones − y + de arriba, o las teclas `+` `-`).
- **Mover el mapa:** arrastrar con la rueda apretada, o mantener **Espacio** y arrastrar, o las
  **flechas** del teclado (con Shift va más rápido).
- **Doble click en una salida** (con la pestaña Salidas abierta): abre el mapa al que lleva.

Al pasar el mouse por el mapa, abajo a la izquierda aparecen **X e Y** de la casilla y todo lo
que tiene: gráfico de cada capa, si está bloqueada, trigger, salida, NPC, objeto, luz y
partícula.

### Ver / ocultar

En el recuadro **Ver** (abajo a la izquierda) se prenden y apagan: capas 1 a 4, bloqueos (rojo),
triggers (colores con `T` y el número), salidas (azul con `→` y el mapa destino), NPCs (cuadro
amarillo), objetos (cuadro verde), luces (punto y círculo de alcance), partículas (rombo
violeta), **Grilla** (tecla `G`) y **Animar** (mueve el agua, las antorchas, etc.).

Consejo: la **capa 4 son los techos** y tapan lo que hay adentro de las casas. Apagala para
editar el interior.

### Cómo se edita (vale para todas las pestañas)

Elegí la pestaña (Gráficos, Bloqueos, Triggers, Salidas, NPCs, Objetos, Luces, Partículas) y el
modo:

- **Poner** (click izquierdo): pone lo elegido en la casilla. En Gráficos, Bloqueos y Triggers
  se puede **arrastrar** para pintar y elegir un **pincel** de 1×1, 3×3 o 5×5.
- **Quitar** (o **click derecho** en cualquier modo): saca lo que haya en la casilla.
- **Copiar** (o **Alt + click**): toma lo que hay en la casilla y lo deja elegido (como el
  cuentagotas de un programa de dibujo).

**Deshacer:** `Ctrl+Z` o el botón ↶. **Rehacer:** `Ctrl+Y` (o `Ctrl+Shift+Z`) o ↷. Cada
arrastre cuenta como un solo paso.

### Gráficos (pintar)

1. Elegí la **capa**: 1 piso, 2 (detalles del piso, bordes), 3 objetos (árboles, paredes,
   carteles) o 4 techos.
2. Elegí el gráfico (**Grh**): escribí el número, o navegá la grilla de miniaturas con
   **Ver desde** y ◀ ▶, o usá **Copiar** sobre el mapa. Debajo del número se ve la vista previa y
   el archivo `.bmp` del que sale.
3. Click (o arrastrar) en el mapa. En modo Poner, al pasar el mouse se ve el gráfico semitransparente
   donde va a quedar.

Los gráficos grandes (árboles, casas) se apoyan en la casilla donde hacés click igual que en el
juego: centrados a lo ancho y "parados" sobre la casilla.

### Bloqueos

Las casillas rojas no se pueden caminar. Pintá o quitá con el pincel. El botón **Bloquear los
bordes del mapa** bloquea todo el contorno.

### Triggers

Elegí el número de la lista o escribilo:

| N° | Significado |
|---|---|
| 1 | Bajo techo |
| 2 | Sin uso |
| 3 | Posición inválida para NPCs (los NPCs no pisan ahí) |
| 4 | Zona segura (no se puede pelear) |
| 5 | Anti piquete |
| 6 | Zona de pelea (combate libre) |
| 20 o más | Bajo techo de una casa: el cliente oculta el techo cuando entrás. Cada casa del mapa usa su propio número (20, 21, 22…). |

### Salidas (teleports)

Completá **Mapa**, **X** e **Y** de destino y hacé click donde va la salida. Para ver o copiar los
datos de una salida existente usá **Copiar** (o Alt+click) sobre ella.

### NPCs y objetos

Escribí parte del nombre (o el número) en **Buscar**, elegí de la lista (se ve la vista previa) y
hacé click en el mapa. Para objetos poné también la **cantidad**. Los nombres salen de
`Servidor/Dat/NPCs.dat` y `Servidor/Dat/obj.dat`. Un NPC que no está en `NPCs.dat` se ve como un
círculo amarillo con su número.

### Luces y partículas

- **Luces:** elegí color y rango (en casillas). Una luz por casilla. Las dibuja el cliente.
- **Partículas:** buscá por nombre (fuego, humo, fuente…; salen de `Cliente/Init/particulas.ini`).

### Propiedades

En la pestaña **Propiedades**:

- **Encabezado del .csm** (lo usan cliente y servidor): nombre, música (número de MIDI), zona
  (`CAMPO`, `CIUDAD`, `DUNGEON`), terreno (`BOSQUE`, `NIEVE`, `DESIERTO`, `INFRAMUNDO`),
  restringir (`No`/`Si`), sonido ambiente, luz base, seguro, modo batalla, backup, etc.
- **`MapaN.dat`** (sólo servidor; casi ningún mapa lo tiene): `Pk` (vacío o 0 = se puede atacar,
  1 = no), posición inicial, magia/invisibilidad/resucitar sin efecto. Si lo dejás todo vacío y
  el mapa no tenía `.dat`, no se crea.

### Mapa nuevo y duplicar

- **Nuevo:** pide el número (propone el siguiente libre) y el gráfico de piso para llenarlo.
  Queda sin guardar hasta que apretás Guardar.
- **Duplicar…:** pasa el mapa abierto (con tus cambios) a otro número. Guardá para crearlo.

Si el número ya existe, el editor pregunta antes de reemplazarlo.

⚠️ El servidor sólo carga los mapas del 1 al **851** (`NumMaps` en `Servidor/Dat/Map.dat`). Para
usar un mapa con número mayor hay que subir ese valor en `Map.dat` (en Windows-1252, ver
[EDITAR.md](EDITAR.md)). El editor lo avisa al guardar.

### Guardar

**Guardar** o `Ctrl+S`. Abajo a la derecha aparece dónde quedó. Antes de guardar se controla que
no haya nada fuera del mapa ni gráficos con número mayor a 32767 (eso haría que el juego deje el
mapa a medio cargar); si hay algo así no guarda y dice qué es.

Al guardar se escribe un archivo limpio: muchos mapas originales tienen basura al final (restos
de una versión anterior más larga) que ni el cliente ni el servidor leen; el editor no la copia,
así que el archivo puede quedar más chico que el original aunque no hayas cambiado nada.

## 3. Llevar los cambios al juego

Los mapas tienen que ser **iguales en el cliente y en el servidor**. Si no, el jugador ve una
cosa y el servidor hace otra (paredes que se atraviesan, salidas que no andan).

### Opción A (recomendada): subir `datos-editados/`

Lo guardado queda en `datos-editados/Maps/` (`mapaN.csm` y, si hace falta, `mapaN.dat`). Hacé
commit y push de esa carpeta (`git add datos-editados && git commit -m "Mapa 1" && git push`):

- el pipeline copia esos mapas **encima** de los originales en el servidor y lo reinicia;
- los `.csm` también van en el parche del cliente, así que los jugadores los reciben solos al abrir
  el juego.

Las mayúsculas no importan (`Mapa869.csm` / `mapa869.csm`): el despliegue reemplaza el original
sin dejar dos archivos.

### Opción B: que el editor escriba en el repo

```sh
cargo run --release -p ao-editor -- --datos .. --escribir-en-repo
```

Así, cada vez que guardás, el editor escribe el `.csm` en `Servidor/Maps/` **y** en
`Cliente/Recursos/` (y el `.dat` en `Servidor/Maps/`). La primera vez que pisa un archivo deja
una copia del original con `.bak` al final (`mapa1.csm.bak`); las siguientes veces no la toca,
así que el `.bak` siempre es el original. Para volver atrás, borrá el archivo y sacale el `.bak`
a la copia. No subas los `.bak` al repo.

> `Cliente/Recursos/Mapas.iao` **no hace falta regenerarlo**: el cliente no lo usa (tiene otro
> formato y el cliente lee directamente los `mapaN.csm` sueltos de `Recursos/`). Por eso el
> editor no lo toca.

### Después: servidor y jugadores

1. **Servidor:** `git commit` y `git push` de los mapas cambiados (`Servidor/Maps/…` y
   `Cliente/Recursos/…`). El pipeline sube los datos al VPS y reinicia el servidor
   (ver [EDITAR.md](EDITAR.md) y [PIPELINE.md](PIPELINE.md)). Los mapas se cargan al arrancar.
2. **Jugadores:** si cambiaste mapas del cliente (siempre que cambiás un mapa), hay que **volver
   a armar y repartir el ZIP del cliente**, porque cada jugador tiene su copia de los mapas:

   ```sh
   python3 server-rs/tools/armar-cliente.py --ip IP_DEL_VPS --zip dist/CoverAO-cliente.zip
   ```

   (en Windows: `py server-rs\tools\armar-cliente.py …`). Ver [CLIENTE.md](CLIENTE.md). Quien
   juegue con el cliente viejo va a ver el mapa viejo.

## 4. Problemas comunes

- **"no pude escuchar en 127.0.0.1:8765"**: ya hay un editor abierto (o otro programa usa ese
  puerto). Cerralo o usá `--puerto 8766`.
- **"no encontré la carpeta del repo"**: poné `--datos` con la ruta de la carpeta que tiene
  `Servidor` y `Cliente`.
- **Se ve todo negro o faltan gráficos**: el editor usa las imágenes de `Cliente/Graficos/*.bmp`
  (no `Graficos.iao`, que en el repo está vacío). Verificá que esa carpeta exista.
- **Ctrl+Z no hace nada**: hacé click en el mapa primero (si el cursor está en un cuadro de
  texto, Ctrl+Z deshace el texto).

## 5. Detalles técnicos

- Código: `server-rs/crates/ao-editor/` (Rust, servidor HTTP `tiny_http`; la página está en
  `src/web/` y queda dentro del ejecutable). Formato `.csm`: `docs-migracion/FORMATOS.md` §2.
- `cargo test -p ao-editor` lee los 873 mapas del servidor y los 873 del cliente, los vuelve a
  escribir sin cambios y verifica que salen **idénticos byte a byte** (incluida la basura del
  final), que escritos "limpios" y releídos tienen el mismo contenido, y que el parser del
  servidor (`ao-data`) lee lo mismo.
- Dibuja igual que el cliente (`clsEngineDX8.cls`): capa 1 y 2, después objetos, capa 3 y
  personajes, después capa 4; el negro de los `.bmp` es transparente.
