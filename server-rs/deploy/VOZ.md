# Chat de voz por cercanía

Los que están cerca se oyen por voz, más fuerte cuanto más cerca y del lado en que están (D-531 en
`MIGRATION_LOG.md`, plan en `docs-migracion/PLAN-VOZ.md`). Todo pasa por el servidor del juego: ningún
jugador ve la dirección de otro y no se usa ningún servicio de afuera. No se graba nada.

## Prenderlo en el VPS (una sola vez)

La voz va por **UDP** en el mismo número de puerto que el juego (7666, y 7667 en el Battlemap). El
servidor ya la atiende; falta abrir el puerto en el firewall:

    sudo bash /opt/coverao/data/instalar-voz/instalar-voz.sh

Tiene que terminar en "Listo: el chat de voz está andando". No reinicia el juego. Si el proveedor del
VPS tiene además un firewall propio en su panel, ahí también hay que permitir UDP 7666.

Para cerrarlo: el mismo comando con `--cerrar`. Para apagar la voz del todo, en
`/etc/coverao/server.toml`:

    [voz]
    activo = false

y `sudo systemctl restart coverao`.

## En el juego

| Tecla | Qué hace | Se oye hasta |
|---|---|---|
| V (mantener) | hablar | 8 pasos |
| Shift + V | gritar | 12 pasos |
| Alt + V | susurrar | 3 pasos |
| B (mantener) | hablarle al clan | cualquier mapa |
| G (mantener) | hablarle al grupo | cualquier mapa |

- Al clan y al grupo sólo los oyen ellos, aunque haya gente al lado, y no descubre al que está oculto. Quien
  no los quiera oír los apaga en Opciones → Voz → *A mi clan y a mi grupo*.
- Las teclas se cambian en Opciones → Teclas. En **Opciones → Voz** se eligen micrófono y parlantes, los
  volúmenes, y está "Probar el micrófono" para escucharse a uno mismo.
- `/VOZ` abre la lista de los que hablaron cerca, para bajarle el volumen o silenciar a cada uno.
- El que habla lleva un parlante sobre la cabeza.
- Oyen todos los que estén cerca, también los enemigos. En las partidas por equipos del Battlemap,
  sólo el propio equipo.
- Hablar descubre al que está oculto, igual que escribir. A un invisible se lo oye, pero no se marca
  dónde está. A los muertos sólo los oyen otros muertos.
- GMs: `/MUTEVOZ nick minutos` deja a alguien sin voz (0 se la devuelve).
- Sólo en el cliente nuevo de Windows. El `.exe` viejo no la tiene y no nota nada.

## Cuánto gasta

- **Servidor:** no procesa el audio, sólo lo reenvía. Cada persona que habla son unos 4 KB por segundo
  por cada uno que la oye. El juego atiende igual aunque la voz falle: son tareas separadas.
- **Cliente:** corre en su propio hilo, no en el del dibujo.

## Si no anda

- *"El servidor no contesta por voz"*: falta abrir el UDP (arriba), o la red del jugador bloquea UDP
  (algunas oficinas y universidades). El resto del juego anda igual.
- *"Windows no deja usar el micrófono"*: Configuración → Privacidad → Micrófono → permitir a las
  aplicaciones de escritorio.
- En el VPS: `journalctl -u coverao --no-pager | grep -i voz` tiene que mostrar `Chat de voz: UDP 7666`.
