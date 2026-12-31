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
   mergee el PR). **Cada push a esas ramas se despliega a producción.** Lo más cómodo es el botón
   **Publicar** del editor de datos (ver abajo), que revisa y hace el commit y el push solo.
3. El pipeline prueba, sube los datos al VPS y reinicia el servidor (tarda de 20 a 50 minutos). Los jugadores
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
| `datos-editados/Dat/Niveles.dat` | Cuánta experiencia pide cada nivel (la velocidad general y el oro: `MultiplicadorExperiencia` y `MultiplicadorOro` en `Server.ini`) |
| `datos-editados/Dat/DropGlobal.dat` | Lo que puede soltar cualquier criatura (las gemas) y con qué chance, y cuántos Cofres de Pociones y de Reliquias caen por hora de caza (lo que trae el cofre está en el objeto 2089) |
| `datos-editados/Dat/Clanes.dat` | Los clanes: qué hace falta para fundar, cuánto entra en la bóveda y cuántos miembros (y lo que cuesta agrandarlos), la espera para sacar cosas y la sede |
| `datos-editados/Dat/Tutorial.dat` | El tutorial de los personajes nuevos y las tareas por nivel: textos, premios y adónde manda (el formato está explicado arriba en el archivo) |
| `datos-editados/Dat/Trabajo.dat` | El trabajo: cuánto dura la energía, cuánto se descansa, desde qué carga se avisa y cuántos personajes pueden trabajar por conexión |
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
ReSpawn=0         ' 0 = reaparece al morir; 1 = no vuelve nunca. Un jefe lleva 0 y ReapareceMin=minutos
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
poné el nombre del personaje (`Dios3=TuPersonaje`; `Dioses=` dice cuántos hay), subilo y reconectá.
Con eso tenés los comandos de GM (`/TELEP`, `/RELOADNPCS`, `/ACC` para invocar NPCs, etc.). Para sacar
a alguien, borrá el nombre y subilo.

Los permisos van por nombre y el repositorio es público: primero se crea el personaje y después se lo
agrega. Un nombre de la lista que no existe no lo puede crear nadie (D-613).

## Mapas

Los `.csm` son binarios: se editan con el editor de mapas ([EDITOR-MAPAS.md](EDITOR-MAPAS.md)),
que guarda en `datos-editados/Maps/`. El despliegue los pone en el servidor y en el parche del
cliente, así que los jugadores los reciben solos (con una salvedad en los mapas que el cliente tiene
distintos; ver la advertencia en EDITOR-MAPAS.md).

## Herramientas de administración (D-449)

### Publicar desde el editor de datos

Pestaña **Publicar** del editor de datos (`ao-dateditor`, también se llega desde "¿Cómo llevo
los cambios al juego?"). Usa el Git de tu PC (tiene que estar instalado y el repo clonado, con tu
usuario de GitHub ya configurado: si `git push` funciona en la consola, el botón también).

1. Al abrir la pestaña revisa todo (tarda unos segundos porque consulta GitHub):
   - qué archivos cambiaron dentro de `datos-editados/` y `cliente-editado/` (con líneas + y −);
     incluye los mapas que guardó el editor de mapas, así que **los mapas se publican desde acá**
     (el editor de mapas no tiene botón propio);
   - valida los datos: los errores que tu edición **agrega** en NPCs, objetos, hechizos, balance,
     etc. (lo que ya venía mal en `Servidor/` no frena) y, si tenés Python instalado, corre
     `server-rs/tools/revisar_datos.py`, la misma revisión que frena el despliegue en el
     pipeline. Sin Python avisa y sigue (el pipeline la corre igual).
   - si alguna guía cuenta un valor que cambiaste (`revisar_al_dia.py`), también lo dice: corregila
     (`server-rs/web/guias/` o `server-rs/crates/ao-client/assets/guia/primeros-pasos.md`) y se publica junta.
2. Escribí un mensaje corto ("Más vida a los dragones") y la línea que van a leer los jugadores en
   Novedades (o marcá **No se nota jugando**: sin una de las dos el pipeline no despliega), y tocá
   **Publicar**: agrega la línea a `server-rs/web/novedades.md`, hace `git add` de ese archivo, de
   las guías y de esas dos carpetas, `git commit` y `git push` a la rama actual, y te muestra el commit con un
   enlace al pipeline en GitHub Actions. En 20 a 50 minutos está en producción.

No publica (y no toca nada) si:

- hay archivos **modificados o preparados fuera** de esas carpetas (código, documentación...):
  esos se suben aparte con git o GitHub Desktop. Los archivos nuevos sin agregar a git fuera de
  las carpetas sólo se avisan y no viajan;
- tu copia está **atrasada** respecto de GitHub (hace `git fetch` antes): aparece el botón
  **Traer lo nuevo**, que hace `git pull --ff-only --autostash` (no mezcla nada raro; si no se
  puede, lo resolvés con git);
- la validación encontró errores, el repo no está en una rama, o no hay nada para publicar.

Nunca hace `push --force`. Si el push falla (por ejemplo, alguien subió algo justo antes), el
commit queda en tu PC: tocá "Traer lo nuevo" y después Publicar otra vez (sube el commit
pendiente si sólo tiene datos).

### Panel de estado del servidor

Una página con la versión (commit) y hace cuánto está prendido, jugadores conectados (nombre,
nivel, clase, mapa), cuántos hay por mapa, CPU y memoria del proceso, tiempos del loop de juego,
tráfico (envíos y bytes por segundo), los últimos avisos y errores del log y el último
despliegue. Se actualiza sola cada 5 segundos.

Se sirve en el **mismo puerto del juego** (no se abre ningún puerto nuevo):
`http://IP-DEL-VPS:7666/estado?token=TU_TOKEN`. Los mismos datos en JSON:
`/estado.json?token=...` (o con la cabecera `Authorization: Bearer TU_TOKEN`).

Para prenderlo, en el VPS (no en el repo, que es público):

```bash
openssl rand -hex 24                       # inventa un token largo
sudo nano /etc/coverao/server.toml         # agregá al final:
#   [admin]
#   token = "el-token-que-salió"
sudo chgrp coverao /etc/coverao/server.toml && sudo chmod 640 /etc/coverao/server.toml
sudo systemctl restart coverao
```

Vacío o de menos de 12 caracteres = apagado (responde 404 como cualquier ruta). Con un token
equivocado responde 401 (y tarda un poco, para que probar tokens sea lento). El token no se
escribe nunca en el log. Ojo: el puerto 7666 es HTTP sin cifrar; usalo desde redes de confianza y
cambiá el token si sospechás que se filtró. Guardalo como marcador en el navegador.

Qué mirar: "Loop de juego" es cuánto tarda el servidor en procesar cada vuelta; con el máximo
seguido por encima de 40 ms el juego se siente trabado (se pinta en rojo). "Ticks/s" debería
estar cerca de 25.

### Editor de personajes

Pestaña **Personajes** del editor de datos. Abre los `.chr` de una carpeta de **copias** (por
defecto `personajes/` en la raíz del repo, que git ignora; se cambia con `--charfiles CARPETA` o
desde la misma pestaña) y deja editar nivel, experiencia, oro (encima y en el banco), skills,
atributos, vida/maná/energía, posición, ciudad de hogar, facción, inventario (las 36 casillas;
las ranuras de equipo se ven pero no se editan), bóveda, hechizos, mascotas y el familiar, con
buscadores de objetos (con ícono), hechizos y criaturas.

Guarda con el mismo código del servidor (`SaveUser` de `ao-data`), así el archivo lo siguen
leyendo el servidor nuevo y el VB6. Antes de cada guardado deja `NOMBRE.chr.bak` con lo que
había. No deja guardar:

- un personaje que figura **conectado** (`Logged=1` en el archivo): el servidor pisaría los
  cambios al guardarlo;
- cambiar el objeto de una casilla **equipada** (sí la cantidad) ni las ranuras de equipo: para
  darle algo, ponelo en una casilla libre;
- objetos o hechizos que no existen, cantidades de más de 10.000, más de 90 millones de oro,
  skills de más de 100, posiciones fuera del mapa, etc.;
- si el archivo cambió en el disco desde que lo abriste.

**Cómo aplicarlo en el VPS** (los personajes están en `/var/lib/coverao/Charfile/NOMBRE.chr`):

1. Mirá en el panel de estado que el personaje **no esté conectado**. El servidor sólo lee el
   archivo al entrar y lo escribe mientras está conectado, así que con el personaje afuera se
   puede reemplazar sin apagar nada. Para estar 100 % seguro (o si es un personaje que puede
   entrar en cualquier momento), apagá el servidor: `sudo systemctl stop coverao` (desconecta a
   todos).
2. Bajalo: `scp usuario@VPS:/var/lib/coverao/Charfile/NOMBRE.chr personajes/`
3. Editalo en el editor y guardá.
4. Subilo y dejalo con el dueño correcto:
   ```bash
   scp personajes/NOMBRE.chr usuario@VPS:/tmp/
   ssh usuario@VPS 'sudo install -m 0644 -o coverao -g coverao /tmp/NOMBRE.chr /var/lib/coverao/Charfile/NOMBRE.chr'
   ```
5. Si lo apagaste: `sudo systemctl start coverao`.

Si el personaje entró al juego entre el paso 2 y el 4, no lo subas: el servidor lo vuelve a
guardar al salir y se pierde uno de los dos cambios. Bajalo de nuevo y repetí.
