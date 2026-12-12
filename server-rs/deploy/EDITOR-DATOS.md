# Editor de datos del juego (bichos, objetos, hechizos, balance, GMs)

`ao-dateditor` es un programa que abre una página web **en tu propia PC** para editar los datos
del juego sin tocar los `.dat` a mano: NPCs y criaturas, objetos, hechizos, el balance de clases
y razas, la lista de GMs y el resto de la configuración de `Servidor/`.

- No necesita internet y nadie más lo puede abrir: escucha sólo en tu PC
  (`http://127.0.0.1:8766`).
- Guarda los archivos **igual que estaban**, cambiando sólo las líneas que tocaste: respeta
  comentarios, orden, mayúsculas, espacios, saltos de línea y la codificación (Windows-1252, y
  `obj.dat`, que está en UTF-16). Las tildes y la ñ no se rompen.
- Antes de guardar revisa que los números entren donde el juego los guarda (un valor fuera de
  rango hace que el servidor deje de cargar todos los objetos o hechizos que vienen después).

## 1. Cómo abrirlo

Hace falta tener Rust instalado una sola vez (es lo mismo que para el servidor, ver
`WINDOWS.md` paso 1).

### Windows

En una consola (`cmd` o PowerShell), dentro de la carpeta `server-rs` del repo:

```bat
cargo build --release --bin ao-dateditor
target\release\ao-dateditor.exe
```

Se abre solo el navegador. Si no, entrá a <http://127.0.0.1:8766>. Las veces siguientes podés
hacer doble clic en `server-rs\target\release\ao-dateditor.exe` (encuentra la carpeta
`Servidor\` del repo solo). Para cerrarlo: **Ctrl+C** en la consola o cerrar esa ventana.

### Linux

```sh
cd server-rs
cargo build --release --bin ao-dateditor
./target/release/ao-dateditor
```

### Opciones

| Opción | Qué hace |
|---|---|
| `--salida CARPETA` | Dónde guarda los archivos editados. Por defecto `datos-editados/` en la raíz del repo (al lado de `Servidor/`). |
| `--escribir-en-repo` | Guarda **directo** en `Servidor/` del repo. Antes del primer cambio de cada archivo deja una copia `NOMBRE.bak` al lado. |
| `--servidor CARPETA` | La carpeta `Servidor/` a editar, si no la encuentra solo. |
| `--puerto N` | Otro puerto (por defecto 8766), por si el 8766 está ocupado. |
| `--no-abrir` | No abre el navegador al arrancar. |
| `--cliente CARPETA` | La carpeta `Cliente/` de donde saca los gráficos para las vistas previas (por defecto la que está al lado de `Servidor/`). Sin ella el editor funciona igual, sin imágenes. |
| `--salida-cliente CARPETA` | Dónde guarda los íconos nuevos subidos. Por defecto `cliente-editado/` en la raíz del repo. |

**Usalo siempre sin opciones.** Todo lo que guardes va a `datos-editados/`, que es parte del
repo y es lo que se despliega encima de `Servidor/`. Si cerrás el editor y lo volvés a abrir,
**sigue desde lo que guardaste** en `datos-editados/` (arriba de la página te avisa).
**No borres `datos-editados/`**: ahí están todos los cambios del juego.

⚠️ No uses `--escribir-en-repo`: escribe en `Servidor/`, que tiene los datos originales y no se
toca. Los `.bak` que deja están en `.gitignore`.

Los archivos se guardan en Windows-1252 con saltos de línea LF, igual que los de `Servidor/`.
El `.gitattributes` del repo hace que Git los suba siempre con LF aunque los edites en Windows.

## 2. Las pantallas

Arriba a la izquierda dice dónde se están guardando los cambios. En todas las pantallas lo que
cambiaste se pinta de amarillo hasta que tocás **Guardar**; si querés salir sin guardar te
pregunta.

### NPCs, Objetos, Hechizos

- A la izquierda, la lista con buscador: escribí el número (`500`) o parte del nombre
  (`murcie`, sin importar tildes).
- Al elegir uno aparece el formulario con **todas** las claves que tiene en el archivo,
  agrupadas (Básico, Vida y combate, Recompensa, Comportamiento, Comercio/inventario, ...),
  con el nombre en castellano, la clave real abajo en gris y una ayuda corta.
  - Los campos con valores fijos (tipo de NPC, movimiento, tipo de objeto, tipo de poción,
    objetivo del hechizo...) son listas desplegables.
  - Donde va un número de objeto, hechizo o NPC, muestra al lado el nombre (`→ Manzana Roja`)
    o avisa si no existe.
  - En **Experiencia que da** y **Oro que da** muestra lo que da de verdad: el juego multiplica
    `GiveEXP` por 200 y `GiveGLD` por 40.
  - Las claves que el editor no conoce igual aparecen ("Otras claves") y se editan como texto.
  - "Claves que el servidor no usa": están en el archivo pero el servidor actual no las lee
    (por ejemplo `LocaleID`, `ObjVendido1`); cambiarlas no hace nada.
- **Inventario / drops de un NPC** (`Obj1`..`ObjN`): una fila por objeto con número, cantidad y
  probabilidad. En comerciantes es lo que venden (la probabilidad no se usa); en criaturas es lo
  que pueden tirar al morir, cada objeto con su probabilidad en % (`Obj1=38-1-5` = 5 %; vacía =
  9 %). `+ Agregar`, `↑` para subir y `✕` para quitar; la cantidad
  (`NROITEMS`) se ajusta sola. Lo mismo para los hechizos que lanza (`Sp1`..) y las frases
  (`Exp1`..). En objetos, la lista "Clases que NO lo pueden usar" (`CP1`..) usa las clases que
  conoce el juego; si en el archivo hay una que el juego no conoce (p.ej. `DRAKKAR`) lo avisa.
- **Objetos: formulario por tipo** (D-130). Arriba, un recuadro explica qué hace ese tipo en el
  juego, si un objeto nuevo de ese tipo funciona solo y un ejemplo real. Los campos se ordenan en
  "Básico", "«Tipo»: lo que usa este tipo" (sólo lo que el servidor lee para ese tipo; con
  <b>*</b> los obligatorios, que aparecen aunque falten) y "Claves que este tipo no usa" (sobran,
  no hacen nada). Al cambiar el tipo o el subtipo el formulario se rearma.
- **Gráficos** (D-132, D-133): al lado del ícono (`GrhIndex`) y de lo que se ve equipado (`Anim`
  de armas, cascos y escudos; `NumRopaje` de armaduras) se ve la imagen. **Elegir…** abre un
  buscador (los que usan los objetos del juego, por nombre, o todos por número). **Subir PNG
  nuevo…** da de alta un ícono nuevo en `cliente-editado/` (ver [CREAR-ITEMS.md](CREAR-ITEMS.md)).
- **Ponerlo a la venta o como drop** (D-135): arriba del formulario de un objeto, se elige el NPC,
  la cantidad y la probabilidad y el editor agrega la línea `ObjN` al NPC.
- **Agregar un campo** que el registro no tiene (abajo de todo): por ejemplo darle defensa
  mágica a un bicho que no tenía `DEFm`. Si un campo falta, el juego lo toma como 0.
- **✕ al lado de un campo**: quita esa línea del archivo (se puede deshacer antes de guardar).
- **+ Nuevo copiando este**: crea uno nuevo igual al que tenés abierto (con "(copia)" en el
  nombre) para modificarlo. **+ Nuevo vacío**: uno en blanco.
  - NPCs: te pregunta el número (propone el siguiente libre). Para que aparezca en el juego hay
    que ponerlo en un mapa (editor de mapas) o invocarlo con un GM.
  - Objetos y hechizos: tienen que ser el siguiente número al último, y el editor sube solo
    `NumOBJs` / `NumeroHechizos` en `[INIT]` para que el juego lo cargue.
  - Objetos: **+ Nuevo objeto (elegir tipo)** muestra una tarjeta por tipo y crea el objeto con
    valores de ejemplo de ese tipo. Guía completa: [CREAR-ITEMS.md](CREAR-ITEMS.md).
- **Marcar como borrado**: no se borra nada (borrar rompería mapas, tiendas o pergaminos que lo
  usan); agrega una línea `'EDITOR: BORRADO (no usar este registro)` y en la lista aparece
  tachado. En el juego sigue existiendo igual. Arriba del formulario, "Se usa en N lugares"
  muestra qué NPCs lo venden, qué pergaminos enseñan el hechizo, etc. (los mapas no se revisan).
- Errores (en rojo) no dejan guardar: número que no entra (por ejemplo una defensa de 40000,
  el máximo es 32767), texto donde va un número, coma en vez de punto decimal. En objetos
  (D-134), tampoco un cambio que deja el objeto roto: sin nombre, tipo o ícono, ícono que no
  existe en el cliente, campo obligatorio de su tipo que falta (arma sin daño, armadura sin
  cuerpo), tipo de poción desconocido, pergamino de un hechizo que no existe, animación fuera de
  rango. Avisos (en
  amarillo) sí dejan guardar: daño mínimo mayor que el máximo, objeto que no existe,
  `NROITEMS` que no coincide con la lista, etc.
- Después de guardar objetos u hechizos, el editor prueba cargar el archivo con el mismo
  código que el servidor y avisa si el juego cortaría la carga en algún número.

### Balance

- Tabla de multiplicadores por clase (`Balance.dat`): evasión, puntería y daño con armas y
  proyectiles, daño sin armas, escudo y vida por nivel. 1 = normal, 1.2 = 20% más. Pasá el mouse
  por el título de cada columna para ver qué hace. **Usá punto para los decimales.**
- Las clases que dicen "falta" (Sastre, Mercenario) no tienen valor en el archivo: valen 0.
  Si escribís un valor, se agrega.
- Abajo avisa de las líneas que el juego no lee (`Bandido`, `Pirata`: esas clases no existen en
  el juego).
- Modificadores de atributos por raza, reparto de vida al subir de nivel (`E1..E5` y `S1..S4`,
  cada grupo tiene que sumar 100, la pantalla muestra la suma), recupero de maná y party.
- **Experiencia por nivel**: tabla de cuánta experiencia hace falta para pasar de cada nivel.
  Está fija en el código del servidor (`ao-game/src/niveles.rs`), no en un archivo, así que acá
  sólo se ve (sirve para decidir cuánta experiencia dan los bichos).

### GMs

Las listas de `Server.ini`: Dioses, SemiDioses, Consejeros, RolesMasters y Admines. Escribí el
nombre del personaje, **Guardar**, y el editor actualiza los `Dios1=`, `Dios2=`... y la cantidad
en `[INIT]`. El servidor revisa esta lista cada vez que alguien entra: el GM nuevo tiene que
salir y volver a entrar (no hace falta `/RELOADSINI`).

### Ciudades por facción

`Dat/CiudadesFaccion.dat`: qué mapas son de qué facción (`Real`, `Milicia`, `Caos` o `Neutral`),
a qué ciudad pertenecen y si son zona segura para los de su facción (por defecto sí; destildá
*Segura* para escribir `Segura=0`). Una fila por mapa: cambiá la facción o la ciudad y
**Guardar**; **Quitar** borra el mapa del archivo; la última fila agrega uno nuevo. Marca en
rojo las facciones que no existen o los mapas repetidos. Si el archivo no existe todavía, se crea
al guardar el primero.

### Otros archivos

Edición directa, clave por clave, de `Server.ini` (intervalos, máximo de usuarios, objetos de
facción...), `Balance.dat`, `Invokar.dat`, `Ciudades.Dat`, armas y armaduras del herrero,
objetos del carpintero y `Motd.ini`. Con un filtro para buscar claves. Muestra ayudas donde las
conoce (por ejemplo, los intervalos están en milisegundos; `IntervaloWS` en minutos) y el
nombre del objeto o NPC cuando el valor es un número de objeto o NPC.

### Cambios

Lista de todo lo que guardaste desde que abriste el editor: archivo, bloque, clave, valor
anterior y nuevo.

## 3. Cómo llevar los cambios al juego

También está en el botón **"¿Cómo llevo los cambios al juego?"** de arriba a la derecha, con la
lista de los archivos que tocaste.

1. **No hace falta copiar nada.** El editor guarda en `datos-editados/` (al lado de `Servidor/`,
   con la misma forma), y el despliegue copia esa carpeta **encima** de los datos originales.
   `Servidor/` queda intacto. Si tenés el repo con `sparse-checkout`, incluí la carpeta:
   `git sparse-checkout set Cliente Servidor datos-editados`.
   **No edites ni subas estos archivos desde la web de GitHub**: los guarda en otra codificación
   y se rompen las tildes.
2. **Commit y push** (GitHub Desktop, o `git add datos-editados && git commit -m "Balance" && git push`).
   En el diff tienen que verse sólo las líneas que cambiaste.
3. **El pipeline hace el resto**: prueba, sube los datos al servidor y lo reinicia (1-2 minutos;
   los conectados se desconectan unos segundos). Con el reinicio se aplica todo, también
   `Balance.dat`.
4. **Para probar sin esperar un reinicio**, con un personaje GM:

   | Comando | Recarga | Ojo |
   |---|---|---|
   | `/RELOADNPCS` | `Dat/NPCs.dat` | Los bichos que ya están en el mapa no cambian; los cambios se ven en los que aparecen o reaparecen después. |
   | `/RELOADOBJ` | `Dat/obj.dat` | |
   | `/RELOADHECHIZOS` | `Dat/Hechizos.dat` | |
   | `/RELOADSINI` | `Server.ini` | Intervalos y opciones. `MaxUsers` sólo cambia al reiniciar. |

   Estos comandos recargan los archivos que hay **en el servidor**, no los de tu PC: sirven
   después de que el pipeline subió los datos, o si copiaste el archivo a mano a
   `/opt/coverao/data/` (el próximo despliegue lo vuelve a pisar con el del repo).
   `Balance.dat`, `Invokar.dat`, `Ciudades.Dat` y herrería/carpintería no tienen comando: se
   leen al arrancar.

Estos cambios son del servidor, pero el pipeline además arma el parche del cliente nuevo con los
datos de objetos y criaturas (nombre, ícono, descripción, drops) y con los íconos subidos en
`cliente-editado/`: los jugadores los reciben solos al abrir el juego. Si subiste íconos, incluí
`cliente-editado/` en el commit.

### Si un GM nuevo no toma en el servidor

El servidor guarda una copia propia de `Server.ini` en su carpeta de estado
(`/var/lib/coverao/Server.ini`) la primera vez que se bate el récord de usuarios conectados, y
desde ese momento **lee la lista de GMs de esa copia**, no de la del repo. Si agregaste un GM,
desplegaste y no le da los comandos, hay que editar también esa copia en el VPS (o borrarla para
que vuelva a usar la del repo; se pierde sólo el número de récord).

## 4. Problemas comunes

- **"no pude abrir 127.0.0.1:8766"**: ya hay otro editor abierto (cerralo) o usá `--puerto 8767`.
- **"no encontré la carpeta Servidor/"**: corré el programa desde dentro del repo o pasá
  `--servidor C:\ruta\al\repo\Servidor`.
- **"cambió fuera del editor desde que lo abriste"**: abriste el mismo archivo con otro
  programa y lo guardaste. El editor no lo pisa: tocá **Releer archivos del disco** (arriba,
  en la franja que dice dónde se guarda) y volvé a hacer el cambio.
- **"el carácter X no existe en Windows-1252"**: algunos símbolos (emojis, letras de otros
  alfabetos) no se pueden guardar en estos archivos. Las tildes, la ñ, ¡ y ¿ sí.
