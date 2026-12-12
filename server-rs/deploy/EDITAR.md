# Editar el juego: bichos, objetos, hechizos y configuración

Los datos originales del juego están en `Servidor/` del repo y **no se tocan**. Todo cambio va
en `datos-editados/`, con la misma estructura que `Servidor/` (`datos-editados/Dat/NPCs.dat`,
`datos-editados/Maps/mapa1.csm`, ...). En cada despliegue el pipeline copia `Servidor/` al VPS
(`/opt/coverao/data`) y pone `datos-editados/` **encima**. Por eso: **se edita en el repo, no en
el VPS.**

Lo más cómodo es usar los editores, que ya guardan en `datos-editados/`:

- datos (`.dat`, `Server.ini`): [EDITOR-DATOS.md](EDITOR-DATOS.md);
- mapas (`.csm`): [EDITOR-MAPAS.md](EDITOR-MAPAS.md);
- objetos nuevos (armas, pociones, armaduras, con ícono, venta y drops): [CREAR-ITEMS.md](CREAR-ITEMS.md).

## Flujo de trabajo

1. Editá en tu PC (clon del repo) con los editores, o a mano copiando primero el archivo de
   `Servidor/` a la misma ruta dentro de `datos-editados/`.
2. `git commit` y `git push` a la rama `claude/sweet-lovelace-ym0n01` (o a `master` cuando se
   mergee el PR). **Cada push a esas ramas se despliega a producción.**
3. El pipeline prueba, sube los datos al VPS y reinicia el servidor (1-2 minutos). Los jugadores
   conectados se desconectan unos segundos. Conviene juntar los cambios y subirlos de a tandas.

Para probar un cambio sin reiniciar, con un personaje GM (ver abajo) podés recargar en caliente:
`/RELOADNPCS`, `/RELOADOBJ`, `/RELOADHECHIZOS`, `/RELOADSINI` (Server.ini). Eso usa los archivos
del VPS: sirve si además copiaste el archivo a `/opt/coverao/data/...`, pero el próximo
despliegue lo vuelve a pisar con el del repo.

## ⚠️ Codificación: Windows-1252, no UTF-8

Los `.dat` y `.ini` están en Windows-1252 (como los guardaba el VB6), con saltos de línea LF. Si
los guardás en UTF-8, las tildes y la ñ (`Murciélago`, `Daño`) se rompen en el juego. La
excepción es `obj.dat`, que está en UTF-16 (el editor de datos lo respeta). El `.gitattributes`
del repo hace que Git suba los archivos de `datos-editados/` siempre con LF.

- **No los edites desde la web de GitHub** (los guarda en UTF-8).
- **VS Code:** abajo a la derecha, clic en `UTF-8` → "Reopen with Encoding" → "Western
  (Windows 1252)". Para que lo haga solo, en la configuración del proyecto:
  `"files.encoding": "windows1252"`.
- **Notepad++:** menú Codificación → "ANSI".

## Qué hay en cada archivo

(Las rutas son las de `Servidor/`; la copia editada va en la misma ruta dentro de `datos-editados/`.)

| Archivo | Qué define |
|---|---|
| `Servidor/Dat/NPCs.dat` | Bichos y NPCs: vida, daño, experiencia, oro, drops, comercio (625 NPCs) |
| `Servidor/Dat/obj.dat` | Objetos: armas, armaduras, pociones, precios, requisitos |
| `Servidor/Dat/Hechizos.dat` | Hechizos: daño, maná, skill mínima, efectos |
| `Servidor/Dat/Balance.dat` | Modificadores por clase y raza (evasión, ataque, vida por nivel) |
| `Servidor/Dat/Invokar.dat` | Criaturas invocables |
| `Servidor/Dat/ArmasHerrero.dat`, `ArmadurasHerrero.dat`, `ObjCarpintero.dat` | Qué se puede fabricar |
| `Servidor/Dat/Ciudades.Dat` | Posición de las ciudades (dónde aparecés) |
| `datos-editados/Dat/CiudadesFaccion.dat` | Facción de cada mapa de ciudad (archivo nuevo, sólo existe en `datos-editados/`) |
| `Servidor/Server.ini` | Configuración general, intervalos, GMs (`[Dioses]`, `[SemiDioses]`, `[Consejeros]`) |
| `Servidor/Maps/mapaN.csm` | Mapas (binario: hace falta un editor, ver abajo) |

Los cambios de `Servidor/Dat` y `Server.ini` son del servidor: no hace falta mandarle nada a
mano a los jugadores. El pipeline igual arma el parche del cliente nuevo con los datos de objetos
y criaturas (`Init/coverao-datos.json`: nombres, íconos, descripciones, drops) y con los íconos
nuevos de `cliente-editado/` (carpeta que crea el editor de datos al subir un PNG; va en el
commit como `datos-editados/`).

## Un bicho (NPCs.dat)

```ini
[NPC500] 'Murcielago
Name=Murciélago
Body=9            ' gráfico del cuerpo
Movement=3        ' 1 quieto, 2 camina al azar, 3 hostil que ataca, 4 se defiende, 5 guardia
Attackable=1
Hostile=1
ReSpawn=0         ' 0 = reaparece al morir
GiveEXP=20        ' experiencia que da
GiveGLD=0         ' oro que da
MinHP=15
MaxHP=15
MinHIT=1          ' daño mínimo y máximo
MaxHIT=1
PoderAtaque=15
PoderEvasion=15
DEF=0             ' defensa
NROITEMS=0        ' cantidad de objetos que lleva/vende (Obj1=numero-cantidad ...)
```

`'` empieza un comentario. Para que un NPC aparezca en un mapa hay que ponerlo en el `.csm` del
mapa (editor de mapas) o invocarlo con un GM.

**Armaduras de facción (D-268):** defensa y precio en `obj.dat` (`[OBJ1500]`…`[OBJ1593]`:
`MINDEF`/`MAXDEF`/`Valor`; `Jerarquia=1` o `2` decide qué rango hace falta para comprarla y
`NoSeCae=1` que no se caiga al morir). Qué vende cada intendente: `Obj1`… de `[NPC621]`…
`[NPC625]` en `NPCs.dat` (Sagrada Orden 621/622 en Nix, Caos 623/624 en Orac, Milicia 625 en
Illiandor). Se apaga con `armaduras_faccion_venta = false` en `server.toml`.

## Hacerte GM

En `datos-editados/Server.ini` (copia del original; no se toca `Servidor/`), sección `[Dioses]`,
poné el nombre de tu personaje (`Dios2=TuPersonaje`), subilo y reconectá. Ojo: si en el VPS existe
`/var/lib/coverao/Server.ini` (lo crean algunos comandos de GM al escribir el archivo), el servidor
lee esa copia y hay que agregar el nombre ahí también. Con eso tenés los comandos de GM (`/TELEP`,
`/RELOADNPCS`, `/ACC` para invocar NPCs, etc.).

## Mapas

Los `.csm` son binarios: se editan con el editor de mapas ([EDITOR-MAPAS.md](EDITOR-MAPAS.md)),
que guarda en `datos-editados/Maps/`. El despliegue los pone en el servidor y en el parche del
cliente, así que los jugadores los reciben solos (con una salvedad en los mapas que el cliente tiene
distintos; ver la advertencia en EDITOR-MAPAS.md).
