# Cómo apuntar el cliente original de CoverAO al servidor nuevo

El servidor en Rust habla exactamente el mismo protocolo que el VB6, así que el cliente
original (`Cliente/`, VB6, Windows) se conecta sin cambios de código. Lo único que hay que
resolver es **a qué IP y puerto se conecta**.

## Dónde está la IP en el cliente

La IP y el puerto **no** están en un archivo de configuración: están escritos en el código del
formulario de conexión y quedan compilados dentro de `Cover AO.exe`.

`Cliente/Codigo/Forms/frmConnect.frm`, `Form_Load` (líneas 187-193):

```vb
lServer(1).port = 7666
lServer(1).Ip = "127.0.0.1"
lServer(1).name = "Larias(Exp x25 Orox20)(Offine)"

lServer(2).port = 7666
lServer(2).Ip = "127.0.0.1"
lServer(2).name = "Alphaeron(Exp x50 Oro x40)(online)"
```

Y al elegir un servidor de la lista (`lst_servers_Click`, líneas 246-249):

```vb
CurServerIp = lServer(lst_servers.ListIndex + 1).Ip
CurServerPort = lServer(lst_servers.ListIndex + 1).port
```

`CurServerIp` y `CurServerPort` son los que usan `frmConnect` (`Socket1.HostName` y
`Socket1.RemotePort` al conectar la cuenta, línea 231), `frmCrearCuenta` (línea 138) y
`frmCrearPersonaje` (línea 1678). `lServer` se declara en `Cliente/Codigo/Modules/Declares.bas:707`
(`Public lServer(1 To 2) As tServerInfo`).

Notas:
- El proyecto `Cliente/Cliente.vbp` referencia `CODIGO\Forms\frmConnect.frm`. Windows no
  distingue mayúsculas, así que es `Cliente/Codigo/Forms/frmConnect.frm`. La carpeta
  `Cliente/Codigo/CODIGO/` es una copia vieja que el `.vbp` no usa.
- `Cliente/Init/*.ini` y `Init.iao` **no** tienen la IP del servidor.
- El puerto por defecto del servidor es `StartPort=7666` de `Servidor/Server.ini`, el mismo que
  tiene el cliente.

## Opción A: recompilar el cliente con la IP nueva (recomendada para distribuir)

1. En una PC con Windows y Visual Basic 6 abrí `Cliente/Cliente.vbp`.
2. En `frmConnect`, `Form_Load`, cambiá `lServer(1).Ip` (y/o `lServer(2).Ip`) por la IP
   pública o el nombre DNS del VPS, por ejemplo `lServer(1).Ip = "203.0.113.10"`. Si cambiaste
   el puerto del servidor, cambiá también `.port`.
3. Si querés, cambiá `.name`, que es el texto que aparece en la lista de servidores.
4. `Archivo → Generar Cover AO.exe` y distribuí ese exe con el resto de la carpeta `Cliente/`.

`Socket1.HostName` también acepta un nombre DNS. Con un dominio (`juego.ejemplo.com`) podés
cambiar de VPS sin recompilar otra vez.

> Esta migración no modifica nada dentro de `Cliente/`. Este cambio lo hace quien distribuye el
> cliente, en su copia.

## Opción B: sin recompilar, redirigir 127.0.0.1:7666 al VPS (para probar)

Como el cliente trae `127.0.0.1:7666`, en cada PC con Windows se puede reenviar ese puerto local
al servidor con el `portproxy` que trae Windows. En una consola **como administrador**:

```bat
netsh interface portproxy add v4tov4 listenaddress=127.0.0.1 listenport=7666 connectaddress=IP_DEL_VPS connectport=7666
```

Para ver o quitar la regla:

```bat
netsh interface portproxy show all
netsh interface portproxy delete v4tov4 listenaddress=127.0.0.1 listenport=7666
```

Requiere el servicio "Aplicación auxiliar IP" (iphlpsvc), que viene activo por defecto. No sirve
si en esa misma PC también corre un servidor escuchando en 7666.

## Opción C: servidor y cliente en la misma PC

Sin cambiar nada: el servidor en Rust escucha por defecto en `0.0.0.0:7666`, así que el cliente
original con `127.0.0.1` se conecta directo. En Windows ver [WINDOWS.md](WINDOWS.md).

## Prueba con el cliente original (hecha)

El ejecutable compilado que trae el repo (`Cliente/Codigo/CODIGO/Forms/Hunter AO.exe`, con la lista
de servidores "Larias/Alphaeron" en `127.0.0.1:7666`) se corrió con Wine 9 en Linux contra el
servidor en Rust. Con la config original y sin ninguna advertencia del servidor funcionó:

1. Crear cuenta (`frmCrearCuenta`): el servidor guardó `Cuentas/PRUEBA.cnt`.
2. Conectar a la cuenta: se ve el panel de personajes ([captura](capturas/2-cuenta.jpg)).
3. Crear personaje (Mago humano, ciudad Nix): entra al juego en el mapa 34 (40, 87), con
   salud, maná, energía, hambre, sed, oro, nivel, atributos y minimapa del servidor
   ([captura](capturas/3-en-juego.jpg)).
4. Hablar: el mensaje vuelve como `Probador>hola desde el cliente original`.
5. Caminar: la posición cambia a (37, 83).
6. `/SALIR`: vuelve al panel de cuenta y el charfile guarda `Position=34-37-83`.
7. Volver a entrar con el personaje existente: aparece en (37, 83).

El área de juego y el inventario se ven en blanco/negro en Wine porque Direct3D 8 no dibuja en
la pantalla virtual (Xvfb sin aceleración). Es un problema de esa prueba, no del protocolo: los
datos llegan, como muestran los paneles. Falta probar en un Windows real con pantalla:
combate, hechizos, comercio y el resto de los formularios.

Para repetir la prueba en Linux: [`server-rs/tools/cliente-wine.sh`](../tools/cliente-wine.sh).

### Atención: fines de línea de `Cliente/Init/*.ini`

El repo guarda los `.ini` del cliente con fin de línea LF. El lector de INI del cliente
(`clsIniReader`) corta las líneas en `vbCrLf`: con LF no encuentra ninguna clave y el cliente se
cae al cargar con **"Run-time error 9"** (`CargarParticulas`: `Total` queda en 0).

- Clonando con Git para Windows (por defecto `core.autocrlf=true`) los archivos quedan en CRLF y
  funciona.
- **Descargando el ZIP desde GitHub, o copiando los archivos desde Linux, quedan en LF y el
  cliente no arranca.** Antes de distribuir el cliente hay que convertir `Init/*.ini` a CRLF
  (por ejemplo con `unix2dos`, o abriéndolos y guardándolos con el Bloc de notas).

## Cliente listo para jugar (recomendado para distribuir)

```bash
python3 server-rs/tools/armar-cliente.py --ip IP_DEL_VPS --zip dist/CoverAO-cliente.zip
```

Genera un .zip (~130 MB) que se descomprime y se juega, sin instalar nada ni permisos de
administrador. Sobre una copia (no toca `Cliente/`):

- **Gráficos:** `Cliente/Recursos/Graficos.iao` está vacío en el repo (0 bytes desde el primer
  commit) y el ejecutable carga todas las texturas de ahí: sin él el área de juego se ve en
  blanco. `server-rs/tools/iao.py` lo reconstruye desde `Cliente/Graficos/*.bmp` con el formato
  de `modCompression.bas` (las claves coinciden con las constantes del `.exe`).
- **IP:** el literal `127.0.0.1` del ejecutable se reemplaza por la IP del VPS (si no cabe, el
  texto nuevo va al final de `.text` y se actualizan las dos instrucciones que lo usan).
- **"Error de script":** el recuadro de noticias abría `http://www.imperiumao.com.ar/noticias.php`,
  una web que el Internet Explorer embebido ya no entiende; pasa a `about:blank`.
- **Sin regsvr32:** `Cover AO.exe.manifest` declara los OCX/DLL de la carpeta (COM sin registro,
  datos en `server-rs/tools/cliente-com.json`).
- `Init/*.ini` en CRLF.

Probado con Wine en un prefijo limpio (sin registrar nada): conecta, entra y dibuja el mapa.

## Firewall

En el VPS, `install-ubuntu.sh` abre sólo el puerto del juego (7666/tcp) y SSH. La clave
`StartPortEstadisticas=7669` de `Server.ini` no se abre: el código del servidor VB6 no la usa y el
cliente tampoco.
