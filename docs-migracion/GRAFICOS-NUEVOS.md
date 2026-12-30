# Gráficos nuevos (D-415)

Cuerpos (animación de caminar), un casco y los íconos que faltaban para que el equipo nuevo o
variante no use el dibujo de otro objeto. Todo vive en `cliente-editado/` (no se toca `Cliente/` ni
`Servidor/`) y llega a los jugadores con el parche del cliente nuevo. Versión para máquinas:
[`datos-editados/graficos_nuevos.json`](../datos-editados/graficos_nuevos.json).

**Falta aplicarlo en `datos-editados/Dat/obj.dat`** (lo estaba editando otro trabajo): en cada
objeto de la tabla, `NumRopaje` y `GrhIndex` pasan al valor nuevo. Los objetos del apéndice C que
todavía no existen (Sacro II/III/IV livianas y túnica, gorro Sacro IV) tienen el gráfico listo y
esperan que se les dé de alta.

## Cómo se hicieron

- **Cuerpos**: recoloreo de los cuadros originales en código (`server-rs/tools/graficos_nuevos/`,
  `python3 -I gen.py`). Se toma un cuerpo existente (las 4 direcciones y todos sus cuadros, con el
  mismo tamaño y el mismo desplazamiento de cabeza) y cada grupo de color del original (grises,
  azules, rojos, amarillos, marrones, verdes) se pasa a una rampa de 4–7 colores de la paleta de
  facción o de tramo, según el brillo de cada píxel normalizado con **todos** los cuadros del cuerpo
  (así las direcciones y los cuadros quedan coherentes). No se usó la animación de PixelLab.
  - Armada: azul con plata (1.ª) u oro (2.ª). Caos: rojo y negro con plata / oro. Milicia: naranja
    con plata / oro; las placas de 2.ª son doradas y la túnica de 2.ª, óxido con oro.
  - Sacro II liviana (C2): cuero negro con brillos de acero. Sacro IV liviana (C3): violeta con oro.
    Sacro III túnica (C4/C9): índigo con oro.
  - Placas Completa +1/+2 (Bajos): la Placas Completa corta en plata y en plata y oro, como sus
    gemelas altas.
- **Íconos (32×32, fondo transparente)**: recoloreo del ícono original con la misma receta del
  cuerpo para las facciones y el gorro; **PixelLab** (bitforge, el recoloreo como imagen inicial y
  el ícono original como estilo) para las tres piezas Sacro donde el dibujo tenía que cambiar.
  7 generaciones usadas.
- Los gemelos para bajos que se pidieron revisar (OBJ 356, 369, 518, 1017, 1022, 1101) **ya tienen
  cuerpo corto e ícono propios** en el cliente: no hizo falta nada. Los gemelos bajos nuevos usan
  el ícono del alto (igual que muchos del juego): 1571/1579/1581/1583 el 870, 392 el 22253 y 393 el
  22226.

Hoja antes/después y animación: `hoja_nuevos.png` y `cuerpos_nuevos.gif` (se regeneran con
`gen.py` y el parche aplicado).

## Objetos existentes: cambios para `obj.dat`

| OBJ | objeto | NumRopaje antes → nuevo | GrhIndex antes → nuevo | apéndice |
|---|---|---|---|---|
| 392 | Armadura de Placas Completa +1 (Bajos) | 54 → **508** | 659 → **22253** | Sacro I |
| 393 | Armadura de Placas Completa +2 (Bajos) | 54 → **509** | 659 → **22226** | Sacro I |
| 1506 | Armadura de Asesino del Caos de 1ª Jerarquía | 77 → **487** | 691 → **32721** | C14 |
| 1507 | Armadura de Asesino del Caos de 1ª Jerarquía (Bajos) | 23 → **488** | 691 → **32721** | C14 |
| 1528 | Armadura de Asesino del Caos de 2ª Jerarquía | 322 → **489** | 940 → **32722** | C14 |
| 1529 | Armadura de Asesino del Caos de 2ª Jerarquía (Bajos) | 117 → **490** | 783 → **32722** | C14 |
| 1550 | Armadura de Asesino Imperial de 1ª Jerarquía | 64 → **483** | 690 → **32719** | C14 |
| 1551 | Armadura de Asesino Imperial de 1ª Jerarquía (Bajos) | 102 → **484** | 768 → **32719** | C14 |
| 1571 | Armadura de Guerrero Imperial de 2ª Jerarquía (Bajos) | 323 → **501** | 5340 → **870** | C15 |
| 1572 | Armadura de Asesino Imperial de 2ª Jerarquía | 169 → **485** | 870 → **32720** | C14 |
| 1573 | Armadura de Asesino Imperial de 2ª Jerarquía (Bajos) | 323 → **486** | 5340 → **32720** | C14 |
| 1579 | Armadura de Gladiador Imperial de 2ª Jerarquía (Bajos) | 323 → **501** | 5340 → **870** | C15 |
| 1581 | Armadura de Paladín Imperial de 2ª Jerarquía (Bajos) | 323 → **501** | 5340 → **870** | C15 |
| 1583 | Armadura de Cazador Imperial de 2ª Jerarquía (Bajos) | 323 → **501** | 5340 → **870** | C15 |
| 1588 | Vestimentas de Miliciano de 1ª Jerarquía | 420 → **495** | 30495 → **32725** | C12 |
| 1589 | Vestimentas de Miliciano de 1ª Jerarquía (Bajos) | 421 → **496** | 30496 → **32725** | C12 |
| 1590 | Armadura de Guerrero Miliciano de 2ª Jerarquía | 420 → **497** | 30495 → **32726** | C12/C13 |
| 1591 | Armadura de Guerrero Miliciano de 2ª Jerarquía (Bajos) | 421 → **498** | 30496 → **32726** | C12/C13 |
| 1592 | Túnica de Hechicero Miliciano de 2ª Jerarquía | 217 → **499** | 31201 → **32727** | C13 |
| 1593 | Túnica de Hechicero Miliciano de 2ª Jerarquía (Bajos) | 216 → **500** | 31202 → **32727** | C13 |
| 1599 | Armadura de Asesino Miliciano de 1ª Jerarquía | 420 → **491** | 30495 → **32723** | C14 |
| 1600 | Armadura de Asesino Miliciano de 1ª Jerarquía (Bajos) | 421 → **492** | 30496 → **32723** | C14 |
| 1601 | Armadura de Asesino Miliciano de 2ª Jerarquía | 420 → **493** | 30495 → **32724** | C14 |
| 1602 | Armadura de Asesino Miliciano de 2ª Jerarquía (Bajos) | 421 → **494** | 30496 → **32724** | C14 |

## Objetos por crear (apéndice C de PLAN-EQUIPAMIENTO)

| diseño | nombre sugerido | NumRopaje / Anim | GrhIndex | apéndice |
|---|---|---|---|---|
| `sacro_liv2` | Armadura de Cuero Sacra (Sacro II) | 502 | 32728 | C2 |
| `sacro_liv2_b` | Armadura de Cuero Sacra (Sacro II, Bajos) | 503 | 32728 | C2 |
| `sacro_liv4` | Armadura de Cuero de Dragón Sacra (Sacro IV) | 504 | 32729 | C3 |
| `sacro_liv4_b` | Armadura de Cuero de Dragón Sacra (Sacro IV, Bajos) | 505 | 32729 | C3 |
| `sacro_tun3` | Túnica Sacra III (rúnica) | 506 | 32730 | C4 |
| `sacro_tun3_b` | Túnica Sacra III (rúnica, Bajos) | 507 | 32730 | C4/C9 |
| `sacro_gorro4` | Gorro Sacro IV (dorado) | Anim 43 | 32731 | C5 |

Los `_b` son las versiones para bajos (`RazaEnana=1`). El gorro es casco (`ObjType=3`,
`SubTipo=1`, `Anim=43`).

## Cuerpos nuevos (`cliente-editado/cuerpos-nuevos.txt`)

| cuerpo | nombre | base (recoloreada) | archivo | caminar N/E/S/O |
|---|---|---|---|---|
| 483 | Armadura de Asesino Imperial 1ª | 48 | 19101.bmp | 32035/32036/32037/32038 |
| 484 | Armadura de Asesino Imperial 1ª (Bajos) | 430 | 19102.bmp | 32061/32062/32063/32064 |
| 485 | Armadura de Asesino Imperial 2ª | 48 | 19103.bmp | 32087/32088/32089/32090 |
| 486 | Armadura de Asesino Imperial 2ª (Bajos) | 430 | 19104.bmp | 32113/32114/32115/32116 |
| 487 | Armadura de Asesino del Caos 1ª | 48 | 19105.bmp | 32139/32140/32141/32142 |
| 488 | Armadura de Asesino del Caos 1ª (Bajos) | 430 | 19106.bmp | 32165/32166/32167/32168 |
| 489 | Armadura de Asesino del Caos 2ª | 48 | 19107.bmp | 32191/32192/32193/32194 |
| 490 | Armadura de Asesino del Caos 2ª (Bajos) | 430 | 19108.bmp | 32217/32218/32219/32220 |
| 491 | Armadura de Asesino Miliciano 1ª | 48 | 19109.bmp | 32243/32244/32245/32246 |
| 492 | Armadura de Asesino Miliciano 1ª (Bajos) | 430 | 19110.bmp | 32269/32270/32271/32272 |
| 493 | Armadura de Asesino Miliciano 2ª | 48 | 19111.bmp | 32295/32296/32297/32298 |
| 494 | Armadura de Asesino Miliciano 2ª (Bajos) | 430 | 19112.bmp | 32321/32322/32323/32324 |
| 495 | Vestimentas de Miliciano 1ª (placas) | 64 | 19113.bmp | 32347/32348/32349/32350 |
| 496 | Vestimentas de Miliciano 1ª (placas, Bajos) | 102 | 19114.bmp | 32373/32374/32375/32376 |
| 497 | Armadura de Guerrero Miliciano 2ª | 169 | 19115.bmp | 32399/32400/32401/32402 |
| 498 | Armadura de Guerrero Miliciano 2ª (Bajos) | 102 | 19116.bmp | 32425/32426/32427/32428 |
| 499 | Túnica de Hechicero Miliciano 2ª | 217 | 19117.bmp | 32451/32452/32453/32454 |
| 500 | Túnica de Hechicero Miliciano 2ª (Bajos) | 216 | 19118.bmp | 32477/32478/32479/32480 |
| 501 | Armadura Imperial de 2ª, placas (Bajos) | 102 | 19119.bmp | 32503/32504/32505/32506 |
| 502 | Armadura de Cuero Sacra (Sacro II) | 281 | 19120.bmp | 32529/32530/32531/32532 |
| 503 | Armadura de Cuero Sacra (Sacro II, Bajos) | 430 | 19121.bmp | 32555/32556/32557/32558 |
| 504 | Armadura de Cuero de Dragón Sacra (Sacro IV) | 281 | 19122.bmp | 32581/32582/32583/32584 |
| 505 | Armadura de Cuero de Dragón Sacra (Sacro IV, Bajos) | 430 | 19123.bmp | 32607/32608/32609/32610 |
| 506 | Túnica Sacra III (rúnica) | 269 | 19124.bmp | 32633/32634/32635/32636 |
| 507 | Túnica Sacra III (rúnica, Bajos) | 305 | 19125.bmp | 32659/32660/32661/32662 |
| 508 | Armadura de Placas Completa +1 (Bajos) | 54 | 19126.bmp | 32685/32686/32687/32688 |
| 509 | Armadura de Placas Completa +2 (Bajos) | 54 | 19127.bmp | 32711/32712/32713/32714 |

Casco nuevo (`cliente-editado/cascos-nuevos.txt`): **43**, Gorro Sacro IV dorado (recoloreo del 35,
Gorro Arcano), gráficos 32715–32718, archivo 19128.bmp.

## Íconos nuevos

| GrhIndex | ícono | base | método |
|---|---|---|---|
| 32719 | Armadura de Asesino Imperial 1ª | 680 | recoloreo del ícono original |
| 32720 | Armadura de Asesino Imperial 2ª | 680 | recoloreo del ícono original |
| 32721 | Armadura de Asesino del Caos 1ª | 680 | recoloreo del ícono original |
| 32722 | Armadura de Asesino del Caos 2ª | 680 | recoloreo del ícono original |
| 32723 | Armadura de Asesino Miliciano 1ª | 680 | recoloreo del ícono original |
| 32724 | Armadura de Asesino Miliciano 2ª | 680 | recoloreo del ícono original |
| 32725 | Vestimentas de Miliciano 1ª (placas) | 690 | recoloreo del ícono original |
| 32726 | Armadura de Guerrero Miliciano 2ª | 870 | recoloreo del ícono original |
| 32727 | Túnica de Hechicero Miliciano 2ª | 31201 | recoloreo del ícono original |
| 32728 | Armadura de Cuero Sacra (Sacro II) | 17509 | PixelLab (bitforge, ícono original como estilo y recoloreo como base) |
| 32729 | Armadura de Cuero de Dragón Sacra (Sacro IV) | 17509 | PixelLab (bitforge, ícono original como estilo y recoloreo como base) |
| 32730 | Túnica Sacra III (rúnica) | 1011 | PixelLab (bitforge, ícono original como estilo y recoloreo como base) |
| 32731 | Gorro Sacro IV (dorado) | 26237 | recoloreo del ícono original |


## Números usados

- Gráficos 32013–32731 (719; el máximo del formato es 32767, quedan 36 para el editor de datos,
  que sigue numerando después del último). Cada cuerpo usa 26: 22 cuadros y 4 animaciones.
- Archivos `Graficos/19101.bmp`–`19141.bmp` (un `.bmp` por cuerpo con una fila por dirección, uno
  por casco y uno por ícono).
- Cuerpos 483–509 y casco 43: siguen al último del cliente sin huecos (los `.ind` sólo guardan la
  cantidad).

## Cómo llega al juego

- `ao-publicar graficos-nuevos --cliente DIR --nuevos cliente-editado` (ya está en
  `.github/workflows/servidor.yml`) copia los `.bmp` y agrega al final de `Init/graficos.ind`
  (cuadros y animaciones), `Init/minimap.dat`, `Init/personajes.ind` y `Init/Cascos.ind` de la
  carpeta que se publica (`ao-recursos::nuevos::aplicar`). El cliente nuevo los lee como al resto.
- El editor de datos (`ao-dateditor`) muestra los cuerpos, el casco y los íconos nuevos en sus
  buscadores y sigue dando números después del 32731.
- **Cliente viejo (VB6)**: no recibe el parche. Con un `NumRopaje` mayor que sus cuerpos, `MakeChar`
  (con `On Error Resume Next`) y `HandleCharacterChange` (que lo cambia por el 0) dibujan el
  personaje **sin cuerpo** (sólo la cabeza), y un `GrhIndex` nuevo se ve **sin ícono** (no se probó con el `.exe`; el código no debería
  cortarse).
  Si todavía se juega con el VB6, el servidor tendría que mandarle el número viejo (`antes` en el
  JSON) a los usuarios que no son `cliente_nuevo`; no está hecho.

## Prueba de PixelLab (armadura, arma y efecto)

Prueba de calidad y costo antes de pagar PixelLab. Lo generado está registrado en
`cliente-editado/` y lo arma `server-rs/tools/graficos_nuevos/prueba_pixellab.py` (no llama a la
API: usa las salidas guardadas en `pixellab/prueba/`). Dado de alta en D-434 como el **set
Glacial** (objetos 1764–1766, Cometa de hielo y Lanza de hielo con el FX 55; ver
PLAN-PROGRESION-LENTA.md).

| qué | número | archivo | cómo |
|---|---|---|---|
| Armadura de Escamas Glaciales (cuerpo) | cuerpo **510**, gráficos 23800–23825 | 19142.bmp | recoloreo del cuerpo 281 + bitforge sobre la hoja entera (1 llamada para los 22 cuadros), recortado a la silueta original |
| Ícono de la armadura | GrhIndex **23865** | 19143.bmp | bitforge 32×32 (ícono 17509 como estilo) |
| Espada Glacial en la mano | Anim **33** (`armas.dat`), gráficos 23826–23851 | 19144.bmp | ARMA1 recoloreada + inpaint fuerte (en la práctica, un recoloreo) |
| Ícono de la espada | GrhIndex **23866** | 19145.bmp | bitforge 32×32 (ícono 562 como estilo) |
| Estallido Glacial (efecto) | FX **55** (`fxs.ind`), gráficos 23852–23864 | 19146.bmp | pixflux con sólo texto (10 cuadros en una hoja), ordenados/escalados/apagados en código |
| Armadura de Escamas Glaciales (Bajos) (cuerpo corto, D-434) | cuerpo **511**, gráficos 23867–23892 | 19147.bmp | sin PixelLab: recoloreo del cuerpo 254 (el corto del 281) con la paleta del 510, mangas azul noche (`graficos_nuevos/glacial_bajos.py`) |

- Los números de gráfico van en un **hueco** del cliente (23774–24999 está libre): después del
  32731 quedaban 36. `ao-recursos::nuevos::agregar` acepta ahora números en huecos y rearma
  `minimap.dat` en orden.
- Listas nuevas en `cliente-editado/`: `armas-nuevas.txt` (secciones `[ARMAn]` al final de
  `Init/armas.dat`, sube `NumArmas`) y `fxs-nuevos.txt` (registros al final de `Init/fxs.ind`).
- 11 generaciones usadas (cada llamada cuesta 1, sin importar el tamaño).

## Set Glacial completo (D-437)

El resto del set Glacial (objetos 1767–1775, ver PLAN-PROGRESION-LENTA.md). Lo arma
`server-rs/tools/graficos_nuevos/set_glacial.py` (no llama a la API: usa las salidas guardadas en
`pixellab/glacial/`, con los pedidos y el costo de cada llamada en `costos_pixellab.log`).
Cuerpos con el método de la prueba: el cuerpo original recoloreado es la imagen inicial de
**bitforge** sobre la hoja entera (fuerza 600, estilo = la misma hoja, una llamada para los 22
cuadros); la salida se recorta a la silueta original (cada cuadro queda en su lugar, con las manos
del original), se reduce a 20 colores y se le corrige el tono hacia el azul hielo (PixelLab la
devuelve grisácea). Los gemelos para bajos son recoloreos del cuerpo corto del original, como
`glacial_bajos.py`.

| qué | número | archivo | cómo |
|---|---|---|---|
| Armadura de Placas Glaciales (cuerpo) | cuerpo **512**, gráficos 23893–23918 | 19148.bmp | recoloreo del 45 (Placas Completa) + bitforge |
| Armadura de Placas Glaciales (Bajos) | cuerpo **513**, 23919–23944 | 19149.bmp | recoloreo del 54 (su versión corta) |
| Túnica Glacial (cuerpo) | cuerpo **514**, 23945–23970 | 19150.bmp | recoloreo del 130 (Túnica Dorada) + bitforge |
| Túnica Glacial (Bajos) | cuerpo **515**, 23971–23996 | 19151.bmp | recoloreo del 428 (Túnica Dorada (Bajos)) |
| Yelmo Glacial (en la cabeza) | casco **44**, 23997–24000 | 19152.bmp | recoloreo del casco 30 (Casco Legendario) |
| Gorro Glacial (en la cabeza) | casco **45**, 24001–24004 | 19153.bmp | recoloreo del casco 15 (Gorro de Hechicería) |
| Escudo Glacial (en la mano) | escudo **33** (`escudos-nuevos.txt`, nueva), 24005–24030 | 19154.bmp | recoloreo del escudo 29 (Escudo de Torre) |
| Báculo Glacial (en la mano) | arma **34**, 24031–24056 | 19155.bmp | recoloreo del arma 23 (báculos DM) |
| Arco Glacial (en la mano) | arma **35**, 24057–24082 | 19156.bmp | recoloreo del arma 7 (arcos) |
| íconos de las 7 piezas | GrhIndex **24083–24089** | 19157–19163.bmp | bitforge 32×32 (recoloreo del ícono base como imagen inicial, el original como estilo) |
| Gorro de Hechicería (Adepto, Avanzado, Experto) | GrhIndex **24090** | 19164.bmp | recoloreo del ícono del Aprendiz (19343) al azul de su casco 20: el 1231 que usaban era un cuadrado azul oscuro |

- Lista nueva `cliente-editado/escudos-nuevos.txt` (secciones `[ESCn]` al final de
  `Init/escudos.dat`, sube `NumEscudos`): la aplica `ao-recursos::nuevos::aplicar` igual que
  `armas-nuevas.txt`, y el editor de datos muestra las armas y escudos nuevos en su buscador.
- Las armas 36 y 37 siguen sin existir en el cliente (las nombran la Espada de Aire y la de Oro);
  la próxima arma nueva tiene que ser la 36 y cambiar antes esos dos objetos.
- Revisión de íconos rotos del equipo (todos los `GrhIndex` de `obj.dat`: que exista el gráfico,
  que no esté vacío ni sea un cuadrado de un color): sólo apareció el 1231. Lo demás que salta son
  objetos de mapa (puertas, cuadros, carteles) que son así.
- 22 generaciones usadas (6 de cuerpos, 16 de íconos; quedan 1978 del mes).
- Vistas: `server-rs/tools/graficos_nuevos/set_glacial.py` deja todo en `cliente-editado/`; las
  previsualizaciones (caminando en las 4 direcciones, íconos) se arman con las reglas de dibujo
  de `ao-client` (`dibujar_partes`).

## Íconos únicos (D-440, P-44)

Pedido del dueño: *"varios tienen el mismo nombre que otro o mismo ícono… hacelos únicos"*.
Cada arma, cuerpo, casco, escudo y flecha que se consigue (se compra, se fabrica, se cae o se
gana en una misión) tiene su propio ícono de inventario. Cuando dos lo compartían, se lo queda
el de número más bajo (o el del set temático) y los demás reciben un recoloreo del mismo dibujo
(bronce, zafiro, oro, ébano, carmesí, cobre, amatista, esmeralda, turquesa, jade, rosa, oliva,
plata y ámbar, en ese orden). Lo que se ve puesto o en la mano (`Anim`, `NumRopaje`) no cambia.
Quedan compartidos a propósito: "X" y "X (Bajos)" (es la misma pieza) y las armaduras de
facción del mismo rango para distintas clases.

- Script: `server-rs/tools/graficos_nuevos/iconos_unicos.py` (sin PixelLab; con `SOLO_PLAN=1`
  sólo muestra el plan; se puede volver a correr, no repite lo hecho). El mapeo objeto → ícono
  queda en `iconos_unicos.json`.
- Archivos `Graficos/19500.bmp`–`19502.bmp` (planchas de 8×8 íconos de 32×32), gráficos
  24500–24642 en `graficos-nuevos.txt` (143): 125 recoloreos para objetos que compartían ícono
  (40 armas, 50 cuerpos, 19 cascos, 10 escudos y 6 flechas; algunos con su gemelo de bajos), 14 para
  las armas cazadoras, la armadura de bajos y los escudos livianos nuevos (1900–1918) y 4 trofeos
  (Escama de Dragón, Cuerno de Demonio, Hueso Maldito, Fragmento de Titán; recoloreos de gemas y
  piedras).
- Lo controla `equipamiento::nombres_e_iconos_unicos`.

## Sets temáticos: Silvestre, Volcánico, Celestial y Abisal (D-442)

Los cuatro sets que siguieron al Glacial (objetos 1776–1821, ver PLAN-PROGRESION-LENTA.md). Los
arma `server-rs/tools/graficos_nuevos/sets_tematicos.py` (`python3 -I sets_tematicos.py [set]`):
no llama a la API, usa las salidas guardadas en `pixellab/<set>/` (los pedidos, semillas y el
costo de cada llamada en `pixellab/<set>/costos_pixellab.log`). Mismo método que el Glacial:
cuerpos altos con **bitforge** sobre el cuerpo original recoloreado (fuerza 600, estilo = la misma
hoja, una llamada por cuerpo), recortados a la silueta original con la piel del original y 20
colores; gemelos para bajos, casco, gorro, escudo y armas en la mano por recoloreo de un gráfico
del cliente; íconos 32×32 con bitforge sobre el recoloreo del ícono del objeto base. Cada set
tiene sus huecos de números de gráfico (pedido de coordinación: debajo del 24500, salvo el
Abisal en el hueco 27794–28099 del cliente) y de archivos.

| set | gráficos | archivos | piezas |
|---|---|---|---|
| Silvestre | 20380–20699 (usados 20380–20656) | 19165–19185.bmp | Armadura de Placas Silvestres cuerpo **516** (19165.bmp, recoloreo del 107 + bitforge); Armadura de Placas Silvestres (Bajos) cuerpo **517** (19166.bmp, recoloreo del 54 (corto)); Túnica Silvestre cuerpo **518** (19167.bmp, recoloreo del 56 + bitforge); Túnica Silvestre (Bajos) cuerpo **519** (19168.bmp, recoloreo del 331 (corto)); Armadura de Cuero Silvestre cuerpo **520** (19169.bmp, recoloreo del 243 + bitforge); Armadura de Cuero Silvestre (Bajos) cuerpo **521** (19170.bmp, recoloreo del 431 (corto)); Yelmo Silvestre casco **46** (19171.bmp, recoloreo del casco 22); Gorro Silvestre casco **47** (19172.bmp, recoloreo del casco 16); Escudo Silvestre escudo **34** (19173.bmp, recoloreo del escudo 15); Espada Silvestre arma **36** (19174.bmp, recoloreo del arma 4); Báculo Silvestre arma **37** (19175.bmp, recoloreo del arma 16); Arco Silvestre arma **38** (19176.bmp, recoloreo del arma 7); íconos GrhIndex 20648–20656 |
| Volcánico | 24091–24380 (usados 24091–24340) | 19200–19218.bmp | Armadura de Placas Volcánicas cuerpo **522** (19200.bmp, recoloreo del 338 + bitforge); Armadura de Placas Volcánicas (Bajos) cuerpo **523** (19201.bmp, recoloreo del 339 (corto)); Túnica Volcánica cuerpo **524** (19202.bmp, recoloreo del 268 + bitforge); Túnica Volcánica (Bajos) cuerpo **525** (19203.bmp, recoloreo del 135 (corto)); Armadura de Cuero Volcánico cuerpo **526** (19204.bmp, recoloreo del 281 + bitforge); Armadura de Cuero Volcánico (Bajos) cuerpo **527** (19205.bmp, recoloreo del 254 (corto)); Yelmo Volcánico casco **48** (19206.bmp, recoloreo del casco 29); Gorro Volcánico casco **49** (19207.bmp, recoloreo del casco 14); Escudo Volcánico escudo **35** (19208.bmp, recoloreo del escudo 7); Báculo Volcánico arma **39** (19209.bmp, recoloreo del arma 24); Arco Volcánico arma **40** (19210.bmp, recoloreo del arma 7); íconos GrhIndex 24333–24340 |
| Celestial | 20700–20899, 24381–24499 (usados 20700–24484) | 19235–19257.bmp | Armadura de Placas Celestiales cuerpo **528** (19235.bmp, recoloreo del 354 + bitforge); Armadura de Placas Celestiales (Bajos) cuerpo **529** (19236.bmp, recoloreo del 426 (corto)); Túnica Celestial Sagrada cuerpo **530** (19237.bmp, recoloreo del 269 + bitforge); Túnica Celestial Sagrada (Bajos) cuerpo **531** (19238.bmp, recoloreo del 305 (corto)); Armadura de Cuero Celestial cuerpo **532** (19239.bmp, recoloreo del 281 + bitforge); Armadura de Cuero Celestial (Bajos) cuerpo **533** (19240.bmp, recoloreo del 254 (corto)); Yelmo Celestial casco **50** (19241.bmp, recoloreo del casco 25); Gorro Celestial casco **51** (19242.bmp, recoloreo del casco 33); Escudo Celestial escudo **36** (19243.bmp, recoloreo del escudo 23); Espada Celestial arma **41** (19244.bmp, recoloreo del arma 4); Báculo Celestial arma **42** (19245.bmp, recoloreo del arma 18); Arco Celestial arma **43** (19246.bmp, recoloreo del arma 7); Daga Celestial arma **44** (19247.bmp, recoloreo del arma 8); íconos GrhIndex 24475–24484 |
| Abisal | 27794–28099 (usados 27794–28017) | 19270–19287.bmp | Armadura de Placas Abisales cuerpo **534** (19270.bmp, recoloreo del 355 + bitforge); Armadura de Placas Abisales (Bajos) cuerpo **535** (19271.bmp, recoloreo del 110 (corto)); Armadura de Escamas Abisales cuerpo **536** (19272.bmp, recoloreo del 48 + bitforge); Armadura de Escamas Abisales (Bajos) cuerpo **537** (19273.bmp, recoloreo del 430 (corto)); Yelmo Abisal casco **52** (19274.bmp, recoloreo del casco 9); Gorro Abisal casco **53** (19275.bmp, recoloreo del casco 31); Espada Abisal arma **45** (19276.bmp, recoloreo del arma 4); Báculo Abisal arma **46** (19277.bmp, recoloreo del arma 23); Arco Abisal arma **47** (19278.bmp, recoloreo del arma 7); Daga Abisal arma **48** (19279.bmp, recoloreo del arma 25); íconos GrhIndex 28010–28017 |

- Antes de usar el arma 36 se cambiaron los dos objetos que nombraban armas inexistentes: la
  Espada de Aire (1192) pasó de `Anim=36` a la 22 y la Espada de Oro (1259) de `Anim=37` a la 5.
- Los gráficos del cliente que no sirven de base: el arma 13 (le faltan los gráficos 18256–18259)
  y el arma 12 (es una flecha). El arma 17 y la 22 se ven con un cuadro de más.
- 47 generaciones de PixelLab (12 cuerpos, uno repetido por color, y 35 íconos; con el Glacial, 69; quedaban 1931 del mes).


## Rediseño: lo que era un recoloreo de otro objeto (D-447, P-73)

Pedido del dueño: *"son réplicas de otros en otros colores (el escudo de tortuga para cazadores,
lo multiplicaste y cambiaste de color N veces)"*. Lo arma `server-rs/tools/graficos_nuevos/rediseno.py`
(sin API; pedidos con `rediseno_pl.py`, descripciones en `rediseno_prompts.py`, costos en
`pixellab/rediseno/costos_pixellab.log`). Los íconos **conservan su GrhIndex**: sus líneas de
`graficos-nuevos.txt` apuntan a `Graficos/19600–19602.bmp`; los cuadros puestos reemplazados también
conservan su número (archivos 19603–19667); los broqueles tienen escudos nuevos 40–49 (gráficos
28100–28359). `set_glacial.py`, `sets_tematicos.py` y `gen.py` llaman a `rediseno.py` al terminar.
Control: `equipamiento::ningun_icono_nuevo_es_recoloreo_de_otro`.

### Íconos (160)

| objeto | copiaba a | gráfico | ahora |
|---|---|---|---|
| 1785 Espada Silvestre | Espada de Plata (713) | ícono 20654 (set / D-437) | bitforge, semilla 11 |
| 1767 Armadura de Placas Glaciales, 1768 Armadura de Placas Glaciales (Bajos) | Armadura de Placas Completa (605) | ícono 24083 (set / D-437) | bitforge, semilla 61 |
| 1771 Yelmo Glacial | Casco Legendario (21685) | ícono 24085 (set / D-437) | bitforge, semilla 11 |
| 1773 Escudo Glacial | Escudo de Torre (1017) | ícono 24087 (set / D-437) | bitforge, semilla 11 |
| 1240 Gorro de Hechicería (Adepto) | Gorro de Hechicería (Aprendiz) (19343) | ícono 24090 (set / D-437) | bitforge, semilla 61 |
| 1801 Túnica Celestial Sagrada, 1802 Túnica Celestial Sagrada (Bajos) | Túnica del Velo Arcano (RM +5) (1011) | ícono 24476 (set / D-437) | bitforge, semilla 53 |
| 1808 Espada Celestial | Espada de Plata (713) | ícono 24481 (set / D-437) | bitforge, semilla 11 |
| 165 Daga +1 | Daga (510) | ícono 24500 (recoloreo D-440) | bitforge, semilla 11 |
| 399 Cimitarra | Sable (563) | ícono 24501 (recoloreo D-440) | bitforge, semilla 11 |
| 1663 Maza de Hierro | Martillo de Piedra (708) | ícono 24502 (recoloreo D-440) | bitforge, semilla 11 |
| 1665 Espada Bastarda | Spatha (709) | ícono 24503 (recoloreo D-440) | bitforge, semilla 11 |
| 1672 Puñal del Cazador | Daga +5 (710) | ícono 24504 (recoloreo D-440) | bitforge, semilla 11 |
| 1666 Mandoble de Acero | Espada de Plata (713) | ícono 24505 (recoloreo D-440) | bitforge, semilla 61 |
| 709 Arco Reforzado | Arco de Cazador (750) | ícono 24506 (recoloreo D-440) | bitforge, semilla 11 |
| 1612 Arco Largo | Arco de Cazador (750) | ícono 24507 (recoloreo D-440) | bitforge, semilla 11 |
| 1682 Arco Recurvo | Arco de Cazador (750) | ícono 24508 (recoloreo D-440) | bitforge, semilla 11 |
| 1681 Arco de Tejo | Arco Compuesto (751) | ícono 24509 (recoloreo D-440) | bitforge, semilla 11 |
| 1693 Báculo de Runas Mayores (DM +11) | Báculo de Hechicero (DM +10) (873) | ícono 24510 (recoloreo D-440) | bitforge, semilla 11 |
| 1694 Báculo del Archimago (DM +12) | Báculo de Hechicero (DM +10) (873) | ícono 24511 (recoloreo D-440) | bitforge, semilla 11 |
| 1900 Báculo Exorcista | Báculo de Hechicero (DM +10) (873) | ícono 24512 (recoloreo D-440) | bitforge, semilla 61 |
| 1683 Ballesta Pesada | Ballesta (896) | ícono 24513 (recoloreo D-440) | bitforge, semilla 11 |
| 1690 Daga de Mithril | Daga Infernal (900) | ícono 24514 (recoloreo D-440) | bitforge, semilla 11 |
| 747 Espada de Lazurt +1 | Espada de Lazurt (912) | ícono 24515 (recoloreo D-440) | bitforge, semilla 11 |
| 1613 Arco de Guerra | Arco Élfico (917) | ícono 24516 (recoloreo D-440) | bitforge, semilla 11 |
| 1684 Arco de Batalla | Arco Élfico (917) | ícono 24517 (recoloreo D-440) | bitforge, semilla 11 |
| 1685 Arco Largo de Fresno Negro | Arco Élfico (917) | ícono 24518 (recoloreo D-440) | bitforge, semilla 11 |
| 751 Daga Arrojadiza +1 | Daga Arrojadiza (Newbies) (927) | ícono 24519 (recoloreo D-440) | bitforge, semilla 11 |
| 1608 Daga Curva | Daga de Plata (963) | ícono 24520 (recoloreo D-440) | bitforge, semilla 11 |
| 1673 Daga Dentada | Daga de Plata (963) | ícono 24521 (recoloreo D-440) | bitforge, semilla 61 |
| 1664 Maza Pesada | Martillo de Guerra (1000) | ícono 24522 (recoloreo D-440) | bitforge, semilla 11 |
| 1692 Martillo del Juicio | Martillo de Guerra (1000) | ícono 24523 (recoloreo D-440) | bitforge, semilla 11 |
| 1607 Daga de Acero | Daga +4 (5603) | ícono 24524 (recoloreo D-440) | bitforge, semilla 11 |
| 1671 Daga de Hierro Templado | Daga +4 (5603) | ícono 24525 (recoloreo D-440) | bitforge, semilla 61 |
| 1674 Estilete de Acero | Daga +4 (5603) | ícono 24526 (recoloreo D-440) | bitforge, semilla 61 |
| 1689 Daga Ígnea +1 | Daga Ígnea (5605) | ícono 24527 (recoloreo D-440) | bitforge, semilla 11 |
| 1902 Daga Exorcista | Daga Ígnea (5605) | ícono 24528 (recoloreo D-440) | bitforge, semilla 11 |
| 1691 Maza Sagrada | Martillo de Guerra +1 (17507) | ícono 24529 (recoloreo D-440) | bitforge, semilla 11 |
| 1609 Báculo de Roble (DM +2) | Báculo Arcano (17513) | ícono 24530 (recoloreo D-440) | bitforge, semilla 11 |
| 1678 Báculo de Ónix (DM +1) | Báculo Arcano (17513) | ícono 24531 (recoloreo D-440) | bitforge, semilla 11 |
| 1667 Hacha de Batalla | Hacha de Piedra (19584) | ícono 24532 (recoloreo D-440) | bitforge, semilla 11 |
| 1668 Gran Hacha de Guerra | Hacha de Piedra +1 (19585) | ícono 24533 (recoloreo D-440) | bitforge, semilla 11 |
| 1901 Hacha Rompegigantes | Hacha de Piedra +1 (19585) | ícono 24534 (recoloreo D-440) | bitforge, semilla 61 |
| 1677 Báculo de Sauce Blanco | Báculo de Aquâlin (19586) | ícono 24535 (recoloreo D-440) | bitforge, semilla 11 |
| 1680 Báculo de Ébano (DM +4) | Báculo del Orden (DM +4) (19587) | ícono 24536 (recoloreo D-440) | bitforge, semilla 11 |
| 1610 Báculo Rúnico (DM +3) | Báculo Óseo (19589) | ícono 24537 (recoloreo D-440) | bitforge, semilla 11 |
| 1675 Báculo de Avellano | Báculo Óseo (19589) | ícono 24538 (recoloreo D-440) | bitforge, semilla 11 |
| 1676 Báculo de Fresno | Báculo Óseo (19589) | ícono 24539 (recoloreo D-440) | bitforge, semilla 11 |
| 1679 Báculo de Ámbar (DM +3) | Báculo de Larzüll (19590) | ícono 24540 (recoloreo D-440) | bitforge, semilla 11 |
| 1669 Daga de Bronce | Daga +3 (19593) | ícono 24541 (recoloreo D-440) | bitforge, semilla 11 |
| 1670 Daga Afilada | Daga +3 (19593) | ícono 24542 (recoloreo D-440) | bitforge, semilla 61 |
| 1645 Capacete de Bronce | Casco de Campeón (559) | ícono 24543 (recoloreo D-440) | bitforge, semilla 11 |
| 1646 Capacete de Hierro | Casco de Campeón (559) | ícono 24544 (recoloreo D-440) | bitforge, semilla 11 |
| 1605 Yelmo de Acero | Celada (717) | ícono 24545 (recoloreo D-440) | bitforge, semilla 11 |
| 1648 Celada de Acero | Celada (717) | ícono 24546 (recoloreo D-440) | bitforge, semilla 61 |
| 1650 Yelmo de la Guardia | Yelmo (867) | ícono 24547 (recoloreo D-440) | bitforge, semilla 11 |
| 1712 Yelmo Rúnico | Casco Dorado (883) | ícono 24548 (recoloreo D-440) | bitforge, semilla 11 |
| 1604 Yelmo de Hierro | Almete de Hierro (990) | ícono 24549 (recoloreo D-440) | bitforge, semilla 11 |
| 1647 Bacinete | Almete de Hierro (990) | ícono 24550 (recoloreo D-440) | bitforge, semilla 11 |
| 1713 Yelmo de las Sombras | Casco Bifurcado (991) | ícono 24551 (recoloreo D-440) | bitforge, semilla 11 |
| 1711 Casco Pretoriano +1 | Casco Pretoriano (17510) | ícono 24552 (recoloreo D-440) | bitforge, semilla 11 |
| 1656 Gorro de Hechicería (Erudito) | Gorro de Hechicería (Maestro) (17516) | ícono 24553 (recoloreo D-440) | bitforge, semilla 61 |
| 1651 Gorro de Novicio | Gorro del Astrólogo (19341) | ícono 24554 (recoloreo D-440) | bitforge, semilla 11 |
| 1653 Capucha del Iniciado | Gorro del Astrólogo (19341) | ícono 24555 (recoloreo D-440) | bitforge, semilla 11 |
| 1652 Gorro de Mago Errante | Gorro del Escriba (19342) | ícono 24556 (recoloreo D-440) | bitforge, semilla 11 |
| 1654 Gorro de Hechicería (Iniciado) | Gorro de Hechicería (Aprendiz) (19343) | ícono 24557 (recoloreo D-440) | bitforge, semilla 61 |
| 1649 Yelmo Cerrado | Celada Bárbara (21700) | ícono 24558 (recoloreo D-440) | bitforge, semilla 11 |
| 1606 Gorro de Hechicería (Experto) | Gorro de Hechicería (Aprendiz) (19343) | ícono 24559 (recoloreo D-440) | bitforge, semilla 61 |
| 1655 Gorro de Hechicería (Avanzado) | Gorro de Hechicería (Aprendiz) (19343) | ícono 24560 (recoloreo D-440) | bitforge, semilla 61 |
| 1714 Gorro Rúnico | Gorro Ancestral (26235) | ícono 24561 (recoloreo D-440) | bitforge, semilla 11 |
| 1621 Coraza de Hierro | Coraza Clerical (571) | ícono 24562 (recoloreo D-440) | bitforge, semilla 23 |
| 1625 Armadura de Placas Templada | Armadura de Placas Completa (605) | ícono 24563 (recoloreo D-440) | bitforge, semilla 23 |
| 1637 Túnica del Peregrino | Túnica de Mago (606) | ícono 24564 (recoloreo D-440) | bitforge, semilla 23 |
| 1622 Coraza de Hierro (Bajos) | Armadura de Placas Completa (Bajos) (659) | ícono 24565 (recoloreo D-440) | bitforge, semilla 23 |
| 1624 Armadura de Placas Pavonada (Bajos) | Armadura de Placas Completa (Bajos) (659) | ícono 24566 (recoloreo D-440) | bitforge, semilla 23 |
| 1635 Armadura de Sombras | Armadura de Asesino (680) | ícono 24567 (recoloreo D-440) | bitforge, semilla 23 |
| 1707 Manto del Bosque | Túnica de Druida (681) | ícono 24568 (recoloreo D-440) | bitforge, semilla 23 |
| 1709 Manto del Bosque Ancestral | Túnica de Druida (681) | ícono 24569 (recoloreo D-440) | bitforge, semilla 23 |
| 1617 Cota de Mallas Reforzada | Cota de Mallas (682) | ícono 24570 (recoloreo D-440) | bitforge, semilla 23 |
| 1615 Túnica de Novicio | Túnica de Monje (693) | ícono 24571 (recoloreo D-440) | bitforge, semilla 23 |
| 1628 Armadura de Placas de la Guardia (Bajos) | Armadura de Dragón Rojo (Bajos) (758) | ícono 24572 (recoloreo D-440) | bitforge, semilla 23 |
| 1623 Armadura de Placas Pavonada | Armadura de Placas Azul (765) | ícono 24573 (recoloreo D-440) | bitforge, semilla 23 |
| 1762 Túnica Ceremonial (Bajos) | Túnica Celestial (767) | ícono 24574 (recoloreo D-440) | bitforge, semilla 23 |
| 1627 Armadura de Placas de la Guardia | Armadura de Placas Roja (773) | ícono 24575 (recoloreo D-440) | bitforge, semilla 23 |
| 1626 Armadura de Placas Templada (Bajos) | Armadura Bruñida (Bajos) (776) | ícono 24576 (recoloreo D-440) | bitforge, semilla 23 |
| 1642 Túnica del Erudito (Bajos) | Túnica Arcana (Bajos) (801) | ícono 24577 (recoloreo D-440) | bitforge, semilla 23 |
| 1616 Túnica de Novicio (Bajos) | Túnica Reforzada (Bajos) (802) | ícono 24578 (recoloreo D-440) | bitforge, semilla 23 |
| 1638 Túnica del Peregrino (Bajos) | Túnica Reforzada (Bajos) (802) | ícono 24579 (recoloreo D-440) | bitforge, semilla 23 |
| 1639 Túnica de Seda Lunar | Túnica de las Penumbras (806) | ícono 24580 (recoloreo D-440) | bitforge, semilla 23 |
| 1695 Coraza de Escamas de Sierpe | Armadura de Pieles (933) | ícono 24581 (recoloreo D-440) | bitforge, semilla 23 |
| 1632 Ropaje del Merodeador (Bajos) | Armadura de Cazador (Bajos) (993) | ícono 24582 (recoloreo D-440) | bitforge, semilla 43 |
| 1630 Armadura de Cuero Reforzado (Bajos) | Armadura de Cuero (Bajos) (994) | ícono 24583 (recoloreo D-440) | bitforge, semilla 23 |
| 1698 Armadura de Cuero de Wyvern (Bajos) | Armadura de Cuero (Bajos) (994) | ícono 24584 (recoloreo D-440) | bitforge, semilla 23 |
| 1761 Armadura de Cuero Endurecido (Bajos) | Armadura de Cuero (Bajos) (994) | ícono 24585 (recoloreo D-440) | bitforge, semilla 23 |
| 1699 Armadura de Placas Consagrada | Armadura de Placas Dorada (RM +10) (1001) | ícono 24586 (recoloreo D-440) | bitforge, semilla 23 |
| 1701 Armadura de Placas Consagrada +1 | Armadura de Placas Dorada (RM +10) (1001) | ícono 24587 (recoloreo D-440) | bitforge, semilla 23 |
| 1633 Ropaje del Acechador | Pantalones Arabicos Rojos (1004) | ícono 24588 (recoloreo D-440) | bitforge, semilla 23 |
| 1631 Ropaje del Merodeador | Pantalones Arabicos (1005) | ícono 24589 (recoloreo D-440) | bitforge, semilla 43 |
| 1705 Túnica del Archimago | Túnica del Velo Arcano (RM +5) (1011) | ícono 24590 (recoloreo D-440) | bitforge, semilla 23 |
| 1703 Túnica de Hechicero | Túnica de Absorción Mágica (RM +15) (1012) | ícono 24591 (recoloreo D-440) | bitforge, semilla 23 |
| 1641 Túnica del Erudito | Túnica de Nigromante (1048) | ícono 24592 (recoloreo D-440) | bitforge, semilla 23 |
| 1644 Túnica del Sabio (Bajos) | Túnica de Druida (Bajos) (1444) | ícono 24593 (recoloreo D-440) | bitforge, semilla 23 |
| 1708 Manto del Bosque (Bajos) | Túnica de Druida (Bajos) (1444) | ícono 24594 (recoloreo D-440) | bitforge, semilla 23 |
| 1710 Manto del Bosque Ancestral (Bajos) | Túnica de Druida (Bajos) (1444) | ícono 24595 (recoloreo D-440) | bitforge, semilla 23 |
| 1618 Cota de Mallas Reforzada (Bajos) | Cota de Mallas (Bajos) (5755) | ícono 24596 (recoloreo D-440) | bitforge, semilla 23 |
| 1620 Cota de Escamas (Bajos) | Cota de Mallas (Bajos) (5755) | ícono 24597 (recoloreo D-440) | bitforge, semilla 23 |
| 1696 Coraza de Escamas de Sierpe (Bajos) | Armadura de Pieles (Bajos) (13910) | ícono 24598 (recoloreo D-440) | bitforge, semilla 23 |
| 1139 Armadura de Cuero de Basilisco (RM +10), 1908 Armadura de Cuero de Basilisco (RM +10) (Bajos) | Armadura de Cuero Endurecido (17509) | ícono 24599 (recoloreo D-440) | bitforge, semilla 23 |
| 1603 Armadura de Cuero Tachonado | Armadura de Cuero Endurecido (17509) | ícono 24600 (recoloreo D-440) | bitforge, semilla 23 |
| 1629 Armadura de Cuero Reforzado | Armadura de Cuero Endurecido (17509) | ícono 24601 (recoloreo D-440) | bitforge, semilla 23 |
| 1697 Armadura de Cuero de Wyvern | Armadura de Cuero Endurecido (17509) | ícono 24602 (recoloreo D-440) | bitforge, semilla 23 |
| 1640 Túnica de Seda Lunar (Bajos) | Túnica del Aventurero (Bajos) (19365) | ícono 24603 (recoloreo D-440) | bitforge, semilla 23 |
| 1763 Túnica Infernal (Bajos) | Túnica del Aventurero (Bajos) (19365) | ícono 24604 (recoloreo D-440) | bitforge, semilla 23 |
| 1704 Túnica de Hechicero (Bajos) | Túnica de Absorción Mágica (RM +15) (Bajos) (19446) | ícono 24605 (recoloreo D-440) | bitforge, semilla 23 |
| 1706 Túnica del Archimago (Bajos) | Túnica de Absorción Mágica (RM +15) (Bajos) (19446) | ícono 24606 (recoloreo D-440) | bitforge, semilla 23 |
| 1619 Cota de Escamas | Cota de Mallas +1 (21357) | ícono 24607 (recoloreo D-440) | bitforge, semilla 23 |
| 1643 Túnica del Sabio | Túnica de Clérigo (26169) | ícono 24608 (recoloreo D-440) | bitforge, semilla 23 |
| 1700 Armadura de Placas Consagrada (Bajos) | Armadura de Placas Dorada (RM +10) (Bajos) (31873) | ícono 24609 (recoloreo D-440) | bitforge, semilla 23 |
| 1702 Armadura de Placas Consagrada +1 (Bajos) | Armadura de Placas Dorada (RM +10) (Bajos) (31873) | ícono 24610 (recoloreo D-440) | bitforge, semilla 23 |
| 1634 Ropaje del Acechador (Bajos) | Armadura de Asesino (Bajos) (31954) | ícono 24611 (recoloreo D-440) | bitforge, semilla 23 |
| 1636 Armadura de Sombras (Bajos) | Armadura de Asesino (Bajos) (31954) | ícono 24612 (recoloreo D-440) | bitforge, semilla 23 |
| 1657 Escudo de Hierro Remachado | Escudo de Hierro (557) | ícono 24613 (recoloreo D-440) | bitforge, semilla 11 |
| 1660 Escudo de Infantería | Escudo Imperial (560) | ícono 24614 (recoloreo D-440) | bitforge, semilla 37 |
| 1909 Broquel de Roble | Escudo de Tortuga (712) | ícono 24615 (recoloreo D-440) | bitforge, semilla 11 |
| 1910 Broquel de Fresno | Escudo de Tortuga (712) | ícono 24616 (recoloreo D-440) | bitforge, semilla 61 |
| 1911 Rodela de Mimbre Trenzado | Escudo de Tortuga (712) | ícono 24617 (recoloreo D-440) | bitforge, semilla 11 |
| 1912 Broquel Tachonado | Escudo de Tortuga (712) | ícono 24618 (recoloreo D-440) | bitforge, semilla 61 |
| 1913 Broquel de Corteza Élfica | Escudo de Tortuga (712) | ícono 24619 (recoloreo D-440) | bitforge, semilla 11 |
| 1914 Rodela del Trovador | Escudo de Tortuga (712) | ícono 24620 (recoloreo D-440) | bitforge, semilla 67 |
| 1915 Broquel de Ébano | Escudo de Tortuga (712) | ícono 24621 (recoloreo D-440) | bitforge, semilla 61 |
| 1916 Égida del Bosque | Escudo de Tortuga (712) | ícono 24622 (recoloreo D-440) | bitforge, semilla 11 |
| 1917 Égida de Madera Élfica | Escudo de Tortuga (712) | ícono 24623 (recoloreo D-440) | bitforge, semilla 61 |
| 1918 Égida del Árbol Ancestral | Escudo de Tortuga (712) | ícono 24624 (recoloreo D-440) | bitforge, semilla 61 |
| 1662 Escudo Real +1 | Escudo Real (914) | ícono 24625 (recoloreo D-440) | bitforge, semilla 11 |
| 1715 Escudo de León +2 | Escudo de León +1 (996) | ícono 24626 (recoloreo D-440) | bitforge, semilla 11 |
| 1716 Escudo de León +3 | Escudo de León +1 (996) | ícono 24627 (recoloreo D-440) | bitforge, semilla 11 |
| 1717 Escudo de León +4 | Escudo de León +1 (996) | ícono 24628 (recoloreo D-440) | bitforge, semilla 11 |
| 1718 Escudo Bendecido | Escudo Dual (5201) | ícono 24629 (recoloreo D-440) | bitforge, semilla 11 |
| 1658 Rodela de Hierro | Escudo de Hierro +1 (17517) | ícono 24630 (recoloreo D-440) | bitforge, semilla 23 |
| 1661 Escudo Imperial +2 | Escudo Imperial +1 (17518) | ícono 24631 (recoloreo D-440) | bitforge, semilla 11 |
| 1659 Escudo de Hierro Templado | Escudo de Hierro +2 (17521) | ícono 24632 (recoloreo D-440) | bitforge, semilla 11 |
| 1084 Flecha Incendiaria | Flecha +3 (753) | ícono 24633 (recoloreo D-440) | bitforge, semilla 11 |
| 1688 Flecha de Punta Dentada | Flecha +3 (753) | ícono 24634 (recoloreo D-440) | bitforge, semilla 11 |
| 1085 Flecha Paralizante | Flecha +2 (754) | ícono 24635 (recoloreo D-440) | bitforge, semilla 11 |
| 1687 Flecha de Acero | Flecha +2 (754) | ícono 24636 (recoloreo D-440) | bitforge, semilla 11 |
| 1082 Flecha Explosiva | Flecha +1 (755) | ícono 24637 (recoloreo D-440) | bitforge, semilla 11 |
| 1686 Flecha Afilada | Flecha +1 (755) | ícono 24638 (recoloreo D-440) | bitforge, semilla 11 |
| 1903 Escama de Dragón | Gema Naranja (702) | ícono 24639 (recoloreo D-440) | bitforge, semilla 23 |
| 1904 Cuerno de Demonio | Gema Azul (701) | ícono 24640 (recoloreo D-440) | bitforge, semilla 37 |
| 1905 Hueso Maldito | Gema Lunar (700) | ícono 24641 (recoloreo D-440) | bitforge, semilla 37 |
| 1906 Fragmento de Titán | Piedra de Hogar (707) | ícono 24642 (recoloreo D-440) | bitforge, semilla 23 |
| 1818 Espada Abisal | Espada de Plata (713) | ícono 28014 (set / D-437) | bitforge, semilla 61 |
| 1550 Armadura de Asesino Imperial de 1ª Jerarquía, 1551 Armadura de Asesino Imperial de 1ª Jerarquía (Bajos) | Armadura de Asesino (680) | ícono 32719 (recoloreo D-415) | bitforge, semilla 61 |
| 1572 Armadura de Asesino Imperial de 2ª Jerarquía, 1573 Armadura de Asesino Imperial de 2ª Jerarquía (Bajos) | Armadura de Asesino (680) | ícono 32720 (recoloreo D-415) | bitforge, semilla 61 |
| 1506 Armadura de Asesino del Caos de 1ª Jerarquía, 1507 Armadura de Asesino del Caos de 1ª Jerarquía (Bajos) | Armadura de Asesino (680) | ícono 32721 (recoloreo D-415) | bitforge, semilla 61 |
| 1528 Armadura de Asesino del Caos de 2ª Jerarquía, 1529 Armadura de Asesino del Caos de 2ª Jerarquía (Bajos) | Armadura de Asesino (680) | ícono 32722 (recoloreo D-415) | bitforge, semilla 61 |
| 1599 Armadura de Asesino Miliciano de 1ª Jerarquía, 1600 Armadura de Asesino Miliciano de 1ª Jerarquía (Bajos) | Armadura de Asesino (680) | ícono 32723 (recoloreo D-415) | bitforge, semilla 67 |
| 1601 Armadura de Asesino Miliciano de 2ª Jerarquía, 1602 Armadura de Asesino Miliciano de 2ª Jerarquía (Bajos) | Armadura de Asesino (680) | ícono 32724 (recoloreo D-415) | bitforge, semilla 61 |
| 1588 Vestimentas de Miliciano de 1ª Jerarquía, 1589 Vestimentas de Miliciano de 1ª Jerarquía (Bajos) | Armadura de Guerrero Imperial de 1ª Jerarquía (690) | ícono 32725 (recoloreo D-415) | bitforge, semilla 23 |
| 1590 Armadura de Guerrero Miliciano de 2ª Jerarquía, 1591 Armadura de Guerrero Miliciano de 2ª Jerarquía (Bajos) | Armadura de Guerrero Imperial de 2ª Jerarquía (870) | ícono 32726 (recoloreo D-415) | bitforge, semilla 23 |
| 1592 Túnica de Hechicero Miliciano de 2ª Jerarquía, 1593 Túnica de Hechicero Miliciano de 2ª Jerarquía (Bajos) | Túnica de Hechicero Miliciano de 1ª Jerarquía (31201) | ícono 32727 (recoloreo D-415) | bitforge, semilla 23 |

### Gráficos puestos

| objeto | copiaba a | gráfico | ahora |
|---|---|---|---|
| Armadura de Asesino Imperial de 1ª Jerarquía | cuerpo 48 | cuerpo 483 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Asesino Imperial de 1ª Jerarquía (Bajos) | cuerpo 430 | cuerpo 484 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Asesino Imperial de 2ª Jerarquía | cuerpo 48 | cuerpo 485 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Asesino Imperial de 2ª Jerarquía (Bajos) | cuerpo 430 | cuerpo 486 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Asesino del Caos de 1ª Jerarquía | cuerpo 48 | cuerpo 487 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Asesino del Caos de 1ª Jerarquía (Bajos) | cuerpo 430 | cuerpo 488 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Asesino del Caos de 2ª Jerarquía | cuerpo 48 | cuerpo 489 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Asesino del Caos de 2ª Jerarquía (Bajos) | cuerpo 430 | cuerpo 490 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Asesino Miliciano de 1ª Jerarquía | cuerpo 48 | cuerpo 491 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Asesino Miliciano de 1ª Jerarquía (Bajos) | cuerpo 430 | cuerpo 492 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Asesino Miliciano de 2ª Jerarquía | cuerpo 48 | cuerpo 493 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Asesino Miliciano de 2ª Jerarquía (Bajos) | cuerpo 430 | cuerpo 494 | bitforge sobre la hoja, recortado a la silueta |
| Vestimentas de Miliciano de 1ª Jerarquía | cuerpo 64 | cuerpo 495 | bitforge sobre la hoja, recortado a la silueta |
| Vestimentas de Miliciano de 1ª Jerarquía (Bajos) | cuerpo 102 | cuerpo 496 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Guerrero Miliciano de 2ª Jerarquía | cuerpo 169 | cuerpo 497 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Guerrero Miliciano de 2ª Jerarquía (Bajos) | cuerpo 102 | cuerpo 498 | bitforge sobre la hoja, recortado a la silueta |
| Túnica de Hechicero Miliciano de 2ª Jerarquía | cuerpo 217 | cuerpo 499 | bitforge sobre la hoja, recortado a la silueta |
| Túnica de Hechicero Miliciano de 2ª Jerarquía (Bajos) | cuerpo 216 | cuerpo 500 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Guerrero Imperial de 2ª Jerarquía (Bajos) | cuerpo 102 | cuerpo 501 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Placas Completa +1 (Bajos) | cuerpo 54 | cuerpo 508 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Placas Completa +2 (Bajos) | cuerpo 54 | cuerpo 509 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Escamas Glaciales (Bajos) | versión corta del cuerpo base (estilo: cuerpo 510) | cuerpo 511 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Placas Glaciales (Bajos) | versión corta del cuerpo base (estilo: cuerpo 512) | cuerpo 513 | bitforge sobre la hoja, recortado a la silueta |
| Túnica Glacial (Bajos) | versión corta del cuerpo base (estilo: cuerpo 514) | cuerpo 515 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Placas Silvestres (Bajos) | versión corta del cuerpo base (estilo: cuerpo 516) | cuerpo 517 | bitforge sobre la hoja, recortado a la silueta |
| Túnica Silvestre (Bajos) | versión corta del cuerpo base (estilo: cuerpo 518) | cuerpo 519 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Cuero Silvestre (Bajos) | versión corta del cuerpo base (estilo: cuerpo 520) | cuerpo 521 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Placas Volcánicas (Bajos) | versión corta del cuerpo base (estilo: cuerpo 522) | cuerpo 523 | bitforge sobre la hoja, recortado a la silueta |
| Túnica Volcánica (Bajos) | versión corta del cuerpo base (estilo: cuerpo 524) | cuerpo 525 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Cuero Volcánico (Bajos) | versión corta del cuerpo base (estilo: cuerpo 526) | cuerpo 527 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Placas Celestiales (Bajos) | versión corta del cuerpo base (estilo: cuerpo 528) | cuerpo 529 | bitforge sobre la hoja, recortado a la silueta |
| Túnica Celestial Sagrada (Bajos) | versión corta del cuerpo base (estilo: cuerpo 530) | cuerpo 531 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Cuero Celestial (Bajos) | versión corta del cuerpo base (estilo: cuerpo 532) | cuerpo 533 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Placas Abisales (Bajos) | versión corta del cuerpo base (estilo: cuerpo 534) | cuerpo 535 | bitforge sobre la hoja, recortado a la silueta |
| Armadura de Escamas Abisales (Bajos) | versión corta del cuerpo base (estilo: cuerpo 536) | cuerpo 537 | bitforge sobre la hoja, recortado a la silueta |
| Yelmo Glacial | gráfico del cliente (ver «Sets temáticos») | casco 44 | sin cambio (sigue recoloreo) |
| Gorro Glacial | gráfico del cliente (ver «Sets temáticos») | casco 45 | sin cambio (sigue recoloreo) |
| Yelmo Silvestre | gráfico del cliente (ver «Sets temáticos») | casco 46 | sin cambio (sigue recoloreo) |
| Gorro Silvestre | gráfico del cliente (ver «Sets temáticos») | casco 47 | sin cambio (sigue recoloreo) |
| Yelmo Volcánico | gráfico del cliente (ver «Sets temáticos») | casco 48 | sin cambio (sigue recoloreo) |
| Gorro Volcánico | gráfico del cliente (ver «Sets temáticos») | casco 49 | sin cambio (sigue recoloreo) |
| Yelmo Celestial | gráfico del cliente (ver «Sets temáticos») | casco 50 | sin cambio (sigue recoloreo) |
| Gorro Celestial | gráfico del cliente (ver «Sets temáticos») | casco 51 | sin cambio (sigue recoloreo) |
| Yelmo Abisal | gráfico del cliente (ver «Sets temáticos») | casco 52 | sin cambio (sigue recoloreo) |
| Gorro Abisal | gráfico del cliente (ver «Sets temáticos») | casco 53 | sin cambio (sigue recoloreo) |
| Espada Glacial | gráfico del cliente (ver «Sets temáticos») | arma 33 | bitforge sobre la hoja, recortado a la silueta |
| Báculo Glacial (DM +11) | gráfico del cliente (ver «Sets temáticos») | arma 34 | bitforge sobre la hoja, recortado a la silueta |
| Arco Glacial | gráfico del cliente (ver «Sets temáticos») | arma 35 | bitforge sobre la hoja, recortado a la silueta |
| Espada Silvestre | gráfico del cliente (ver «Sets temáticos») | arma 36 | bitforge sobre la hoja, recortado a la silueta |
| Báculo Silvestre (DM +6) | gráfico del cliente (ver «Sets temáticos») | arma 37 | bitforge sobre la hoja, recortado a la silueta |
| Arco Silvestre | gráfico del cliente (ver «Sets temáticos») | arma 38 | bitforge sobre la hoja, recortado a la silueta |
| Báculo Volcánico (DM +10) | gráfico del cliente (ver «Sets temáticos») | arma 39 | bitforge sobre la hoja, recortado a la silueta |
| Arco Volcánico | gráfico del cliente (ver «Sets temáticos») | arma 40 | bitforge sobre la hoja, recortado a la silueta |
| Espada Celestial | gráfico del cliente (ver «Sets temáticos») | arma 41 | bitforge sobre la hoja, recortado a la silueta |
| Báculo Celestial (DM +11) | gráfico del cliente (ver «Sets temáticos») | arma 42 | bitforge sobre la hoja, recortado a la silueta |
| Arco Celestial | gráfico del cliente (ver «Sets temáticos») | arma 43 | bitforge sobre la hoja, recortado a la silueta |
| Daga Celestial | gráfico del cliente (ver «Sets temáticos») | arma 44 | bitforge sobre la hoja, recortado a la silueta |
| Espada Abisal | gráfico del cliente (ver «Sets temáticos») | arma 45 | bitforge sobre la hoja, recortado a la silueta |
| Báculo Abisal (DM +12) | gráfico del cliente (ver «Sets temáticos») | arma 46 | bitforge sobre la hoja, recortado a la silueta |
| Arco Abisal | gráfico del cliente (ver «Sets temáticos») | arma 47 | bitforge sobre la hoja, recortado a la silueta |
| Daga Abisal | gráfico del cliente (ver «Sets temáticos») | arma 48 | bitforge sobre la hoja, recortado a la silueta |
| 1909 Broquel de Roble | Escudo de Tortuga (escudo 6) | escudo 6 → **40** | cara = ícono 24615, silueta del escudo 16 |
| 1910 Broquel de Fresno | Escudo de Tortuga (escudo 6) | escudo 6 → **41** | cara = ícono 24616, silueta del escudo 20 |
| 1911 Rodela de Mimbre Trenzado | Escudo de Tortuga (escudo 6) | escudo 6 → **42** | cara = ícono 24617, silueta del escudo 16 |
| 1912 Broquel Tachonado | Escudo de Tortuga (escudo 6) | escudo 6 → **43** | cara = ícono 24618, silueta del escudo 20 |
| 1913 Broquel de Corteza Élfica | Escudo de Tortuga (escudo 6) | escudo 6 → **44** | cara = ícono 24619, silueta del escudo 6 |
| 1914 Rodela del Trovador | Escudo de Tortuga (escudo 6) | escudo 6 → **45** | cara = ícono 24620, silueta del escudo 10 |
| 1915 Broquel de Ébano | Escudo de Tortuga (escudo 6) | escudo 6 → **46** | cara = ícono 24621, silueta del escudo 18 |
| 1916 Égida del Bosque | Escudo de Tortuga (escudo 6) | escudo 6 → **47** | cara = ícono 24622, silueta del escudo 12 |
| 1917 Égida de Madera Élfica | Escudo de Tortuga (escudo 6) | escudo 6 → **48** | cara = ícono 24623, silueta del escudo 24 |
| 1918 Égida del Árbol Ancestral | Escudo de Tortuga (escudo 6) | escudo 6 → **49** | cara = ícono 24624, silueta del escudo 23 (D-458; la del 26 tapaba la espalda) |
| escudo 33 (Escudo Glacial) | recoloreo de un escudo del cliente | escudo 33 | cara = ícono 24087, silueta del escudo 29 |
| escudo 34 (Escudo Silvestre) | recoloreo de un escudo del cliente | escudo 34 | cara = ícono 20653, silueta del escudo 16 |
| escudo 35 (Escudo Volcánico) | recoloreo de un escudo del cliente | escudo 35 | cara = ícono 24338, silueta del escudo 7 |
| escudo 36 (Escudo Celestial) | recoloreo de un escudo del cliente | escudo 36 | cara = ícono 24480, silueta del escudo 23 |

Los cascos y gorros de los sets (44–53) siguen siendo recoloreos de cascos del cliente: a 16×25
PixelLab los agrisaba o los deformaba (se probaron 3 métodos). Las armas en la mano cambian dibujo y
paleta pero no la silueta (miden 2–3 px de ancho).

## Objetos de facción: armas, cascos, gorros y escudos (P-80, P10 de PROPUESTA-FACCIONES)

Ocho piezas por ejército (Armada azul, plata y oro; Caos rojo, negro y hueso; Milicia naranja, cuero y
acero), cada una con **forma propia**: ninguna es el dibujo de otro ejército en otro color. Las 6 armas
que ya existían (978, 979, 564, 655, 1249, 1250) cambiaron valores, ícono y dibujo en la mano; las otras 18
son los objetos 1962–1979. Hoja de muestra: `server-rs/tools/graficos_nuevos/pixellab/faccion/muestra-faccion.png`.

| objeto | nombre | ejército | tipo | rango / nivel | golpe o defensa | ícono | puesto | dibujo de origen |
|---|---|---|---|---|---|---|---|---|
| 979 | Espada Imperial | Armada | espada | 4 / 40 | 19–25 | 24643 (19700.bmp) | arma **49** (19728.bmp) | `armada_lote1` 2 |
| 655 | Arco de Cazador Imperial | Armada | arco | 4 / 40 | 17–24 | 24644 (19701.bmp) | arma **50** (19729.bmp) | `armada_lote1` 14 |
| 1249 | Báculo del Orden (DM +7) | Armada | báculo | 4 / 40 | 19–23 · DM +7 | 24645 (19702.bmp) | arma **51** (19730.bmp) | `armada_lote1` 19 |
| 1962 | Daga del Alba Imperial | Armada | daga | 4 / 40 | 12–15 | 24646 (19703.bmp) | arma **52** (19731.bmp) | `mixto_lote2` 0 |
| 1963 | Yelmo del Águila Imperial | Armada | casco | 7 / 45 | 38–42 | 24647 (19704.bmp) | casco **54** (19724.bmp) | `armada_lote1` 33 |
| 1964 | Capirote Estrellado Imperial | Armada | gorro | 7 / 45 | 21–24 | 24648 (19705.bmp) | casco **55** (19725.bmp) | `armada_lote1` 41 |
| 1965 | Escudo del Águila Imperial | Armada | escudo | 8 / 48 | 17–19 | 24649 (19706.bmp) | escudo **50** (19726.bmp) | `armada_lote1` 51 |
| 1966 | Rodela Alada Imperial | Armada | escudo liviano | 8 / 48 | 10–11 | 24650 (19707.bmp) | escudo **51** (19727.bmp) | `mixto_lote2` 8 |
| 978 | Espada de Guerrero Abismal | Caos | espada | 4 / 40 | 19–25 | 24651 (19708.bmp) | arma **53** (19736.bmp) | `caos_lote1` 5 |
| 564 | Arco de Cazador Abismal | Caos | arco | 4 / 40 | 17–24 | 24652 (19709.bmp) | arma **54** (19737.bmp) | `caos_lote1` 11 |
| 1250 | Báculo de la Destrucción (DM +7) | Caos | báculo | 4 / 40 | 19–23 · DM +7 | 24653 (19710.bmp) | arma **55** (19738.bmp) | `caos_lote1` 16 |
| 1967 | Kris Abismal | Caos | daga | 4 / 40 | 12–15 | 24654 (19711.bmp) | arma **56** (19739.bmp) | `caos_lote1` 25 |
| 1968 | Yelmo del Demonio Abismal | Caos | casco | 7 / 45 | 38–42 | 24655 (19712.bmp) | casco **56** (19732.bmp) | `caos_lote1` 33 |
| 1969 | Sombrero de la Calavera Abismal | Caos | gorro | 7 / 45 | 21–24 | 24656 (19713.bmp) | casco **57** (19733.bmp) | `caos_lote1` 43 |
| 1970 | Escudo del Demonio Abismal | Caos | escudo | 8 / 48 | 17–19 | 24657 (19714.bmp) | escudo **52** (19734.bmp) | `caos_lote1` 50 |
| 1971 | Broquel de Alas Abismales | Caos | escudo liviano | 8 / 48 | 10–11 | 24658 (19715.bmp) | escudo **53** (19735.bmp) | `mixto_lote2` 27 |
| 1972 | Alfanje del Miliciano | Milicia | espada | 4 / 40 | 19–25 | 24659 (19716.bmp) | arma **57** (19744.bmp) | `mixto_lote2` 40 |
| 1973 | Arco del Montaraz Miliciano | Milicia | arco | 4 / 40 | 17–24 | 24660 (19717.bmp) | arma **58** (19745.bmp) | `milicia_lote1` 9 |
| 1974 | Cayado de la Milicia (DM +7) | Milicia | báculo | 4 / 40 | 19–23 · DM +7 | 24661 (19718.bmp) | arma **59** (19746.bmp) | `milicia_lote1` 22 |
| 1975 | Puñal del Miliciano | Milicia | daga | 4 / 40 | 12–15 | 24662 (19719.bmp) | arma **60** (19747.bmp) | `mixto_lote2` 48 |
| 1976 | Capelina del Miliciano | Milicia | casco | 7 / 45 | 38–42 | 24663 (19720.bmp) | casco **58** (19740.bmp) | `milicia_lote1` 36 |
| 1977 | Sombrero de Plumas Miliciano | Milicia | gorro | 7 / 45 | 21–24 | 24664 (19721.bmp) | casco **59** (19741.bmp) | `milicia_lote1` 43 |
| 1978 | Pavés del Miliciano | Milicia | escudo | 8 / 48 | 17–19 | 24665 (19722.bmp) | escudo **54** (19742.bmp) | `mixto_lote2` 37 |
| 1979 | Rodela de Tablas Miliciana | Milicia | escudo liviano | 8 / 48 | 10–11 | 24666 (19723.bmp) | escudo **55** (19743.bmp) | `milicia_lote1` 59 |

Programas (en `server-rs/tools/graficos_nuevos/`, todos se pueden volver a correr y reemplazan lo suyo):

1. `faccion_pl.py`: los pedidos a PixelLab (sólo hace falta para dibujos nuevos). Salidas, semillas y costo
   en `pixellab/faccion/`.
2. `faccion.py`: elige los dibujos, arma los íconos, los cascos, gorros y escudos en 4 direcciones y las
   armas en la mano, y los registra en `cliente-editado/` (líneas marcadas `(P-80)`). No llama a la API.
3. `faccion_objetos.py`: escribe `obj.dat` y las listas de los intendentes 622, 624 y 625 de `NPCs.dat`.
4. `faccion_muestra.py SALIDA.png`: la hoja de muestra, leyendo lo ya registrado.

Números: gráficos 24643–24999 y 16927–17049 (huecos del cliente), archivos 19700–19747.bmp, cascos 54–59,
escudos 50–55, armas 49–60. Ojo: `iconos_unicos.py` numera desde el último usado entre 24500 y 27793, que
ahora es el 24999, y del 25000 en adelante hay números del cliente: antes de volver a usarlo hay que
cambiarle el rango (`GRH_DESDE`).

Cómo se hizo, por si sirve para la próxima:

- **PixelLab v2 rinde mucho más que bitforge v1** para piezas chicas: `/generate-with-style-v2` (íconos, con
  4 íconos del juego como estilo) y `/generate-image-v2` (vistas puestas, con el ícono elegido como
  referencia) cuestan 10 generaciones por pedido y devuelven **64 dibujos** de hasta 32×32. Se pide una hoja
  por ejército describiendo las 8 filas y se elige a mano: no respeta bien el orden de filas y columnas.
  Trabajan en segundo plano (60–100 s). Total: 110 generaciones de 350 permitidas (quedaban 1396 del mes);
  10 fueron de un pedido que se cortó y hubo que repetir.
- **Cascos y gorros puestos**: PixelLab dibuja bien las 4 vistas a 24×24 (a 16×25 con bitforge salían grises,
  ver D-447). El cliente centra el casco en la cabeza y apoya la última fila en el cuello, así que cualquier
  tamaño sirve; van en cuadros de 24×32 y los gorros llevan 8–9 filas vacías abajo para quedar en la frente.
- **Escudos**: de frente y de costado, la cara; hacia el este, el dorso de madera detrás del cuerpo; de
  espaldas asoman **sólo 5 columnas** al costado (el arreglo de D-458: nunca tapan la espalda). La posición en
  cada cuadro es la del escudo 23 del cliente (Escudo Mediano).
- **Armas en la mano**: el dibujo del ícono se gira hasta el eje del arma del cliente en cada cuadro (la mano
  y el balanceo son los originales: espada 1, daga 8, báculo 23), con guarda, hoja y cabeza propias. Donde el
  cuerpo la tapa se usa la silueta original con los colores de la hoja. Los arcos son la **excepción**: en el
  juego son un trazo de 1–2 píxeles, así que conservan la silueta del arco 7 y cada tramo toma los colores del
  mismo tramo del ícono (puntas, palas y empuñadura).
- Los íconos del Caos se aclararon 40 %: como venían no se leían en la casilla negra del inventario. A la
  cuerda del arco de la Milicia, que venía negra, se le puso color de cuerda.

## Muebles de los locales y establos (D-539, P-165 y P-166)

`tools/graficos_nuevos/muebles.py` los pide a PixelLab, los recorta y arma la hoja `Graficos/19812.bmp` (512×568, 52 piezas); los números van
del 17392 al 17443 en `graficos-nuevos.txt` y quedan en `tools/graficos_nuevos/muebles.json` (nombre → gráfico y baldosas que ocupa). Hay
mostradores, bóveda, caja fuerte, fragua, armero, armaduras, telares, pociones, libros, caballeriza, caballos, heno, cercas, carteles y las dos
escaleras. `tools/ciudades_orden.py` los pone en los mapas. Quedan libres del 17444 al 17450.

## Conjunto del Cuervo, para la Tienda Legión (D-550)

`tools/graficos_nuevos/cuervo.py` arma todo con lo que devolvió PixelLab (guardado en `pixellab/cuervo/`) y deja los números en
`cuervo.json`. Los pedidos están en `cuervo_pl.py`, listos para repetir con otros textos.

| Pieza | Número |
|---|---|
| Armadura (altos / bajos) | cuerpos 542 / 543 |
| Manto (altos / bajos) | cuerpos 544 / 545 |
| Yelmo / Capucha | cascos 62 / 63 |
| Escudo | escudo 58 |
| Espada / Báculo / Daga | armas 65 / 66 / 67 |
| Íconos de las piezas y de los servicios | gráficos 12810 a 12823 |

Gráficos 12810 a 12916, 12422 a 12499 y 15524 a 15650 (reservados), archivos 19820 a 19830 (hasta 19849 reservados).

- **Todo dibujado desde cero**, porque se vende: del juego se toman las medidas (dónde va el cuello, la mano y el escudo en cada paso),
  no los dibujos. Por eso no hay arco: los que hicimos antes conservan la silueta del original.
- **Un cuerpo entero con su caminata**: `/generate-with-style-v2` da 16 personajes para elegir (10), `/create-character-v3` con el
  elegido de referencia da las 4 direcciones (1) y `/characters/animations` con `walking-6-frames` en `skeleton-v3` la caminata (12).
  Se piden calvos: la cabeza se recorta, porque el cliente la dibuja aparte.
- **Bajos**: el mismo cuerpo con 8 filas menos. No hace falta pedir otro.
- **Costo de un conjunto con dos cuerpos: 77 generaciones** (de 2000 por mes en el plan actual) y unos diez minutos de pedidos. Con un
  cuerpo solo, unas 54. Si hace falta otra hoja de cascos o de escudos, 10 más.
- Las direcciones de las imágenes de los personajes dan 403 desde acá: se bajan con `GET /v2/characters/{id}/zip`.

## Cuerpos alineados (C-274, P-248)

`server-rs/tools/graficos_nuevos/alinear_cuerpos.py`. Archivos `19860.bmp` en adelante, uno por cuerpo. Gráficos marcados `(P-248)`, en huecos del
cliente de 29999 para abajo. Los cuerpos originales corregidos tienen su línea en `cuerpos-nuevos.txt`; los propios conservan sus números.

- Sin opciones mide y lista lo que está mal; `--muestra archivo.png` dibuja el antes y el después; `--aplicar` escribe; `--revisar` falla si queda algo.
- Correr `--revisar` después de agregar o regenerar una armadura.

## Caras por clase (C-277, P-240)

`server-rs/tools/graficos_nuevos/caras.py`. Lo que devolvió PixelLab, ya en 16×16, está en `pixellab/caras/` (una hoja por cara: norte, este, sur,
oeste). Archivos `19912.bmp` a `19923.bmp`, uno por raza y género. Gráficos marcados `(C-277)`, en huecos del cliente.

- `/edit-images-v2` con 16 dibujos de 64×64 (cuatro cabezas en sus cuatro direcciones, ampliadas cuatro veces) cuesta 10 generaciones, lo mismo que
  con cuatro. Las 156 caras: 390.
- La descripción va por filas ("The first row is…"). Las cuatro salen distintas y cada una coherente en sus cuatro lados.
- Algún pedido termina en error del servicio (código 5000): se vuelve a pedir igual y sale.
- Para rehacer una: `caras.py pedir drow-h-mercenario` y después `caras.py armar`.

## Aspectos de armas por nivel (D-590, P-245)

`server-rs/tools/graficos_nuevos/aspectos.py`; los pedidos, en `aspectos_pl.py`. Armas 68 a 88, escudos 59 a 61, archivos `19924.bmp` a `19950.bmp`.
Los números de cada pieza quedan en `aspectos.json`.

- Una hoja de 64 íconos por familia (10 generaciones), con una fila por tipo de arma: ocho dibujos para elegir de cada uno (`ELEGIDOS`).
- El arma en la mano sale del ícono, sin gastar generaciones: `cuervo.en_la_mano` lo lleva a la mano de cada cuadro. Báculos y lanzas usan la
  animación 23, los arcos la 7, las dagas la 8 y el resto la 1.
- Para otra familia: un texto más en `aspectos_pl.py`, su fila en `ELEGIDOS`, `PRECIO` y `TEXTO`, y `python3 -I aspectos.py ver hoja.png` para mirarla.
- Los números libres se piden descartando `aoidx.nombrados()`: hay gráficos que no existen pero que un objeto o una cabeza nombra.

## Un aspecto por arma, con brillo (D-596, P-254)

`server-rs/tools/graficos_nuevos/aspectos_armas.py`; la lista, los textos y los pedidos, en `aspectos_armas_pl.py`. 135 armas nuevas (1001 a 1135) y las
24 de D-590 y el Cuervo repartidas en armas concretas.

- Van aparte, en `cliente-editado/aspectos.txt` (`Init/coverao-aspectos.txt` en el cliente), con gráficos y archivos desde el 40000: en `graficos.ind`
  los números son `Integer` del VB6 y quedan unos 1.300 libres. El `.exe` viejo no los usa. Cómo se escribe cada renglón está en
  `ao-recursos/src/aspectos.rs`.
- Diez hojas de 64 íconos, 100 generaciones: ocho de 16 armas con cuatro dibujos de cada una, y dos (`otra`, `otra2`) de ocho armas con ocho dibujos.
- Los cuadros en la mano salen del ícono, como en D-590. Las imágenes son de 8 bits: 11 MB en total, un tercio de lo que pesarían en 24.
- `brillo 1001=2,7FB4FF`: nivel (1 contorno, 2 también reflejo, 3 también chispas) y color. Lo dibuja `ao-client/src/brillos.rs`.
- Para sumar un arma: un renglón al final de `ARMAS` y de `TEXTOS`, su pedido, y correr los dos. Al final, porque el orden da los números de los
  productos y cada compra guarda el suyo.

## Efectos de hechizos (C-286, P-257)

`server-rs/tools/graficos_nuevos/conjuros_pl.py` pide las tres hojas (16 proyectiles, 16 símbolos y 8 círculos; 30 generaciones en total) y `conjuros.py`
arma con ellas `server-rs/crates/ao-client/assets/conjuros.png`, de 256×448, que va adentro del cliente nuevo. Qué usa cada hechizo está en
`assets/conjuros.txt`, con las palabras explicadas arriba de todo: combinar o teñir lo que ya hay no gasta generaciones.

## Íconos emparejados con los clásicos (D-598, P-246)

Los íconos nuevos parecían de otro juego al lado de los clásicos. Se midieron todos (mediana de cada grupo, armas):

| | tonos | brillo del borde | contraste |
|---|---|---|---|
| clásicos (56) | 78 | 67 | 55 |
| nuevos, antes (82) | 11 | 26 | 78 |
| nuevos, ahora | 108 | 76 | 47 |

`tools/graficos_nuevos/emparejar.py` pasa cada ícono nuevo de un objeto (273) por el mismo filtro: el contorno negro toma el color de al lado,
aparecen los tonos intermedios y el contraste y el brillo bajan a los de un clásico. A la ropa, menos fuerte: la clásica también es más definida.

- Los GrhIndex no cambian. Las hojas nuevas son `19671.bmp` a `19675.bmp`; las de antes quedan y `emparejar.json` guarda de dónde sale cada ícono,
  así que se puede volver a correr. Sus líneas en `graficos-nuevos.txt` terminan en `[P-246]`.
- 47 estaban en pose, no se entendían o quedaban iguales a otro: tienen dibujo nuevo, de frente y sin muñeco (`emparejar_pl.py`, tres hojas de
  PixelLab en `pixellab/emparejar/`, 30 generaciones). El color sale de cómo se ve puesta la prenda.
- Los aspectos de la Tienda Legión no pasan por acá: ahí el detalle es lo que se vende.
- Después de sumar un objeto con ícono propio, o de volver a correr `rediseno.py`: `python3 emparejar.py --aplicar`. Control:
  `equipamiento::los_iconos_nuevos_tienen_los_tonos_de_un_clasico` y `emparejar.py --revisar`.

## La ropa puesta coincide con su nombre y su ícono (D-599, P-265)

`server-rs/tools/graficos_nuevos/ropa_puesta.py`: la tabla `ROPA` dice qué cuerpo e ícono lleva cada una (197 objetos). `--datos` escribe `obj.dat` y el
cuerpo de los guardias del Caos, `--cuerpos` arma `50000.bmp` en adelante y `cuerpos-cliente.txt`, `--muestra F` dibuja el antes y el después.

- **Primero los del juego:** los cuerpos originales que nadie vestía. Sólo dos se dibujaron con PixelLab, el Manto del Bosque Ancestral y la Coraza de
  Escamas de Sierpe (`ropa_puesta_pl.py`, 36 generaciones).
- **Altos y bajos, la misma prenda:** cuando el juego trae un cuerpo para una sola altura, la otra sale de ahí (`otra_altura.py`). 65 cuerpos nuevos.
- **Corregidos sin cambiar de número** (47): cabeza despegada, cuadros corridos, restos de la figura de al lado, huecos. Los originales quedan anotados
  en `ropa_puesta.json`, así que se puede volver a correr.
- **Asesinos de facción:** el cuerpo 48 con una tabla de colores fija por facción (`FACCION`). Los de antes cambiaban de mancha en cada cuadro.
- **Neutrales que parecían de la Armada:** el Archimago pasó de azul a violeta con dorado y la Seda Lunar a plateado con una luna.
- **Íconos:** los 33 que no tenían uno original salen del cuerpo puesto, con el filtro de `emparejar.py` (`19999.bmp`).
- **`cuerpos-cliente.txt`** (`Init/coverao-cuerpos.txt`): los cuerpos como los ve el cliente nuevo, con sus gráficos del 50000 al 65535. En `graficos.ind`
  los números son `Integer` del VB6 y quedan unos 1.200 libres; cada cuerpo lleva 26. Mismo formato que `aspectos.txt`, con renglones
  `cuerpo 557=norte,este,sur,oeste,cabezaX,cabezaY`. Las próximas ropas, monturas y barcas van ahí.
- El `.exe` viejo no lo abre: ve lo que diga `cuerpos-nuevos.txt`, que para los nuevos apunta a la ropa de la que salen.
- Los GrhIndex de los íconos sí tienen que ser de 32767 para abajo: `revisar_datos.py` lo controla.
- Quedan para cuando haya generaciones: un dibujo propio para la Armadura de Cuero de Basilisco, que se ve como de placas, y para la Túnica del Archimago.

Control: `ropa_puesta.py --revisar`, `alinear_cuerpos.py --revisar`.

## Un dibujo en la mano para cada arma (D-608, P-275)

`server-rs/tools/graficos_nuevos/armas_propias.py`: 92 armas compartían 9 dibujos y 83 tienen ahora uno propio, sacado de su ícono. Sin argumentos escribe
`armas-cliente.txt`, `60000.bmp` a `60082.bmp`, el final de `armas-nuevas.txt` y el `Anim` de `obj.dat`; `--muestra F DESDE HASTA` dibuja cada una al lado de su
ícono.

- El ícono se gira a la pose de una animación del juego de su tipo (espada, daga, hacha, maza, báculo, arco o ballesta) y sigue su mano cuadro por cuadro.
- Los números van del 97 al 179, por posición en la tabla `ARMAS`: no se reordena ni se saca ninguna. Los de 1001 en adelante son de la Tienda Legión.
- `armas-cliente.txt` se publica como `Init/coverao-armas.txt` y sus gráficos empiezan en 60000. El `.exe` viejo no lo abre: el servidor le manda el
  número de `AnimViejo` (D-610), entre 1 y 32. Un arma nueva con `Anim` mayor a 32 lo necesita; `armas_propias.py` lo pone solo.
- Si cambia el ícono de una de esas armas, hay que volver a correrlo. Control: `armas_propias.py --revisar`.

## Las skins en varios colores (D-609, D-630, P-312)

No llevan imágenes: `ao-recursos/src/tinte.rs` tiñe el dibujo de la skin al cargarlo. Cambia sólo el adorno (la bola, la gema, la llama, la tela), nunca la madera, el
hueso, el cuero ni el metal; en la ropa y los sombreros, toda la tela del color principal (`"familia": true`, C-313). Qué parte es se elige a mano para cada skin, con
`server-rs/tools/graficos_nuevos/tintes.py`:

```bash
cd server-rs/tools/graficos_nuevos
python3 -I tintes.py grupos /tmp/g.png 1087      # el dibujo en grande, con sus colores separados en grupos
python3 -I tintes.py poner 1087 '{"grupos": [0, 4]}'
python3 -I tintes.py ver /tmp/v.png 1087         # los siete colores, en el ícono y en la mano
python3 -I tintes.py                             # escribe cliente-editado/tintes.txt
```

- Las zonas elegidas quedan en `tintes.json`. Una skin nueva necesita la suya: sin ella no cambia de color, y `cargo test -p ao-recursos` falla. También hay que volver a correrlo si cambia el dibujo de una.
- Al pedir un dibujo conviene un adorno grande y de un color distinto al del resto: es lo que se va a ver cambiar.
- Control: `tintes.py --revisar`.

## Las habilidades de las clases guerreras (D-627, P-292)

**Íconos.** `server-rs/tools/graficos_nuevos/habilidades.py`: 22 pergaminos en una tira, `20009.bmp`, GrhIndex 17076 a 17097, en el orden de los hechizos 156 a
177. No gastan PixelLab.

- Es el pergamino de siempre (26048) con las puntas y el papel del color de la clase: gris hierro el que comparten cinco clases, rojo el Guerrero, ocre el
  Mercenario, naranja el Gladiador, verde el Cazador, dorado el Paladín, violeta el Asesino y azul noche el Ladrón.
- Encima va un símbolo de la hoja de los efectos, `ao-client/assets/conjuros.png`, achicado a 16 píxeles. La cadena está dibujada en el script: la de la
  hoja es azul sobre azul y a ese tamaño no se entendía.
- Dos de la misma clase nunca llevan el mismo símbolo. Si lo comparten dos clases, las separa el color.
- `--muestra F.png` dibuja la tira ampliada sin escribir nada.

**Efectos.** Las 22 líneas de `ao-client/assets/conjuros.txt`, con animaciones y partículas que el juego ya tenía, casi todas sin uso en otro hechizo. Se
miraron una por una con el comando de demostración `conjuros`.

- Las columnas (FX 26 a 29 y 40), las llamas y los anillos van teñidos de un color apagado. Como suman luz, a pleno tapaban al personaje y a los símbolos.
- El FX 36 mide 256 píxeles y se ve muy arriba de la cabeza, el 35 también queda corrido hacia arriba, y el 52 arranca de costado y mide 145. Por eso Pulso
  firme y Filo hambriento usan el óvalo 37, que rodea al personaje, y Ensañarse, sangre con tres dagas que giran.
- Golpe de arena levanta una nube de polvo (46) y Ojo de halcón, los anillos de un blanco (partícula 90). La mira de la partícula 31 duraba 4 s.

## Skins de ropa, cascos y escudos (D-631)

`server-rs/tools/graficos_nuevos/aspectos_ropa_pl.py` pide los dibujos y `aspectos_ropa.py` arma los gráficos y los productos. 48 skins, unas 370 generaciones.

- **Diseños:** una hoja de 16 personajes calvos por cada cuatro ropas (10 generaciones), con la ropa del juego como modelo del tamaño y las proporciones. Después, el
  elegido se gira y camina (13).
- **Cascos y escudos:** primero el ícono, y con ése de referencia una hoja de 64 dibujos de 24 × 24 con las cuatro vistas de cuatro piezas (10).
- **La cabeza** calva se borra cuadro por cuadro: el cliente dibuja la del personaje. El oro de las alas tiene un color parecido al de la piel; se separan por el azul.
- Con muchos pedidos a la vez PixelLab entrega personajes con rumbos sin caminar, y no los cobra: el script vuelve a pedir sólo ésos.
- `aspectos_ropa.py ver F.png ropa` (o `bajos`, `cascos`, `escudos`) las muestra puestas y caminando, dibujadas en el orden del cliente.

## Monturas y barcas (D-633)

`server-rs/tools/graficos_nuevos/monturas_pl.py` pidió los primeros dibujos (y las barcas y los íconos), `monturas2_pl.py` los animales que se usan (D-642) y `monturas.py` arma
los gráficos, los objetos y los productos. Unas 370 generaciones entre las dos veces.

- **Las monturas van sin jinete**: el cliente sienta arriba al propio personaje. La primera vez se pidieron con un jinete de capa gris, como las del juego, y se veía un cuerpo
  que no era el de nadie. `monturas2_pl.py sinjinete` se lo saca a cada una con `/create-character-state`, que conserva el animal.
- `grande` las agranda con `/resize`, que vuelve a dibujar los puntos en vez de estirarlos.
- `caminar` pide la caminata con `/animate-with-text-v3`: ocho cuadros que empiezan y terminan en la misma postura, así el ciclo cierra. El oeste es el espejo del este.
  Cuando hay fuego o lava en el dibujo, PixelLab agrega humo y chispas: `monturas.py` deja la cabeza del primer cuadro (`CABEZA`) y borra lo que flota.
- En todos los cuadros la silla y el piso quedan en el mismo lugar: si no, el que va arriba se hundiría y saldría del asiento.
- **Las barcas** son un dibujo por rumbo y se mecen por código: de frente se inclinan y de costado cabecean, como las del juego.
- Cambian de color las astas, el hielo, las alas, el fuego o las velas. El Draco cambia entero: las escamas son lo suyo.
- `monturas.py ver F.png` (o `bajos`, `barcas`) las muestra con un personaje arriba, como el cliente, y al lado de una del juego.
- Las premium (D-640) son las últimas cuatro de cada lista: sus cuerpos empiezan en 1121 y 1171, y por ese número van más rápido (`ao-protocol/src/cuerpos.rs`).
- Las de D-659 (`SOLAS` en `monturas2_pl.py`; `NUEVAS` y `SKINS2` en `monturas.py`) se pidieron ya sin jinete y de costado, de frente y de espaldas: `solas`, `costados`,
  `caminar`, `iconos` y `acomodar`. Unas 190 generaciones. Donde un ala o las astas tapan la silla, la altura del asiento va escrita en `ASIENTO`. Van al final de cada
  lista para no cambiar los números de las que ya estaban, y las de `NUEVAS` no se venden como skin.
- Los productos del 776 en adelante (`A_MANO` en `aspectos_armas.py`) están escritos a mano, arriba, y ningún programa los toca.
- Cuatro programas escriben `Tienda.dat`, y cada uno corta el archivo donde empieza lo suyo. Van siempre en este orden: `aspectos_armas.py`, `aspectos_ropa.py`,
  `monturas.py`, `variantes_armas.py`. Al final, `tintes.py`.

## Varias skins para cada arma (D-638, P-315)

`server-rs/tools/graficos_nuevos/variantes_pl.py` pide los dibujos y `variantes_armas.py` arma los gráficos y los productos. 376 skins, unas 270 generaciones,
y 248 de ellas dibujadas de nuevo con 170 más (C-315).

- La lista está en `variantes.json`: para qué armas es, el nombre, el efecto de fondo y su color, el pedido y el texto de la tienda. **No se reordena ni se saca
  ninguna**: el lugar en la lista es el número de producto. Las nuevas van al final.
- Cada hoja de 64 íconos trae cuatro versiones de 16 skins y cuesta 10 generaciones. `variantes_pl.py ver F.png N` la muestra numerada y en `variantes_elegidas.json` se
  anota cuál se usa (sin anotar, la primera). Las que se volvieron a pedir están en `OTRAS`.
- Lo que se pide es **el arma**, fina y con un adorno chico: nada de animales enteros, frascos, instrumentos, herramientas ni muebles (C-315). De la hoja 28 en adelante van
  de muestra armas del juego del mismo tipo (`MUESTRA`). Palabras como "glow" dejan una mancha alrededor.
- Al cambiar un dibujo hay que elegir de nuevo su zona de color: se borra su clave de `tintes.json` y se pone con `tintes.py poner`.
- Un pedido corto sale mejor: el objeto, un adorno grande de un color distinto y nada más. En los arcos hay que decir "tight straight bowstring".
- El arma en la mano sale del ícono, con la medida de las armas del juego (`MANO`, en `aspectos.py`).
- Los efectos de fondo están en `ao-client/src/efectos.rs`. `demo_brillos` de `bench.rs` los muestra todos.
- Control: `variantes_armas.py --revisar`.

## Reliquias (D-644, P-319)

`server-rs/tools/graficos_nuevos/reliquias_pl.py` pide las hojas (cuatro, 40 generaciones: ocho armas por hoja y ocho versiones de cada una) y `reliquias.py` arma los íconos, los
objetos y el cofre.

- La lista está en `reliquias.json` y la versión elegida, en `DIBUJO`. El dibujo en la mano sale del ícono, con `armas_propias.py`; los nudillos no se ven en la mano, como los de siempre.
- El efecto de fondo de cada una está en `FIGURA`, en `tools/brillo_armas.py`. Una reliquia brilla según el nivel que pide y no sólo por el golpe.
- Los números de gráfico son del 17444 al 17472. El programa se niega a pisar uno ajeno (D-643).
- Control: `reliquias.py --revisar`.
