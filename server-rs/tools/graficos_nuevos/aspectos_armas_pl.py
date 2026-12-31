"""P-254 (D-596): un aspecto para cada arma del juego. Acá está la lista y los pedidos a PixelLab; los gráficos los arma `aspectos_armas.py`.

    python3 aspectos_armas_pl.py [0 1 2 ...]

Cada hoja son 64 íconos (10 generaciones): 16 armas, 4 dibujos de cada una para elegir. El aspecto sigue siendo esa arma: mantiene su forma,
así los demás ven qué llevás.
"""
import os
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
from PIL import Image

import rediseno as R
from cuervo_pl import con_estilo
from faccion_pl import grilla

SAL = os.path.join(AQUI, 'pixellab', 'aspectos_armas')
CAB = ('Legendary medieval fantasy RPG weapon icons. One single weapon per icon, big, very detailed. Always diagonal: handle bottom left, point or '
       'head top right. 8 icons per row: 4 of one weapon, 4 of another.\n')
# (tipo, objetos que lo usan: el arma y sus "+1", nombre, color del brillo, pedido)
ARMAS = [
    ('espada', (2,), 'Espada Larga del Heraldo', '7FB4FF', 'slim knightly long sword, bright steel blade with a blue center line, silver winged crossguard, blue grip'),
    ('espada', (164, 743), 'Espada Corta del Centinela', 'FFD070', 'short broad sword, polished steel with a golden center line, round golden guard, green grip'),
    ('espada', (19,), 'Mandoble del Coloso', 'C8D8FF', 'huge two handed greatsword, very wide pale steel blade with carved runes, long dark grip, spiked guard'),
    ('espada', (125,), 'Sable del Corsario', 'FF9040', 'curved pirate sabre, engraved steel, big golden basket hilt, orange tassel'),
    ('espada', (123,), 'Espada Vikinga de Odín', '80E0FF', 'viking sword, broad blade with glowing pale blue runes, bronze lobed pommel, short bronze guard'),
    ('espada', (399,), 'Cimitarra del Sultán', 'FFC840', 'wide curved scimitar, golden inlays on the blade, golden hilt with turquoise jewels'),
    ('espada', (748,), 'Kodachi de la Luna', 'B0A0FF', 'short curved japanese sword, pale violet steel, silver crescent moon guard, black wrapped grip'),
    ('espada', (124,), 'Katana del Loto', 'FF70B0', 'long slim curved katana, pink glowing edge, round golden lotus guard, crimson wrapped grip'),
    ('espada', (1665,), 'Espada Bastarda del Lobo', 'A8C8E8', 'bastard sword, dark grey steel, silver wolf head guard, grey fur on the grip'),
    ('espada', (569,), 'Spatha del Centurión', 'FF5040', 'roman straight sword, bright steel, golden eagle guard, red grip with a red tassel'),
    ('espada', (1666,), 'Mandoble de Acero del Verdugo', 'FF4040', 'executioner greatsword with a wide blade and flat tip, dark steel with a red engraving, black grip'),
    ('espada', (403,), 'Espada de Plata de la Luz', 'F4F8FF', 'shining silver sword, white glowing blade, angel wing crossguard, white grip'),
    ('espada', (744, 747), 'Espada de Lazurt del Océano', '3070FF', 'deep blue lapis crystal sword, wave shaped edges, golden sea shell guard'),
    ('espada', (1785,), 'Espada Silvestre del Bosque Viejo', '70E050', 'sword with a green leaf shaped blade, hilt made of twisted roots with small leaves'),
    ('espada', (904,), 'Sica de Fuego del Volcán', 'FF6020', 'curved sword made of black rock with bright orange lava cracks and flames on the edge'),
    ('espada', (906,), 'Sica de Lazurt de la Tormenta', '50B0FF', 'curved blue sword shaped like a lightning bolt, electric sparks, silver guard'),
    ('espada', (402,), 'Espada Matadragones del Dragón Rojo', 'FF5020', 'huge sword coming out of the open mouth of a red dragon head guard, orange hot blade, scaled grip'),
    ('espada', (984,), 'Espada de Tierra de la Montaña', 'D0A050', 'sword carved in brown rock with glowing amber cracks, golden guard'),
    ('espada', (1192,), 'Espada de Aire del Huracán', 'D0F0FF', 'translucent white sword made of swirling wind, silver spiral guard, pale blue light'),
    ('espada', (398,), 'Sica de la Víbora', '90FF50', 'curved sword dripping green venom, green snake coiled around the hilt'),
    ('espada', (905,), 'Espada de Hielo del Invierno', '90E8FF', 'sword made of jagged light blue ice crystals, frost, silver snowflake guard'),
    ('espada', (978,), 'Espada Abismal del Juramento Negro', 'FF3050', 'black spiked sword with a glowing red core, demon horn guard, red gem'),
    ('espada', (979,), 'Espada Imperial del Emperador', 'FFE080', 'royal sword, bright steel blade with golden engraving, golden lion guard, blue gem, blue grip'),
    ('espada', (1095,), 'Espada Argentum de los Fundadores', '60D0FF', 'long thin silver sword, cross shaped guard made of cyan crystals, glowing cyan line on the blade'),
    ('espada', (1257,), 'Espada Saramiana del Sol', 'FFE040', 'golden sword with a wavy flame shaped yellow blade, sun shaped guard'),
    ('espada', (1972,), 'Alfanje del Comandante', 'FF9030', 'wide heavy falchion, bright steel, bronze guard, long orange cloth banner tied to the hilt'),
    ('espada', (1808,), 'Espada Celestial del Serafín', 'FFF0B0', 'ivory and gold holy sword, guard made of six white feathered wings, soft golden light'),
    ('espada', (1259,), 'Espada de Oro del Rey Midas', 'FFC020', 'solid gold sword covered in engravings, crown shaped guard, red and green jewels'),
    ('espada', (1766,), 'Espada Glacial de la Aurora', '70FFE0', 'long ice sword with northern lights inside the blade, green cyan and violet, frozen guard'),
    ('espada', (668,), 'Harbinger Kin del Apocalipsis', 'FF4010', 'demonic burning greatsword, blade of red and yellow fire, black skull guard with horns'),
    ('espada', (1818,), 'Espada Abisal del Leviatán', '30E0C0', 'dark teal sword shaped like a sea serpent, glowing turquoise eyes and edge, tentacle guard'),
    ('espada', (1988,), 'Espada Astral del Cometa', 'A080FF', 'night blue sword full of tiny stars, violet comet trail along the blade, golden star guard'),
    ('hacha', (126,), 'Alabarda de la Guardia Real', '6090FF', 'long halberd, bright axe head with golden border and a spike on top, long dark pole, blue tassel'),
    ('hacha', (159,), 'Hacha Bárbara del Oso', 'FFB060', 'barbarian axe, rough big blade with a bear claw mark, brown fur and bear teeth on the handle'),
    ('hacha', (129, 1080), 'Hacha de Dos Filos del Minotauro', 'FF7030', 'double bladed axe with two bull horns and a bronze bull head in the middle, red leather handle'),
    ('hacha', (2052,), 'Alabarda de Acero del Torneo', 'FFE070', 'long halberd with a polished steel axe head, golden sun engraved, red and yellow striped pole'),
    ('hacha', (1094,), 'Hacha Orca del Caudillo', '80FF40', 'orc axe, jagged dark iron blade with green glowing paint, small skull, bone spikes'),
    ('hacha', (1245,), 'Hacha de Plata Ligera de la Brisa', 'C0F0FF', 'light slim silver axe, blade shaped like a bird wing, thin white handle, pale blue ribbon'),
    ('hacha', (1243,), 'Hacha de Plata de la Luna Llena', 'E0E8FF', 'silver axe with a big crescent moon blade, round moonstone in the middle, dark blue handle'),
    ('hacha', (1246, 1247), 'Hacha de Piedra del Gólem', '60E0FF', 'heavy axe carved in grey stone with glowing cyan runes, stone handle'),
    ('hacha', (1667,), 'Hacha de Batalla del Berserker', 'FF3030', 'brutal battle axe, red painted steel blade with notches, chains around a black handle'),
    ('hacha', (1244,), 'Hacha Saramiana del Mediodía', 'FFD840', 'golden axe with a blade shaped like a radiant sun, yellow light, white handle'),
    ('hacha', (2054,), 'Alabarda del Dragón Negro', 'C050FF', 'black halberd, axe head shaped like a dragon wing with a purple glowing edge, black pole'),
    ('hacha', (1668,), 'Gran Hacha del Trueno', '70B0FF', 'giant double axe with electric blue lightning on the blades, dark steel, blue crystal'),
    ('hacha', (1901,), 'Hacha Rompegigantes del Titán', 'FFA030', 'massive bronze axe with an enormous blade, titan face engraved, thick handle with golden rings'),
    ('hacha', (2056,), 'Alabarda Infernal del Cancerbero', 'FF4018', 'hellish halberd, black axe head with three dog fangs and lava cracks, flames, dark red pole'),
    ('maza', (1663,), 'Maza de Hierro del Penitente', 'B080FF', 'flanged iron mace with violet enamel, violet cloth and a small chain on the handle'),
    ('maza', (401,), 'Martillo de Piedra de las Runas', '50D0FF', 'war hammer with a square grey stone head and bright blue glowing runes, wooden handle'),
    ('maza', (1664,), 'Maza Pesada del Erizo', 'FF6060', 'morning star mace, big round steel ball with long red tipped spikes, black handle'),
    ('maza', (1144, 1148), 'Martillo de Guerra del Enano', 'FFA840', 'dwarven war hammer, big square steel head with golden knotwork, orange gem, short thick handle'),
    ('maza', (1691,), 'Maza Sagrada del Alba', 'FFF0A0', 'holy mace, white and gold head shaped like a sunrise, glowing yellow light, white handle'),
    ('maza', (1692,), 'Martillo del Juez Supremo', 'FFE890', 'giant holy hammer, white marble head with golden scales of justice, golden wings, golden handle'),
    ('lanza', (9,), 'Horquilla de la Cosecha', 'FFC850', 'long pitchfork with three golden prongs, wheat ears and a red ribbon tied under them, wooden pole'),
    ('lanza', (656, 742), 'Lanza del Hoplita', 'FF8040', 'long greek spear, bronze leaf point, red horsehair tassel under the point, dark wooden pole'),
    ('lanza', (2050,), 'Partesana de la Corte', '70A0FF', 'long partisan polearm, wide steel point with two side wings engraved in gold, blue velvet and golden tassels'),
    ('lanza', (2051,), 'Tridente de Poseidón', '30D0FF', 'long trident with three glowing sea blue prongs, coral and pearls, golden pole'),
    ('lanza', (2053,), 'Lanza de Caballería del Paladín', 'F0F0FF', 'long white and gold spiral tournament lance, round golden hand guard, small white banner'),
    ('lanza', (2055,), 'Lanza del Vigía del Halcón', 'FFD060', 'long spear, silver point held by golden falcon wings, brown feathers, dark green pole'),
    ('lanza', (2057,), 'Lanza Astral del Eclipse', 'B070FF', 'long violet spear, point made of a black sun with a bright violet ring, stars, dark blue pole'),
    ('daga', (15, 165, 365, 366, 367, 746), 'Daga de la Rosa', 'FF5080', 'short dagger, thin bright blade, guard shaped like a red rose, green thorn grip'),
    ('daga', (994,), 'Daga de Corsario del Kraken', '40E0D0', 'curved pirate dagger, turquoise tentacles around the hilt, golden skull pommel'),
    ('daga', (1669,), 'Daga de Bronce del Escarabajo', '50E0A0', 'egyptian bronze dagger, green scarab with open wings as guard, golden blade'),
    ('daga', (1670,), 'Daga Afilada del Colibrí', '60FFA0', 'very thin sharp dagger like a hummingbird beak, emerald green feather guard'),
    ('daga', (1671,), 'Daga Templada de la Fragua', 'FF7828', 'dagger with a red hot blade fresh from the forge, embers, black iron guard'),
    ('daga', (1672,), 'Puñal del Cazador del Ciervo', 'C8E070', 'hunting knife, wide steel blade, handle and guard made of deer antlers, green cord'),
    ('daga', (559,), 'Daga de Plata del Búho', 'D8E4FF', 'silver dagger, guard shaped like an owl with spread wings, two yellow eyes, blue grip'),
    ('daga', (1261, 1689), 'Daga Ígnea de la Salamandra', 'FF6418', 'burning dagger, flame blade, orange salamander coiled around the grip'),
    ('daga', (1902,), 'Daga Exorcista del Rosario', 'FFF080', 'holy dagger shaped like a golden cross, white glowing blade, small rosary beads hanging'),
    ('daga', (1673,), 'Daga Dentada del Tiburón', '60C0FF', 'dagger with a serrated blade made of shark teeth, blue grey shark head guard'),
    ('daga', (1607,), 'Daga de Acero del Duelista', 'B8D0FF', 'elegant parrying dagger, narrow bright blade, silver swept basket guard, blue ribbon'),
    ('daga', (1674,), 'Estilete de la Viuda Negra', 'C040E0', 'needle stiletto, black spider guard with a purple mark, purple poison on the thin blade'),
    ('daga', (1608,), 'Daga Curva del Escorpión', 'FFB020', 'strongly curved dagger shaped like a golden scorpion tail with a sting, amber gem'),
    ('daga', (1690,), 'Daga de Mithril del Elfo', '90FFE0', 'elven mithril dagger, pale mint shining leaf blade, silver vine guard'),
    ('daga', (1962,), 'Daga Imperial del León', 'FFD860', 'royal dagger, wide bright blade, golden lion head guard with a mane, blue grip'),
    ('daga', (1967,), 'Kris Abismal de la Serpiente Roja', 'FF3048', 'wavy kris dagger, black blade with a red glowing edge, red snake head guard'),
    ('daga', (1975,), 'Puñal del Emboscado', 'FF9838', 'wide combat knife, dark blade with an orange edge, orange scarf tied to a leather handle'),
    ('daga', (1811,), 'Daga Celestial de la Pluma', 'FFF8D0', 'holy dagger with a blade shaped like a white feather, golden halo guard'),
    ('daga', (740,), 'Daga Infernal del Diablo', 'FF3818', 'red devil dagger, burning red blade, guard with two devil horns and bat wings'),
    ('daga', (1821,), 'Daga Abisal de la Medusa', '30FFC0', 'dark teal dagger, glowing jellyfish guard with small tentacles, translucent turquoise blade'),
    ('daga', (1991,), 'Daga Astral de la Estrella Fugaz', '90A0FF', 'night blue dagger, blade like a shooting star with a bright white tip, golden star guard'),
    ('baculo', (1251,), 'Báculo Óseo del Cráneo', 'D0FF90', 'long staff made of bones with a skull on top, green glowing eyes'),
    ('baculo', (1675,), 'Báculo de Avellano de la Luciérnaga', 'F0FF70', 'long light wooden staff, top curled around a small glass lantern full of yellow fireflies'),
    ('baculo', (400,), 'Báculo Arcano del Ojo', 'C070FF', 'long curled purple staff, big magic eye floating inside the spiral top'),
    ('baculo', (1676,), 'Báculo de Fresno del Mochuelo', 'FFC880', 'long pale wooden staff with a small brown owl carved on top, orange gem eyes, feathers'),
    ('baculo', (1248,), 'Báculo de Aquâlin de la Sirena', '40C0FF', 'long blue staff, mermaid tail top holding a big water drop, pearls'),
    ('baculo', (1677,), 'Báculo de Sauce de la Mariposa', 'F0C0FF', 'long white wooden staff, big glowing pink and violet butterfly on top'),
    ('baculo', (1252,), 'Báculo de Larzüll del Gran Mago', '4060FF', 'long twisted golden staff, huge sapphire orb held by silver claws, blue light'),
    ('baculo', (1678,), 'Báculo de Ónix de la Sombra', '9068E0', 'long black onyx staff, dark orb with violet smoke held by thin black claws'),
    ('baculo', (1609,), 'Báculo de Roble del Druida', '70D040', 'long thick oak staff, green leaves and acorns, glowing green crystal inside the branches'),
    ('baculo', (1786,), 'Báculo Silvestre de la Primavera', 'FF90C0', 'long living branch staff covered with pink cherry blossoms, petals'),
    ('baculo', (1679,), 'Báculo de Ámbar de la Abeja', 'FFB820', 'long staff with a golden honeycomb top holding glowing amber, small bee, honey'),
    ('baculo', (710,), 'Báculo del Deseo del Genio', 'FFD040', 'long golden staff, magic oil lamp on top with blue smoke, red jewels'),
    ('baculo', (1181,), 'Báculo de Hechicero de la Hoguera', 'FF5830', 'long dark wooden staff, iron brazier on top with a big burning fire'),
    ('baculo', (1610,), 'Báculo Rúnico de los Ancestros', '60FFD0', 'long grey stone totem staff with glowing mint green runes and a carved face on top'),
    ('baculo', (1900,), 'Báculo Exorcista de la Catedral', 'FFF0B0', 'long golden staff with a big ornate cross and stained glass window colors on top'),
    ('baculo', (1147,), 'Báculo de Garveloth de la Llama Eterna', 'FF7020', 'long bronze staff, two dragon claws holding an eternal orange flame sphere'),
    ('baculo', (1680,), 'Báculo de Ébano de la Pantera', 'B060FF', 'long black staff with a black panther head on top, glowing purple eyes, golden collar'),
    ('baculo', (1797,), 'Báculo Volcánico del Magma', 'FF4810', 'long black rock staff, top like an erupting volcano with lava dripping'),
    ('baculo', (1249,), 'Báculo del Orden del Sol Invicto', 'FFE060', 'long silver staff, big radiant golden sun with a blue gem in the center'),
    ('baculo', (1250,), 'Báculo de la Calamidad', 'FF2840', 'long black staff, horned demon skull on top with red glowing eyes and red smoke'),
    ('baculo', (1611,), 'Báculo de Cristal del Prisma', 'C0F0FF', 'long transparent crystal staff, big diamond on top with rainbow reflections'),
    ('baculo', (1693,), 'Báculo de Runas del Oráculo', '50A0FF', 'long dark blue staff, blue crystal ball with golden rings orbiting around it'),
    ('baculo', (1974,), 'Cayado de la Milicia del Farol', 'FFA838', 'long shepherd crook staff, bright orange iron lantern hanging from the hook, orange cloth'),
    ('baculo', (1809,), 'Báculo Celestial del Querubín', 'FFF4C0', 'long ivory staff, white feathered wings and a golden halo on top, soft light'),
    ('baculo', (1774,), 'Báculo Glacial del Copo de Nieve', 'A0ECFF', 'long ice staff, giant glowing snowflake crystal on top, frost'),
    ('baculo', (1819,), 'Báculo Abisal del Pulpo', '28E8B8', 'long dark teal staff, octopus on top holding a glowing turquoise pearl with its tentacles'),
    ('baculo', (1989,), 'Báculo Astral de la Galaxia', 'B080FF', 'long night blue staff, spiral violet galaxy with stars on top, golden rings'),
    ('arco', (479,), 'Arco Compuesto del Halconero', 'FFC060', 'wooden bow with its string, limbs shaped like falcon wings, brown feathers, golden grip'),
    ('arco', (749,), 'Ballesta del Tirador Real', '70A0FF', 'crossbow, polished dark wood with golden trims, steel limbs, blue gem'),
    ('arco', (1681,), 'Arco de Tejo del Trébol', '60E060', 'green wooden bow with its string, four leaf clovers and small vines, golden grip'),
    ('arco', (709,), 'Arco Reforzado del Jabalí', 'E09050', 'thick wooden bow with its string, reinforced with iron plates and boar tusks at the tips'),
    ('arco', (1682,), 'Arco Recurvo del Jinete', 'FF8050', 'short recurve horse bow with its string, red and gold painted limbs, horsehair tassel'),
    ('arco', (478,), 'Arco de Cazador del Zorro', 'FF8830', 'hunting bow with its string, orange limbs ending in white fox tails, leather grip'),
    ('arco', (1683,), 'Ballesta Pesada del Asedio', 'FFB050', 'huge heavy crossbow, thick iron limbs, bronze gears, loaded with a big bolt'),
    ('arco', (899,), 'Arco Élfico de la Reina', '90FFB0', 'elegant elven bow with a glowing string, silver and green curved limbs with leaves, emerald'),
    ('arco', (1684,), 'Arco de Batalla del Lobo Gris', 'B0D0F0', 'war bow with its string, grey steel limbs with silver wolf heads at the tips, fur grip'),
    ('arco', (1787,), 'Arco Silvestre de las Enredaderas', '78F048', 'bow made of twisted green vines with thorns and small red flowers, glowing green string'),
    ('arco', (1612,), 'Arco Largo del Viento Norte', 'B0F0FF', 'very long white bow with its string, swirling pale blue wind carved on the limbs'),
    ('arco', (1798,), 'Arco Volcánico de la Erupción', 'FF5818', 'bow of black rock with orange lava cracks, string made of fire'),
    ('arco', (1685,), 'Arco de Fresno Negro de la Noche', '8070F0', 'long black bow with its string, dark violet limbs with small silver stars, crescent moon grip'),
    ('arco', (564,), 'Arco Abismal del Murciélago', 'FF3050', 'black bow with its string, limbs shaped like open bat wings, red gem in the middle'),
    ('arco', (655,), 'Arco Imperial del Águila', 'FFE070', 'golden bow with its string, limbs shaped like open eagle wings, blue gem in the middle'),
    ('arco', (1973,), 'Arco del Montaraz del Rastreador', 'FFA040', 'ranger bow with its string, dark wood with orange cloth wraps, bronze tips, feathers'),
    ('arco', (1810,), 'Arco Celestial del Arpa', 'FFF0B8', 'ivory and gold holy bow shaped like a harp with several thin glowing strings, small white wings'),
    ('arco', (1775,), 'Arco Glacial de la Ventisca', '88E4FF', 'bow made of sharp blue ice crystals, frozen glowing string, snow'),
    ('arco', (666,), 'Arco Cazademonios de la Cruz de Plata', 'E8F0FF', 'holy silver bow with its string, silver cross in the middle, white light, black leather grip'),
    ('arco', (1820,), 'Arco Abisal de la Anguila', '30F0D0', 'dark teal bow made of an electric eel, turquoise lightning as string'),
    ('arco', (1990,), 'Arco Astral de la Constelación', 'A890FF', 'night blue bow with bright stars joined by thin golden lines, violet glowing string'),
    # Desde acá, en la hoja `otra2`: 8 dibujos de cada una.
    ('arco', (989,), 'Arco Simple del Pastor', 'FFE0A0', ''),
    ('arco', (1001,), 'Arco Simple Reforzado del Montaraz', '80D080', ''),
    ('arco', (1613,), 'Arco de Guerra del Estandarte', 'FF5040', ''),
    ('baculo', (1694,), 'Báculo del Archimago de las Runas', 'C890FF', ''),
    ('daga', (671, 751), 'Daga Arrojadiza de la Golondrina', '80C0FF', ''),
    ('daga', (720,), 'Shuriken del Loto', 'FF80C0', ''),
    ('lanza', (741,), 'Jabalina del Cóndor', 'FFB070', ''),
]
POR_HOJA = 16
# Lo que dice la tienda de cada uno.
TEXTOS = """\
Acero claro con una línea azul y guarda de alas.
Hoja ancha con una línea dorada y empuñadura verde.
Una hoja enorme y pálida, con runas talladas.
Acero grabado, cazoleta dorada y una borla naranja.
Runas celestes que se encienden sobre la hoja.
Hoja ancha con incrustaciones de oro y turquesas.
Acero violeta y una guarda en forma de luna.
Filo rosado, guarda dorada de loto y empuñadura carmesí.
Acero oscuro y una cabeza de lobo en la guarda.
Guarda dorada de águila y una borla roja.
Punta chata, acero negro y grabados en rojo.
Plata que alumbra, con dos alas en la guarda.
Lapislázuli con filo de olas y un caracol de oro.
La hoja es una hoja, y la guarda, raíces.
Roca negra con grietas de lava.
Un rayo hecho espada.
Sale de la boca de un dragón rojo.
Roca con vetas de ámbar.
Viento que da vueltas alrededor del filo.
Una víbora enroscada y el filo con veneno.
Cristales de hielo y un copo en la guarda.
Negra, con púas y el corazón al rojo.
Acero grabado en oro y un león en la guarda.
Fina, larga y con la cruz de cristal celeste.
Una llama amarilla que sale del sol.
Hoja pesada y un estandarte naranja atado.
Marfil, oro y seis alas blancas.
Oro macizo y piedras preciosas.
Hielo con las luces del norte adentro.
Una hoja de fuego sobre una calavera con cuernos.
Una serpiente del fondo del mar.
Un pedazo de noche con la cola de un cometa.
Filo con borde dorado y una borla azul.
Marcas de garra, piel y colmillos de oso.
Dos filos y la cabeza de un toro de bronce.
Un sol grabado y el asta a rayas.
Hierro mellado, huesos y una calavera.
Liviana y blanca, con forma de ala.
Dos medialunas y una piedra lunar.
Piedra gris con runas celestes.
Acero pintado de rojo y cadenas en el mango.
Un sol de oro grabado en el filo.
El filo es un ala de dragón con borde violeta.
Dos filos cruzados por relámpagos.
Bronce tallado: hacen falta dos manos y ganas.
Negra, con colmillos y envuelta en llamas.
Hierro con esmalte violeta y una cinta.
Un bloque de piedra con runas que alumbran.
Una bola de acero con púas rojas.
Nudos de oro sobre acero y una gema roja.
Blanca y dorada, con un amanecer en la punta.
Mármol, oro y alas.
Tres puntas de oro, espigas y una cinta roja.
Punta de bronce y crin roja.
Punta con alas de oro y terciopelo azul.
Tres puntas de agua, corales y asta de oro.
Lanza de torneo, blanca y dorada, con su banderín.
La punta entre dos alas de halcón.
Un sol negro con un anillo violeta.
Una rosa roja en la guarda y espinas en el mango.
Tentáculos turquesas alrededor de la mano.
Hoja dorada y un escarabajo verde.
Fina como un pico, con plumas esmeralda.
Recién salida del fuego, todavía al rojo.
La guarda es una cornamenta.
Un búho con las alas abiertas.
Una salamandra naranja enroscada en la llama.
Una cruz de oro con su rosario.
Filo de dientes de tiburón.
Hoja angosta, cazoleta de plata y cinta azul.
Una araña negra y la punta con veneno.
La cola de un escorpión de oro.
Mithril verde claro, con guarda de enredadera.
Un león de oro en la guarda.
Hoja ondulada con filo rojo y cabeza de serpiente.
Hoja oscura con filo naranja y un pañuelo.
Una pluma blanca con su aureola.
Roja, con alas y cuernos de diablo.
Una medusa que alumbra en la guarda.
Azul noche, con una estrella en la punta.
Huesos y una calavera con ojos verdes.
Un farol lleno de luciérnagas.
Un ojo que mira desde la espiral.
Un mochuelo tallado en la punta.
Una cola de sirena que sostiene una gota.
Una mariposa violeta posada en la punta.
Un zafiro enorme sobre oro trenzado.
Humo violeta alrededor de una esfera negra.
Hojas, bellotas y un cristal verde entre las ramas.
Una rama en flor, con pétalos rosados.
Un panal que gotea miel.
Una lámpara mágica que echa humo azul.
Un brasero siempre encendido.
Piedra gris con runas verdes y una cara tallada.
Una cruz de oro con vidrios de colores.
Dos garras que sostienen una llama.
Una pantera negra de ojos violetas.
Un volcán en erupción en la punta.
Un sol de oro con una gema azul.
Una calavera con cuernos que echa humo.
Un diamante que parte la luz en colores.
Una esfera azul con anillos de oro.
Un farol y un pañuelo naranjas.
Alas blancas y una aureola.
Un copo de nieve gigante.
Un pulpo que abraza una perla.
Una galaxia que da vueltas en la punta.
Una cabeza de halcón y plumas colgando.
Madera lustrada, oro y una gema azul.
Tréboles de cuatro hojas y enredaderas.
Placas de hierro y colmillos de jabalí.
Palas rojas y doradas, para tirar a caballo.
Naranja y con las puntas blancas, como un zorro.
Hierro grueso y engranajes de bronce.
Plata y verde, con una esmeralda.
Acero gris con cabezas de lobo en las puntas.
Enredaderas con espinas y flores rojas.
Blanco y largo, tallado con viento.
Roca con lava y la cuerda de fuego.
Violeta oscuro con estrellas de plata.
Dos alas de murciélago abiertas.
Dos alas de águila, de oro.
Madera oscura, bronce y plumas.
Marfil, oro y alitas en las puntas.
Cristales de hielo con filo.
Plata bendecida.
Una anguila del fondo del mar.
Estrellas unidas por hilos de oro.
Madera clara, lana en la empuñadura y una campanita.
Madera verde con tiras de cuero y hojas.
Negro y rojo, con bandas de oro y cintas de guerra.
Blanco y oro, con un cristal violeta entre runas.
Acero azul, cola de golondrina y una cinta blanca.
Una estrella de acero con una flor de loto.
Plumas de cóndor y una cinta roja.""".split('\n')
# Los que no se parecían a su arma, pedidos de nuevo con ocho dibujos de cada uno (hoja "otra").
OTRA = {
    107: 'wooden hunting bow with its string, a carved falcon head at the top tip, brown and white feathers hanging from the limbs, golden grip',
    110: 'thick curved wooden bow with its string, limbs reinforced with iron plates, a white boar tusk at each tip',
    123: 'holy ivory and gold bow with one glowing string, thin curved limbs, a small white feathered wing at each tip',
    41: 'golden battle axe, wide curved golden axe blade engraved with a radiant sun, white handle, yellow light',
    91: 'very long thin golden wizard staff, small magic oil lamp with blue smoke on top, red jewels',
    126: 'curved dark teal bow made of a sea eel body, smooth limbs, straight glowing turquoise string',
    93: 'very long thin grey stone wizard staff, glowing mint green runes along the shaft, small carved totem face on top',
    97: 'very long thin black rock wizard staff, small erupting volcano with orange lava on top',
}

OTRA2 = {
    128: 'simple light wooden bow with its string, white wool wrapped grip, one small golden bell',
    129: 'green painted wooden bow with its string, brown leather bands along the limbs, small green leaves',
    130: 'big war bow with its string, black and red limbs with golden bands, small red war ribbons at the tips',
    131: 'very long thin white and gold wizard staff, big violet crystal with small glowing runes around it on top',
    132: 'small throwing knife, narrow blue steel blade, handle shaped like a swallow tail, white ribbon',
    133: 'one ninja shuriken, four pointed dark steel throwing star with a glowing pink lotus flower in the center',
    134: 'very long thin throwing javelin, sharp steel point, black and white condor feathers at the tail, red wrapped grip',
    -1: 'one ninja kunai knife with a black steel leaf shaped blade, ring at the end of the handle, pink ribbon',
}
OTRAS = {'otra': (OTRA, 77), 'otra2': (OTRA2, 78)}


def hoja(h, _hechas={}):
    if h not in _hechas:
        _hechas[h] = Image.open(os.path.join(SAL, f'{h}.png')).convert('RGBA')
    return _hechas[h]


def guardar(h, d, semilla):
    ims = con_estilo([R.img(g) for g in (24545, 24481, 24631, 24090)], d, '32x32 pixel art RPG inventory icons, dark one pixel outline, crisp '
                     'shading, vivid colors, no background', semilla)
    grilla(ims[:64]).save(os.path.join(SAL, f'{h}.png'))


def main():
    os.makedirs(SAL, exist_ok=True)
    for h in [x if x in OTRAS else int(x) for x in sys.argv[1:]] or [*range(min(OTRA2, key=lambda k: k if k > 0 else 999) // POR_HOJA), *OTRAS]:
        if h in OTRAS:
            filas, semilla = OTRAS[h]
            d = CAB.split(' 8 icons per row')[0] + '\n' + '\n'.join(f'Row {k + 1} (8 icons): {x}.' for k, x in enumerate(filas.values()))
            guardar(h, d, semilla)
            continue
        v = ARMAS[h * POR_HOJA:(h + 1) * POR_HOJA]
        d = CAB + '\n'.join(f'Row {k // 2 + 1} {"left" if k % 2 == 0 else "right"}: {x[4]}.' for k, x in enumerate(v))
        guardar(h, d, 40 + h)
        print(h, 'listo', len(v), flush=True)


if __name__ == '__main__':
    main()
