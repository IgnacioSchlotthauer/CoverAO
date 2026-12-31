"""P-319 (D-644): los dibujos de las reliquias, las armas que sólo salen del Cofre de Reliquias. Los arma `reliquias.py`.

    python3 reliquias_pl.py [0 1 2 ...]         pide las hojas que falten, o ésas (10 generaciones cada una)
    python3 reliquias_pl.py ver salida.png 0 1  las mira agrandadas

Cada hoja son 64 íconos: 8 reliquias de `reliquias.json`, con 8 dibujos de cada una para elegir.
"""
import json
import os
import sys

AQUI = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, AQUI)
ARGS, sys.argv = sys.argv[1:], sys.argv[:1]
from PIL import Image, ImageDraw  # noqa: E402

LISTA = json.load(open(os.path.join(AQUI, 'reliquias.json'), encoding='utf-8'))
SAL = os.path.join(AQUI, 'pixellab', 'reliquias')
N = len(LISTA)
HOJAS = {0: list(range(8)), 1: list(range(8, 16)), 2: [16, 17, 18, 19, 20, 20, 18, 19], 3: list(range(21, 29))}
CAB = ('Legendary fantasy RPG weapon icons. One single object per icon, big, clear silhouette, easy to recognize. Weapons are SLIM and always diagonal: '
       'handle bottom left, head top right. The 8 icons of a row are 8 variations of the same object.\n')


def hoja(h):
    return Image.open(f'{SAL}/{h}.png').convert('RGBA')


def ver(salida, cuales, z=4):
    w = Image.new('RGB', (8 * 32 * z * len(cuales), 8 * 32 * z), (70, 90, 62)); d = ImageDraw.Draw(w)
    for n, h in enumerate(cuales):
        im = hoja(h).resize((256 * z, 256 * z), 0); w.paste(im, (n * 256 * z, 0), im)
        for f, k in enumerate(HOJAS[h]):
            d.text((n * 256 * z + 3, f * 32 * z + 2), f'{k} {LISTA[k]["nombre"]}', fill=(255, 255, 160))
    w.save(salida)


def main():
    if ARGS[:1] == ['ver']:
        return ver(ARGS[1], [int(x) for x in ARGS[2:]])
    import rediseno as R
    from cuervo_pl import con_estilo
    from faccion_pl import grilla
    os.makedirs(SAL, exist_ok=True)
    for h in [int(x) for x in ARGS] or [h for h in HOJAS if not os.path.exists(f'{SAL}/{h}.png')]:
        t = CAB + '\n'.join(f'Row {k + 1}: {LISTA[i]["pedido"]}.' for k, i in enumerate(HOJAS[h])); assert len(t) <= 2000, len(t)
        ims = con_estilo([R.img(g) for g in (24545, 24481, 24631, 24090)], t, '32x32 pixel art RPG inventory icons, dark one pixel outline, crisp shading, vivid '
                         'colors, no background', 900 + h)
        grilla(ims[:64]).save(f'{SAL}/{h}.png'); print('hoja', h, flush=True)


if __name__ == '__main__':
    main()
