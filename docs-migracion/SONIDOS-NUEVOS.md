# Sonidos nuevos de hechizos (D-436)

Sonidos generados con ElevenLabs (`POST /v1/sound-generation`, `prompt_influence` 0.6),
aprobados por el dueño ("Muy buenos"). Viven en `cliente-editado/WAV/<n>.wav` y llegan al
cliente nuevo en el parche (`ao-publicar graficos-nuevos` los copia a `Recursos/WAV/`, ver
`server-rs/crates/ao-recursos/src/sonidos.rs`). `Cliente/` no se toca.

## Por qué estos números

El servidor manda el sonido en un byte (`PlayWave`, igual que el cliente VB6), así que sólo
sirven los números 1–255, y el cliente ya los tiene todos. Se usan los números cuyo `.wav` es
una **copia exacta** de otro que queda (p. ej. 87, 106, 214 y 242 son el mismo archivo que el
83) y que nada más usa. Así:

- no se pierde ningún sonido original (lo comprueba `sonidos::planear`, que rechaza pisar un
  archivo único);
- el cliente VB6, que no recibe `cliente-editado/`, sigue sonando con sus archivos (en la
  mayoría de los casos el número nuevo es copia del sonido que el hechizo ya tenía).

Para liberar 88 y 129 (copias del 75), Bomba mágica (8) y Tornado (65) pasan de `WAV=88`/`129`
a `WAV=75`: es el mismo archivo, no cambia lo que se oye.

Formato: PCM 16 bits mono 22050 Hz; se corta el silencio del principio y del final, se lleva a
~-15 dB de volumen medio con limitador a -1,4 dB de pico (como `65.wav`, -11/-2 dB) y un
fundido de 80 ms al final.

Para agregar otro: elegir un número de la lista de copias libres (`python3` con md5 sobre
`Cliente/Recursos/WAV/*.wav`; quedan 187, 188, 195 y 196, copias de `click`, `cupdice`,
`lluviaoutend` y `lluviaoutst`; 219 y 229 ya no, su pareja se usó), poner
el `.wav` en `cliente-editado/WAV/`, el `WAV=` en `datos-editados/Dat/Hechizos.dat` y una
fila acá. `sonidos::tests::los_hechizos_tienen_sus_sonidos` controla que cada `WAV=` exista y
que un sonido nuevo no lo compartan hechizos de distinto propósito.

## Lista

Prompts con la forma "Fantasy RPG <hechizo> spell: <descripción>, short game sound effect, no
music". "Antes" = archivo del que el número era copia (lo que oye el cliente VB6).

| WAV | Hechizo(s) | Antes | Seg. | Prompt |
|---|---|---|---|---|
| 87 | 109 Dardo de hueso | 83 | 1.2 | Fantasy RPG bone dart spell: a necromantic bone shard whistles through the air and cracks on impact, short game sound effect, no music |
| 106 | 103 Dardo de escarcha | 83 | 1.2 | Fantasy RPG frost bolt spell: a sharp shard of ice whooshes and shatters with a crystalline crack, short game sound effect, no music |
| 214 | 106 Cometa de hielo | 83 | 2.0 | Fantasy RPG ice comet spell: a huge frozen comet roars down and explodes into shattering ice shards, short game sound effect, no music |
| 242 | 142 Lanza de hielo | 83 | 1.5 | muestra aprobada `hielo.mp3` (hielo) |
| 216 | 1 Curar veneno (y la poción violeta, D-420) | 239 | 1.5 | muestra aprobada `curar.mp3` (curación) |
| 213 | 102 Invisibilidad arcana | 110 | 1.5 | Fantasy RPG arcane invisibility spell: shimmering magical whoosh fading into silence as the caster vanishes, short game sound effect, no music |
| 248 | 80 Sirviente invisible | 110 | 1.8 | Fantasy RPG summon invisible servant spell: ghostly airy whisper and soft magical swirl materializing, short game sound effect, no music |
| 203 | 9 Paralizar, 81 Mirada penetrante | 16 | 1.5 | Fantasy RPG paralyze spell: magical binding chains crackle and lock the target in place, short game sound effect, no music |
| 212 | 95 Invocar esqueletos | 105 | 2.0 | Fantasy RPG summon skeletons spell: dark magic rumble and rattling bones rising from the ground, short game sound effect, no music |
| 253 | 96 Invocar zombies | 105 | 2.0 | Fantasy RPG summon zombies spell: dark necromantic surge, earth breaking and undead groans rising, short game sound effect, no music |
| 38 | 29 Implorar ayuda | 49 | 2.0 | muestra aprobada `invocar.mp3` (invocación) |
| 215 | 20 Fuerza | 76 | 1.5 | Fantasy RPG strength buff spell: powerful rising magical surge with a deep empowering thump, short game sound effect, no music |
| 230 | 70 Aura sagrada | 76 | 1.8 | Fantasy RPG holy aura spell: radiant angelic shimmer and warm sacred glow enveloping the target, short game sound effect, no music |
| 218 | 86 Asistencia divina | 77 | 2.0 | Fantasy RPG divine assistance spell: heavenly chime and holy light descending as a celestial guardian appears, short game sound effect, no music |
| 228 | 85 Inspiración | 74 | 1.5 | Fantasy RPG inspiration buff spell: uplifting bright magical sparkle and rising chime, short game sound effect, no music |
| 233 | 91 Arma mágica | 81 | 1.5 | Fantasy RPG enchant weapon spell: metallic blade ring infused with humming magical energy, short game sound effect, no music |
| 204 | 62 Detectar invisibilidad | 219 | 1.5 | Fantasy RPG detect invisibility spell: mystical pulse wave sweeping outward with a revealing shimmer, short game sound effect, no music |
| 129 | 99 Remover invisibilidad | 75 y 88 | 1.2 | Fantasy RPG dispel invisibility spell: magical veil tearing away with a sharp sparkling pop, short game sound effect, no music |
| 217 | 30 Ceguera | 229 | 1.5 | Fantasy RPG blindness curse spell: dark hissing shadow swirl closing over the eyes, short game sound effect, no music |
| 88 | 31 Estupidez | 75 y 129 | 1.5 | Fantasy RPG confusion curse spell: warbling dizzy magical wobble with a dull mind-numbing tone, short game sound effect, no music |
| 251 | 26 Invocar elemental de fuego | 8 | 2.0 | Fantasy RPG summon fire elemental spell: roaring flames erupting as a burning creature forms, short game sound effect, no music |
| 255 | 27 Invocar elemental de agua | 108 | 2.0 | Fantasy RPG summon water elemental spell: surging splashing water swirling up into a creature, short game sound effect, no music |
| 234 | 28 Invocar elemental de tierra | 109 | 2.0 | Fantasy RPG summon earth elemental spell: heavy rocks grinding and rumbling as a stone golem rises, short game sound effect, no music |
| 237 | 59 Llamado al familiar | 85 | 1.8 | Fantasy RPG call familiar spell: soft magical chime and a small creature's mystical arrival swirl, short game sound effect, no music |
| 245 | 38–50 Metamorfosis (las 13) | 71 | 2.0 | Fantasy RPG shapeshift metamorphosis spell: magical swirling transformation with a beastly growl at the end, short game sound effect, no music |
| 135 | 19 Torpeza | 46 | 1.3 | Fantasy RPG clumsiness curse spell: sluggish descending magical drone that slows the target, short game sound effect, no music |
| 103 | 21 Debilidad | 72 y 74 | 1.3 | Fantasy RPG weakness curse spell: draining dark magical whoosh sapping strength, short game sound effect, no music |
| 93 | 74 Animar a la naturaleza | 258 | 2.0 | Fantasy RPG animate nature spell: rustling leaves and creaking wood as a forest creature awakens, short game sound effect, no music |

## Cascos de la montura (sonidos del cliente)

El servidor no los manda: el cliente nuevo los elige al dar un paso montado (`pasos()` en
`ao-client/src/juego.rs`, `sonido::sonido_paso`), así que pueden usar números > 255 libres.
Si faltan, suenan los pasos de siempre (23/24).

| WAV | Uso | Seg. | Prompt |
|---|---|---|---|
| 374 | paso montado (alterna con 375) | 0.27 | Single horse hoof step on dirt road, one short clop, close and dry, short game sound effect, no music |
| 375 | paso montado (alterna con 374) | 0.32 | Single horse hoof step on dirt road, one short clop slightly lower pitch, close and dry, short game sound effect, no music |

Volumen como los pasos 23/24 (pico -12,5 dB, bastante más bajo que los hechizos).

Compartidos a propósito: 245 (las 13 Metamorfosis) y 203 (Paralizar y Mirada penetrante, que
también paraliza). La poción violeta usa el sonido de "Curar veneno" (D-420), así que suena con
el 216.

## Pendiente

Los hechizos nuevos de daño que siguen con sonido prestado de su mismo elemento (fuego, sombra,
luz, rayo) no se cambiaron: quedan sólo cuatro números libres ≤ 255 (187, 188, 195, 196), y en el cliente VB6 esos
hechizos sonarían a clic, dados o lluvia. Los "de luz con fuego" (Llama
bendita 119, Sol purificador 130, Juicio del cruzado 139, Ira divina 145, Espada de los cielos
151, `WAV=89` = 83) serían los siguientes; harían falta un paquete de sonido con número de 16
bits para el cliente nuevo o liberar más copias.
