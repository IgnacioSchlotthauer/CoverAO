# Actualizaciones automáticas del cliente

Los jugadores bajan el cliente **una sola vez** (un ZIP). Después, cada vez que abren el juego,
el cliente le pregunta al servidor si hay algo nuevo y se baja solo lo que cambió: gráficos,
mapas, índices y hasta el propio programa. Nadie vuelve a bajar un ZIP.

## Cómo funciona (en una línea por pieza)

- **El pipeline de GitHub** compila el cliente para Windows, arma la carpeta de parches y la
  **firma** con una clave privada que sólo conoce GitHub.
- **El servidor del juego** (el mismo `ao-server`, en el mismo puerto 7666) reparte esa carpeta.
  No hay que abrir puertos, ni tener dominio, ni instalar nada más.
- **El cliente** baja la lista de archivos, revisa la firma y el código de cada archivo, y sólo
  si todo está perfecto reemplaza los archivos. Si alguien en el medio intentara meter un
  archivo falso, la firma no coincide y el cliente no instala nada.

## Paso 1 (una sola vez): crear la clave de firma

La clave tiene dos partes: la **privada** (secreta, firma los parches) y la **pública** (va
dentro del cliente, no es secreta). Cualquiera de estas dos formas sirve:

**Con OpenSSL** (ya viene en el VPS con Ubuntu y en Git Bash de Windows):

```bash
openssl genpkey -algorithm ed25519 -outform DER | tail -c 32 | base64
```

Lo que imprime (una línea de 44 caracteres que termina en `=`) es la **clave privada**.

**Con Rust** (en una PC con el repo):

```bash
cd server-rs
cargo run --release -p ao-publicar -- generar-clave
```

Imprime la privada y la pública.

> Guardá la clave privada también en un lugar seguro fuera de GitHub (un gestor de
> contraseñas). Si se pierde, los clientes que ya están instalados no aceptan parches firmados
> con otra clave y cada jugador tendría que bajar el ZIP de nuevo **una vez**.

## Paso 2 (una sola vez): cargar la clave en GitHub

1. En GitHub, entrá al repositorio → **Settings** → **Secrets and variables** → **Actions**.
2. **New repository secret**.
3. Nombre: `CLIENTE_CLAVE_FIRMA`. Valor: la clave privada del paso 1. **Add secret**.

No hace falta cargar la pública: el pipeline la calcula a partir de la privada y la mete en el
cliente al compilarlo.

## Paso 3 (una sola vez): actualizar el script de despliegue del VPS

El script que recibe los despliegues en el VPS (`/opt/coverao/bin/coverao-deploy`) es anterior
a esta función y no sabe copiar la carpeta de parches. Hay que reemplazarlo **una vez**; desde
ahí se actualiza solo en cada despliegue. Desde una PC con el repo:

```bash
scp server-rs/deploy/coverao-deploy.sh root@IP_DEL_VPS:/opt/coverao/bin/coverao-deploy
ssh root@IP_DEL_VPS chmod 755 /opt/coverao/bin/coverao-deploy
```

(o volver a correr `install-ubuntu.sh`, que también lo instala).

**No hay que tocar `/etc/coverao/server.toml`.** El servidor reparte automáticamente la carpeta
`/opt/coverao/actualizaciones` si existe (la crea el primer despliegue con parches). Si no
existe, el servidor funciona exactamente igual que antes. Para apagar los parches sin borrar
nada, agregar al `server.toml`:

```toml
[actualizaciones]
habilitado = false
```

## Publicar un parche

1. Hacé el cambio: gráficos o mapas en `Cliente/Graficos`, `Cliente/Init`, `Cliente/Interfaces`,
   `Cliente/Recursos`, o código del cliente nuevo en `server-rs/crates/ao-client`.
2. Commit y push.
3. El pipeline (pestaña **Actions** de GitHub, "Servidor CoverAO") hace todo: compila el cliente,
   arma y firma el parche, y lo sube al VPS junto con el servidor.
4. La próxima vez que cada jugador abra el juego, se actualiza solo. Si cambió el `.exe`, el
   juego se cierra y se vuelve a abrir solo. Las tarjetas del lanzador salen de `web/novedades.md`:
   cada `### Título <!-- dibujo -->` del día es una (dibujos: `tools/graficos_nuevos/lanzador.py`).

Cada publicación lleva un número de versión (la fecha y hora en segundos) y un texto con la
fecha y el commit. Los jugadores sólo aceptan versiones más nuevas que la que tienen.

### Comprobar que el VPS está repartiendo los parches

Desde cualquier PC:

```bash
curl -s http://IP_DEL_VPS:7666/manifiesto.json | head -c 300
```

Tiene que mostrar el comienzo de la lista (`"firma"`, `"version"`, ...). En el log del servidor
(`journalctl -u coverao`) aparece al arrancar: `Actualizaciones del cliente: sirviendo ...`.

## El primer instalador (el ZIP para jugadores nuevos)

Cada ejecución del pipeline con clave guarda el cliente completo como **artifact**:

1. Pestaña **Actions** → la última ejecución verde de "Servidor CoverAO".
2. Abajo, en **Artifacts**, bajá **CoverAO-cliente** (GitHub lo entrega como ZIP).
3. Ese ZIP es el instalador: tiene `LegionAO.exe`, las carpetas `Graficos`, `Init`, `Interfaces`,
   `Recursos` y `version-cliente.json`. Subilo a donde lo bajen los jugadores (Drive, Mega, la
   web). GitHub borra los artifacts a los 30 días, así que guardá una copia.

No hace falta volver a armar el ZIP con cada cambio: un jugador con un ZIP viejo baja al abrir
el juego todo lo que cambió desde entonces. Conviene renovarlo de vez en cuando para que la
primera descarga sea más corta.

El programa se llamaba `CoverAO.exe` hasta el 27/12/2026. A quien lo tiene con ese nombre el parche le reemplaza ese mismo
archivo, así que sus accesos directos siguen andando.

## Qué pasa si algo falla

| Situación | Qué pasa |
|---|---|
| Falta el secreto `CLIENTE_CLAVE_FIRMA` | El pipeline avisa ("Falta el secreto..."), compila el cliente pero no publica parches. El servidor se despliega igual. |
| El cliente no compila | Aviso en la ejecución; el servidor se despliega igual y los jugadores siguen con el último parche. |
| El VPS todavía tiene el script viejo (paso 3) | El despliegue del servidor funciona igual; los parches no llegan al VPS hasta reemplazar el script. |
| El servidor está apagado o no responde | El juego avisa "No se pudo buscar actualizaciones" y arranca igual con lo que tiene. |
| Se corta internet a mitad de la descarga | Lo bajado se guarda en `.parche/`; la próxima vez sigue desde donde quedó, aunque ya haya salido otra versión. |
| Un archivo llega dañado o adulterado | Se descarta, se reintenta y, si sigue mal, no se instala nada: el juego queda como estaba. |
| Se corta la luz justo mientras se reemplazan archivos | Al abrir de nuevo, el cliente termina o deshace el cambio a medias (nunca queda mezclado). |
| Se filtró la clave privada | Generar una nueva (paso 1) y cargarla (paso 2). Los clientes instalados no aceptan la nueva: hay que repartir un ZIP nuevo y cada jugador lo baja una vez. |

## Detalles técnicos (para quien mantenga esto)

- Formato y API: `server-rs/crates/ao-update` (`INTEGRACION.md`). Herramienta:
  `server-rs/crates/ao-publicar` (`ao-publicar --help`).
- La carpeta publicada es `manifiesto.json` + `objetos/<sha256>`. El servidor la sirve por HTTP
  (sólo `GET`/`HEAD`, con `Range`, sin listado de carpetas ni rutas con `..`, máximo 32
  conexiones y 4 por IP, configurable en `[actualizaciones]`; ver `server.toml.example`).
- El servidor distingue una conexión HTTP de una del juego por el primer byte (`G`/`H`): ningún
  cliente del juego empieza así (el primer paquete de una conexión siempre es de login, IDs 0 a
  3, o el saludo del cliente nuevo, 250).
- Probar todo en una sola PC: publicar con
  `ao-publicar armar --origen <carpeta del cliente> --salida <carpeta> --ejecutable LegionAO.exe --clave <archivo con la privada>`,
  apuntar `[actualizaciones] dir` del `server.toml` a esa carpeta, y correr el cliente (o
  `cargo run -p ao-update --example cliente_prueba -- 127.0.0.1:7666 <pública>`).
