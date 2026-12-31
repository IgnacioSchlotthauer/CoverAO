"""P-318: los pedidos a PixelLab de las monturas sin jinete y más grandes. Los gráficos los arma `monturas.py`. Gasta créditos.

    python3 monturas2_pl.py sinjinete [draco ...]   el mismo animal de `monturas_pl.py`, con la montura vacía, en las 4 direcciones
    python3 monturas2_pl.py grande [draco ...]      más grandes, en tres rumbos (el oeste es el espejo del este)
    python3 monturas2_pl.py caminar [draco draco:north ...]   la caminata, en ocho cuadros
    python3 monturas2_pl.py solas [0 1]             las ocho de P-335, ya sin jinete: cuatro por hoja, dos de frente, una de costado y una de atrás (10 generaciones)
    python3 monturas2_pl.py costados                de nuevo las de costado que salieron cortadas (10)
    python3 monturas2_pl.py iconos                  sus íconos, ocho versiones de cada uno (10)

Las de P-335 siguen con `grande` y `caminar`, como las otras.
"""
import json
import os
import sys
from concurrent.futures import ThreadPoolExecutor

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
import numpy as np
from PIL import Image

import aspectos_ropa_pl as P
import cuervo_pl as C
import monturas_pl as M

VIEJO = M.SAL
SAL = P.SAL = os.path.join(AQUI, 'pixellab', 'monturas2')
DIRS = M.DIRS


# P-335: tres que se consiguen jugando y cinco skins, pedidas sin jinete desde el principio. `M.MONTURAS` y `monturas.py` las ven como a las demás.
SOLAS = {
    'jabali': ('ARMORED WAR BOAR: a huge stocky dark brown wild boar with two big curved ivory tusks, a bristly mane along its back, riveted iron plates on its head and shoulders and '
               'a thick leather saddle', 'bear'),
    'huargo': ('WAR WARG: a giant shaggy charcoal black wolf with red eyes, spiked dark iron armor on its head, neck and shoulders, bone ornaments and a torn dark red saddle cloth', 'dog'),
    'guiverno': ('WYVERN: a slender dark teal green wyvern with a pale bronze belly, two strong hind legs, two big folded leathery wings that it uses as front legs, long neck, '
                 'swept back horns, long thin tail with a spike and a bronze saddle', 'lion'),
    'alce': ('MOUNTAIN MOOSE: a massive dark brown moose with very wide flat antlers dusted with snow, a thick pale grey mane on neck and chest and a saddle over a blue woven '
             'blanket', 'horse'),
    'pantera': ('SHADOW PANTHER: a big sleek black panther with glowing violet rune marks on shoulders and hips, violet eyes, long tail, thin silver harness and a dark purple '
                'saddle cloth', 'lion'),
    'rinoceronte': ('RUNIC RHINOCEROS: a massive grey rhinoceros with thick skin plates carved with glowing cyan runes, one long horn with a golden tip and a leather saddle with '
                    'golden rings', 'bear'),
    'escorpion': ('DESERT SCORPION: a giant sandy yellow scorpion with dark brown armor edges, eight legs, two big pincers in front, a segmented tail curved up behind its back with a '
                  'black sting and a red desert carpet as saddle', 'bear'),
    'fenix': ('PHOENIX: a giant walking bird of ember orange and golden feathers, two strong bird legs, big folded wings at its sides, long curved neck, golden beak, a crest and a long '
              'tail of red and golden feathers and a small dark leather saddle', 'horse'),
}
M.MONTURAS.update(SOLAS)
# Qué dibujo de la hoja quedó: (hoja, columna, fila) por rumbo.
CUAL = {('jabali', 'east'): (2, 1, 0), ('huargo', 'east'): (2, 0, 1), ('guiverno', 'east'): (2, 0, 2), ('pantera', 'east'): (2, 0, 3), ('fenix', 'north'): (2, 3, 0),
        ('rinoceronte', 'east'): (1, 1, 1), ('escorpion', 'east'): (1, 1, 2), ('fenix', 'east'): (1, 1, 3), ('alce', 'east'): (0, 1, 3)}
# En qué columna de su dibujo tiene la silla, de costado: ahí va sentado el jinete, en el medio del lienzo.
LUGAR = {'jabali': 35, 'huargo': 38, 'guiverno': 48, 'alce': 30, 'pantera': 43, 'rinoceronte': 39, 'escorpion': 38, 'fenix': 47}
SOLO = 112                                   # el lienzo de cada uno, con lugar a los costados
ICONO = {'jabali': 'head of a brown wild boar with big tusks and iron plates', 'huargo': 'head of a black wolf with spiked dark iron armor and red eyes', 'guiverno': 'head of a dark teal wyvern with '
         'swept back horns', 'alce': 'head of a brown moose with very wide snowy antlers', 'pantera': 'head of a black panther with violet eyes and violet runes', 'rinoceronte': 'head of a grey '
         'rhinoceros with cyan runes and a golden tipped horn', 'escorpion': 'sandy yellow scorpion with its tail up', 'fenix': 'head of an orange and golden phoenix with a feather crest'}
M.ICONO3 = ICONO
L = M.L


def solas(n):
    n = int(n); p = f'{SAL}/solas{n}.png'
    if os.path.exists(p):
        return
    ks = list(SOLAS)[n % 2 * 4:n % 2 * 4 + 4]
    pedido = ('Riderless mounts of an old 2D top-down RPG, big animals with an empty saddle on the back, nobody on them, no person, no reins in the air. Standing on their legs, all the body '
              'inside the image. Exactly 4 mounts, one per row.\nColumns of every row: 1 and 2 = seen exactly from the FRONT, walking towards the camera, symmetrical, face in the center, '
              'narrow; 3 = full RIGHT side profile, head on the right; 4 = seen exactly from BEHIND, going away, hips and tail in the center, no face.\n'
              + '\n'.join(f'Row {i + 1}: {SOLAS[k][0]}.' for i, k in enumerate(ks))); assert len(pedido) <= 2000, len(pedido)
    est = []
    for k, d in (('leon', 'south'), ('oso', 'east'), ('draco', 'north'), ('corcel', 'east')):
        im = suelto(k, d); im = im.crop(im.getbbox()); q = Image.new('RGBA', (L, L)); q.alpha_composite(im.crop((0, 0, min(L, im.width), min(L, im.height))), (max(0, (L - im.width) // 2), max(0, L - im.height)))
        est.append(q)
    ims = C.con_estilo(est, pedido, 'pixel art mount without rider of an old 2D RPG, realistic proportions, soft shading, thin dark outline, muted natural colors, no background', 131 + n)
    o = Image.new('RGBA', (4 * L, 4 * L))
    for j, i in enumerate(ims[:16]):
        o.paste(i, (j % 4 * L, j // 4 * L))
    o.save(p); print('solas', n, ks, len(ims), ims[0].size, flush=True)


def costados(_=0):
    """De costado, a cuatro se les cortaba el hocico; y el fénix no tenía ninguna de atrás."""
    p = f'{SAL}/solas2.png'; ks = ('jabali', 'huargo', 'guiverno', 'pantera')
    if os.path.exists(p):
        return
    pedido = ('Riderless mounts of an old 2D top-down RPG, exactly the same designs as the style images, empty saddle on the back, nobody on them. Every animal is drawn a bit smaller than the '
              'image, with a wide empty margin on the left and on the right: the snout, the horns, the paws and the tail are complete, nothing touches the border of the image.\n'
              'Columns 1, 2 and 3 of every row: three variations of the same animal in full RIGHT side profile, standing, head on the right.\n'
              + '\n'.join(f'Row {i + 1}: {SOLAS[k][0]}.' for i, k in enumerate(ks)) + '\nColumn 4 of every row: ' + SOLAS['fenix'][0].split(':')[1].strip()
              + ', seen exactly from BEHIND, going away: back, folded wings and long tail in the center, back of the head, no face, no beak.')
    h = [Image.open(f'{SAL}/solas{n}.png').convert('RGBA') for n in (0, 1)]; cel = lambda n, c, f: h[n].crop((c * L, f * L, c * L + L, f * L + L))
    est = [cel(0, 2, 0), cel(0, 2, 1), cel(0, 2, 2), cel(1, 2, 0)]
    ims = C.con_estilo(est, pedido[:2000], 'pixel art mount without rider of an old 2D RPG, realistic proportions, soft shading, thin dark outline, muted natural colors, no background', 141)
    o = Image.new('RGBA', (4 * L, 4 * L))
    for j, i in enumerate(ims[:16]):
        o.paste(i, (j % 4 * L, j // 4 * L))
    o.save(p); print('costados', len(pedido), len(ims), flush=True)


def iconos(_=0):
    p = f'{SAL}/iconos3.png'; v = 8
    if os.path.exists(p):
        return
    pedido = ('Inventory icons of an old 2D RPG, one object per icon, filling the 32x32 square, three quarter or side view, no text, no frame, no background. '
              f'Every group of {v} consecutive icons is {v} variations of the same object:\n' + '\n'.join(f'Icons {i * v + 1}-{i * v + v}: {t}.' for i, t in enumerate(ICONO.values())))
    h = Image.open(f'{VIEJO}/iconos.png').convert('RGBA'); est = [h.crop((c * 32, f * 32, c * 32 + 32, f * 32 + 32)) for c, f in ((0, 0), (1, 1), (2, 1), (7, 0))]
    ims = C.con_estilo(est, pedido[:2000], 'pixel art inventory icon of an old 2D RPG, soft shading, dark outline, muted natural colors, no background', 95)
    o = Image.new('RGBA', (len(ICONO) * 32, v * 32)); print('iconos', len(pedido), len(ims), ims[0].size, flush=True)
    for k, i in enumerate(ims[:64]):
        o.paste(i, (k // v * 32, k % v * 32))
    o.save(p)


def ids(k, v=None):
    p = f'{SAL}/personajes.json'
    with P._candado:
        t = json.load(open(p)) if os.path.exists(p) else {}
        if v:
            t[k] = v; json.dump(t, open(p, 'w'), indent=0)
        return t.get(k)


def sinjinete(k):
    if ids(k + ':solo'):
        return
    d = P.req('/create-character-state', {'character_id': json.load(open(f'{VIEJO}/personajes.json'))[k], 'seed': 5, 'state_name': 'riderless',
                                          'edit_description': 'Remove the rider completely: no person, no cloak, no legs, no head, nobody on the back. The animal is alone, with its empty saddle and '
                                                              'harness on its back. Keep exactly the same animal, same size, same pose, same colors.'})
    print(k, {a: b for a, b in d.items() if a != 'usage'}, d.get('usage')); P.esperar(d['background_job_id']); ids(k + ':solo', d['character_id'])


# Cuánto crecen: las de cuerpo de caballo, menos; las que son bestias grandes, más.
CRECE = {'jabali': 1.1, 'huargo': 1.25, 'guiverno': 1.3, 'alce': 1.25, 'pantera': 1.2, 'rinoceronte': 1.2, 'escorpion': 1.25, 'fenix': 1.25, 'corcel': 1.25, 'pesadilla': 1.25, 'ciervo': 1.25, 'pegaso': 1.25, 'osario': 1.4, 'draco': 1.4}
CRECE_MAS = 1.35
RUMBOS = ('south', 'east', 'north')          # el oeste es el espejo del este
LIENZO = 176


def suelto(k, d):
    """El dibujo sin jinete, como lo dejó PixelLab."""
    if k in SOLAS:
        n, f = divmod(list(SOLAS).index(k), 4); h, c, f = CUAL.get((k, d), (n, {'south': 0, 'east': 2, 'north': 3}[d], f))
        im = Image.open(f'{SAL}/solas{h}.png').convert('RGBA').crop((c * L, f * L, c * L + L, f * L + L)); q = Image.new('RGBA', (SOLO, SOLO))
        im = acomodar(k, d, im); m = LUGAR[k] if d == 'east' else (im.getbbox()[0] + im.getbbox()[2]) // 2
        q.alpha_composite(im, (SOLO // 2 - m, SOLO - 1 - im.getbbox()[3])); return entero(k, q) if d == 'east' and k in CORTADO else q
    d_ = f'{SAL}/{k}/solo'
    if not os.path.exists(f'{d_}/{d}.png'):
        P.bajar(ids(k + ':solo'), d_)
    im = Image.open(f'{d_}/{d}.png').convert('RGBA')
    return con_alas(im, suelto(k, 'south')) if (k, d) == ('pegaso', 'north') else im


def acomodar(k, d, im):
    """Lo que taparía al jinete: de frente el animal se dibuja encima de él. Las cabezas altas bajan y la cola del escorpión, que
    queda justo detrás del jinete, no se dibuja."""
    x = np.array(im); x[x[..., 3] < 128] = 0; o = x.copy()
    if (k, d) in BAJA:
        c0, c1, hasta, n = BAJA[k, d]; o[:hasta, c0:c1] = 0; b = o[:, c0:c1]; a = x[:hasta - n, c0:c1]; m = a[..., 3] > 0; b[n:hasta][m] = a[m]
    if k == 'escorpion' and d != 'east':
        o[:34 if d == 'south' else 42] = 0
    return Image.fromarray(o, 'RGBA')


# (desde qué columna, hasta cuál, fila de la base del cuello, cuánto baja la cabeza)
BAJA = {('guiverno', 'south'): (29, 56, 38, 14), ('fenix', 'south'): (28, 58, 40, 14)}


# Lo que quedó cortado en el borde, de costado: (lo que falta, si es adelante, filas del lienzo)
CORTADO = {'huargo': ('complete wolf snout with black nose and fangs', True, 42, 84), 'fenix': ('complete long red and golden tail feathers with pointed tips', False, 70, 112)}


def entero(k, q):
    """La punta que falta la completa PixelLab. Al fénix, que vino con cuatro patas, se le rehicieron después de la misma manera."""
    p = f'{SAL}/{k}_punta.png'; que, adelante, a, b = CORTADO[k]
    if not os.path.exists(p):
        m = Image.new('RGBA', q.size, (0, 0, 0, 255)); x0, _, x1, _ = q.getbbox(); m.paste((255, 255, 255, 255), (x1 - 5, a, x1 + 10, b) if adelante else (max(0, x0 - 12), a, x0 + 5, b))
        r = P.req('/inpaint', {'description': f'{SOLAS[k][0]}, side view, {que}', 'image_size': {'width': SOLO, 'height': SOLO}, 'no_background': True,
                               'inpainting_image': C.b64(q), 'mask_image': C.b64(m), 'view': 'low top-down', 'direction': 'east', 'seed': 4})
        imagen(r).save(p); print(k, 'punta', r.get('usage'), flush=True)
    return Image.open(p).convert('RGBA')


def con_alas(n, s):
    """El pegaso de espaldas vino sin alas: las que tiene de frente, detrás del cuerpo."""
    x = np.array(s); m = (s.getbbox()[0] + s.getbbox()[2]) // 2; x[:, m - 13:m + 13] = 0; x[s.getbbox()[1] + 46:] = 0
    r, g, b = (x[..., i].astype(int) for i in range(3)); arnes = (x[..., 3] > 0) & (r > g + 25) & (r < 170); arnes[:, :m - 19] = arnes[:, m + 19:] = False; x[arnes] = 0
    o = Image.new('RGBA', n.size); a = Image.fromarray(x, 'RGBA'); w = n.width; cn = (n.getbbox()[0] + n.getbbox()[2]) // 2
    for izq in (True, False):
        o.alpha_composite(a.crop((0, 0, m, w)) if izq else a.crop((m, 0, w, w)), (max(0, cn - m + 5) if izq else cn - 5, 3))
    o.alpha_composite(n); return o


def imagen(r):
    r = r.get('image') or r['images'][0]
    return C.imagenes({'images': [r]})[0]


def grande(k):
    """Los tres rumbos, más grandes: PixelLab los vuelve a dibujar en vez de estirar los puntos."""
    os.makedirs(f'{SAL}/{k}', exist_ok=True)
    for d in RUMBOS:
        p = f'{SAL}/{k}/{d}.png'
        if os.path.exists(p):
            continue
        im = suelto(k, d); n = round(im.width * CRECE.get(k, CRECE_MAS) / 4) * 4; t = lambda x: {'width': x, 'height': x}
        ref = im.resize((n, n), 0)
        q = P.req('/resize', {'description': M.MONTURAS[k][0] + '. Riderless animal, empty saddle', 'reference_image': C.b64(im), 'reference_image_size': t(im.width), 'target_size': t(n),
                              'view': 'low top-down', 'direction': d, 'no_background': True, 'init_image': C.b64(ref), 'init_image_strength': 300, 'seed': 7})
        imagen(q).save(p); print(k, d, im.size, n, q.get('usage'), flush=True)


COMO = {'east': 'seen from its right side', 'south': 'seen from the front, walking towards the camera', 'north': 'seen from behind, walking away from the camera'}
COLA = {'east': 'the tail hangs behind the body and swings softly up and down', 'south': 'the tail sways behind it from one side to the other',
        'north': 'the tail swings like a pendulum: to the left, to the middle, to the right and back again, the same distance to both sides'}
PASOS = 8
LIMPIO = ' Only the animal moves: no sparks, no smoke, no flames growing, no particles, nothing new appears in the image.'
# Las que hubo que pedir de nuevo: con qué semilla quedó cada una y qué se le aclaró.
OTRA_VEZ = {('grifo', 'south'): (2, LIMPIO), ('pesadilla', 'north'): (2, LIMPIO), ('osario', 'east'): (2, LIMPIO),
            ('tigre', 'south'): (2, 'The tail is hidden behind the body all the time, it is never visible.' + LIMPIO),
            ('draco', 'south'): (2, 'The tip of the long red tail swings behind the body: it shows on the left side, hides behind the body, shows on the right side and hides again.' + LIMPIO)}


ANDA = {'fenix': 'two-legged', 'escorpion': 'eight-legged'}
PIERNAS = {'': 'The legs move in diagonal pairs, one pair forward while the other goes back, then they swap, every leg the same length of step.',
           'fenix': 'Its two bird legs take turns: one goes forward while the other goes back, then they swap. The wings stay folded.',
           'escorpion': 'The legs of each side move in turns, in a small wave; the pincers stay in front of it.',
           'guiverno': 'The legs move in diagonal pairs, one pair forward while the other goes back, then they swap. The wings stay still, they never flap.'}


def quieto(k, d):
    """El dibujo del que sale la caminata."""
    im = Image.open(f'{SAL}/{k}/{d}.png').convert('RGBA')
    if (k, d) == ('draco', 'south'):    # la cola asomaba sólo a la derecha
        x = np.array(im); x[:, 80:] = 0; im = Image.fromarray(x, 'RGBA')
    return im


def andar(k, d):
    """La caminata: ocho cuadros que empiezan y terminan en la misma postura, así el ciclo cierra."""
    p = f'{SAL}/{k}/{d}_{{}}.png'; sem, aclara = OTRA_VEZ.get((k, d), (0, ''))
    if os.path.exists(p.format(PASOS - 1)):
        return
    im = quieto(k, d); q = Image.new('RGBA', (LIENZO, LIENZO)); q.alpha_composite(im, ((LIENZO - im.width) // 2, LIENZO - im.height - 6)); b = C.b64(q)
    accion = (f'A riderless {M.MONTURAS[k][0].split(":")[0].lower()}, {COMO[d]}, walks in place with a calm steady {ANDA.get(k, 'four-legged')} gait. The camera follows it: the body, the head and the empty '
              f'saddle stay in the same place of the image. {PIERNAS.get(k, PIERNAS[""])} '
              + (aclara or f'{COLA[d][0].upper() + COLA[d][1:]}.'))
    r = P.req('/animate-with-text-v3', {'first_frame': b, 'last_frame': b, 'action': accion[:1000], 'frame_count': PASOS, 'seed': 11 + sem, 'no_background': True, 'drift_threshold': 0})
    ims = C.imagenes(P.esperar(r['background_job_id'])); print(k, d, len(ims), ims[0].size, r.get('usage'), flush=True)
    for j, i in enumerate(ims):
        i.save(p.format(j))


def caminar(k):
    k, _, ds = k.partition(':')
    for d in ds.split(',') if ds else RUMBOS:
        andar(k, d)


def main():
    os.makedirs(SAL, exist_ok=True); que, args = sys.argv[1], sys.argv[2:]; mal = 0
    with ThreadPoolExecutor(3) as ex:
        for k, r in [(k, ex.submit({'sinjinete': sinjinete, 'grande': grande, 'caminar': caminar, 'solas': solas, 'costados': costados, 'iconos': iconos}[que], k))
                     for k in args or {'solas': [0, 1], 'costados': [0], 'iconos': [0]}.get(que) or list(M.MONTURAS)]:
            try:
                r.result()
            except Exception as e:
                mal += 1; print('MAL', k, repr(e)[:500], flush=True)
    sys.exit(mal)


if __name__ == '__main__':
    main()
