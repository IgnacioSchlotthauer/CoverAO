# Crear objetos nuevos

Guía corta para inventar un objeto (una espada, una poción, una armadura...) y que funcione en el
juego, todo desde el **editor de datos** (`ao-dateditor`, ver [EDITOR-DATOS.md](EDITOR-DATOS.md)
para abrirlo). No hay que tocar archivos a mano.

## Resumen

1. Abrí el editor (`target\release\ao-dateditor.exe`) → pestaña **Objetos** → **+ Nuevo objeto (elegir tipo)**.
2. Elegí el **tipo** (Arma, Armadura, Casco, Escudo, Poción, ...) y escribí el nombre.
3. Completá los campos marcados con <b>*</b> (obligatorios) y los que quieras cambiar.
   Elegí el **ícono** con **Elegir…** (o subí uno con **Subir PNG nuevo…**).
4. **Guardar cambios**. Si falta algo que el juego necesita, el editor no deja guardar y dice qué.
5. Arriba del formulario, **Ponerlo a la venta en un comerciante o como drop de una criatura**.
6. Commit y push de `datos-editados/` (y `cliente-editado/` si subiste íconos). El servidor y el
   parche de los jugadores se actualizan solos.

## 1. Crear el objeto

En **Objetos**, **+ Nuevo objeto (elegir tipo)** muestra una tarjeta por tipo. Cada tarjeta dice si un objeto
nuevo de ese tipo funciona solo (verde), con alguna limitación (amarillo) o no (gris). El editor
crea el objeto con valores razonables copiados de uno real del juego (por ejemplo, la espada nueva
arranca como la Espada Larga) y lo agrega al final de `obj.dat`, subiendo solo `NumOBJs` para que
el juego lo cargue.

El formulario se ordena según el tipo:

- **Básico**: nombre, ícono, tipo, precio, descripción.
- **«Tipo»: lo que usa este tipo**: sólo los campos que el servidor lee para ese tipo, con una
  explicación de cada uno. Los que tienen <b>*</b> son obligatorios.
- **Claves que este tipo no usa**: si copiaste un objeto de otro tipo, acá quedan las claves que
  sobran (no hacen nada; las podés quitar con ✕).

Si cambiás el **Tipo de objeto** (o el **Subtipo** en armaduras) el formulario se rearma solo.

También podés usar **+ Nuevo copiando este** desde cualquier objeto existente que se parezca a lo
que querés.

### Los tipos que funcionan

| Tipo | Qué hace en el juego | Campos clave |
|---|---|---|
| **Arma** (2) | Se equipa en la mano. Pega con «Daño mínimo/máximo». | `MinHIT`, `MaxHIT`, `Anim` (arma que se ve), `Proyectil`/`Municion` para arcos, `Apuñala`, `StaffPower` (báculos) |
| **Arma arrojadiza** (2, Subtipo 5) | Daga que se tira a distancia con la skill Armas arrojadizas; cada tiro gasta una de la pila. | `MinHIT`, `MaxHIT`, `SubTipo`=5 |
| **Herramienta** (2 con «Es herramienta») | Sirve para trabajar como la original (ver abajo). | `Herramienta` (1 a 9) |
| **Armadura** (3, Subtipo 0) | Se viste: cambia el cuerpo y resta daño. | `NumRopaje` (cuerpo), `MINDEF`/`MAXDEF`, razas y sexo |
| **Casco** (3, Subtipo 1) | Se pone en la cabeza. | `Anim` (casco que se ve), `MINDEF`/`MAXDEF`, `DefensaMagica` |
| **Escudo** (3, Subtipo 2) | En la otra mano; suma defensa. | `Anim` (escudo que se ve), `MINDEF`/`MAXDEF` |
| **Poción** (11) | Se toma con doble clic. | `TipoPocion` y sus valores (abajo) |
| **Invisibilidad** (50) | Te vuelve invisible un rato. | — |
| **Comida** (1) / **Bebida** (13) | Quita hambre / sed. | `MinHam` / `MinAgu` |
| **Pergamino** (24) | Enseña un hechizo. | `HechizoIndex` |
| **Flechas** (32) | Munición de los arcos. Si querés, con un efecto: envenenar, quemar o paralizar. | `MinHIT`, `MaxHIT`; `Envenena` (1 a 5), `Quema` (vida por segundo) o `Paraliza` = 1, con `DuracionEfecto` en milisegundos y `ProbEfecto` de cada 100 |
| **Nudillos** (46) | Arma de artes marciales. | `MinHIT`, `MaxHIT`, `Anim` |
| **Barco** (31) | Navegar. | `NumRopaje` (barco que se ve), `MinSkill` (navegación) |
| **Cofre** (53) | Se abre con doble clic: da pociones según la clase o, con `Reliquias`, un arma de la lista. | `CofreMinimo`, `CofreMaximo`, `ConMana`, `SinMana`; o `Reliquias` |
| **Pasaje** (36) | Viaje en barco a otro puerto. | mapa y posición de destino |
| **Instrumento** (26) | Suena al usarlo. | `SND1` |
| **Material** (29), **Piel** (30), **Mineral** (23) | Para vender o fabricar. | — |
| **Llave** (9), **Libro** (12) | Abre puertas / se lee. | `Clave` / `Texto` |
| **Anillo** (18) — parcial | Defensa mágica. Los anillos especiales (laúd, súper anillo) los reconoce el juego por su número: uno nuevo no los copia. | `DefensaMagica` |
| **Montura** (44) — parcial | Montar. Lo que corre sale del `NumRopaje`: uno nuevo va también en el código (`docs-migracion/MONTURAS.md`). | `NumRopaje`, `MINDEF`/`MAXDEF`, `MinSkill` (Equitación), `RazaTipo` (3: sólo orcos), `ResistenciaMagica` |

Un **arma** o unos **nudillos** también pueden llevar `Potenciador` (velocidad, robo de vida, perforar armadura, daño a criaturas, ahorro de maná o paralizar): los valores que ya están
medidos son los de `docs-migracion/RELIQUIAS.md`.

Cualquier objeto puede llevar `QuedaAlMorir=1` (no se cae al morir ni se roba, pero se comercia) y `SinMercado=1` (no se vende por plata en la web).

Qué trae el **Cofre de la Legión**, con qué porcentaje y cuántos fragmentos da cada jefe está en `Dat/Cofres.dat`, explicado adentro. Los porcentajes tienen que sumar 100: si
no, el cofre queda apagado y el servidor lo avisa al arrancar.

Los tipos 16 y 17 (escudo y casco "viejos") **no se equipan**: usá el 3 con Subtipo 2 o 1. Los
tipos 21, 47, 48, 49 y 37 no hacen nada en el juego. El editor avisa si elegís uno de esos.

### Herramientas (`Herramienta`)

Un arma con **Es herramienta** (`Herramienta=` en obj.dat) funciona igual que la herramienta
original: 1 hacha (talar), 2 piquete (minar), 3 caña de pescar, 4 red de pesca, 5 martillo de
herrero, 6 serrucho de carpintero, 7 tijeras (juntar raíces de los árboles), 8 olla de alquimia,
9 costurero (sastrería). Ponele daño bajo, un ícono y un `Anim` (lo que se ve en la mano). Si
querés que la fabrique el herrero, ponele `SkHerreria` y lingotes y agregala a
`Dat/ArmasHerrero.dat` (sección "Otros archivos" del editor); el carpintero, `SkCarpinteria`,
`Madera` y `Dat/ObjCarpintero.dat`.

### Fabricar: herrería, carpintería, alquimia y sastrería

Cada oficio tiene su lista en "Otros archivos" (`[INIT] NumObjs=` y un `[ObjN] Index=` por
objeto) y sus campos en el objeto:

| Oficio (herramienta) | Lista | Campos del objeto |
|---|---|---|
| Herrería (martillo, en el yunque) | `ArmasHerrero.dat`, `ArmadurasHerrero.dat` (armaduras, cascos y escudos) | `SkHerreria`, `LingH`, `LingP`, `LingO` |
| Carpintería (serrucho) | `ObjCarpintero.dat` | `SkCarpinteria`, `Madera` |
| Alquimia (olla) | `ObjDruida.dat` | `SkPociones`, `Raices` (las raíces se juntan con las tijeras) |
| Sastrería (costurero) | `ObjSastre.dat` | `SkSastreria`, `PielLobo`, `PielOsoPardo`, `PielOsoPolar` |

El jugador sólo ve lo que su skill ya le permite. En alquimia y sastrería la skill que pide la
lista se divide por 3 si no es druida / sastre (respectivamente). Alquimia y sastrería sólo
tienen ventana en el cliente nuevo.

### Pociones (`TipoPocion`)

| Tipo | Efecto | Campos |
|---|---|---|
| 1 | Sube Agilidad un rato | `MinModificador`, `MaxModificador`, `DuracionEfecto` |
| 2 | Sube Fuerza un rato | `MinModificador`, `MaxModificador`, `DuracionEfecto` |
| 3 | Cura vida (entre mínimo y máximo) | `MinModificador`, `MaxModificador` |
| 4 | Recupera maná (fórmula fija del juego) | — |
| 5 | Cura el veneno | — |
| 6 | Liderazgo | — |
| 7 | Quita la parálisis | — |
| 9 | Quita la estupidez | — |

### Requisitos para usarlo

- **Nivel mínimo** (`MinELV`).
- **Clases que NO lo pueden usar** (`CP1`, `CP2`...): lista de clases. «Ignorar clases
  prohibidas» (`ClaseTipo`) = 1 hace que no se revise.
- **Razas** (`RazaTipo`, armaduras): 0 = según tamaño (con «Para razas bajas» = 0 la usan
  humanos, elfos, drows y orcos; con 1, enanos y gnomos).
- **Facción**: `Real` = 1 (sólo Armada Real), `Caos` = 1 (sólo Legión), `Milicia` = 1.
- **Newbie** = 1: sólo para personajes newbie (y no se cae).

## 2. El ícono y cómo se ve equipado

- **Ícono** (`GrhIndex`): lo que se ve en el inventario y en el piso. Al lado del número se ve la
  imagen. **Elegir…** abre un buscador con los íconos de todos los objetos del juego (buscá por
  nombre, por ejemplo "espada") o todos los gráficos por número.
- **Arma, casco y escudo** (`Anim`) y **cuerpo de armadura** (`NumRopaje`): también con vista
  previa y **Elegir…**, que muestra los que usan los objetos de ese tipo.
- **Subir PNG nuevo…**: para un ícono que no existe. Un PNG de 32×32 con fondo transparente
  (hasta 256×256). El editor le da un número de gráfico nuevo (desde 32013), lo guarda en
  `cliente-editado/Graficos/` y lo anota en `cliente-editado/graficos-nuevos.txt`. Al publicar,
  el parche de los jugadores lo agrega al cliente. Si en la imagen hay negro puro, se cambia por
  casi negro (en el juego el negro puro es transparente).
- Animaciones nuevas (un arma o una armadura que se vea distinta en el personaje) **no se suben
  desde el editor**: hay que elegir una de las que ya existen. Los cuerpos y cascos que se
  agregan por fuera (`cliente-editado/cuerpos-nuevos.txt` y `cascos-nuevos.txt`, D-415, ver
  `docs-migracion/GRAFICOS-NUEVOS.md`) aparecen en los buscadores como los demás.

Para ver las imágenes, el editor necesita la carpeta `Cliente/` del repo al lado de `Servidor/`
(si tenés el repo con `sparse-checkout`, incluila: `git sparse-checkout set Cliente Servidor
datos-editados cliente-editado`). Sin ella funciona igual, pero sin vistas previas.

## 3. Venderlo o que lo tire una criatura

Arriba del formulario del objeto: **Ponerlo a la venta en un comerciante o como drop de una
criatura**. Elegí el NPC (buscador por nombre o número), la cantidad y, para criaturas, la
probabilidad en %. El editor agrega `ObjN=objeto-cantidad-probabilidad` al NPC y sube `NROITEMS`.

- **Comerciante**: lo vende siempre (la probabilidad no se usa). Precio de venta = `Valor`.
- **Criatura**: al morir lo tira con esa probabilidad (por ejemplo 15 = 15 %). Sin probabilidad,
  9 %. Una criatura puede llevar hasta 25 objetos.

También se puede hacer desde la pestaña **NPCs**, en la lista de objetos del NPC (columna
«prob. %»).

## 4. Lo que el editor no te deja romper

No se puede guardar un objeto que:

- no tiene nombre, tipo o ícono, o usa un ícono que no existe en el cliente;
- le falta un campo obligatorio de su tipo (un arma sin daño máximo, una armadura sin cuerpo,
  una poción de vida sin cuánto cura...);
- tiene un `TipoPocion` que el juego no conoce, un pergamino con un hechizo que no existe, o una
  animación fuera de rango;
- tiene números que no entran donde el juego los guarda (el servidor dejaría de cargar todos
  los objetos siguientes).

Los avisos en amarillo (falta un campo recomendado, tipo que no hace nada) sí dejan guardar.

## 5. Ejemplos

### Una espada nueva

1. **+ Nuevo objeto** → **Arma**, nombre "Espada de Fuego".
2. Daño mínimo 10, máximo 18. **Animación equipada** → **Elegir…** → una espada.
3. Ícono → **Elegir…** → buscá "espada", o **Subir PNG nuevo…**.
4. Precio 2500, descripción "Arde al tocarla.". Si es sólo para guerreros y paladines, en
   «Clases que NO lo pueden usar» agregá Mago, Clérigo, Druida, etc.
5. **Guardar cambios** → **Ponerlo a la venta** en el herrero, o como drop del dragón con 5 %.

### Una poción

1. **+ Nuevo objeto** → **Poción**, nombre "Poción Roja Grande".
2. Tipo de poción 3 (vida), mínimo 60, máximo 80. Precio 80.
3. **Guardar** → a la venta en el Alquimista.

### Una armadura

1. **+ Nuevo objeto** → **Armadura / ropa**, nombre "Cota de Dragón".
2. Cuerpo (`NumRopaje`) → **Elegir…** → mirá la vista previa. Defensa 25 a 30.
3. Para enanos y gnomos: «Para razas bajas» = 1 (o hacé dos versiones). Si es de facción,
   `Real` = 1 o `Caos` = 1.
4. **Guardar**.

### Probarlo

Con un personaje GM (ver [EDITAR.md](EDITAR.md), "Hacerte GM"), después de publicar:
`/CI número` (o `/CI número cantidad`) crea el objeto en el piso, al lado tuyo. Si sólo cambiaste valores de un objeto que ya
estaba publicado, `/RELOADOBJ` lo recarga sin reiniciar.

## 6. Publicar

1. **Commit y push** de `datos-editados/` (ahí está `Dat/obj.dat` y `Dat/NPCs.dat`) y de
   `cliente-editado/` si subiste íconos. Con GitHub Desktop, marcá todo lo de esas carpetas. Contá el
   cambio en una línea de `server-rs/web/novedades.md`, o poné `[sin novedades]` en el mensaje si no se
   nota jugando: sin una de las dos el pipeline no despliega. El botón **Publicar** lo hace solo.
2. El pipeline prueba, sube los datos al servidor y lo reinicia (tarda de 20 a 50 minutos).
3. Además arma el **parche del cliente nuevo**: los jugadores reciben al abrir el juego el
   archivo de objetos (nombre, ícono, descripción al pasar el mouse, efecto de las pociones,
   drops de cada criatura) y los íconos nuevos.

El cliente viejo (el `.exe` de VB6) no recibe los íconos nuevos: ahí un objeto con un ícono
subido se ve sin imagen. Con un ícono existente se ve bien.

## 7. La Tienda Legión (créditos)

Lo que se vende por créditos está en `datos-editados/Dat/Tienda.dat`, un archivo de texto que se edita a mano (guardarlo en
ANSI / Windows-1252, como los otros `.dat`). Es apariencia, comodidad, los colgantes y los
manuales de experiencia: nada de ahí cuenta en una pelea entre jugadores.

```ini
[PRODUCTO11]
Nombre=Espada del Alba
Tipo=Arma
Precio=200
Icono=12813
Arma=65
Objetos=2
Descripcion=Lo que lee el jugador.
```

- `Tipo`: `Armadura`, `Arma`, `Escudo`, `Casco`, `Conjunto`, `Cabeza`, `Genero`, `Nombre`, `Lugar`, `Boveda`, `Atajos`,
  `Colgante`, `Foto`, `Montura`, `Barca` o `Manual`.
- Según el tipo: `Cuerpo` y `CuerpoBajo` (enanos y gnomos), `Arma` y `Objetos` (los números de las armas en las que se
  ve, separados por comas: el arma y sus mejoras), `Escudo`, `Casco`, o `Incluye=1,2,3` en un conjunto.
- En vez de `Objetos`, `TipoArma` (`Espada`, `Hacha`, `Maza`, `Lanza`, `Daga`, `Baculo` o `Arco`) lo hace valer para todas las de ese tipo. Si
  alguien tiene los dos, se ve el de esa arma.
- Los aspectos de ropa, cascos y escudos (del `[PRODUCTO219]` en adelante) y sus conjuntos (desde el 300) los escribe `tools/graficos_nuevos/aspectos_ropa.py`, con lo
  que pidió `aspectos_ropa_pl.py`. Después también hay que elegir la zona de color.
- `Montura` y `Barca` llevan `Cuerpo` (y `CuerpoBajo` la montura) y se ven sobre cualquier montura o barca. Los que hay (del `[PRODUCTO340]` en adelante) los
  escribe `tools/graficos_nuevos/monturas.py`, junto con las que se consiguen jugando. Las monturas nuestras se dibujan sin jinete: `silla` en
  `cliente-editado/monturas.txt` dice a qué altura va el personaje. Con un `Cuerpo` de 1121 a 1149 (montura) o de 1171 a 1199
  (barca) va apenas más rápido: son las premium.
- `Manual` lleva `Cuanto` (el % de experiencia de más, hasta 25) y `Horas` (de caza). Un número nuevo va del 776 en adelante: los de antes los reparten los programas.
- Las otras skins de cada arma, con su efecto de fondo (del `[PRODUCTO400]` en adelante), las escribe `tools/graficos_nuevos/variantes_armas.py`: para sumar
  una, un renglón al final de `variantes.json` (`docs-migracion/GRAFICOS-NUEVOS.md`, "Varias skins para cada arma").
- En `[INIT]`, `PorcentajeColor` y `PorcentajeColores` son lo que sale un color de una skin y los siete juntos, en % de su precio (25 y 75).
- Los aspectos de armas con brillo (del `[PRODUCTO58]` en adelante) los escribe `tools/graficos_nuevos/aspectos_armas.py`: para sumar uno, un
  renglón al final de `ARMAS` en `aspectos_armas_pl.py`. Después hay que elegir qué parte cambia de color, con `tintes.py`
  (`docs-migracion/GRAFICOS-NUEVOS.md`, "Las skins en varios colores").
- `Clase=Metal` o `Clase=Tela`, en una armadura o un casco: si se ve sobre armaduras y cotas o sobre túnicas y ropa; sobre cascos y yelmos o
  sobre gorros y capuchas. Sin `Clase`, sobre todos.
- `Colgante` lleva `Efecto` (`Vida`, `Mana`, `Oro` o `Botin`) y `Cuanto` (el porcentaje, de 1 a 100). Se lleva uno por vez.
- `Destacado=1` lo muestra en la primera pestaña. `Desde` y `Hasta` (`AAAA-MM-DD`) lo venden sólo entre esas fechas.
  `PrecioOferta` y `OfertaHasta`, más barato por un tiempo.
- Si agregás uno con un número más alto, subí `NumProductos`.
- **El número de `[PRODUCTOn]` no se cambia ni se reutiliza**: queda anotado en cada compra. Para dejar de vender algo se le pone
  `Hasta` con una fecha pasada; los que lo compraron lo siguen usando.
- Vendé sólo dibujos hechos por ustedes. Los del cliente original no son nuestros.

Créditos, con un personaje del staff: `/DARCREDITOS nombre cantidad motivo` los regala, `/CREDITOS nombre` muestra saldo, movimientos y
compras, y `/DEVOLVER número` deshace una compra. También están en el panel de `/MOD`.

### Personaje con tu foto

El jugador lo compra, elige su foto en la misma ventana (o con `/FOTO`), la encuadra y la manda. El servicio de `FOTOS.md` la
dibuja en uno o dos minutos. Tiene tres dibujos y se pone el que quiere; después puede cambiar por otro de esos tres, o borrar su
cara con el botón *Borrar* de la tienda. Si ninguno le gusta, toca *Ninguna me gusta* y le vuelven los créditos: dentro de las
24 horas de la compra, sin haberse puesto ninguno y una vez cada 30 días. En los demás casos decide el staff, con `/DEVOLVER`
(si no se puso ninguno) o `/SACARCARA` y `/DARCREDITOS`.

Si ese servicio no está prendido, la ventana lo avisa y la cara la hace el staff:

1. `/CARA` muestra quién la compró y todavía no la tiene. Si nadie del staff estaba conectado al comprar, también sale ahí.
2. El jugador le pasa a alguien del staff **una foto suya**, de frente y con buena luz. No aceptes fotos de menores ni de otra
   persona. Al terminar, borrá la foto.
3. En una computadora con la clave de PixelLab: `python3 server-rs/tools/foto_personaje.py foto.jpg salida --raza elfo`. La foto
   se manda a PixelLab para dibujarla (la tienda lo avisa) y gasta unas 11 generaciones. En `salida` quedan las imágenes y `personaje.cara`. Los PNG se pueden retocar y volver a armar con `--armar salida`.
4. En el juego, `/CARA nombre` abre una ventana: se suelta ahí el `.cara` (o se guarda antes como `Caras/nombre.cara` al lado del juego),
   se mira cómo quedó y se toca "Ponérsela". Sirve también con el jugador desconectado.
5. `/SACARCARA nombre motivo` la saca. El motivo le llega al jugador y queda en `logs/Creditos.log`.

Sin compra también se puede poner: queda de regalo. El jugador se la saca y se la pone en la tienda, en "Tu cara". El casco no se dibuja
mientras lleva su cara (defiende igual); ahí mismo elige si quiere que se vea.

## Pendiente / limitaciones

- **Anillos especiales y la Espada Matadragones**: igual, por número fijo.
- **Skill y nivel**: si una montura, un barco o un pergamino pide una skill que no se puede tener en su nivel, `revisar_datos.py` da error.
- **Animaciones nuevas** (cuerpo, arma, casco o escudo que se ve en el personaje): el editor sólo
  sube íconos de un cuadro. Cuerpos y cascos se pueden agregar a mano o con un script en
  `cliente-editado/` (formato en `ao-recursos/src/nuevos.rs`, ejemplo en
  `server-rs/tools/graficos_nuevos/`); armas y escudos (`armas.dat`, `escudos.dat`) todavía no.
- **Cliente viejo VB6**: no recibe los íconos subidos (sí los objetos).
