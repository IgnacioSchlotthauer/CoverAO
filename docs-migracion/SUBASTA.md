# Casa de subastas (P-16, D-445 / C-205)

Pedido del dueño: *"Falta un HUD para la subasta, tené en cuenta todos los features que
tendría."*

## Qué había

- **VB6 / AO original**: el Subastador NPC (`NPCTYPE` 31 en CoverAO) y una sola subasta a la vez
  para todo el servidor, por chat (`/SUBASTAR`, `/OFERTAR`, `/SUBASTA`). Sin ventana.
- **Servidor Rust antes de esto (D-179, `[compat] subastas`)**: la misma subasta única, con
  la entrega por correo. Sigue igual si `casa_subastas = false`.

## Decisión

Casa de subastas con **muchos lotes a la vez**, detrás de `[compat] casa_subastas` (necesita
también `subastas` y `correo`). La ventana es sólo para el cliente nuevo (versión ≥ 11); el
cliente viejo sigue usando el chat y recibe un aviso por consola al hablar con el Subastador.

## Reglas (servidor, `ao-game/src/casa_subastas.rs`)

| Regla | Valor |
|---|---|
| Publicar | al lado del Subastador (≤ 3 baldosas), nivel ≥ 10 |
| Duraciones y comisión de publicación | 6 h · 1 %, 12 h · 2 %, 24 h · 3 %, 48 h · 5 % del precio inicial, mínimo 10 monedas, no se devuelve |
| Comisión de venta | 5 % del precio final, se descuenta al vendedor |
| Oferta mínima | el precio inicial, o la mejor oferta + 5 % (mínimo +1) |
| "Comprar ya" | opcional, mayor que el inicial; una oferta que llega a él compra |
| Antisnipe | una oferta con menos de 2 min por terminar la estira a 2 min |
| Límites | 10 subastas abiertas por jugador; 300 en total (`MAX_LOTES_CASA`) |
| Cancelar | sólo el vendedor y sólo sin ofertas; el objeto vuelve por correo, la comisión no |
| Vencimiento | con ofertas: objeto al ganador, oro (menos 5 %) al vendedor; sin ofertas: el objeto vuelve. Todo por correo |

Antiabuso (todo en el servidor): no se puede ofertar ni comprar lo propio; se valida el oro
encima, la cantidad y el slot; no se publican objetos equipados, de newbie, de facción ni los
que no se caen al morir; el oro de una oferta queda **retenido** (se descuenta al ofertar) y
vuelve por correo cuando alguien la supera; quien ya va ganando y sube su oferta, o compra ya, paga
sólo la diferencia (D-648); los nombres se comparan sin mayúsculas.

Avisos: a los conectados por consola (te superaron, vendiste, ganaste, venció) y cartas del
"Subastador" con el objeto o el oro. La ventana abierta se actualiza sola en cada cambio.

### Persistencia

`<save>/Subastas/casa.txt`, texto separado por tabulaciones, se escribe con archivo temporal
y renombrado en cada cambio:

```
N	<próximo id>
L	id	vendedor	obj	cant	inicial	compra_ya	oferta	ofertante	ofertas	vence_unix	postores(separados por coma)
H	vendedor	comprador	obj	cant	precio	resultado	cuando_unix
```

El vencimiento usa la hora real (`vence_unix`), así que una subasta que vence con el servidor
apagado se resuelve al arrancar. El historial guarda las últimas 500 terminadas.

## Protocolo

- Servidor → cliente: `PaqueteExtra::CasaSubastas { abrir, reglas, lotes, historial }`, id
  **230**, versión **11** (`VERSION_CASA_SUBASTAS`; no sube `VERSION_CLIENTE_NUEVO`, que ya
  está en 11 por el inventario 6×6). Cada lote lleva id, objeto, grh, nombre, tipo, nivel,
  cantidad, vendedor, inicial, oferta, cantidad de ofertas, mínima, comprar ya, segundos que
  faltan y el estado para el que lo recibe (ninguno / ganando / superado / mío). El historial
  son las terminadas donde participó (vendida / comprada / vencida / cancelada, a quién, por
  cuánto, hace cuánto).
- Cliente → servidor: no quedan ids libres, así que va como texto en
  `PaqueteExtraCliente::Comando`: `CASA ABRIR`, `CASA LISTA`, `CASA CERRAR`,
  `CASA PUBLICAR slot cantidad inicial compra_ya horas`, `CASA OFERTAR id monto`,
  `CASA COMPRAR id`, `CASA CANCELAR id`.
- Con la opción, en el chat: `/SUBASTA` abre la ventana, `/SUBASTAR slot cantidad precio`
  publica por 12 h sin "comprar ya", `/OFERTAR id monto` oferta.

## Ventana (cliente nuevo, `ao-client/src/subasta.rs`)

Se abre haciendo clic en el Subastador (o `/SUBASTA`). Estilo madera oscura y dorado.

- **Comprar**: categorías (armas, flechas, armaduras, cascos, escudos, anillos, pociones,
  materiales, otros), búsqueda por nombre o vendedor (sin tildes), nivel máximo, "mi clase"
  (oculta lo que tu clase no usa), "sólo comprar ya" y 6 órdenes. Cada fila: ícono con
  cantidad, nombre (color por estado), vendedor, ofertas, precio actual, "ya" y tiempo (en rojo
  si falta poco). El panel derecho muestra el detalle (efecto, nivel, clases que no lo usan),
  la oferta mínima con la regla, campo de monto, "Mínima", "Ofertar" y "Comprar ya por …".
- **Vender**: grilla 6×6 del inventario (lo equipado se marca y no se puede elegir),
  cantidad ("Todo"), precio inicial, comprar ya, duración con su porcentaje, y el cálculo de la
  comisión de publicación y de lo que se recibe si se vende al inicial.
- **Mis ventas**: las que tenés en venta (con "Cancelar subasta" si no tienen ofertas) y el
  historial de las terminadas.
- **Mis ofertas**: donde ofertaste (ganando / te superaron) y lo que ganaste o compraste.
- Pie con el último aviso del servidor o el recordatorio de que todo llega por correo.

Capturas (modo demo, orden `subasta N`): `1-explorar.png`, `2-publicar.png`,
`3-mis-subastas.png`, `4-mis-ofertas.png`.

## Pruebas

- `ao-protocol`: `casa_subastas_ida_y_vuelta`.
- `ao-game`: `casa_subastas::tests` (comisiones, mínima, archivo ida y vuelta).
- `ao-server/tests/casa_subastas.rs`: publicar → ofertar → superar (devolución) → vencer y
  guardar/cargar; comprar ya devuelve la oferta anterior; vencer sin ofertas y cancelar;
  ofertar en lo propio; objetos y jugadores que no pueden (sin oro para la comisión, equipado,
  newbie, nivel bajo, más de 10 abiertas); cancelar ajeno o con ofertas; la prórroga;
  el Subastador abre la ventana con la opción y sin la opción no.
- `ao-client`: `subasta::tests` (filtros y órdenes, tiempos y comisiones, comandos).
