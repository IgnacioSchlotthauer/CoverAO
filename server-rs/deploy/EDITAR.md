# Editar el juego: bichos, objetos, hechizos y configuración

Todos los datos del juego están en `Servidor/` del repo. El VPS usa una copia
(`/opt/coverao/data`) que el pipeline **pisa en cada despliegue** con lo que haya en el repo.
Por eso: **se edita en el repo, no en el VPS.**

## Flujo de trabajo

1. Editá el archivo en tu PC (clon del repo).
2. `git commit` y `git push` a la rama `claude/sweet-lovelace-ym0n01` (o a `master` cuando se
   mergee el PR).
3. El pipeline prueba, sube los datos al VPS y reinicia el servidor (1-2 minutos). Los jugadores
   conectados se desconectan unos segundos.

Para probar un cambio sin reiniciar, con un personaje GM (ver abajo) podés recargar en caliente:
`/RELOADNPCS`, `/RELOADOBJ`, `/RELOADHECHIZOS`, `/RELOADSINI` (Server.ini). Eso usa los archivos
del VPS: sirve si además copiaste el archivo a `/opt/coverao/data/...`, pero el próximo
despliegue lo vuelve a pisar con el del repo.

## ⚠️ Codificación: Windows-1252, no UTF-8

Los `.dat` y `.ini` están en Windows-1252 (como los guardaba el VB6). Si los guardás en UTF-8,
las tildes y la ñ (`Murciélago`, `Daño`) se rompen en el juego.

- **No los edites desde la web de GitHub** (los guarda en UTF-8).
- **VS Code:** abajo a la derecha, clic en `UTF-8` → "Reopen with Encoding" → "Western
  (Windows 1252)". Para que lo haga solo, en la configuración del proyecto:
  `"files.encoding": "windows1252"`.
- **Notepad++:** menú Codificación → "ANSI".

## Qué hay en cada archivo

| Archivo | Qué define |
|---|---|
| `Servidor/Dat/NPCs.dat` | Bichos y NPCs: vida, daño, experiencia, oro, drops, comercio (620 NPCs) |
| `Servidor/Dat/obj.dat` | Objetos: armas, armaduras, pociones, precios, requisitos |
| `Servidor/Dat/Hechizos.dat` | Hechizos: daño, maná, skill mínima, efectos |
| `Servidor/Dat/Balance.dat` | Modificadores por clase y raza (evasión, ataque, vida por nivel) |
| `Servidor/Dat/Invokar.dat` | Criaturas invocables |
| `Servidor/Dat/ArmasHerrero.dat`, `ArmadurasHerrero.dat`, `ObjCarpintero.dat` | Qué se puede fabricar |
| `Servidor/Dat/Ciudades.Dat` | Posición de las ciudades (dónde aparecés) |
| `Servidor/Server.ini` | Configuración general, intervalos, GMs (`[Dioses]`, `[SemiDioses]`, `[Consejeros]`) |
| `Servidor/Maps/mapaN.csm` | Mapas (binario: hace falta un editor, ver abajo) |

Los cambios de `Servidor/Dat` y `Server.ini` son **solo del servidor**: no hace falta mandarle
nada nuevo a los jugadores.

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

## Hacerte GM

En `datos-editados/Server.ini` (copia del original; no se toca `Servidor/`), sección `[Dioses]`,
poné el nombre de tu personaje (`Dios2=TuPersonaje`), subilo y reconectá. Ojo: si en el VPS existe
`/var/lib/coverao/Server.ini` (lo crean algunos comandos de GM al escribir el archivo), el servidor
lee esa copia y hay que agregar el nombre ahí también. Con eso tenés los comandos de GM (`/TELEP`,
`/RELOADNPCS`, `/ACC` para invocar NPCs, etc.).

## Mapas

Los `.csm` son binarios: hace falta un editor de mapas. **Todavía no hay uno que funcione con
este formato** (es el próximo trabajo pendiente). Además, el cliente tiene su propia copia de
los mapas en `Cliente/Recursos/`: un mapa cambiado hay que actualizarlo en los dos lados y
mandarles a los jugadores el cliente nuevo.
