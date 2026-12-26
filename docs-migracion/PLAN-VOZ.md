# Plan: chat de voz por cercanía (P-127)

Estado: **hecho** (26/12/2026, D-531 y C-238) con las respuestas recomendadas: fases 1, 2 y 3. La fase 4 (canal de grupo
o de clan) no se hizo. Cómo prenderlo en el VPS: `server-rs/deploy/VOZ.md`.

Pedido: *"Se puede planificar un chat de voz por cercania? Que costo tendría? Arruinaría mucho los fps? Que sea
configurable x tiles para que te escuchen y volumen."*

## 1. Respuesta corta

- **Se puede**, sin servicios pagos: el audio pasa por tu mismo VPS y el códec (Opus) es libre.
- **Costo:** sólo el tráfico del VPS. Con 50 jugadores, unos 45 GB por mes (§3).
- **FPS:** no debería notarse. Va en hilos aparte del dibujo y usa entre 2 y 6 % de un núcleo.
- **Configurable:** alcance en tiles y volumen, los dos.
- **Sólo en el cliente nuevo.** El `.exe` viejo de VB6 sigue andando, pero sin voz.

## 2. Cómo se usaría

- **Tecla para hablar** (configurable en Controles). El micrófono está cerrado si no la apretás. Micrófono siempre abierto,
  sólo si alguien lo elige.
- **Alcance según cómo hablás:** susurrar 3 tiles, hablar 8, gritar 12. El tope lo fijás vos en `server.toml`. Cuanto más
  lejos, más bajo se oye, y suena del lado de donde está el que habla.
- **Volumen** general de la voz, volumen de cada jugador y un botón para silenciarlo.
- **Ícono** sobre la cabeza del que habla.
- **Los GMs** pueden sacarle la voz a alguien. El servidor no graba nada.

## 3. Cuánto cuesta

Opus a 20 kbps, que está en el rango recomendado para voz (16 a 20 kbps según el
[RFC 7587](https://www.rfc-editor.org/rfc/rfc7587.html)). Con los encabezados de red son 3,4 KB por segundo **por cada
persona que escucha**, o sea 12,4 MB por hora hablada y oyente.

| jugadores conectados 8 h por día | tráfico de voz por mes | tráfico del juego hoy (`COSTOS.md`) |
|---|---|---|
| 50 | ≈ 45 GB | 45 a 390 GB |
| 200 | ≈ 180 GB | 175 GB a 1,6 TB |
| 500 | ≈ 450 GB | 440 GB a 3,9 TB |

Supone que cada uno habla el 10 % del tiempo y lo oyen 3 personas. Es una estimación: 20 personas hablando juntas en una
plaza gastan mucho más. Por eso el servidor manda como máximo las **6 voces más cercanas** a cada uno (unos 165 kbps).

**CPU del servidor:** casi nada. No decodifica el audio: lo reenvía a los que están cerca.

**Hay que mirar** cuánto tráfico mensual incluye tu VPS.

## 4. Efecto en los FPS

Medido con `libopus` en la máquina de desarrollo (Xeon de 2,1 GHz, con otras pruebas corriendo a la vez):

| tarea | uso de un núcleo |
|---|---|
| codificar tu voz mientras hablás | 1,6 % |
| decodificar cada voz que escuchás | 0,8 % |
| hablar y escuchar 6 voces a la vez | ≈ 6,5 % |

Va en un hilo propio, como la música, así que no frena el dibujo. Falta medirlo dentro del juego y en una PC con pocos
núcleos: es lo primero que se prueba en la fase 1.

## 5. Cómo se haría

| fase | qué | tamaño |
|---|---|---|
| 1 | Prueba técnica: micrófono y códec en el cliente de Windows, y escucharse a uno mismo. Mide los FPS | M |
| 2 | Reenvío en el servidor por cercanía, en un **puerto UDP aparte**. Tecla, alcance, volumen e ícono | L |
| 3 | Silenciar, sanción de GM, volumen por jugador, elegir micrófono, cancelación de ruido | M |
| 4 | Canal de grupo o de clan sin importar la distancia (opcional) | S |

**Por qué un puerto aparte:** el juego usa TCP. Si se pierde un paquete, TCP frena todo lo que viene atrás hasta
recuperarlo: la voz se cortaría y además trabaría el movimiento. Con UDP se pierde una fracción de sílaba y nada más. Hay
que abrir un puerto más en el VPS, con un comando como el del Battle.

**El riesgo** es la fase 1: compilar el códec y la captura de micrófono para Windows. No encontré un ejemplo armado
de esa combinación, así que conviene probarlo antes de prometer el resto.

## 6. Preguntas

| # | pregunta | opciones |
|---|---|---|
| **V1** | ¿Lo arranco? | ★ **Sólo la fase 1 y te cuento los FPS** · todo · más adelante |
| **V2** | ¿Los enemigos se escuchan? | ★ **Sí, todos los que estén cerca** · sólo tu facción y tu grupo |
| V3 | ¿El que está invisible u oculto se oye si habla? | ★ **Sí: hablar te delata** · no se oye |
| V4 | ¿Los muertos? | ★ **Sólo los oyen otros muertos** · los oyen todos · nadie |
| V5 | ¿Viene prendido? | ★ **Escuchar sí, micrófono sólo con la tecla** · todo apagado hasta que lo prendan |
| V6 | ¿También en el Battle? | ★ **Sí, sólo con tu equipo** · como en el Mundo · no |
