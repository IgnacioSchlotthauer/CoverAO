"""P-246 (D-598): la ropa nueva cuyo ícono era un muñeco en pose o no se entendía, pedida de nuevo a PixelLab de frente y vacía, como la clásica.

    python3 emparejar_pl.py [0 1 2]

Cada hoja son 64 íconos (10 generaciones): 16 ropas, 4 dibujos de cada una para elegir. Los pone `emparejar.py`.
"""
import os
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)

import rediseno as R
from cuervo_pl import con_estilo
from faccion_pl import grilla

SAL = os.path.join(AQUI, 'pixellab', 'emparejar')
CAB = ('Medieval fantasy RPG clothing icons. One single empty garment or armor per icon, big, seen exactly from the front, symmetrical, standing '
       'upright. No person, no head, no face, no hands, no weapon. 8 icons per row, 4 icons of the same garment side by side.\n')
# objeto: descripción. Los "(Bajos)" son la misma ropa para enanos y gnomos: más ancha y corta.
ROPA = {
    1761: 'short wide hardened brown leather cuirass with sleeves, short trousers and dark boots',
    1630: 'short wide dark brown leather armor reinforced with iron studs and a belt, trousers',
    1698: 'short wide wyvern hide armor, green brown scales and orange leather straps, trousers',
    1620: 'short wide shirt of grey iron scales with a brown belt and dark trousers',
    1763: 'short wide infernal wizard robe, black cloth with orange flames embroidered on the hem',
    1640: 'short wide pale silver blue silk robe with a small crescent moon on the chest',
    1623: 'full plate armor of dark blued steel with big shoulder plates and blue cloth',
    1631: 'dark plum colored thief outfit, long sleeves, red sash, trousers and boots',
    1632: 'short wide dark plum colored thief outfit with hood down, red sash and trousers',
    1633: 'stalker outfit, grey shoulder cape over a dark red tunic, brown trousers',
    1629: 'brown leather armor reinforced with grey iron plates on chest and shoulders, trousers',
    1603: 'dark brown leather armor covered with round steel studs, trousers and boots',
    1697: 'wyvern hide armor, olive green scales with orange brown leather straps, trousers',
    1139: 'basilisk skin armor, yellow green reptile scales with dark leather and bronze buckles, trousers',
    1695: 'long cuirass of dark brown serpent scales with a bronze collar and belt',
    1643: 'long white sage robe with wide sleeves and a dark red trim',
    1705: 'long white and grey archmage robe with golden trim and a golden sun on the chest',
    1706: 'short wide turquoise and purple archmage robe with golden trim and small golden stars',
    1703: 'long grey sorcerer robe with wide sleeves and a small red rune on the chest',
    1801: 'long white silk robe with a golden sun embroidered on the chest and golden trim',
    1762: 'short wide white ceremonial robe with a crimson sash and golden trim',
    1621: 'iron breastplate with shoulder plates, plain grey steel, over a dark tunic and trousers',
    1588: 'orange and brown militia uniform, padded tunic with a leather belt, trousers and boots',
    1599: 'orange leather assassin armor with a white scarf, dark trousers and boots',
    1601: 'orange and black elite assassin armor with golden buckles and trousers',
    1506: 'dark red leather assassin armor of the chaos, black trousers and boots',
    1528: 'dark red and black elite assassin armor of the chaos with golden buckles, trousers',
    1550: 'blue leather assassin armor of the empire with a white sash, dark trousers and boots',
    1572: 'blue and black elite assassin armor of the empire with golden buckles, trousers',
    1767: 'full plate armor of light blue frozen steel with icicles on the shoulder plates',
    1788: 'full plate armor of black obsidian with orange lava glowing between the plates',
    1812: 'full plate armor of dark violet steel with glowing purple runes on the chest',
}
# Hoja 2: lo que quedaba demasiado parecido a otro al suavizarlo y otras prendas flojas. Se pidieron 14; las dos últimas las agregó PixelLab.
SEGUNDA = [
    (1608, 'one curved dagger, wide crescent shaped steel blade curving strongly to one side, red leather handle, diagonal'),
    (1669, 'one bronze dagger, short straight triangular bronze orange blade, dark wooden handle, diagonal'),
    (1647, 'one bascinet helmet of grey steel with a long pointed snout visor with holes, seen from the side'),
    (1717, 'one round golden shield with a big roaring lion head in the middle and red enamel border'),
    (1618, 'short wide grey chain mail vest with white cloth sleeves, leather belt and dark trousers'),
    (1619, 'grey scale mail shirt, rows of overlapping steel scales, white sleeves, wide belt with golden buckle, trousers'),
    (1696, 'short wide cuirass of reddish brown serpent scales with a bronze collar, long scaled skirt'),
    (1776, 'full plate armor of bright forest green steel with leaf shaped shoulder plates'),
    (1780, 'long leather armor of the forest, brown leather strips and olive green leaves hanging down'),
    (1799, 'full plate armor of white silver steel with small golden wings on the shoulders and a long white cape behind'),
    (1814, 'dark violet black scale armor with small green glowing spikes on the shoulders, trousers'),
    (1590, 'golden and white elite warrior plate armor with an orange cape behind'),
    (1627, 'guard plate armor, polished grey steel with red cloth between the plates and a red belt'),
    (1626, 'short wide tempered plate armor, light grey steel with red borders over a blue tunic'),
    (None, ''),
    (1528, ''),
]
# objeto: (hoja, lugar)
LUGAR = {o: (n // 16, n % 16) for n, o in enumerate(ROPA)} | {o: (2, n) for n, (o, _) in enumerate(SEGUNDA) if o}


def hoja(h):
    v = SEGUNDA[:14] if h == 2 else list(ROPA.items())[h * 16:(h + 1) * 16]
    d = CAB + '\n'.join(f'Row {k // 2 + 1} {"left" if k % 2 == 0 else "right"}: {x}.' for k, (_, x) in enumerate(v))
    if h == 2:
        d = d.replace('One single empty garment or armor per icon', 'One single empty armor (or the single weapon, helmet or shield named) per icon')
    ims = con_estilo([R.img(g) for g in ESTILO], d, 'old school 32x32 RPG inventory icons, muted natural colors, soft shading, thin outline, no background',
                     60 + h)
    grilla(ims[:64]).save(os.path.join(SAL, f'{h}.png'))


# Ropa clásica: Armadura de Cazador, Cotas de Bandas Ocre, Túnica Reforzada y Armadura de Cuero Endurecido.
ESTILO = (683, 761, 803, 17509)
if __name__ == '__main__':
    os.makedirs(SAL, exist_ok=True)
    for h in sys.argv[1:] or '012':
        hoja(int(h))
        print(h, 'listo', flush=True)
