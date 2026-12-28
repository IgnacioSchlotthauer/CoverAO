# Plan: tu cuenta en la web y el mercado entre jugadores

Pedidos P-203 y P-207 (27/12). La portada, la wiki y los filtros ya están hechos (D-558, D-559). Este plan es lo que falta: entrar con tu
cuenta desde el navegador y comprarle o venderle a otro jugador con Mercado Pago.

**La cuenta en la web está hecha y probada, pero apagada: falta el dominio** (D-564; los pasos para prenderla están en
`server-rs/deploy/WEB.md`). El mercado todavía no se programó. Las decisiones del final son tuyas; cada una trae una recomendación.

---

## 1. La idea en corto

1. Entrás a la web con la misma cuenta del juego y ves tus personajes, tus créditos y la seguridad.
2. En **Mercado** publicás un objeto o un personaje con su precio en pesos. El servidor lo guarda mientras está en venta.
3. Otro jugador lo reserva, te transfiere y sube el comprobante.
4. **Vos confirmás que llegó la plata. Después el staff lo revisa.** Con los dos sí, el servidor lo entrega solo.
5. La venta cuesta unos pocos créditos.

La plata va de un jugador a otro. **El juego nunca la recibe ni la guarda.**

---

## 2. Qué hace falta antes

La web pública es sólo páginas, sin nada secreto. Para entrar con tu cuenta, el navegador tiene que hablar con tu servidor de forma
cifrada (HTTPS), y eso pide dos cosas:

| Qué | Por qué | Quién |
|---|---|---|
| **Un dominio** para LegionAO | HTTPS necesita un nombre; con la IP sola no se puede | Lo comprás vos |
| **Un túnel de Cloudflare** en el VPS | Conecta el dominio con el programa nuevo sin abrir puertos ni tocar las otras páginas que tenés ahí | Te dejo un instalador, como el del correo |

También hace falta que esté andando el **código por mail** (P-204, `sudo bash /opt/coverao/data/instalar-correo/instalar-correo.sh`). Sin eso, una
contraseña robada alcanzaría para vender un personaje.

---

## 3. Tu cuenta en la web

| Sección | Qué se puede hacer |
|---|---|
| **Personajes** | Verlos dibujados, con clase, nivel, equipo, clan y dónde quedaron |
| **Créditos** | Saldo de los dos bolsillos, compras y movimientos. Cargar créditos, cuando se abra (fase 3 de `PLAN-PREMIUM.md`) |
| **Seguridad** | Cambiar la contraseña y el mail, prender o apagar el código, ver las computadoras conocidas y olvidarlas |
| **Actividad** | Cuándo y desde dónde se entró, en el juego y en la web. Si no fuiste vos, en Seguridad hay un botón que cierra todo |
| **Mercado** | Tus ventas, tus compras y lo que está esperando algo de vos |

Reglas:

- Se entra con la contraseña del juego y el código por mail. La sesión se cierra sola a los 30 minutos sin uso.
- Apagar el código en el juego sirve para prestar la cuenta. **En la web, vender, cambiar la contraseña o cambiar el mail lo piden
  siempre.** Así, a quien le prestaste la cuenta no puede vendértela.
- Cambiar la contraseña o el mail frena las ventas de personajes por 7 días y avisa al mail de siempre.

---

## 4. El mercado

### 4.1 Paso a paso

| # | Quién | Qué pasa | Si no pasa |
|---|---|---|---|
| 1 | Vendedor | Elige algo de su bóveda o un personaje, pone precio y alias de Mercado Pago. Sale de su bóveda y queda **guardado por el servidor** | Lo retira cuando quiera, si nadie lo reservó |
| 2 | Comprador | Lo reserva. Recién ahí ve el alias y el nombre del titular | La reserva vence en 2 horas y vuelve a la venta |
| 3 | Comprador | Transfiere y sube el comprobante, con el número de operación | Si no lo sube, vence |
| 4 | **Vendedor** | Mira **su cuenta de Mercado Pago**, no el comprobante, y confirma | A las 24 horas pasa al staff como reclamo |
| 5 | **Staff** | Compara monto, fecha, titular y número de operación, y aprueba | Queda en espera; nunca se entrega solo |
| 6 | Servidor | Entrega: el objeto a la bóveda del comprador, el personaje a su cuenta. Avisa a los dos | — |

Todo queda anotado, con quién aprobó y cuándo. Un miembro del staff no puede aprobar una venta en la que participa.

### 4.2 Cuánto cuesta

Se cobra al vendedor, **sólo si se vende**. Al publicar se apartan los créditos y, si retira la venta, vuelven.

| Venta | Créditos | Con el valor propuesto (100 ≈ US$ 1) |
|---|---|---|
| Un objeto | 30 | US$ 0,30 |
| Un personaje | 150 | US$ 1,50 |

Se pueden pagar con créditos de regalo. Con un tope de 10 publicaciones por cuenta, nadie llena la página.

### 4.3 Vender un personaje

*Hecho, en prueba (D-566).*

- **Queda congelado mientras está en venta**: lo que el comprador vio es lo que recibe. Si nadie lo reservó, el vendedor lo descongela.
- **Va con él:** nivel, habilidades, hechizos, inventario, bóveda, oro y mascota.
- **Se queda en la cuenta del vendedor:** los créditos y los aspectos comprados, que son de la cuenta.
- **Se borra:** su lista de amigos, los mensajes, el casamiento y **la cara hecha con una foto**. Es la cara de una persona y no se vende.
- No se puede vender si está en un clan, si está preso o baneado, si es del staff, si tiene una subasta, cartas con cosas o compras sin
  terminar, o si guardó algo en las pestañas compradas de la bóveda, que son de la cuenta. Tampoco si la cuenta compradora no tiene lugar.
- Nivel mínimo: 25. Una vez vendido, no se puede revender por 30 días.

### 4.4 Lo que no se vende

Objetos de newbie, armaduras de facción, lo que no se cae por ser de una misión y lo comprado en la Tienda Legión. El oro tampoco, en
la primera versión: es lo que más rápido arruina la economía.

### 4.5 Las trampas y qué se hace

| Trampa | Cómo se frena |
|---|---|
| Comprobante falso o editado | El comprobante solo no alcanza: el vendedor tiene que ver la plata en su cuenta |
| El mismo comprobante en dos compras | El número de operación se acepta una sola vez |
| El vendedor cobra y dice que no | El objeto sigue guardado. El staff pide a los dos la pantalla del movimiento y decide |
| El comprador desconoce el pago después | No se puede evitar del todo. Quien vendió reclama por 30 días; si tiene razón, el personaje vuelve y la otra cuenta queda marcada. Un objeto no vuelve |
| Cuenta robada que vende todo | Código por mail siempre, freno de 7 días (también para lo que ya estaba en venta) y aviso al dueño |
| Rechazan a uno que sí pagó | Reclama por 30 días con la captura de su movimiento, aunque el objeto ya se haya vendido a otro |
| Pago desde la cuenta de otra persona | El titular del pago tiene que ser el que declaró el comprador |

Tres reclamos perdidos en un año y la cuenta no usa el mercado. El staff puede sacar una marca que no corresponde, o dejar afuera a una
cuenta sin esperar a la tercera. Las capturas de un reclamo son de la cuenta del banco de cada uno: el otro nunca las ve.

### 4.6 El trabajo del staff

Un panel con lo que espera revisión: comprobante, datos de la venta, historial de los dos y botones Aprobar, Rechazar y Pedir más datos.
**Cada venta te va a llevar un par de minutos a vos o a alguien de confianza.** Conviene que sean al menos dos personas, para que nadie
espere un día entero.

---

## 5. ¿Y que Mercado Pago lo haga solo?

Existe: se llama [Split de Pagos](https://www.mercadopago.com.ar/developers/es/docs/split-payments/split-1-1/integration-configuration/integrate-marketplace).
El comprador paga con un botón, la plata va al vendedor, tu comisión en pesos se descuenta sola y no hay comprobantes que revisar. Pero:

- Cada vendedor tiene que
  [autorizar a tu aplicación](https://www.mercadopago.com.ar/developers/es/docs/split-payments/split-1-1/prerequisites) desde su cuenta.
- La documentación pide una cuenta de vendedor con la identidad verificada.
- Dice que sólo acepta dinero en cuenta entre cuentas de Mercado Pago, aunque un ejemplo de la misma página cobra con tarjeta. Hay que
  confirmarlo con ellos.
- La comisión pasaría a ser un ingreso tuyo en pesos, con lo que eso implica para facturar.

**Recomiendo empezar como vos lo pensaste**, a mano, y pasar a esto si las ventas son tantas que el staff no da abasto.

---

## 6. Antes de abrirlo con plata de verdad

No soy abogado ni contador. Esto hay que consultarlo:

- **Mercado Pago:** no pude leer sus términos (la página rechaza las consultas automáticas), así que no sé si permiten vender objetos o
  cuentas de un juego. Preguntales por escrito.
- **Responsabilidad:** aunque la plata no pase por vos, el mercado es tuyo. Hacen falta términos que digan qué cubrís y qué no.
- **Edad:** sólo mayores de 18.
- **Datos personales:** alias, nombre del titular y comprobantes. Los comprobantes se borran a los 90 días de cerrada la venta.
- **Gráficos originales:** son de Argentum Online y CoverAO. Mover plata alrededor de ellos es más delicado que tener un servidor gratis.

Y una cosa del juego: **si todo se puede comprar con plata, subir despacio pierde sentido.** Por eso la lista de lo que no se vende y el
nivel mínimo. Lo bueno: si no existe un mercado propio, esa venta igual ocurre por afuera, con estafas y sin control.

---

## 7. Cómo se programa

- **`ao-web`**, un programa nuevo y separado del juego, detrás del túnel. Si se cae o lo atacan, el juego sigue.
- **No toca los personajes ni las cuentas.** Le hace pedidos al servidor del juego por un socket local, y el servidor decide. Así hay un solo dueño de los datos y nada se duplica.
- **Las ventas van en `creditos.db`**, el libro de créditos: publicaciones, reservas y movimientos que no se editan ni se borran. Así la
  comisión y la venta cambian juntas o no cambia ninguna, y el respaldo se lleva las dos.
- Lo guardado está **en un solo lugar a la vez**: en la bóveda, en custodia o entregado. Si el servidor se apaga en el medio, al volver
  termina el paso o lo deshace. Es la prueba más importante de todas.
- La sesión va en una cookie que las páginas no pueden leer, con límite de intentos por cuenta y por dirección.
- `[mercado] activo = false` lo apaga: lo que nadie reservó vuelve a sus dueños y lo reservado se termina.

## 8. Fases

Cada una se publica y se prueba antes de la siguiente. S, M y L es el tamaño del trabajo.

### Fase 1 — Entrar a tu cuenta
- [x] 1.1 `ao-web`, túnel e instalador (`deploy/instalar-web.sh`). (M)
- [x] 1.2 Entrar con contraseña y código, sesiones y límites. (M)
- [x] 1.3 Personajes, créditos y actividad, para mirar. (M)
- [x] 1.4 Cambiar contraseña, mail y código; computadoras conocidas. (M)
- [ ] 1.5 Ponerla en línea: comprar el dominio y correr el instalador. *Lo hacés vos*
- [ ] 1.6 Con la dirección definitiva: el enlace "Mi cuenta" en la web y en el juego, y la guía. (S)

### Fase 2 — Mercado de objetos, sin plata

Cómo se usa: `server-rs/deploy/WEB.md`. Se prueba cuando estén el correo (P-204) y la página en línea (1.5).

- [x] 2.1 Custodia, publicar, reservar y entregar, con pruebas de corte en cada paso. (L)
- [x] 2.2 Páginas del mercado, con filtros como los de la wiki. (M)
- [x] 2.3 Comprobante, confirmación del vendedor y panel del staff. (M)
- [ ] 2.4 Prueba con tus amigos, con ventas de mentira. *La hacen ustedes*

### Fase 3 — Con plata y personajes
- [ ] 3.1 Términos, edad y borrado de comprobantes. (S) *Después de la consulta de la sección 6*
- [x] 3.2 Venta de personajes. (L) → D-566
- [x] 3.3 Reclamos, marcas y freno por cambio de contraseña. (M) → D-569
- [ ] 3.4 Una venta real entre dos cuentas tuyas. Recién ahí se abre.

---

## 9. Decisiones

Contestá sólo las que quieras distinto.

| # | Pregunta | Recomiendo |
|---|---|---|
| N1 | ¿Qué dominio? | El nombre ya es definitivo (27/12). Falta que compres el dominio; sin él la cuenta en la web, que ya está lista, no se puede abrir |
| N2 | ¿Quién confirma? | **El vendedor y después el staff**, los dos, como pediste |
| N3 | ¿Cuánto cuesta vender? | **30 créditos un objeto y 150 un personaje**, sólo si se vende |
| N4 | ¿Quién aprueba del staff? | **Contestada (28/12): por ahora, sólo vos.** Tus propias ventas no las podés aprobar: para eso hace falta una segunda persona |
| N5 | ¿Se vende oro? | **No al principio** |
| N6 | ¿Desde qué nivel se vende un personaje? | **25** |
| N7 | ¿El personaje en venta se puede seguir usando? | **No**, queda congelado |
| N8 | ¿También se puede vender por oro del juego en la web? | **Después**: para eso ya está la subasta |
