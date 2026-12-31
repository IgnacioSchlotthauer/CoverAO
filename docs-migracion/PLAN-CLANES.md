# Clanes del Mundo: roles, oro y bóveda (P-139)

Pedido del dueño (26/12/2026): *"me gustaría diseñar funciones de clan, bóveda de clan, depósito de oro
del clan, roles de clan, las funciones que puede realizar cada uno"*.

**Estado: hecho (26/12/2026, D-530 y C-237).** Aprobado por el dueño. Los números están en `Dat/Clanes.dat`.
Los clanes del Battle (D-522) son otra cosa y no cambian.

**Desde el 29/12/2026 (D-612)** los clanes son sólo de los ejércitos: para fundar o entrar hay que estar en la Armada
Real, la Milicia o el Caos, y todos los de un clan están en el mismo. Desde el 31/12/2026 (D-665), el que todavía no
tiene nivel para enlistarse entra si es de ese bando. Los de antes conservan todo y no suman gente hasta
que el líder los pasa a su ejército.

## Cómo es hoy

- Hay un líder que hace todo (aceptar, echar, noticias, códex, web, guerra, paz y alianza) y miembros que
  sólo hablan por el chat del clan. No hay roles intermedios.
- El líder cambia por votación (`/ELECCIONES`, `/VOTO`) y es el único que no puede irse: si deja de jugar, el
  clan queda trabado.
- No hay bóveda, ni oro, ni tope de miembros. Ninguna versión de referencia (CoverAO V0.9, InmortalAO, Imperium
  Clásico) tenía bóveda de clan ni rangos en su código, así que esto es nuevo.
- Fundar cuesta 4 gemas y 30.000.000 de oro (D-652; eran 5.000.000 en D-528), con nivel 40 (D-650; era 25) y 90 de Liderazgo.

## Roles

Cinco, de mayor a menor. Nadie puede echar, ascender ni bajar a alguien de su mismo rol o de uno más alto.

| Rol | Cuántos | Para qué |
|---|---|---|
| Líder | 1 | Manda. Puede ceder el mando |
| Segundo al mando | 1 | Reemplaza al líder cuando no está |
| Oficial | hasta 4 | Recluta y ordena |
| Miembro | sin tope | El que ya es de confianza |
| Recluta | sin tope | Recién entrado: aporta pero no saca |

## Qué puede hacer cada uno

Con qué arranca un clan nuevo. El líder puede cambiar las filas marcadas con ✎ para cada rol desde la ventana.

| Función | Líder | Segundo | Oficial | Miembro | Recluta |
|---|---|---|---|---|---|
| Chat del clan y ver quién está conectado | sí | sí | sí | sí | sí |
| Depositar objetos y oro | sí | sí | sí | sí | sí |
| Ver la bóveda ✎ | sí | sí | sí | sí | no |
| Sacar objetos por día ✎ | sin tope | 20 | 10 | 3 | 0 |
| Sacar oro por día ✎ | sin tope | 1.000.000 | 250.000 | 0 | 0 |
| Ver el registro de movimientos ✎ | sí | sí | sí | no | no |
| Aceptar o rechazar solicitudes ✎ | sí | sí | sí | no | no |
| Echar (sólo de rol más bajo) ✎ | sí | sí | sí | no | no |
| Pasar de Recluta a Miembro ✎ | sí | sí | sí | no | no |
| Nombrar Oficiales | sí | sí | no | no | no |
| Nombrar Segundo | sí | no | no | no | no |
| Editar noticias ✎ | sí | sí | sí | no | no |
| Editar códex y web | sí | sí | no | no | no |
| Guerra, paz y alianza | sí | sí | no | no | no |
| Gastar oro del clan en mejoras | sí | sí | no | no | no |
| Cambiar permisos | sí | no | no | no | no |
| Ceder el mando o disolver el clan | sí | no | no | no | no |

## Depósito de oro

- Se deposita con el **Maestre de Clanes** (P-142): primero el oro encima y después el del banco propio.
- Sacar va al oro encima, con el tope diario de cada rol. El día corta a las 00:00 del servidor.
- Sirve para las mejoras de abajo; no se pierde al morir nadie.

## Bóveda

- Se abre con el Maestre de Clanes de cualquier ciudad donde te atiendan o el de la sede, con los mismos cuadrados que la
  bóveda propia y arrastrando.
- Empieza con 20 lugares y se agranda con oro del clan:

| Mejora | Lugares o cupo | Oro del clan |
|---|---|---|
| Bóveda 2 | 40 lugares | 10.000.000 |
| Bóveda 3 | 60 lugares | 25.000.000 |
| Bóveda 4 | 80 lugares | 60.000.000 |
| Cupo 2 | de 20 a 30 miembros | 10.000.000 |
| Cupo 3 | 40 miembros | 25.000.000 |
| Cupo 4 | 50 miembros | 60.000.000 |

- No entran objetos de newbie, de facción ni los que no se caen (las mismas reglas que la subasta).

## Contra robos y trampas

- **Registro**: quién, qué, cuánto y cuándo, los últimos 200 movimientos en la ventana y todos en un archivo del
  servidor.
- **Espera de 3 días**: quien entra a un clan, o sube de rol, no saca nada hasta que pasen.
- **Echar o irse** no devuelve lo aportado. Un clan sólo se disuelve con la bóveda vacía.
- **Sin duplicar**: cada movimiento guarda el personaje y el clan en el momento. Si el servidor se corta justo en el
  medio, en el peor caso se pierde ese movimiento; nunca queda el objeto en los dos lados.
- Dos personas en la misma casilla: gana el primero y al otro se le refresca la ventana.

## Mando

- Se saca la votación. El líder cede el mando cuando quiere.
- Si el líder no entra por 30 días, pasa al Segundo; si no hay, al Oficial más antiguo; y si no, al Miembro más antiguo.
- Desde D-665, antes que ellos y con ese mismo orden, los que están en el ejército del clan, juegan y no son Reclutas. No se le cede el mando
  a uno que todavía no se enlistó, salvo que no haya ninguno del ejército.
- Los clanes que ya existen: el líder queda como Líder y los demás como Miembros, con el cupo que tengan.

## Maestre de Clanes y sede (P-142, P-143)

- **Maestre de Clanes** (NPC 643): uno por ciudad, al lado del banquero. Doble clic abre la ventana con todo: fundar, pedir
  ingreso, miembros y roles, oro, bóveda, mejoras, registro, permisos y otros clanes. Lejos de él, `/CLAN` abre la misma
  ventana sin oro, bóveda ni mejoras.
- **Sede**: un predio cercado (mapa 859, D-576) con salón del trono, templo con sacerdote, taberna, plaza y casas, y adentro un
  Maestre, un banquero y un subastador. Cada clan tiene el suyo: nadie ve ni se cruza con los de otro clan. Se entra con el botón "Ir a la sede" del Maestre, si no peleaste en los últimos 10 segundos; se sale con el
  botón o por el portón de abajo, y se vuelve al lugar de donde se vino. Adentro no se pelea. El clan ve quién entra.

## Etapas

- [x] 1. Roles, permisos, ceder el mando y ventana del clan con el estilo del juego. (L)
- [x] 2. Oro del clan, con topes y registro. (M)
- [x] 3. Bóveda. (L)
- [x] 4. Mejoras de bóveda y cupo, y el pase de mando por ausencia. (M)
- [x] 5. Pruebas de punta a punta con varios personajes a la vez, cortes del servidor en el medio y el cliente
      real. (M)

El `.exe` viejo sigue con lo de siempre; lo nuevo es del cliente nuevo.

## Lo que se decidió

El dueño aprobó el diseño completo ("me gustó bastante, procede"), así que quedó lo recomendado en cada punto.

1. Los cinco roles y la tabla de arriba. *Recomendado: así.*
2. Sacar la votación de líder. *Recomendado: sí; con roles y ausencia no hace falta.*
3. Tope de miembros. *Recomendado: 20 al fundar, hasta 50 con mejoras; así hay lugar para más de un clan.*
4. Nivel para fundar: hoy 25; CoverAO V0.9, InmortalAO e Imperium Clásico pedían 40. *Recomendado: 25, porque con las gemas y
   el oro ya cuesta.* El 30/12 el dueño pidió 40 (D-650).

## Más adelante

Niveles de clan, castillos o territorios, ranking de clanes y guerras con premio. Conviene verlo con la bóveda
andando.
