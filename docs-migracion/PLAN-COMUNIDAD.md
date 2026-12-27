# Plan: Discord, web y wiki de LegionAO

Pedidos P-191, P-192 y P-193 (27/12): "Habría que ir viendo de hacer la wiki, la web y el discord, planificandolos de a poco."
El 27/12 el dueño eligió empezar por la web y la wiki: **están hechas** (`server-rs/web/LEEME.md`) y falta activar GitHub Pages. El
Discord queda para después.

## El orden

| Paso | Qué queda andando | Qué ponés vos | Costo |
|---|---|---|---|
| 1 | **Discord** con canales, roles, reglas y avisos automáticos de cada versión | Crear el servidor de Discord y pegar un enlace en GitHub | Gratis |
| 2 | **Web** de una página: qué es el juego, capturas, botón de descarga y Discord | Activar GitHub Pages (tres clics) | Gratis |
| 3 | **Wiki** que se arma sola con los datos del juego | Nada | Gratis |
| 4 | **Dominio** propio | Comprarlo | Anual, a verificar |
| 5 | **Cuenta y créditos** en la web, ranking y estado del servidor | Dominio, Mercado Pago y contador (fase 3 de `PLAN-PREMIUM.md`) | Comisión de Mercado Pago |

El Discord va primero porque es lo que junta a la gente y donde te van a avisar los errores. La wiki va después de la web
porque es una sección de ella.

## 1. Discord

**Canales**

| Categoría | Canales |
|---|---|
| Empezar | `#bienvenida`, `#reglas`, `#descarga` |
| Novedades (sólo escribe el staff) | `#anuncios`, `#parches` (automático), `#eventos` |
| Comunidad | `#general`, `#capturas`, `#busco-grupo`, `#comercio`, `#clanes` |
| Ayuda | `#preguntas`, `#errores` (foro: un tema por error), `#sugerencias` (foro) |
| Facciones | `#imperio`, `#república`, `#caos`, `#renegados`: cada uno ve la suya |
| Voz | Tres salas de grupo y una general |
| Staff | `#staff`, `#denuncias`, `#registro` |

**Roles:** Dueño, GM, Ayudante, Tester, los cuatro de facción (los elige cada uno) y Jugador.

**Automático**

1. En `#parches`, un mensaje por cada versión publicada, escrito para jugadores. Lo manda GitHub: alcanza con una dirección de
   *webhook* guardada como secreto.
2. Aviso si el servidor no responde y cuando vuelve.
3. Más adelante, un bot: `/ranking`, `/online`, `/item nombre` (lee la wiki) y unir la cuenta del juego con la de Discord.

**`#errores`** pide siempre lo mismo: personaje, mapa, qué hiciste, qué pasó y una captura. **Nunca la contraseña.**

## 2. Web

Una página con los colores y marcos del juego. **Desde el 27/12 la portada es un recorrido:** un personaje camina por mapas reales
(Ullathorpe, el Newbie Dungeon, el salón de Draco, Rinkel y el puerto) y en cada parada aparece una sección.

- Arriba: logo, una frase, captura grande y **Descargar para Windows**.
- Clases y razas, facciones, dungeons y jefes, Battlemap. Con capturas del juego, no con dibujos de otros.
- Cómo empezar en tres pasos.
- Novedades: las mismas notas que van a `#parches`.
- Reglas, contacto y Discord.

**Dónde vive:** en GitHub Pages. No toca tu VPS, donde tenés otras páginas funcionando, y aguanta cualquier cantidad de visitas.
Al VPS sólo va lo que necesita la base del juego (paso 5).

**En el juego:** el botón "Sitio web" de la entrada hoy apunta a `www.cover-ao.com.ar`, que es la dirección del CoverAO original.
Pasa a la tuya apenas la web esté en línea, y se suma un botón de Discord.

## 3. Wiki

Si se escribe a mano queda vieja con el primer cambio de balance. Por eso **se genera con los mismos datos que usa el servidor**
cada vez que se publica una versión. Buena parte ya existe: `guia_datos.py` arma la "Guía de mi clase" y `inventario_mundo.py`,
los mapas.

| Sección | Qué muestra | De dónde sale |
|---|---|---|
| Clases | Vida y maná por nivel, equipo y hechizos paso a paso | `guia_datos.py` |
| Objetos | Dibujo, daño o defensa, nivel, clases, quién lo vende, quién lo tira y cómo se fabrica | `obj.dat`, recetas, `NPCs.dat` |
| Hechizos | Maná, daño, skill, clases y dónde se compra | `Hechizos.dat` |
| Criaturas y jefes | Dibujo, vida, golpe, experiencia, oro y botín | `NPCs.dat` |
| Mapas y dungeons | Imagen, niveles, criaturas y salidas | Los mapas |
| Profesiones | Qué se hace, con qué materiales y cuánto se tarda | `PROFESIONES.md` y recetas |
| Guías | Primeros pasos, facciones, clanes, comandos, Battlemap | Se escriben a mano, en Markdown |

- Buscador que anda en el celular y enlaces entre todo: del objeto al jefe que lo tira y de ahí al mapa.
- Filtros por clase, raza, nivel, tipo, lugar y de dónde sale cada cosa. El filtro queda en el enlace y se puede compartir.
- **Siempre al día:** es una regla del repositorio (`CLAUDE.md`) y el pipeline no despliega si una guía o las novedades quedaron viejas.
- **Orden:** objetos, criaturas y clases primero; después hechizos, mapas y dungeons; al final profesiones y guías.
- **Los secretos se deciden antes de publicar.** Todo lo que está en el repositorio ya es público, pero ponerlo en la wiki lo
  muestra fácil: porcentajes de gemas, botín de los jefes, trampas de los dungeons.

## 4. Lo que falta decidir

| # | Pregunta | Recomendado |
|---|---|---|
| W1 | ¿El nombre es LegionAO definitivo? | Decidirlo antes del dominio y del Discord: después cuesta cambiarlo |
| W2 | ¿Dónde vive la web? | GitHub Pages |
| W3 | ¿La wiki muestra el porcentaje de cada botín? | Sí el de las criaturas comunes. En jefes y gemas, sólo quién lo tira |
| W4 | ¿Quién escribe en la wiki? | Los datos, solos. Las guías, vos y los ayudantes que elijas |
| W5 | ¿Discord abierto o con invitación? | Con invitación mientras prueban tus amigos; abierto con la web |

**Antes de abrirlo al público** conviene mirar los derechos: los gráficos y sonidos originales son de Argentum Online y CoverAO.
Es el mismo motivo por el que la tienda sólo vende lo que dibujamos nosotros.
