# La página de la cuenta

Cada jugador entra con su cuenta del juego y ve sus personajes, sus créditos y desde dónde entraron; también cambia la
contraseña y el mail (D-564, plan en `docs-migracion/PLAN-WEB.md`). **Viene apagada**: no hay nada en línea hasta que
corras el instalador.

## Qué hace falta

- Un **dominio** agregado a tu cuenta de Cloudflare.
- El **código por mail** andando (`CORREO.md`). Sin eso se puede entrar y mirar, pero no cambiar la contraseña ni el mail.

## Prenderla (una sola vez)

1. En el [panel de Cloudflare](https://dash.cloudflare.com), Networking, Tunnels, "Create a tunnel". Ponele un nombre
   (por ejemplo, `legionao`) y elegí Linux. Va a mostrar un comando de instalación con un token largo: **no lo corras**,
   copialo.
2. En el VPS, corré esto. Te pide la dirección y ahí pegás el comando o el token:

```bash
sudo bash /opt/coverao/data/instalar-web/instalar-web.sh
```

3. En Cloudflare, dentro del túnel: solapa Routes, "Add route", "Published application". Subdominio `cuenta`, tu dominio
   y en "Service URL" `http://localhost:8088`.
4. Abrí `https://cuenta.tudominio`. Si el instalador terminó antes de este paso va a decir que desde internet todavía no
   se llega: es normal.

El token es la llave del túnel: no lo mandes por chat ni lo subas al repositorio. Queda en `/etc/coverao/tunel.token`, que
sólo lee root. Si se filtró, renovalo en Cloudflare y corré el instalador de nuevo.

## Cómo está armada

```
navegador -> Cloudflare (https) -> coverao-tunel -> coverao-web (127.0.0.1:8088) -> socket -> el juego
```

- No se abre ningún puerto: el túnel sale desde el VPS (necesita el 7844 de salida). No toca las webs que ya tenés.
- `coverao-web` corre con un usuario propio que no puede leer cuentas, personajes ni créditos. Le pasa los pedidos al
  juego por `/var/lib/coverao/Web/juego.sock`, y el juego decide.
- Las contraseñas mal puestas cuentan junto con las del juego. La sesión se cierra a la media hora sin uso, a las 12 horas
  y cuando se reinicia el juego.
- Cambiar la contraseña o el mail pide siempre un código al mail, aunque la cuenta tenga el código apagado.
- Los despliegues la actualizan solos.

## Si algo no anda

```bash
journalctl -u coverao-web -u coverao-tunel -n 40 --no-pager
```

- "El servidor del juego se está reiniciando" todo el tiempo: el juego no abrió el socket. Tiene que decir
  `Cuenta en la web: atendiendo` en `journalctl -u coverao`. Se apaga con `cuenta_web = false` en `server.toml`.
- Error 1033 o 502 de Cloudflare: el túnel no está conectado, o la ruta no apunta a `http://localhost:8088`.
- "Pasó algo raro": la dirección con la que entraste no es la que cargaste en el instalador.

Para sacarla de línea:

```bash
sudo bash /opt/coverao/data/instalar-web/instalar-web.sh --sacar
```

## Probarla en tu computadora

Sin `dominio` anda sólo en la propia máquina y sin https. Con el servidor del juego corriendo y la carpeta `Web` creada
en su `save_dir`:

```toml
juego = "/ruta/save/Web/juego.sock"
actualizaciones = "/ruta/actualizaciones"
```

```bash
cargo run -p ao-web -- web.toml
```
