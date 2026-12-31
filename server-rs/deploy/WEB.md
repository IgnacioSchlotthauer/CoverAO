# La página de la cuenta

Cada jugador entra con su cuenta del juego y ve sus personajes, sus créditos y desde dónde entraron; también cambia la
contraseña y el mail, y compra y vende en el mercado (D-564 y D-565, plan en `docs-migracion/PLAN-WEB.md`). **Viene apagada**: no hay nada en línea hasta que
corras el instalador.

## Qué hace falta

- Un **dominio** agregado a tu cuenta de Cloudflare.
- El **código por mail** andando (`CORREO.md`). Sin eso se puede entrar y mirar, pero no cambiar la contraseña ni el mail,
  ni comprar ni vender.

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

## El mercado

Se prende solo con la página. Está **en prueba**: arriba de todo dice que todavía no se transfiera plata de verdad. Los
objetos sí se mueven.

1. El vendedor elige algo de su bóveda, pone precio, alias y titular. El objeto sale de la bóveda y lo guarda el servidor.
   Se apartan 30 créditos, que vuelven si no se vende.
2. El comprador reserva por 2 horas. Recién ahí ve el alias. Paga y sube el comprobante.
3. El vendedor dice si le llegó. Si no contesta en 24 horas, o dice que no, queda como reclamo.
4. El staff lo ve en la solapa **Mercado, Revisar**, y aprueba, rechaza o pide más datos. Al aprobar, el objeto aparece en
   la bóveda del comprador.

**Quién aprueba:** las cuentas de los personajes que están en `[Mercado]` de `datos-editados/Server.ini`, y nadie más: ser Dios o
Admin no alcanza (sólo si la lista está vacía). Son también los que reciben los avisos por mail. Para sumar a otra persona, agregá
el nombre de un personaje suyo **que ya exista** y subilo. No hay que tocar nada en el servidor:

```ini
[Mercado]
Aprueba1=NombreDelPersonaje
Aprueba2=OtroPersonaje
```

Nadie puede resolver una venta en la que compra o vende con su propia cuenta.

**Personajes:** se venden igual, desde el nivel 25 y por 150 créditos. Mientras está en venta el personaje queda congelado: no
se puede entrar con él. Al aprobar pasa a la otra cuenta con su equipo, su bóveda, su oro y su mascota. No pasan los créditos,
los aspectos ni la cara hecha con una foto, y se borran sus amigos, sus cartas y su casamiento. Si alguien dice que "no puede
entrar", fijate primero si lo tiene en venta. Con `[mercado] personajes = false` no se publican más, y los que ya están en
venta siguen.

**Qué no se puede publicar:** los objetos con `SinMercado=1` (las armas del Cofre de la Legión) y los personajes que tengan uno, encima o en la bóveda. Entre jugadores se
comercian por oro dentro del juego.

**Si algo sale mal (D-569).** Todo se resuelve en **Mercado, Revisar**:

- **Reclamos de ventas terminadas.** El que vendió puede reclamar por 30 días si le desconocen el pago, y el que pagó, si se lo
  rechazaron. Los dos cuentan su parte y mandan capturas; cada captura la ven sólo quien la mandó y el staff. Vos decidís quién
  tiene razón, si el otro queda marcado y, si era un personaje, si vuelve a quien lo vendió. **Un objeto no vuelve.** La plata
  tampoco: eso es entre ellos y Mercado Pago.
- **Buscar una cuenta**, por su nombre o el de un personaje: sus ventas, sus marcas y si cambió la contraseña hace poco. Desde ahí
  se saca una marca o se la deja afuera del mercado, con un motivo que la persona lee.
- **Las marcas:** tres reservas sin pagar en una semana, o tres reclamos perdidos en un año, y no se puede usar el mercado.
- **El freno:** después de cambiar la contraseña o el mail no se vende por 7 días, y lo que estaba en venta queda en pausa
  (`[mercado] freno_dias`). Lo que ya estaba reservado sigue: ahí te aparece un aviso antes de aprobar. Si una persona te jura que
  no cambió nada, le robaron la cuenta.
- Si algo te espera más de un día, llega un mail por día para recordártelo.

- Todo lo que pasa queda en `/var/lib/coverao/logs/Mercado.log`. Los comprobantes y las capturas están en
  `/var/lib/coverao/Mercado`, y se borran a los 90 días de cerrada la venta. El comprobante lo ven quien compra y el staff.
- Para apagarlo, `[mercado] activo = false` en `/etc/coverao/server.toml` y reiniciar: lo que nadie reservó vuelve a su
  dueño, y lo que ya estaba reservado se termina.
- Antes de que haya plata de verdad: `espera_dias = 7`, `prueba = false` y lo de la sección 6 de
  `docs-migracion/PLAN-WEB.md`.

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
