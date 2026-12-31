# Plan de los sistemas premium (P-175, P-178 a P-180)

Pedidos del dueño (27/12/2026): *"Hagamos la prueba de cómo funciona, quiero que sea una función premium"* (armar el
personaje con una foto) y *"Quiero que armes un plan para aplicar todo el funcionamiento de los sistemas premium, qué cosas
vamos a ofrecer, ítems por créditos, todo"*.

**Estado: plan para revisar.** No se tocó el juego. Lo único hecho es la prueba de la foto (sección 5). Las decisiones que
necesito están marcadas **[M1]…[M12]** y juntas en la sección 11, cada una con lo que recomiendo. Los precios son propuestas
para discutir, no salen de ninguna medición.

---

## 1. La idea en corto

- **Créditos**: se compran con plata y son de la cuenta, no del personaje. 100 créditos ≈ 1 dólar **[M1]**.
- **Se vende apariencia, comodidad, colgantes con una mejora chica [M2] y manuales de experiencia [M6]**: nada de armas, armaduras,
  gemas ni pociones. Los colgantes los pidió el dueño el 27/12 (sección 2.4) y sólo cuentan contra criaturas; los manuales, el 30/12 (2.4.1).
  Desde el 31/12 se vende también el Cofre de la Legión, que sí trae armas (2.4.2).
- **Todo se ve antes de comprar**, puesto en tu personaje.
- **Primero funciona sin plata**: los créditos los da el staff, se prueba con amigos, y recién después se conecta el cobro.

**Por qué sin poder.** La subida es lenta a propósito (unas 250 horas hasta el 50) y el equipo Sacro se fabrica. Si alguien
compra ese camino, el que juega gratis pierde el motivo para seguir, y sin ellos no hay a quién mostrarle un aspecto.

**Qué hacían los otros AO** (código que ya teníamos bajado):

| Servidor | Qué vendía |
|---|---|
| CoverAO V0.9 | Armaduras, escudos y espadas por créditos (`frmShop`, `frmDonador`) y aspectos (`frmSkins`) |
| AO20 (`ObjDonador.dat`) | Runa, cambio de cara y de sexo, **+50 % y +100 % de experiencia y de oro**, poción de sanar, fuegos artificiales |
| InmortalAO | Marca de donador: mapa exclusivo y salida del juego en 5 segundos |
| Imperium Clásico | Créditos en la cuenta, que el staff suma y resta |

De ahí tomo los créditos por cuenta, los aspectos y los cambios de cara. Dejo afuera el equipo y los multiplicadores.

---

## 2. Qué se ofrece

### 2.1 Aspectos (lo principal)

Cambian cómo te ves. **Las estadísticas siguen siendo las de lo que tenés equipado.** Quedan en la cuenta para siempre.

| Producto | Créditos | Notas |
|---|---|---|
| Aspecto de armadura o túnica | 500 | Con versión para razas altas y bajas |
| Aspecto de un arma | 200, 300 o 400 | Uno o más por arma, con brillo (D-596). Según el nivel del arma: hasta 20, hasta 39 y de 40 en adelante. Los del Viajero, 100, y los del Capitán, 200 |
| Aspecto de escudo | 100, 200 o 400 | Según el detalle del dibujo: Viajero, Capitán o Fénix (D-590). El del Cuervo, 200 |
| Aspecto de casco | 200 | |
| Conjunto del Cuervo | 750 | Armadura, escudo y yelmo. El del Cuervo Sabio, manto y capucha: 600 |
| Aspecto de montura | 400 | |
| Aspecto de barca | 300 | |
| Aspecto de mascota o familiar | 400 | Uno por criatura |
| Aura | 300 | Las de rango de facción y las de temporada del Battle no se venden |
| Estela al caminar, efecto al subir de nivel o al entrar | 150 | |

**Reglas para que no arruinen la pelea:**
- Cada aspecto se pone por separado y tapa sólo las piezas de su clase (D-586). Las armas, una por una: el aspecto de la Daga se ve
  sólo en la Daga y conserva su forma (D-596). Los de tipo de arma ya no se venden; quien los compró los sigue usando.
  La ropa y los cascos, metal o tela: una túnica nunca se ve como una armadura. Los conjuntos son sólo un precio más bajo por comprar varias piezas.
- La tienda abre con los aspectos que sirven para lo que el personaje lleva puesto (C-275).
- Ninguno imita ropa de facción, de guardia ni de GM.
- Los colores de los nombres no se venden: dicen de qué facción sos.
- En Opciones, "Ver aspectos de los demás" se puede apagar y cada uno se ve con su equipo real.

### 2.2 Tu cara

| Producto | Créditos | Notas |
|---|---|---|
| **Personaje con tu foto** | 600 | Cabeza en 4 direcciones y retrato; incluye 3 dibujos y te ponés el que quieras (sección 5) |
| Cambio de cabeza | 100 | Entre las de siempre, de tu raza y género |
| Cara de Premium | 250 | Las dibujadas para el juego. Gratis mientras dura Premium (2.6), también al crear el personaje |
| Cara de la tienda | 400 | Las más trabajadas (mago, asesino y nigromante). Se pagan siempre |
| Cambio de género | 300 | |

### 2.3 Comodidad

| Producto | Créditos | Notas |
|---|---|---|
| Cambio de nombre | 500 | Una vez cada 30 días; el nombre viejo queda reservado 90 días y el staff ve el historial |
| Lugar para otro personaje | 300 | Hoy son 10 por cuenta; hasta 5 más |
| Pestaña de bóveda (40 lugares) | 400 | Hasta 2 **[M3]** |
| Más listas de compras | 150 | Tres listas de 30 objetos en el Proveedor, en vez de una de 12 (D-585; antes, conjuntos de atajos) |

### 2.4 Colgantes [M2]

Se lleva uno por vez, junto con el anillo del juego. No ocupa lugar en el inventario, no se cae al morir y sirve para todos los
personajes de la cuenta.

| Colgante | Créditos | Qué hace |
|---|---|---|
| Del Vampiro | 1.200 | Devuelve en vida el 3 % del daño que hacés |
| De la Luna Azul | 1.200 | Devuelve en maná el 5 % del daño que hacés |
| De Midas | 1.000 | 5 % más de oro de las criaturas |
| Del Buscador | 1.000 | Los objetos caen un 5 % más seguido |

Límites para que nadie gane una pelea por pagar: sólo cuentan contra criaturas, los de vida y maná no andan contra jefes, y ninguno
funciona en el Battlemap. Con los hechizos de cazar, el de maná devuelve cerca del 14 % de lo que cuestan; con los de pelea, del 1 al 3 %.

Se venden sueltos hasta el 7/1/2027. Después salen sólo del Cofre de la Legión (2.4.2); el que ya tiene uno lo conserva.

### 2.4.1 Manuales de experiencia [M6]

Pedido del dueño del 30/12: "tienen que salir caros porque la idea es que sea progresivo, maximo 25% extra" (D-656).

| Manual | Créditos | Qué hace | Usándolo siempre hasta el nivel 50 |
|---|---|---|---|
| I | 300 | +10 % por 10 horas de caza | 23 manuales, 6.900 créditos, 22 horas menos de 245 |
| II | 500 | +15 % | 22 manuales, 11.000 créditos, 32 horas menos |
| III | 1.000 | +25 % | 20 manuales, 20.000 créditos, 49 horas menos |

El tiempo corre sólo cazando. No se suman entre sí, no se devuelven y en el Battle no sirven.

### 2.4.2 Cofre de la Legión

Pedido del dueño del 30/12 (P-336, D-663): 250 créditos por un premio al azar, con los cuatro colgantes y 20 armas adentro. Por ahora se paga sólo con créditos de regalo.
Las mismas armas se consiguen jugando, con fragmentos. Está todo en `PLAN-COFRE-CREDITOS.md`.

### 2.5 Clan

| Producto | Créditos | Notas |
|---|---|---|
| Emblema propio junto al nombre del clan | 800 | De una lista, o una imagen que aprueba el staff |
| Decoración de la sede | 500 | Muebles, estandartes y piso |
| Cambio de nombre del clan | 800 | Lo pide el líder |

### 2.6 Premium [M4]

500 créditos por 30 días, para toda la cuenta. No se renueva sola; comprarla antes de que termine suma 30 días.

Ya está (D-626):
- Las caras de Premium son gratis: al crear un personaje y para cambiarla las veces que quieras. La que te pusiste queda cuando termina.
- 300 créditos para gastar, 75 por semana, en el mismo bolsillo con que se pagó (D-663).

Falta:
- Un aspecto exclusivo por mes, que queda.
- Una pestaña de bóveda y dos publicaciones más en la subasta mientras dura.
- Insignia en la lista de amigos y en el foro.

### 2.7 Pase de temporada [M5]

Una temporada de 8 semanas, igual que la del Battle, con misiones semanales. Tiene un camino gratis para todos (títulos,
algunos créditos y un aspecto) y uno pago de 800 créditos con más aspectos. Es lo que más sirve para que la gente vuelva cada
semana, y también lo que más trabajo lleva. Va al final.

### 2.8 Lo que no se vende

- Equipo con estadísticas (salvo las armas del Cofre de la Legión, 2.4.2), hechizos, gemas, materiales, oro y puntos de habilidad.
- Oro o botín multiplicado, ni más experiencia que la de los manuales (2.4.1) **[M6]**.
- Cajas sorpresa con plata. **Cambió el 31/12**: el dueño pidió el Cofre de la Legión (2.4.2), que muestra los porcentajes y se paga sólo con créditos de regalo. El problema legal
  si juegan menores sigue en pie: hasta hablar con un abogado no se abre a los créditos comprados.
- Personajes subidos de nivel, perdones, desbaneos o rangos de facción.
- Entradas a mapas o jefes.

---

## 3. Los créditos

### 3.1 Dos bolsillos

| Bolsillo | De dónde sale | ¿Se devuelve? |
|---|---|---|
| **Comprados** | Pagos | Sí, los que no se usaron |
| **De regalo** | Eventos, staff y la suscripción que se pagó con créditos de regalo | No |

Se gastan primero los de regalo. No se pasan entre cuentas. Comprar para un amigo sí: es una compra con otro destino.

### 3.2 Packs (propuesta) [M1]

| Pack | Créditos | De regalo | Precio de referencia |
|---|---|---|---|
| Recluta | 300 | — | US$ 3 |
| Soldado | 700 | 50 | US$ 7 |
| Caballero | 1.500 | 200 | US$ 15 |
| Legión | 3.500 | 700 | US$ 35 |

El precio en pesos va en un archivo de configuración y se cambia sin publicar versión nueva.

### 3.3 Ganar créditos jugando [M7]

Pocos y con tope: hasta 50 por semana con eventos y temporadas. Así todos usan la tienda alguna vez. Nunca por matar
criaturas ni por trabajar, porque eso premia dejar un programa jugando solo.

### 3.4 Créditos por oro entre jugadores [M8]

Es la "ficha" de otros juegos: uno la compra con créditos y la vende por oro en la subasta. Le saca negocio a la venta de oro
por afuera, pero **es comprar oro con plata**. Recomiendo no hacerlo al principio y mirarlo cuando la economía tenga meses.

---

## 4. Cómo se compra

### 4.1 En el juego: gastar

- **Tienda Legión**, desde el Menú y con un vendedor en cada ciudad principal, con los marcos y botones del juego.
- Pestañas: Destacados, Aspectos, Tu cara, Comodidad, Clan y Mis cosas.
- **Probador**: tu personaje con lo elegido, que gira y camina.
- **Vestidor** en "Mis cosas": activás o sacás cada aspecto y guardás conjuntos.
- Confirmación con el saldo de antes y el de después. Un aspecto que no usaste se devuelve en 24 horas.

### 4.2 En la web: cargar créditos

Hace falta una página chica con HTTPS **[M9]**. Por el juego no puede viajar nada de un pago. (La foto sí: va cifrada desde D-554.)

1. En el juego tocás **Cargar créditos** y se abre el navegador con un enlace de un solo uso, que dura 10 minutos.
2. La página ya sabe qué cuenta es. No vuelve a pedir la contraseña.
3. Elegís el pack y pagás en Mercado Pago. **Nunca vemos ni guardamos datos de tarjeta.**
4. Mercado Pago avisa, el servidor **le vuelve a preguntar** si ese pago está aprobado y por qué monto, y recién ahí acredita.
5. Si estás jugando, aparece "Recibiste 700 créditos".

La misma página tiene historial de compras, botón de arrepentimiento, términos y contacto.

**Medios de pago [M10]:** Mercado Pago para Argentina. Para el resto del mundo, PayPal u otro, más adelante. La comisión
depende del plazo en que quieras tener la plata: hay que mirarla en tu cuenta antes de fijar los precios en pesos.

---

## 5. Personaje con tu foto

### 5.1 La prueba (hecha)

`server-rs/tools/foto_personaje.py FOTO SALIDA [--raza …]`. Probada con tres cuadros de dominio público (Van Gogh, La joven de
la perla y La Gioconda) y con las cabezas puestas en el cliente real, en la pantalla de crear personaje.

| Paso | Qué hace | Costo | Demora |
|---|---|---|---|
| 1 | Mira la foto y anota lo que **se ve**: pelo, barba, anteojos, tono de piel | 0,1 | 3 s |
| 2 | Redibuja una cabeza del juego con eso, en las 4 direcciones | 10 | 45–55 s |
| 3 | Hace el retrato de 96×96 | 1 | 8 s |

Un intento cuesta **unas 11 generaciones** de PixelLab. Con las 2.000 por mes del plan actual entran unos 180 intentos, y las
mismas generaciones se usan para los gráficos del juego.

**Lo que hay que saber antes de venderla:**
- La cabeza mide 16×16 píxeles. Se reconocen el pelo, la barba, los anteojos y los colores, **no los rasgos de la cara**.
- **El parecido está en el retrato.** Por eso el producto son las dos cosas juntas: cabeza en el mapa, retrato en tu ventana de
  estadísticas y en la que ven los demás al hacerte clic.
- Sale distinto cada vez. Por eso incluye tres dibujos y elegís.
- La orden de raza (orejas de elfo, piel de orco) está escrita y falta probarla. La prueba fue solo con humanos.

### 5.2 Cómo quedaría en el juego

1. Comprás y en la misma ventana elegís la foto, la encuadrás y aceptás las condiciones.
2. Se controla que haya una sola cara. Ves el dibujo, y si no te convence mandás otra foto: son tres.
3. El servidor guarda la cabeza (menos de 1,5 KB) y le da un número propio.
4. Cuando otro jugador te ve por primera vez, su juego la pide y la guarda. **No hace falta publicar un parche.**
5. El `.exe` viejo no conoce esas cabezas: te ve con la que tenías antes.

### 5.3 Fotos: qué se cuida

- **La foto no se guarda.** Se borran sus datos ocultos (lugar, fecha, teléfono), se manda a PixelLab, se genera y se elimina.
  Las condiciones avisan que la procesa PixelLab, que dice que puede guardar imágenes en algunos de sus servicios.
- Solo mayores de 18 años y solo fotos propias o con permiso. Se acepta con una casilla.
- El servicio filtra antes de generar y el retrato se puede denunciar desde el juego. El staff lo saca con un comando.
- Si no sale nada usable, se devuelven los créditos.

**Al que no le gustó (D-611).** Preguntaste qué pasa si la generación fue mala, que "sería plata desperdiciada por un cliente". Se compararon
tres salidas:

| Opción | A favor | En contra |
|---|---|---|
| Ver el dibujo antes de pagar | Nadie paga a ciegas | Cualquiera gasta tus generaciones gratis, con cuentas nuevas |
| Más intentos sueltos, pagos | No cuesta nada | Sigue pagando el que ya quedó disconforme |
| **Tres dibujos y devolución** (elegida) | Nadie pierde créditos y para dibujar hay que haber comprado | Hasta 33 generaciones por devolución, una vez cada 30 días por cuenta |

Después de ponerse un dibujo no se devuelve, pero se puede cambiar por otro de la misma compra, usar los que falten o borrar la cara.

### 5.4 ¿PixelLab lo permite?

Sus [términos](https://www.pixellab.ai/termsofservice) dicen que lo generado es tuyo y se puede usar comercialmente, y que su
API es para crear gráficos "en vivo dentro del juego". Para montar un servicio propio o revender piden escribirles. Esto es lo
primero, pero como se cobra por cada foto conviene **mandarles un mail y guardar la respuesta** antes de abrirlo al público.

---

## 6. Antes de cobrar: proteger las cuentas

Con créditos adentro, una cuenta robada es plata robada. Lo que encontré:

| Hoy | Qué hay que hacer |
|---|---|
| Las contraseñas están escritas tal cual en `Cuentas/*.cnt` y en los backups | Guardarlas con hash (Argon2) y convertir cada una cuando su dueño entra |
| La contraseña viaja sin cifrar | Cifrar la entrada del cliente nuevo |
| Se puede probar contraseñas sin límite por cuenta: cada error solo corta la conexión | Pausa creciente por cuenta y por conexión, y aviso al dueño |
| El original tiene una contraseña maestra que abre cualquier cuenta y está en el repo público | La plantilla del servidor la trae apagada. Sacarla del código y **confirmar que esté apagada en tu VPS** |
| El tope de 10 personajes lo controla solo el cliente | Controlarlo en el servidor, si no el lugar extra no vale nada |
| Las copias de seguridad quedan en el mismo VPS | Copia diaria afuera, como mínimo de créditos y compras |

Consecuencia: **el `.exe` viejo sigue jugando, pero sin tienda** **[M11]**.

---

## 7. Cómo se programa

### 7.1 Piezas

- **`ao-tienda`** (programa nuevo, separado del juego): la página, Mercado Pago y PixelLab. Es el único que tiene las claves,
  que viven en `/etc/coverao/` del VPS y nunca en el repo. Si se cae, el juego sigue.
- **Libro de créditos** en SQLite: cada movimiento es un renglón que no se borra ni se edita. El saldo es la suma. Así cualquier
  diferencia se puede explicar.
- **`ao-game/src/premium.rs`**: catálogo, compras, aspectos y suscripción. `[premium] activo = false` lo apaga entero.
- **`datos-editados/Dat/Tienda.dat`**: productos, precios, fechas y descuentos, editable desde el editor de datos.
- **Cliente**: tienda, probador, vestidor y pedido de cabezas propias. Los paquetes nuevos van solo a versiones que los entienden.

### 7.2 Reglas que no se negocian

- Cada compra lleva un número único: si se corta la conexión y se repite, no cobra dos veces.
- Un pago se acredita **una sola vez**, aunque Mercado Pago avise diez.
- El precio lo pone el servidor. Lo que diga el cliente no cuenta.
- Si se devuelve un pago ya gastado, el saldo queda en negativo y los aspectos se apagan. No se borra el personaje.
- Los créditos comprados que no se gastaron se pueden devolver aunque la cuenta esté baneada.

### 7.3 Para el staff

- `/CREDITOS nombre`, `/DARCREDITOS nombre cantidad motivo` y `/DEVOLVER compra`, solo para el rango más alto y con registro.
- En el panel de estado: ventas del día, producto más vendido, pagos sin acreditar y devoluciones.
- Aviso si alguien del staff da créditos por encima de un tope diario.

### 7.4 Pruebas

Doble aviso del mismo pago, monto cambiado, corte en medio de una compra, saldo justo, dos compras a la vez, enlace vencido o
usado, devolución con saldo gastado, aspecto en cada raza y género, y el `.exe` viejo mirando a alguien con aspectos.

---

## 8. Gráficos

**Solo se vende lo que dibujamos nosotros.** Los gráficos originales vienen de CoverAO, Imperium y otros autores. Los trajes que
ya existen (Conde, Duque, Marqués, Novio) siguen en el juego como están, pero no van a la tienda.

Primera tanda: 4 conjuntos, 3 monturas, 4 auras, 3 mascotas y 2 barcas. Los cinco sets temáticos **no** se venden: son equipo que
se gana. El costo en generaciones lo mido con el primer conjunto antes de seguir con el resto.

### 8.1 Próxima tanda (P-274, P-275 y P-276)

Pedido del 29/12: más barcas y monturas con mejores diseños, un dibujo propio para cada báculo, y skins de cascos, escudos y armaduras en varios
colores. Lo que cuesta en PixelLab, con lo medido en las tandas anteriores (una hoja de diseños, 10; un cuerpo que camina, 13; una barca, 1):

| Qué | Cuántos | Generaciones |
|---|---|---|
| ✅ Dibujo propio en la mano para cada arma que compartía (D-608) | 83 | 0: salió del ícono |
| ✅ Cada skin en ocho colores (D-609); en las armas cambia sólo el adorno (D-630) y en la ropa, toda la tela (C-313) | todas | 0: se tiñen |
| ✅ Barcas (D-633) | 8 | 40 |
| ✅ Monturas, para altos y bajos (D-633) | 8 | 160 |
| ✅ Skins de escudo (D-631) | 16 | 50 |
| ✅ Skins de casco y gorro (D-631) | 16 | 60 |
| ✅ Skins de armadura y túnica, para altos y bajos (D-631) | 16 | 260 |
| ✅ Armadura de Cuero de Basilisco y Túnica del Archimago (D-632) | 2 | 36 |
| ✅ Más skins para cada arma, con efecto de fondo propio (D-638) | 376 | 270 |
| ✅ De esas, las que no parecían el arma, dibujadas de nuevo (C-315) | 248 | 170 |
| ✅ Monturas y barcas premium (D-640) | 8 | 90 |
| ✅ Monturas para conseguir jugando y skins nuevas (D-659) | 3 + 5 | 190 |

El plan se subió el 29/12 (3.839 generaciones). Se hicieron 16 de cada una y no 8: cada hoja de diseños da 16 dibujos al mismo costo.

- **Mitad y mitad:** tres barcas y tres monturas se consiguen jugando, con su nivel y su precio; las otras cinco de cada una son skins, de 400 a 700 créditos, y se ven
  sobre cualquier montura o barca. Las tres monturas también se vendían como skin hasta el 31/12/2026 (D-666); las tres barcas siguen.
- **El de fábrica y el comprado:** el de fábrica sale del ícono del arma, sin brillo propio; la skin tiene más detalle, brillo y colores a elegir.
  Es el incentivo a comprarlas (P-245).
- **Colores (D-639):** la skin viene en el suyo. Un color más sale el 25 % de la skin y los siete, el 75 %; se compran juntos o después y se cambian cuando se quiera. Así
  se combinan piezas de conjuntos distintos. Quien compró antes de este cambio conserva los ocho.
- **Las premium (D-640):** cuatro monturas a 1000 créditos y cuatro barcas a 800. La única ventaja es la velocidad: 125 o 2 más que la montura que se use (D-657), y 105 contra 100 de
  cualquier barca. No suman golpe ni defensa.
- Los cuerpos van en `cliente-editado/cuerpos-cliente.txt`, que tiene lugar de sobra (D-599).

---

## 9. Lo legal (para hablarlo con un contador o un abogado)

No soy abogado. Esto es lo que encontré para que lo consultes:

- **Facturar.** Vender créditos es un ingreso. Preguntá qué inscripción necesitás y cómo se factura cada venta.
- **Arrepentimiento.** El [Código Civil y Comercial](https://servicios.infoleg.gob.ar/infolegInternet/anexos/235000-239999/235975/norma.htm)
  (art. 1110) da 10 días para arrepentirse de una compra a distancia. El 1116 tiene excepciones para archivos digitales y cosas
  personalizadas. La regla que propongo, devolver lo no usado, queda del lado seguro.
- **Botón de arrepentimiento** a la vista en la página de inicio
  ([Resolución 424/2020](https://www.argentina.gob.ar/normativa/nacional/norma-342869/texto)).
- **Datos personales.** Mail, compras y fotos entran en la ley de protección de datos.
- **Licencia del servidor.** CoverAO es Affero GPL (`Servidor/Licencia.doc`). Permite cobrar servicios, pero obliga a ofrecer el
  código a los jugadores. El repo hoy es público, así que alcanza con un enlace en el juego. Si algún día lo hacés privado, esto
  hay que resolverlo antes.
- **Nombre.** Vender con la marca CoverAO o Imperium es buscar problemas. LegionAO evita eso; falta ver que no esté registrado.

---

## 10. Fases

Cada fase se publica y se prueba antes de la siguiente. S, M y L es el tamaño del trabajo.

### Fase 0 — Cuentas seguras
- [x] 0.1 Contraseñas con hash y conversión al entrar (D-547). (M)
- [x] 0.2 Límite de intentos y aviso al dueño de la cuenta (D-548). (S)
- [x] 0.3 Sacar la contraseña maestra del código, y cerrar otras tres formas de entrar sin la contraseña (D-544). (S)
- [x] 0.4 Entrada cifrada en el cliente nuevo (D-549, C-247). (M)
- [x] 0.5 Tope de personajes en el servidor (D-545). (S)

### Fase 1 — Créditos y tienda, sin plata
- [x] 1.1 Libro de créditos y comandos del staff. (M)
- [x] 1.2 `Tienda.dat`, compra segura e historial. (M)
- [x] 1.3 Tienda, probador y vestidor en el cliente. (L)
- [x] 1.4 Aspectos de armadura, arma, escudo y casco, y la opción de no verlos. (L)
- [x] 1.5 Cambio de cabeza, de género y de nombre; lugar extra y pestaña de bóveda. (M)
- [x] 1.6 Primer conjunto dibujado (el del Cuervo) y costo medido: 77 generaciones de PixelLab. (M)
- [ ] 1.7 Prueba con amigos y créditos de regalo (`/DARCREDITOS nombre cantidad motivo`). Falta que la hagan ustedes.

### Fase 2 — Personaje con tu foto
- [x] 2.0 Prueba de foto a cabeza y retrato.
- [ ] 2.1 Probar las seis razas, anteojos, gorras y fotos reales con permiso. (S) Las seis razas, hechas con cuadros famosos: el drow y el
  orco quedan con la piel de su raza. Faltan los anteojos y una foto real.
- [x] 2.2 Cabezas propias: guardarlas, mandarlas y verlas. (M) D-553.
- [x] 2.3 Retrato en estadísticas y al hacer clic en otro. (S)
- [x] 2.4 Elegir la foto, encuadrarla, mandarla, ver el dibujo y ponérselo. (L) Se hizo adentro del juego y no en una página: la foto
  viaja cifrada como las contraseñas. D-554, `deploy/FOTOS.md`.
- [ ] 2.6 Escribirle a PixelLab (5.4) antes de abrirlo a todos los jugadores. (S, lo hace el dueño)
- [x] 2.5 Comando para ponerla (`/CARA nombre`) y para sacarla (`/SACARCARA nombre motivo`). (S) Las denuncias van por los canales de siempre.

### Fase 3 — Cobrar
- [ ] 3.1 Packs y Mercado Pago en modo de prueba. (M)
- [ ] 3.2 Acreditación, devoluciones y pagos trabados. (M)
- [ ] 3.3 Términos, privacidad, arrepentimiento y enlace al código. (S)
- [ ] 3.4 Copia de seguridad fuera del VPS y panel de ventas. (S)
- [ ] 3.5 Una compra real hecha por vos y devuelta. Recién ahí se abre.

### Fase 4 — Que vuelvan
- [ ] 4.1 Suscripción Legionario. (M)
- [ ] 4.2 Emblemas y decoración de clan. (M)
- [ ] 4.3 Monturas, barcas, mascotas, auras y estelas. (L)
- [ ] 4.4 Pase de temporada. (L)

---

## 11. Decisiones

Contestá solo las que quieras distinto. Con "como recomendás" arranco la fase 0.

| # | Pregunta | Recomiendo |
|---|---|---|
| M1 | ¿Cuánto vale un crédito y qué packs hay? | **100 créditos ≈ US$ 1**, con los 4 packs de 3.2 |
| M2 | ¿Se vende algo que dé ventaja? | **Decidido el 27/12: sí, colgantes** con una mejora chica, sólo contra criaturas. El 31/12, también las armas del Cofre de la Legión (2.4.2) |
| M3 | ¿Bóveda extra por créditos? | **Sí, hasta 2 pestañas.** Es lo más cerca de una ventaja que tiene la lista |
| M4 | ¿Suscripción mensual? | **Sí, en la fase 4** y sin renovación automática |
| M5 | ¿Pase de temporada? | **Sí, al final** |
| M6 | ¿Experiencia u oro multiplicado? | **Decidido el 30/12: experiencia sí, con manuales caros y 25 % como mucho** (2.4.1). Oro, no |
| M7 | ¿Se ganan créditos jugando? | **Sí, hasta 50 por semana** |
| M8 | ¿Cambiar créditos por oro entre jugadores? | **No al principio** |
| M9 | ¿Con qué dirección sale la página? | **Un dominio propio de LegionAO.** Lo comprás vos |
| M10 | ¿Con qué se cobra? | **Mercado Pago**, a tu nombre; el exterior después |
| M11 | ¿El `.exe` viejo tiene tienda? | **No**, solo el cliente nuevo |
| M12 | ¿Precio de la foto? | **600 créditos con 3 dibujos** y devolución si ninguno gusta (D-611) |

**Lo que necesito de vos, y recién para la fase 3:** el dominio, la cuenta de Mercado Pago y la charla con el contador. Las fases
0 y 1 las puedo hacer sin nada de eso.
