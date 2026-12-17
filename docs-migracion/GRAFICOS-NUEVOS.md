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
