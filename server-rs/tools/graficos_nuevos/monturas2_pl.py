"""P-318: los pedidos a PixelLab de las monturas sin jinete y más grandes. Los gráficos los arma `monturas.py`. Gasta créditos.

    python3 monturas2_pl.py sinjinete [draco ...]   el mismo animal de `monturas_pl.py`, con la montura vacía, en las 4 direcciones
    python3 monturas2_pl.py grande [draco ...]      más grandes, en tres rumbos (el oeste es el espejo del este)
    python3 monturas2_pl.py caminar [draco draco:north ...]   la caminata, en ocho cuadros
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
CRECE = {'corcel': 1.25, 'pesadilla': 1.25, 'ciervo': 1.25, 'pegaso': 1.25, 'osario': 1.4, 'draco': 1.4}
CRECE_MAS = 1.35
RUMBOS = ('south', 'east', 'north')          # el oeste es el espejo del este
LIENZO = 176


def suelto(k, d):
    """El dibujo sin jinete, como lo dejó PixelLab."""
    d_ = f'{SAL}/{k}/solo'
    if not os.path.exists(f'{d_}/{d}.png'):
        P.bajar(ids(k + ':solo'), d_)
    im = Image.open(f'{d_}/{d}.png').convert('RGBA')
    return con_alas(im, suelto(k, 'south')) if (k, d) == ('pegaso', 'north') else im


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
    accion = (f'A riderless {M.MONTURAS[k][0].split(":")[0].lower()}, {COMO[d]}, walks in place with a calm steady four-legged gait. The camera follows it: the body, the head and the empty '
              f'saddle stay in the same place of the image. The legs move in diagonal pairs, one pair forward while the other goes back, then they swap, every leg the same length of step. '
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
        for k, r in [(k, ex.submit({'sinjinete': sinjinete, 'grande': grande, 'caminar': caminar}[que], k)) for k in args or list(M.MONTURAS)]:
            try:
                r.result()
            except Exception as e:
                mal += 1; print('MAL', k, repr(e)[:500], flush=True)
    sys.exit(mal)


if __name__ == '__main__':
    main()
