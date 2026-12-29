"""P-314: los pedidos a PixelLab de las monturas y las barcas nuevas. Los gráficos los arma `monturas.py`. Gasta créditos: correr sólo para sumar.

    python3 monturas_pl.py diseno [monturas0 barcas1 ...]   cuatro monturas o cuatro barcas, cada una vista de frente, de costado y de atrás (10 generaciones)
    python3 monturas_pl.py frentes [0 1]   de frente, las cuatro primeras, que no salieron; y el draco de frente y de atrás, con su jinete (10)
    python3 monturas_pl.py barcos          el barco dragón de frente y de atrás, y el élfico de costado y de frente (10)
    python3 monturas_pl.py iconos          los íconos: 16 en cuatro versiones y los 8 de las premium en ocho (10 cada hoja)
    python3 monturas_pl.py caminar [corcel ...]             la caminata de cada montura en las 4 direcciones

No repite lo que ya está en `pixellab/monturas/`. Cada pedido queda en `costos_pixellab.log`.
"""
import json
import os
import sys
from concurrent.futures import ThreadPoolExecutor

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
from PIL import Image

import aspectos_ropa_pl as P
import cuervo_pl as C

SAL = P.SAL = os.path.join(AQUI, 'pixellab', 'monturas')
L = 85                      # el tamaño más grande del que da 16 dibujos por pedido
DIRS = ('south', 'east', 'north', 'west')
VISTAS = ('Columns of every row: 1 = seen from the FRONT, coming towards the camera; 2 = full RIGHT side profile, {} on the right; 3 = seen from BEHIND, going away; '
          '4 = full LEFT side profile, {} on the left.\n')
CAB = {'monturas': 'Mounts of an old 2D top-down RPG, each one with its rider sitting on the saddle. Exactly 4 mounts, one per row, the same mount in its 4 drawings. '
                   'The rider is always the same small person in a plain dark grey hooded cloak with the hood down, bald bare head, holding the reins, no weapon. '
                   'Standing on its four legs, all the body inside the image.\n' + VISTAS.format('head', 'head'),
       'barcas': 'Sailing ships of an old 2D top-down RPG, seen from slightly above, no people, no water, no waves. Exactly 4 ships, one per row, the same ship in its 4 '
                 'drawings, all the ship inside the image.\n' + VISTAS.format('bow', 'bow')}
EST = {'monturas': 'pixel art mount with rider of an old 2D RPG, realistic proportions, soft shading, thin dark outline, muted natural colors, no background',
       'barcas': 'pixel art wooden sailing ship of an old 2D RPG, detailed planks and ropes, soft shading, thin dark outline, no background'}
# clave -> (pedido, esqueleto de PixelLab). De a cuatro por hoja: las tres primeras de cada lista se consiguen jugando.
MONTURAS = {
    'corcel': ('WAR STEED: a big dark brown warhorse covered by a steel plate barding on head, neck and chest, over a long royal blue cloth with silver edges', 'horse'),
    'oso': ('WAR BEAR: a huge brown bear with a thick leather saddle, dark iron plates on its shoulders and a red leather harness', 'bear'),
    'leon': ('WHITE LION: a huge white lion with a big mane, a golden harness and a crimson saddle cloth with golden edges', 'lion'),
    'grifo': ('GRIFFIN: a big griffin with golden brown lion body, white eagle head, yellow beak, big folded brown wings at its sides, eagle front claws and a blue saddle '
              'cloth', 'lion'),
    'pesadilla': ('NIGHTMARE: a pitch black horse whose mane, tail and hooves are bright orange fire, red glowing eyes, dark iron harness', 'horse'),
    'ciervo': ('SACRED STAG: a big white stag with huge antlers with golden tips, a green saddle cloth made of leaves and a glowing amber jewel on the chest', 'horse'),
    'lobo': ('FROST WOLF: a giant silver grey wolf with light blue ice crystals growing along its back and tail, blue glowing eyes, dark blue harness', 'dog'),
    'draco': ('DRAKE: a wingless red dragon with four legs, long tail, dark horns, orange belly scales and a black leather saddle with golden studs', 'lion'),
    # Las premium (P-316): van apenas más rápido.
    'pegaso': ('PEGASUS: a noble white horse with two big folded white feather wings with golden tips at its sides, golden mane and tail, golden armor on the chest', 'horse'),
    'tigre': ('STORM TIGER: a huge black tiger with bright electric blue glowing stripes, blue glowing eyes, long white fangs, silver harness', 'lion'),
    'behemot': ('LAVA BEHEMOTH: a massive beast made of dark cracked stone with glowing orange lava between the cracks, two big curved horns, iron chains as harness', 'bear'),
    'osario': ('BONE DRAGON: a wingless skeleton dragon made of pale bones, long bone tail, horned dragon skull, bright violet ghost fire burning inside its ribs and eyes', 'lion'),
}
BARCAS = {
    'drakar': 'VIKING LONGSHIP: long low wooden hull, a carved dragon head at the bow, a row of round shields on each side, one big square sail with red and white stripes',
    'carabela': 'CARAVEL: brown wooden hull with a high stern, two masts, cream white triangular sails with a big blue star, small golden lantern at the stern',
    'fragata': 'WAR FRIGATE: big dark wooden hull with a black and yellow band and cannons on the sides, three masts full of square white sails, red flag',
    'fantasma': 'GHOST SHIP: rotten black hull with holes, torn ragged dark sails, everything lit by a bright green ghost fire glow, green lanterns',
    'pirata': 'PIRATE SHIP: dark red wooden hull with golden decorations, black sails with a big white skull, golden mermaid at the bow, black flag',
    'cisne': 'ROYAL SWAN SHIP: white hull shaped like a swan with a long curved swan neck and head with a golden crown at the bow, white feather shaped sail, golden edges',
    'dragon': 'DRAGON SHIP: jade green hull covered with scales, a big golden dragon head at the bow and a dragon tail at the stern, red ribbed sail',
    'elfica': 'ELVEN SHIP: slender silver white hull with curved ends, two tall sails shaped like emerald green leaves, thin golden vines, a blue crystal at the bow',
    'leviatan': 'LEVIATHAN SHIP: deep blue scaled hull shaped like a sea serpent, fierce serpent head with open jaws at the bow, big glowing turquoise fin as the sail',
    'solar': 'SUN GALLEY: polished golden hull with white marble details, a radiant golden sun face at the bow, one big white sail with a huge golden sun on it',
    'glaciar': 'ICE SHIP: hull made of big light blue ice crystals, sharp icicle at the bow, two frosted translucent pale blue sails, snow on the deck',
    'infernal': 'INFERNAL SHIP: black iron hull with glowing red lava cracks, big horned demon skull at the bow, tattered dark red sails with burning edges',
}


def modelo(b, d, j=0):
    """Un cuerpo del juego centrado en el tamaño del pedido; las monturas, con cabeza."""
    import aoidx as a
    import cuadros as Q
    im = Q.cuerpo(b, d, j); o = Image.new('RGBA', (im.width + 40, im.height + 40)); o.alpha_composite(im, (20, 20)); hy = a.CUERPOS[b][5]
    if hy:
        h = Q.cabeza(20, d); y = 20 + im.height + hy - h.height; o.alpha_composite(h, ((o.width - h.width) // 2, max(0, y)))
    o = o.crop(o.getbbox()); q = Image.new('RGBA', (L, L))
    if max(o.size) > L:
        o = o.crop((max(0, (o.width - L) // 2), max(0, o.height - L), max(0, (o.width - L) // 2) + min(L, o.width), o.height))
    q.alpha_composite(o, ((L - o.width) // 2, L - o.height)); return q


def diseno(que):
    p = f'{SAL}/diseno_{que}.png'
    if os.path.exists(p):
        return
    tipo, n = que[:-1], int(que[-1]); cosas = MONTURAS if tipo == 'monturas' else BARCAS; ks = list(cosas)[n * 4:n * 4 + 4]
    pedido = CAB[tipo] + '\n'.join(f'Row {i + 1}: {cosas[k][0] if tipo == "monturas" else cosas[k]}.' for i, k in enumerate(ks)); assert len(pedido) <= 2000, len(pedido)
    est = ([vista('pesadilla' if tipo == 'monturas' else 'pirata', d) for d in DIRS] if n > 1 else
           [modelo(416, 1), modelo(416, 2), modelo(317, 1), modelo(415, 0)] if tipo == 'monturas' else [modelo(86, 1), modelo(85, 2), modelo(84, 1), modelo(86, 0)])
    ims = C.con_estilo(est, pedido, EST[tipo], 61 + n); o = Image.new('RGBA', (4 * L, 4 * L))
    for k, i in enumerate(ims[:16]):
        o.paste(i, (k % 4 * L, k // 4 * L))
    o.save(p); print(que, ks, len(ims), ims[0].size, flush=True)


def frentes(n):
    p = f'{SAL}/frentes{n}.png'
    if os.path.exists(p):
        return
    ks = ('corcel', 'oso', 'leon', 'grifo') if n == 0 else ('draco',)
    pedido = ('Mounts of an old 2D top-down RPG with the rider sitting on the saddle, exactly the same designs as the style images. The rider is a small person in a plain dark '
              'grey hooded cloak with the hood down, bald bare head, seen above the head of the animal.\n')
    frente = 'seen exactly from the FRONT: the animal walks towards the camera, symmetrical, its face with both eyes in the center, chest and two front legs visible, narrow, no side view'
    if n == 0:
        pedido += f'All the 16 drawings are {frente}. Each row is 4 variations of one mount.\n' + '\n'.join(f'Row {i + 1}: {MONTURAS[k][0]}.' for i, k in enumerate(ks))
    else:
        pedido += (f'All the drawings are the {MONTURAS["draco"][0]}, standing on four straight legs, with the rider ALWAYS on its back.\nRows 1 and 2: {frente}.\n'
                   'Rows 3 and 4: seen exactly from BEHIND, going away: back of the bald rider and of the cloak, hips and tail of the dragon, no face.')
    est = [vista(k, 'east') for k in ks] + ([vista('pesadilla', 'south'), vista('pesadilla', 'north')] if n else [])
    ims = C.con_estilo(est, pedido[:2000], EST['monturas'], 71 + n); o = Image.new('RGBA', (4 * L, 4 * L))
    for k, i in enumerate(ims[:16]):
        o.paste(i, (k % 4 * L, k // 4 * L))
    o.save(p); print('frentes', n, len(ims), flush=True)


def barcos(_=0):
    p = f'{SAL}/barcos.png'
    if os.path.exists(p):
        return
    pedido = ('Sailing ships of an old 2D top-down RPG, seen from slightly above, no people, no water, no waves, exactly the same designs as the style images. Every row is 4 '
              f'variations of one drawing, all the ship inside the image.\nRow 1: {BARCAS["dragon"]}. Seen exactly from the FRONT: the ship sails towards the camera, narrow and '
              'symmetrical, the golden dragon head in the center looking at the camera, the red ribbed sail open behind it.\n'
              'Row 2: the same dragon ship seen exactly from BEHIND, going away: narrow and symmetrical, the dragon tail in the center, the red ribbed sail, no dragon head.\n'
              f'Row 3: {BARCAS["elfica"]}. Full RIGHT side profile, long hull, the bow with the blue crystal on the right, the two leaf sails wide open.\n'
              'Row 4: the same elven ship seen exactly from the FRONT, narrow and symmetrical, the blue crystal in the center, the green leaf sails wide open behind it.')
    s = Image.open(f'{SAL}/diseno_barcas1.png').convert('RGBA'); cel = lambda c, f: s.crop((c * L, f * L, c * L + L, f * L + L))
    ims = C.con_estilo([cel(1, 2), cel(0, 0), cel(0, 3), cel(3, 3)], pedido[:2000], EST['barcas'], 83); o = Image.new('RGBA', (4 * L, 4 * L))
    for k, i in enumerate(ims[:16]):
        o.paste(i, (k % 4 * L, k // 4 * L))
    o.save(p); print('barcos', len(ims), flush=True)


ICONO = {'corcel': 'head of a dark brown horse in steel barding with blue cloth', 'oso': 'head of a brown bear with iron plates and red harness', 'leon': 'head of a white lion with golden harness',
         'grifo': 'head of a griffin, white eagle, golden brown feathers', 'pesadilla': 'head of a black horse with a mane of orange fire', 'ciervo': 'head of a white stag with golden tipped antlers',
         'lobo': 'head of a silver grey wolf with light blue ice crystals', 'draco': 'head of a red dragon with dark horns', 'drakar': 'viking longship, red and white striped sail',
         'carabela': 'caravel, cream sails with a blue star', 'fragata': 'war frigate, three masts, white sails, black and yellow hull', 'fantasma': 'black ghost ship in green fire',
         'pirata': 'pirate ship, black sail with a white skull, dark red hull', 'cisne': 'white swan shaped ship with golden crown', 'dragon': 'jade green dragon shaped ship, red ribbed sail',
         'elfica': 'silver white elven ship, green leaf sails, blue crystal'}
ICONO2 = {'pegaso': 'head of a white horse with golden mane and a white feather wing behind', 'tigre': 'head of a black tiger with glowing electric blue stripes and long fangs',
          'behemot': 'head of a horned dark stone beast with glowing orange lava cracks', 'osario': 'horned dragon skull with violet ghost fire',
          'leviatan': 'blue sea serpent shaped ship, glowing turquoise sails', 'solar': 'golden galley, white sails with a golden sun', 'glaciar': 'ship made of light blue ice crystals',
          'infernal': 'black ship with lava cracks, horned skull at the bow, burning dark red sails'}


def iconos(n=0):
    p = f'{SAL}/iconos{"2" if n else ""}.png'; cuales, v = (ICONO2, 8) if n else (ICONO, 4)
    if os.path.exists(p):
        return
    import cuadros as Q
    pedido = ('Inventory icons of an old 2D RPG, one object per icon, filling the 32x32 square, three quarter or side view, no text, no frame, no background. '
              f'Every group of {v} consecutive icons is {v} variations of the same object:\n' + '\n'.join(f'Icons {i * v + 1}-{i * v + v}: {t}.' for i, t in enumerate(cuales.values())))
    est = []
    for g in (30094, 29968, 30557, 749):
        q = Image.new('RGBA', (32, 32)); i = Q.cuadro(g); q.alpha_composite(i.crop((0, 0, 32, 32))); est.append(q)
    ims = C.con_estilo(est, pedido[:2000], 'pixel art inventory icon of an old 2D RPG, soft shading, dark outline, muted natural colors, no background', 91)
    o = Image.new('RGBA', (len(cuales) * 32, v * 32)); print('iconos', len(pedido), len(ims), ims[0].size, flush=True)
    for k, i in enumerate(ims[:64]):
        o.paste(i, (k // v * 32, k % v * 32))
    o.save(p)


# Las vistas que salieron bien en otra hoja: (hoja, columna, fila). `None`: la hace PixelLab al girar el personaje.
OTRA = {('corcel', 'south'): ('frentes0', 3, 0), ('oso', 'south'): ('frentes0', 3, 1), ('leon', 'south'): ('frentes0', 3, 2), ('grifo', 'south'): ('frentes0', 0, 3),
        ('grifo', 'east'): ('diseno_monturas0', 2, 3), ('grifo', 'north'): None, ('grifo', 'west'): None, ('draco', 'south'): ('frentes1', 0, 0),
        ('draco', 'north'): ('frentes1', 0, 2)}


def vista(k, d):
    """El dibujo elegido de una montura o de una barca mirando para el rumbo `d` de `DIRS`."""
    if (k, d) in OTRA:
        if not OTRA[k, d]:
            return None
        h, c, f = OTRA[k, d]; return Image.open(f'{SAL}/{h}.png').convert('RGBA').crop((c * L, f * L, c * L + L, f * L + L))
    cosas, tipo = (MONTURAS, 'monturas') if k in MONTURAS else (BARCAS, 'barcas'); n, f = divmod(list(cosas).index(k), 4); c = DIRS.index(d)
    return Image.open(f'{SAL}/diseno_{tipo}{n}.png').convert('RGBA').crop((c * L, f * L, c * L + L, f * L + L))


def caminar(k):
    d_ = f'{SAL}/{k}'; ids = f'{SAL}/personajes.json'
    if all(os.path.exists(f'{d_}/{d}_5.png') for d in DIRS):
        return
    with P._candado:
        cid = json.load(open(ids)).get(k) if os.path.exists(ids) else None
    if not cid:
        v = {d: vista(k, d) for d in DIRS}
        d = P.req('/create-character-v3', {'description': MONTURAS[k][0] + '. Its rider wears a plain dark grey cloak, bald bare head', 'n_directions': 4, 'seed': 1,
                                           'reference_image': C.b64(v['south']), 'direction_images': {q: C.b64(i) for q, i in v.items() if i and q != 'south'},
                                           'view': 'low top-down', 'template_id': MONTURAS[k][1]})
        cid = d['character_id']; P.esperar(d['background_job_id'])
        with P._candado:
            t = json.load(open(ids)) if os.path.exists(ids) else {}
            t[k] = cid
            json.dump(t, open(ids, 'w'), indent=0)
    for _ in range(4):
        faltan = [d for d in DIRS if d not in P.bajar(cid, d_)]
        if not faltan:
            break
        d = P.req('/characters/animations', {'character_id': cid, 'template_animation_id': 'walk-6-frames', 'mode': 'skeleton-v3', 'directions': faltan, 'seed': 3})
        for j in d['background_job_ids']:
            P.esperar(j)
    print(k, len(os.listdir(d_)), 'imágenes', flush=True)


def main():
    os.makedirs(SAL, exist_ok=True); que, args = sys.argv[1], sys.argv[2:]; mal = 0
    f, lista = {'caminar': (caminar, args or list(MONTURAS)), 'diseno': (diseno, args or ['monturas0', 'monturas1', 'monturas2', 'barcas0', 'barcas1', 'barcas2']), 'frentes': (frentes, [int(x) for x in args if x.isdigit()] or [0, 1]), 'barcos': (barcos, [0]), 'iconos': (iconos, [0, 1])}[que]
    with ThreadPoolExecutor(3) as ex:
        for k, r in [(k, ex.submit(f, k)) for k in lista]:
            try:
                r.result()
            except Exception as e:
                mal += 1; print('MAL', k, repr(e)[:500], flush=True)
    sys.exit(mal)


if __name__ == '__main__':
    main()
