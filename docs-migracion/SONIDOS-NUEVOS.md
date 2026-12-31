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

Desde D-597 no se comparten el 245 (queda para Metamorfosis: Tortuga) ni el 203 (Paralizar). La poción violeta usa el sonido de "Curar veneno" (D-420), así que suena con
el 216.

## Sin sonidos repetidos (D-448)

Lo pendiente de arriba quedó resuelto con un sonido de 16 bits. Pedido del dueño: *"Sí,
exceptuando casos puntuales no quiero sonidos repetidos."*

**Cómo llega**: el cliente nuevo con saludo 12 o más recibe `PaqueteExtra::SonidoExt` (ID
248: sonido integer, x, y bytes, como `PlayWave`); el VB6 y los clientes nuevos más viejos
reciben `PlayWave` con el sonido de **respaldo**, el original que ese número reemplaza (columna
"VB6"; la tabla está en `ao-game/src/sonidos.rs`, `RESPALDO`), así que oyen lo mismo que antes.
`[compat] sonidos_ext` (prendido por defecto); apagado, todos reciben el respaldo. Los sonidos
nuevos usan del 400 en adelante (libres: el cliente llega hasta el 375 y el 9999), viven en
`cliente-editado/WAV/` y `ao-publicar graficos-nuevos` los copia al cliente como los demás.

**Auditoría** (`server-rs/tools/sonidos/auditar.py`: agrupa por contenido del archivo los
`WAV=` de `Hechizos.dat`, los `SND1..3` de `NPCs.dat`, el `SND1` de `obj.dat` y los sonidos del
código). Antes de D-448 se repetían, entre otros: 16 hechizos con el 26 (Lluvia de mosquitos),
9 con el 27 (Tormenta de fuego; el 98 de los demonios es el mismo archivo), 8 con el 16
(Envenenar), 8 con el 83/89 (fuego), 7 con el 8 (fuego; también la vaca al recibir un golpe),
6 con el 65/138, 5 con el 56, 4 con el 94, 3 con el 75, 3 con el 109; Pregonar la palabra de
Dios y Destello divino con el grito de muerte de mujer (72 = 74); Honor del Paladín y Prevención
del mal con el de la daga +20 (69 = 243); Inmovilizar con el trueno de `/LLUVIA` (105); dos
hechizos de NPC con el impacto de un golpe (10); el Bandido atacaba con el sonido de beber
(46); un Lobo con el quejido de los zombies; el Guardián, el Castigador, los Asoladores y el
Vampiro morían con el sonido de los hechiceros (142); el Cíclope con el de Furia de Uhkrul
(102 = 73); el Hombre lobo con los de los lobos; el Bardo con el de Llamado musical; y todas
las pociones sonaban igual (46).

**Casos puntuales que siguen compartiendo** (los controla
`ao-server/tests/sonidos_unicos.rs`, `EXCEPCIONES`):

- Furia de Uhkrul y su copia de eventos "Campeón de eventos" (73). Las 13 Metamorfosis, Mirada penetrante, Materializar
  bebida y la segunda Bomba mágica tienen el suyo desde D-597 (`server-rs/tools/sonidos/generar_p257.py`);
- familias de criaturas: dragones (30/31/32, y "Terror Rey Dragón", su rugido como hechizo),
  lobos (el 545 pasa de `SND2=33` a 9), zombies, arañas gigantes, serpientes, gallos y gallinas,
  murciélagos, ogros, hechiceros (de fuego, agua, viento, tierra, Profeta arcano y Garveloth),
  los dos Asoladores de la Muerte y los dos demonios (Abisal y Ryghar);
- una misma acción del código en varios lugares (golpe al aire, impacto, beber una bebida,
  etc.), y la poción violeta, que suena como Curar veneno (D-420).

**Generados**: 89 sonidos (72 hechizos, 6 pociones, 11 de criaturas), ElevenLabs con
`prompt_influence` 0.6, mismo formato y volumen que los de D-436. Registro de cada generación
(prompt, segundos, créditos) en `server-rs/tools/sonidos/registro_d448.jsonl`; plan en
`plan_d448.json`; `generar.py` y `aplicar_datos.py` (cambia sólo `WAV=`/`SND`). Costo: 20
créditos por segundo pedido, 2544 créditos en total (quedan 6504 de 10000 en el plan gratis).
La primera toma de la flecha de la guardia (0,23 s) se descartó.

| Pociones (código) | WAV |
|---|---|
| amarilla (agilidad) `sonidos::pocion::AGILIDAD` | 472 |
| verde (fuerza) | 473 |
| roja (vida) | 474 |
| azul (maná) | 475 |
| de parálisis | 476 |
| anti-estupidez | 477 |

Las bebidas (agua, vino…) siguen con el 46.

| WAV | Para | VB6 | Seg. | Prompt |
|---|---|---|---|---|
| 400 | 100 Llamarada | 26 | 1,48 | Fantasy RPG flame burst spell: a burst of roaring flame blasting from a monster's hands |
| 401 | 101 Tempestad | 26 | 1,75 | Fantasy RPG tempest spell: a violent storm gust with howling wind and crackling thunder |
| 402 | 105 Llamarada arcana | 26 | 1,17 | Fantasy RPG arcane flame spell: a purple arcane flame flare igniting with a magical whoosh and crackle |
| 403 | 110 Marchitar | 26 | 0,82 | Fantasy RPG wither spell: a rotting plague, wet decaying hiss and withering creak |
| 404 | 111 Lanza de sombras | 26 | 0,94 | Fantasy RPG shadow lance spell: a solid lance of darkness hurled with a deep dark whoosh and a piercing thud |
| 405 | 114 Enjambre de avispas | 26 | 1,76 | Fantasy RPG wasp swarm spell: an angry swarm of wasps buzzing in and stinging |
| 406 | 122 Desolación | 26 | 2,0 | Fantasy RPG desolation spell: a devastating wave of desolation, deep rumbling dark boom and crumbling echo |
| 407 | 123 Azote lóbrego | 26 | 1,28 | Fantasy RPG gloomy scourge spell: a dark whip lash with an eerie ghostly crack |
| 408 | 124 Azote | 26 | 0,57 | Fantasy RPG scourge spell: a magical energy whip lash cracking hard |
| 409 | 125 Castigo de la Guardia | 26 | 1,28 | Fantasy RPG city guard punishment spell: a stern magical strike with a sharp metallic impact |
| 410 | 136 Estallido elemental | 26 | 1,76 | Fantasy RPG elemental burst spell: fire, ice and lightning exploding together |
| 411 | 137 Furia de los elementos | 26 | 2,0 | Fantasy RPG fury of the elements spell: roaring fire, crackling lightning, rushing wind and rumbling earth in one powerful blast |
| 412 | 141 Corte umbrío | 26 | 0,76 | Fantasy RPG shadow cut spell: a quick dark swish and a soft cutting hiss |
| 413 | 143 Garra de la muerte | 26 | 1,48 | Fantasy RPG death claw spell: a ghastly raking tear with a deathly wail |
| 414 | 148 Puñal de las sombras | 26 | 1,0 | Fantasy RPG shadow dagger spell: a quick dark whoosh and a sinking stab |
| 415 | 36 Hechizo de NPC | 27 | 1,2 | Fantasy RPG monster magic bolt: a short crackling energy blast |
| 416 | 77 Rayo solar | 27 | 1,48 | Fantasy RPG sunbeam spell: a blinding beam of sunlight, bright radiant hum and searing burst |
| 417 | 84 Lamento de las almas | 27 | 2,0 | Fantasy RPG lament of souls spell: tormented souls wailing as a ghostly wave hits |
| 418 | 116 Furia del bosque | 27 | 1,29 | Fantasy RPG forest fury spell: creaking wood, rustling branches and a heavy wooden smash |
| 419 | 128 Ira de la Naturaleza | 27 | 1,17 | Fantasy RPG nature's wrath spell: roaring wind through leaves and cracking roots |
| 420 | 129 Rayo de fe | 27 | 0,72 | Fantasy RPG ray of faith spell: a clear angelic choir tone with a piercing light zap |
| 421 | 133 Balada cortante | 27 | 0,56 | Fantasy RPG cutting ballad spell: a sharp plucked lute note with slicing metallic swishes |
| 422 | 144 Zarzas desgarradoras | 27 | 1,37 | Fantasy RPG tearing brambles spell: thorny brambles bursting from the ground, rustling and ripping |
| 423 | 33 Desatar la ira | 32 | 1,48 | Fantasy RPG unleash rage curse: a furious dark roar and a draining magical pulse |
| 424 | 7 Proyectil eléctrico | 16 | 1,0 | Fantasy RPG electric projectile spell: a quick zap and a crackling spark impact |
| 425 | 58 Maldición | 16 | 1,48 | Fantasy RPG curse spell: sinister whispering voices and a dark magical hum |
| 426 | 68 Palabra sagrada | 16 | 1,48 | Fantasy RPG holy word spell: a resonant sacred chime with a single echoing choral note |
| 427 | 108 Toque sombrío | 16 | 0,6 | Fantasy RPG shadow touch spell: an icy dark hiss and a biting chill |
| 428 | 113 Espinas punzantes | 16 | 0,92 | Fantasy RPG piercing thorns spell: a burst of sharp thorns erupting from the earth with stabbing cracks |
| 429 | 140 Daga espectral | 16 | 1,0 | Fantasy RPG spectral dagger spell: a ghostly shimmer and a quick stab |
| 430 | 150 Aguijón sombrío | 16 | 0,8 | Fantasy RPG shadow sting spell: a short dark buzz and a sharp piercing sting |
| 431 | 92 Misil mágico | 83 | 1,0 | Fantasy RPG magic missile spell: a bright arcane projectile whizzing and popping on impact |
| 432 | 94 Ráfaga ígnea | 83 | 1,2 | Fantasy RPG fire gust spell: a quick rushing blast of fire |
| 433 | 119 Llama bendita | 89 | 0,97 | Fantasy RPG blessed flame spell: warm holy fire ignition with a soft choir shimmer |
| 434 | 130 Sol purificador | 89 | 1,22 | Fantasy RPG purifying sun spell: a radiant swelling glow that bursts into a searing holy flash |
| 435 | 139 Juicio del cruzado | 89 | 0,51 | Fantasy RPG crusader's judgement spell: a heavy holy hammer strike with a ringing bell tone |
| 436 | 145 Ira divina | 89 | 1,76 | Fantasy RPG divine wrath spell: a thunderous heavenly strike with an angelic choir burst |
| 437 | 151 Espada de los cielos | 89 | 1,48 | Fantasy RPG sword of the heavens spell: a sword of light descending with a shimmering swoosh and a bright ringing blade impact |
| 438 | 98 Hechizo de la vaca loca | 8 | 1,41 | Fantasy RPG mad cow spell: a distorted angry cow moo with a comic magical boing and impact |
| 439 | 118 Luz punitiva | 8 | 0,58 | Fantasy RPG punishing light spell: a sharp bright zap of holy light |
| 440 | 138 Luz justiciera | 8 | 0,83 | Fantasy RPG light of justice spell: a clear rising holy tone with a bright flash impact |
| 441 | 147 Martillo de luz | 8 | 1,48 | Fantasy RPG hammer of light spell: a glowing whoosh and a heavy radiant slam |
| 442 | 149 Golpe de luz | 8 | 0,4 | Fantasy RPG strike of light spell: a short bright holy thump |
| 443 | 78 Terremoto | 65 | 1,61 | Fantasy RPG earthquake spell: deep rumbling ground shake with cracking rocks |
| 444 | 112 Tormento del abismo | 65 | 2,0 | Fantasy RPG torment of the abyss spell: souls screaming from a dark pit with a deep demonic rumble |
| 445 | 117 Ira de Gaia | 65 | 1,76 | Fantasy RPG wrath of Gaia spell: a huge rock eruption with a booming ground crack |
| 446 | 152 Hoja del vacío | 65 | 1,28 | Fantasy RPG void blade spell: a hollow warping whoosh and an otherworldly slicing hum |
| 447 | 51 HechizoNPCC | 56 | 1,2 | Fantasy RPG monster dark energy spell: a crackling purple burst |
| 448 | 76 Semillas de fuego | 56 | 1,48 | Fantasy RPG fire seeds spell: several quick popping little fireball bursts |
| 449 | 107 Haz arcano | 56 | 1,48 | Fantasy RPG arcane beam spell: a humming laser-like beam of pure magical energy |
| 450 | 127 Descarga de la Guardia | 56 | 1,0 | Fantasy RPG guard mage discharge spell: a sharp blue energy bolt crack |
| 451 | 132 Acorde disonante | 94 | 1,19 | Fantasy RPG dissonant chord spell: harsh clashing lute strings with a painful warble |
| 452 | 135 Réquiem atronador | 94 | 2,0 | Fantasy RPG thundering requiem spell: a deep ominous choir note and a booming thunder hit |
| 453 | 146 Alarido de la sirena | 94 | 1,48 | Fantasy RPG siren's shriek spell: a piercing high-pitched eerie female scream |
| 454 | 57 Tormenta ácida | 75 | 2,0 | Fantasy RPG acid storm spell: sizzling acid rain and bubbling corrosive hiss |
| 455 | 65 Tornado | 75 | 1,54 | Fantasy RPG tornado spell: a whirling howling magical wind vortex |
| 456 | 131 Nota hiriente | 49 | 1,0 | Fantasy RPG hurtful note spell: a single shrill high-pitched flute tone that stings |
| 457 | 104 Esfera de relámpagos | 109 | 1,48 | Fantasy RPG lightning sphere spell: a crackling sphere of lightning that bursts with an electric explosion |
| 458 | 134 Canto del trueno | 109 | 2,0 | Fantasy RPG thunder chant spell: a low chanting voice and a rolling thunderclap |
| 459 | 82 Intimidar al espíritu | 17 | 1,48 | Fantasy RPG intimidate spirit spell: a ghostly menacing growl and a weakening low drone |
| 460 | 83 Cobijo seguro de Leomundo | 92 | 1,43 | Fantasy RPG bard shelter spell: a soft lute strum and a warm protective magical dome forming |
| 461 | 115 Raíces asfixiantes | 124 | 1,33 | Fantasy RPG strangling roots spell: creaking wood squeezing tight and cracking |
| 462 | 79 Resucitar familiar o mascota | 55 | 1,76 | Fantasy RPG revive pet spell: a gentle rising magical chime and a soft creature breath |
| 463 | 37 HechizoNPCB | 10 | 1,2 | Fantasy RPG monster heavy magic blow: a thick dark impact blast |
| 464 | 126 Flecha de la Guardia | 10 | 0,54 | Fantasy RPG guard archer shot: a bow string twang, an arrow whooshing through the air and a solid thud into the target |
| 465 | 88 Fuente de vida | 70 | 1,35 | Fantasy RPG fountain of life spell: bubbling magical water and a warm healing shimmer |
| 466 | 75 Círculo curativo | 18 | 1,48 | Fantasy RPG healing circle spell: a soft expanding ring of gentle chimes |
| 467 | 71 Pregonar la palabra de Dios | 72 | 1,51 | Fantasy RPG holy sermon healing spell: a powerful choir chord and a wide warm healing wave |
| 468 | 120 Destello divino | 72 | 1,0 | Fantasy RPG divine flash spell: a quick burst of bright holy light with a sizzle |
| 469 | 89 Honor del Paladín | 69 | 1,4 | Fantasy RPG paladin's honor spell: a noble heroic magical swell and a shining shield ring |
| 470 | 90 Prevención del mal | 69 | 1,48 | Fantasy RPG protection from evil spell: a shimmering defensive barrier forming with a low protective hum |
| 471 | 24 Inmovilizar | 105 | 0,82 | Fantasy RPG immobilize spell: magical vines snapping tight around the target's feet |
| 472 | Poción amarilla (agilidad) | 46 | 0,87 | Fantasy RPG drinking an agility potion: a quick gulp followed by a light swift airy sparkle |
| 473 | Poción verde (fuerza) | 46 | 1,07 | Fantasy RPG drinking a strength potion: a gulp followed by a deep powerful rising thump |
| 474 | Poción roja (vida) | 46 | 0,66 | Fantasy RPG drinking a healing potion: a gulp followed by a warm soft healing shimmer |
| 475 | Poción azul (maná) | 46 | 0,64 | Fantasy RPG drinking a mana potion: a gulp followed by a cool bubbling magical tingle |
| 476 | Poción para la parálisis | 46 | 1,28 | Fantasy RPG drinking a potion that cures paralysis: a gulp followed by magical bonds breaking loose |
| 477 | Poción anti-estupidez | 46 | 0,81 | Fantasy RPG drinking a potion that clears the mind: a gulp followed by a clear bright bell ding |
| 478 | Demonios (muerte) — NPC 572 SND3, NPC 596 SND3 | 98 | 1,76 | Fantasy RPG demon dying: a deep demonic roar fading into a hellish hiss |
| 479 | Guardián (muerte) — NPC 615 SND3 | 142 | 1,48 | Fantasy RPG magical armored guardian dying: metal clanging collapse with a magical fizzle |
| 480 | Castigador (muerte) — NPC 617 SND3 | 142 | 1,28 | Fantasy RPG dark warrior dying: a heavy pained grunt and armor falling to the ground |
| 481 | Asolador de la Muerte (muerte) — NPC 618 SND3, NPC 619 SND3 | 142 | 1,48 | Fantasy RPG undead ravager dying: a ghastly shriek dissolving into dust |
| 482 | Vampiro transformado (muerte) — NPC 620 SND3 | 142 | 1,36 | Fantasy RPG vampire dying: a hissing scream turning into a flutter of bats |
| 483 | Hombre lobo (ataque) — NPC 616 SND1 | 35 | 0,84 | Fantasy RPG werewolf attacking: a vicious snarl and a claw swipe |
| 484 | Hombre lobo (herido) — NPC 616 SND2 | 9 | 0,69 | Fantasy RPG werewolf getting hurt: a short pained growl and yelp |
| 485 | Vaca (herida) — NPC 4 SND2 | 8 | 0,8 | a cow getting hit: a short pained moo |
| 486 | Cíclope (muerte) — NPC 584 SND3 | 102 | 1,76 | Fantasy RPG cyclops dying: a huge giant groaning roar and a heavy body thud |
| 487 | Bardo (ataque) — NPC 10 SND1 | 49 | 0,74 | Fantasy RPG bard attacking with music: a sharp quick angry lute strum |
| 488 | Bandido (ataque) — NPC 530 SND1 | 46 | 0,67 | Fantasy RPG bandit attacking: a gruff shout and a short sword swing |
| 489 | Señor de la Oscuridad (ataque) — NPC 626 SND1 (D-509) | 46 | 1,0 | Fantasy RPG dark lord boss attacking: a heavy greatsword swing with a deep demonic growl |
| 490 | Señor de la Oscuridad (muerte) — NPC 626 SND3 (D-509) | 142 | 2,0 | Fantasy RPG dark lord boss dying: a deep echoing demonic scream fading out as heavy armor collapses |
| 491 | Enredar — hechizo 153 (D-523) | 105 | 1,15 | thick roots and vines quickly wrapping and creaking around legs, magical whoosh |
| 492 | Soltarse — hechizo 154 (D-523) | 108 | 0,59 | chains snapping open with a bright short magical chime of release |
| 493 | Traba — hechizo 155 (D-523) | 105 | 1,2 | heavy iron shackle clamping shut with a dark magical hum |
| 494 | Boleadoras — al tirarlas (`BOLEADORAS`) (D-523) | 2 | 0,73 | bolas throwing weapon spinning through the air, whirling rope whoosh then leather wrap thud |
| 495 | Conde Varkhul (ataque) — NPC 633 SND1 (D-526) | 46 | 0,88 | Fantasy RPG vampire count boss attacking: a sharp aristocratic snarl and a slashing claw swipe |
| 496 | Conde Varkhul (muerte) — NPC 633 SND3 (D-526) | 142 | 2,0 | Fantasy RPG vampire lord boss dying: a long furious hissing scream echoing in a crypt, crumbling to ash |
| 497 | Coloso de Zafiro (ataque) — NPC 641 SND1 (D-526) | 46 | 1,0 | Fantasy RPG crystal golem boss attacking: a massive stone fist slam with ringing crystal |
| 498 | Coloso de Zafiro (muerte) — NPC 641 SND3 (D-526) | 142 | 1,24 | Fantasy RPG crystal golem boss dying: huge sapphire crystals cracking and collapsing into rubble |
| 499 | Esqueleto Guardián (muerte) — NPC 627 SND3 (D-526) | 142 | 0,35 | Fantasy RPG skeleton dying: dry bones rattling and clattering on a stone floor |
| 500 | Fantasma (muerte) — NPC 630 SND3 (D-526) | 142 | 1,36 | Fantasy RPG ghost vanishing: a soft airy wail fading away |
| 501 | Espectro Encadenado (muerte) — NPC 631 SND3 (D-526) | 142 | 1,43 | Fantasy RPG chained specter dying: heavy chains dropping and a hollow moan |
| 502 | Vampiresa (muerte) — NPC 632 SND3 (D-526) | 142 | 1,03 | Fantasy RPG female vampire dying: a short shrill hiss and a gasp |
| 503 | Bestia de las Cavernas (herida) — NPC 634 SND2 (D-526) | 9 | 0,69 | Fantasy RPG cave beast getting hurt: a short deep guttural growl |
| 504 | Guardia Lagarto (muerte) — NPC 636 SND3 (D-526) | 142 | 1,06 | Fantasy RPG lizardman warrior dying: a raspy reptilian croak and a body falling |
| 505 | Gusano Gigante (muerte) — NPC 638 SND3 (D-526) | 142 | 1,48 | Fantasy RPG giant worm dying: a wet slimy screech and squelch |
| 506 | Desgarrador (ataque) — NPC 639 SND1 (D-526) | 46 | 0,8 | Fantasy RPG clawed monster attacking: a fast double claw slash with a snarl |
| 507 | Gigante Rompehuesos (muerte) — NPC 640 SND3 (D-526) | 142 | 1,76 | Fantasy RPG giant dying: a deep bellowing groan and a heavy ground thud |
| 508 | Brasa Viva (muerte) — NPC 642 SND3 (D-526) | 142 | 0,99 | Fantasy RPG fire elemental dying: embers hissing and a flame being snuffed out |
| 509 | Fuego Fatuo (muerte) — NPC 629 SND3 (D-526) | 142 | 1,0 | Fantasy RPG will-o-the-wisp dying: a small ghostly flame popping with an airy whisper |
| 510 | Rata Madre (muerte) — NPC 644 SND3 (D-535) | 142 | 1,2 | Fantasy RPG giant rat boss dying: a loud shrill rat squeal dropping into a wheeze |
| 511 | Bruja de Huesos (muerte) — NPC 646 SND3 (D-535) | 142 | 1,39 | Fantasy RPG old witch boss dying: a cackling scream fading into rattling bones |
| 512 | Tejedora (muerte) — NPC 648 SND3 (D-535) | 142 | 1,36 | Fantasy RPG giant spider queen dying: a chittering screech and legs curling up with crunchy clicks |
| 513 | Centurión Maldito (muerte) — NPC 650 SND3 (D-535) | 142 | 0,96 | Fantasy RPG undead roman centurion boss dying: a hollow groan and heavy armor and shield clattering on stone |
| 514 | Heraldo de la Ceniza (muerte) — NPC 652 SND3 (D-535) | 142 | 2,0 | Fantasy RPG hooded ash specter boss dying: a deep whispering wail collapsing into a gust of embers |
| 515 | Un jefe llama criaturas — `INVOCADOR` (D-535) | 98 | 1,36 | Fantasy RPG dark summoning: a short low horn-like magical swell and creatures emerging from the ground |
| 520 | Metamorfosis: Gólem — hechizo 38 (D-597) | 245 | 1,60 | Fantasy RPG shapeshift into a stone golem spell: magical swell, heavy rocks grinding and locking together, one deep stone thud |
| 521 | Metamorfosis: Dragón — hechizo 39 (D-597) | 245 | 1,76 | Fantasy RPG shapeshift into a dragon spell: magical swell turning into a powerful dragon roar |
| 522 | Metamorfosis: Lobo — hechizo 40 (D-597) | 245 | 1,60 | Fantasy RPG shapeshift into a wolf spell: magical swell turning into a wolf howl |
| 523 | Metamorfosis: Ogro — hechizo 41 (D-597) | 245 | 1,36 | Fantasy RPG shapeshift into an ogre spell: magical swell turning into a deep brutish ogre grunt |
| 524 | Metamorfosis: Jabalí — hechizo 42 (D-597) | 245 | 0,92 | Fantasy RPG shapeshift into a wild boar spell: magical swell turning into an angry boar snort and squeal |
| 525 | Metamorfosis: Árbol — hechizo 43 (D-597) | 245 | 1,32 | Fantasy RPG shapeshift into a tree spell: magical swell, wood creaking and stretching, leaves rustling |
| 526 | Metamorfosis: Oso Pardo — hechizo 44 (D-597) | 245 | 1,18 | Fantasy RPG shapeshift into a brown bear spell: magical swell turning into a big bear growl |
| 528 | Metamorfosis: Araña — hechizo 46 (D-597) | 245 | 1,00 | Fantasy RPG shapeshift into a giant spider spell: magical swell turning into chittering and quick clicking legs |
| 529 | Metamorfosis: Demonio — hechizo 47 (D-597) | 245 | 1,13 | Fantasy RPG shapeshift into a demon spell: dark magical swell turning into a deep demonic growl with fire crackle |
| 530 | Metamorfosis: Serpiente — hechizo 48 (D-597) | 245 | 1,28 | Fantasy RPG shapeshift into a snake spell: magical swell turning into a long snake hiss and a rattle |
| 531 | Metamorfosis: Murciélago — hechizo 49 (D-597) | 245 | 0,71 | Fantasy RPG shapeshift into a bat spell: magical swell turning into fast leathery wing flaps and a high squeak |
| 532 | Metamorfosis: Tigre — hechizo 50 (D-597) | 245 | 1,03 | Fantasy RPG shapeshift into a tiger spell: magical swell turning into a fierce tiger roar |
| 533 | Materializar: Bebida — hechizo 60 (D-597) | 130 | 0,50 | Fantasy RPG conjure drink spell: a soft magical twinkle and water pouring into a goblet |
| 534 | Mirada penetrante — hechizo 81 (D-597) | 203 | 1,28 | Fantasy RPG petrifying gaze spell: an eerie rising glare tone and stone cracking frozen still |
| 535 | Bomba mágica — hechizo 97 (D-597) | 75 | 1,48 | Fantasy RPG magic bomb spell: a violet orb sucking air inwards and bursting in a round magical explosion |
| 536 | Momia (golpe) — `Snd1` de NPC 576 (D-603) | 10 | 0,49 | Mummy melee attack in a fantasy RPG: dry bandaged arm swipes and lands a dull heavy cloth thud with a faint dusty rasp |
| 537 | Golem de bronce (golpe) — `Snd1` de NPC 577 (D-603) | 10 | 0,88 | Bronze golem melee attack in a fantasy RPG: massive metal fist slams down, one deep hollow bronze clang with a heavy low thud |
| 538 | Golem de piedra (golpe) — `Snd1` de NPC 552 (D-603) | 10 | 0,55 | Stone golem melee attack in a fantasy RPG: huge rock fist slams into the ground, one deep stone impact with small falling pebbles |
| 539 | Golem de plata (golpe) — `Snd1` de NPC 579 (D-603) | 10 | 0,40 | Silver golem melee attack in a fantasy RPG: heavy polished metal fist hits armor, one solid bright metallic slam with a low thud |
| 540 | Golem de oro (golpe) — `Snd1` de NPC 575 (D-603) | 10 | 0,59 | Gold golem melee attack in a fantasy RPG: very heavy dense metal fist crashes down, one thick muffled metal boom |
| 541 | Golem infernal (golpe) — `Snd1` de NPC 581 (D-603) | 10 | 0,77 | Infernal golem melee attack in a fantasy RPG: burning rock fist smashes down, deep impact with a short burst of fire and embers |
| 542 | Golem de hielo (golpe) — `Snd1` de NPC 587 (D-603) | 10 | 0,88 | Ice golem melee attack in a fantasy RPG: giant ice fist slams down, one heavy impact with cracking ice |
| 543 | Golem protector del Fuego (golpe) — `Snd1` de NPC 600 (D-603) | 10 | 0,50 | Fire guardian golem melee attack in a fantasy RPG: flaming stone arm whooshes low and hits with a hot heavy thump |
| 544 | Golem protector del Aire (golpe) — `Snd1` de NPC 601 (D-603) | 10 | 0,88 | Air guardian golem melee attack in a fantasy RPG: a dense gust of wind compresses and hits with one deep pressure thump |
| 545 | Golem de Escarcha (golpe) — `Snd1` de NPC 657 (D-603) | 10 | 0,46 | Frost golem melee attack in a fantasy RPG: big frozen fist smashes down, one deep heavy thud with crunching packed snow |
| 546 | Zombi (golpe) — `Snd1` de 6 criaturas (D-603) | 10 | 0,41 | Zombie melee attack in a fantasy RPG: rotten hand slaps and claws flesh, one wet dull thud |
| 547 | Esqueleto (golpe) — `Snd1` de 9 criaturas (D-603) | 10 | 0,68 | Skeleton warrior melee attack in a fantasy RPG: rattling bones and one rusty blade hit, short dry impact |
| 548 | Espectro (golpe) — `Snd1` de 3 criaturas (D-603) | 10 | 0,80 | Ghost melee attack in a fantasy RPG: cold airy swipe with a hollow breath and one soft low impact |
| 549 | Vampiro (golpe) — `Snd1` de 5 criaturas (D-603) | 10 | 0,68 | Vampire melee attack in a fantasy RPG: fast claw slash tearing cloth, one sharp hit |
| 550 | Goblin (golpe) — `Snd1` de 4 criaturas (D-603) | 10 | 0,60 | Small goblin melee attack in a fantasy RPG: quick little club smack, one short wooden hit |
| 551 | Orco (golpe) — `Snd1` de 5 criaturas (D-603) | 10 | 0,43 | Orc melee attack in a fantasy RPG: heavy axe chop landing on leather armor, one thick meaty impact |
| 552 | Ogro (golpe) — `Snd1` de 7 criaturas (D-603) | 10 | 0,88 | Ogre melee attack in a fantasy RPG: giant wooden club smashes down, one deep heavy thud |
| 553 | Árbol viviente (golpe) — `Snd1` de 1 criaturas (D-603) | 10 | 0,66 | Living tree melee attack in a fantasy RPG: creaking branch whips and slams, one heavy wooden crack with rustling leaves |
| 554 | Ave (golpe) — `Snd1` de 4 criaturas (D-603) | 10 | 0,41 | Bird of prey melee attack in a fantasy RPG: quick wing flap and talons scratch, one short hit |
| 555 | Insecto (golpe) — `Snd1` de 6 criaturas (D-603) | 10 | 0,36 | Giant insect melee attack in a fantasy RPG: chitin pincers snap shut and stab, one short crunchy hit |
| 556 | Bestia (golpe) — `Snd1` de 8 criaturas (D-603) | 10 | 0,60 | Wild beast bite in a fantasy RPG: jaws snap shut on flesh, one short bite impact, no growl |
| 557 | Fuego (golpe) — `Snd1` de 5 criaturas (D-603) | 10 | 0,54 | Fire creature melee attack in a fantasy RPG: a small flame lash whooshes and sears, one hot short hit |
| 558 | Agua y barro (golpe) — `Snd1` de 4 criaturas (D-603) | 10 | 0,37 | Water and slime creature melee attack in a fantasy RPG: wet tentacle slaps hard, one heavy splat |
| 559 | Reptil (golpe) — `Snd1` de 6 criaturas (D-603) | 10 | 0,40 | Lizard creature melee attack in a fantasy RPG: scaly tail whips and hits, one sharp leathery smack |
| 560 | Demonio (golpe) — `Snd1` de 6 criaturas (D-603) | 10 | 0,88 | Demon melee attack in a fantasy RPG: huge claws rip through armor, one deep brutal impact with a dark low rumble |
| 561 | Dragón (golpe) — `Snd1` de 3 criaturas (D-603) | 10 | 0,59 | Dragon claw melee attack in a fantasy RPG: enormous claw slams and scrapes stone, one massive deep impact |
| 562 | Humano con arma (golpe) — `Snd1` de 9 criaturas (D-603) | 10 | 0,68 | Sword melee attack in a fantasy RPG: steel blade cuts and hits armor, one short metallic hit |
| 563 | Hechicero (golpe) — `Snd1` de 9 criaturas (D-603) | 10 | 0,17 | Wizard staff melee attack in a fantasy RPG: wooden staff strikes, one solid hit with a faint magic shimmer |
| 564 | Romper cadenas — hechizo 156 (D-627) | 108 | 0,72 | Fantasy RPG warrior skill: iron chains straining then snapping apart, a man's short effort grunt |
| 565 | Grito de guerra — hechizo 157 (D-627) | 17 | 0,70 | Fantasy RPG warrior skill: male warrior battle roar, short, raw and close |
| 566 | Segundo aliento — hechizo 158 (D-627) | 18 | 0,86 | Fantasy RPG warrior skill: a tired warrior takes one deep breath and exhales with resolve, soft warm shimmer |
| 567 | Muro de acero — hechizo 159 (D-627) | 37 | 0,52 | Fantasy RPG warrior skill: a heavy steel tower shield planted hard on stone, one solid metal clang with a short low ring |
| 568 | Pulso firme — hechizo 160 (D-627) | 25 | 0,50 | Fantasy RPG warrior skill: sword drawn slowly and steadily, clean steel ring |
| 569 | Vendaje de campaña — hechizo 161 (D-627) | 18 | 0,99 | Fantasy RPG warrior skill: cloth bandage torn and tightened quickly, small relieved breath |
| 570 | Precio de sangre — hechizo 162 (D-627) | 2 | 0,48 | Fantasy RPG warrior skill: one quick knife slice, two drops of blood falling, and a low menacing breath fading out |
| 571 | Sed de arena — hechizo 163 (D-627) | 17 | 0,81 | Fantasy RPG warrior skill: short roar of an arena crowd and a fist hitting flesh |
| 572 | Juego de piernas — hechizo 164 (D-627) | 2 | 0,68 | Fantasy RPG warrior skill: quick light footsteps shuffling on sand, two fast air whooshes |
| 573 | Golpe de arena — hechizo 165 (D-627) | 10 | 0,68 | Fantasy RPG warrior skill: a handful of sand thrown, gritty hiss through the air, then one dry punch impact |
| 574 | Hierbas del monte — hechizo 166 (D-627) | 18 | 0,72 | Fantasy RPG warrior skill: leaves crushed in the hand and pressed on skin, soft nature chime |
| 575 | Ojo de halcón — hechizo 167 (D-627) | 215 | 0,86 | Fantasy RPG warrior skill: hawk cry and a longbow string drawn slowly, held breath |
| 576 | Paso del zorro — hechizo 168 (D-627) | 2 | 0,46 | Fantasy RPG warrior skill: two quick steps over crunching dry leaves and a light air whoosh of a dodge |
| 577 | Voto del cruzado — hechizo 169 (D-627) | 8 | 0,50 | Fantasy RPG warrior skill: low solemn male vow, sword pommel struck on armor, faint holy choir |
| 578 | Égida de la fe — hechizo 170 (D-627) | 37 | 0,88 | Fantasy RPG warrior skill: bright holy shield forming, glassy shimmer over a soft bell |
| 579 | Plegaria de batalla — hechizo 171 (D-627) | 18 | 0,60 | Fantasy RPG warrior skill: whispered prayer in armor, warm healing glow, one soft church bell |
| 580 | Punto débil — hechizo 172 (D-627) | 135 | 0,44 | Fantasy RPG assassin skill: a thin dagger slides out of its leather sheath with a soft metallic scrape, then one deep heartbeat |
| 581 | Paso de sombra — hechizo 173 (D-627) | 2 | 0,55 | Fantasy RPG warrior skill: dark airy whoosh, cloak in the wind, faint whisper |
| 582 | Filo hambriento — hechizo 174 (D-627) | 85 | 0,60 | Fantasy RPG warrior skill: blade slicing with a wet dark draining hiss |
| 583 | Ensañarse — hechizo 175 (D-627) | 103 | 0,66 | Fantasy RPG warrior skill: three very fast dagger stabs and agitated breathing |
| 584 | Escurrirse — hechizo 176 (D-627) | 76 | 0,55 | Fantasy RPG thief skill: fast light sneaking steps on gravel with a cloth cloak swish slipping past |
| 585 | Remiendo apurado — hechizo 177 (D-627) | 46 | 0,73 | Fantasy RPG thief skill: a cork pops out of a small glass bottle, then two quick gulps |

### Las habilidades de las clases guerreras (D-627, P-292)

Los 22 de arriba (564 a 585) salen de `server-rs/tools/sonidos/plan_p292.json`: `generar_p257.py CARPETA plan_p292.json` y después
`nivelar.py plan_p292.json`. Son secundarios: suenan en medio de una pelea y al lado del golpe, así que duran entre 0,4 y 1 s y quedan por debajo de los
hechizos.

- `generar.py` empareja el volumen medio (-15 dB), pero los agudos y los golpes secos se sentían más fuertes igual: el halcón y la campana de la Plegaria
  quedaban 5 dB arriba de un hechizo.
- `nivelar.py` mide los 100 ms más fuertes con ponderación A, que es como oye una persona. Los de las Metamorfosis y los demás de D-597 dan entre -11 y -20,
  con -14 en el medio; éstos quedan en -16 o menos. También les corta la cola que no se oye. Nunca sube ninguno y se puede volver a correr.
- Siete se generaron de nuevo porque salían cortados, muy graves o casi mudos (567, 570, 573, 576, 580, 584 y 585). El plan tiene el pedido que quedó.
- Control: `nivelar.py plan_p292.json --revisar` y `ao-server/tests/sonidos_unicos.rs`.

### El Cofre de Pociones (D-641, P-317)

| Número | Para qué | Respaldo | Segundos | Pedido |
|---|---|---|---|---|
| 586 | Aparece un cofre (sólo lo oye quien lo encontró) | 46 | 0,36 | Fantasy RPG game sound: a small wooden chest drops on the ground with one soft thud, glass potion bottles clink inside |
| 587 | Se abre un cofre | 46 | 0,42 | Fantasy RPG game sound: small wooden chest lid creaks open quickly, then several small glass bottles clink gently |

Salen de `server-rs/tools/sonidos/plan_p317.json`, con los mismos pasos que los de P-292.

### El Cofre de Reliquias (D-644, P-319)

| Número | Para qué | Respaldo | Segundos | Pedido |
|---|---|---|---|---|
| 588 | Aparece un cofre (sólo lo oye quien lo encontró) | 46 | 1 | Fantasy RPG game sound: a wooden treasure chest with iron bands lands on stone with a crisp clack, then two bright magical bell chimes |
| 589 | Se abre un cofre | 46 | 1,58 | Fantasy RPG game sound: an old golden lock clicks and turns, a heavy chest lid opens, then a short warm magical glow swells and a blade rings softly |

Salen de `server-rs/tools/sonidos/plan_p319.json`.
