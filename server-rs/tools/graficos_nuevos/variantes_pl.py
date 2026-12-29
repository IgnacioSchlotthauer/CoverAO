"""P-315 (D-638): más skins para cada arma. Los pedidos a PixelLab; los gráficos y los productos los arma `variantes_armas.py`.

    python3 variantes_pl.py [0 1 2 ...]     las hojas que falten, o ésas
    python3 variantes_pl.py ver salida.png 0 1   las mira agrandadas, con su número

La lista está en `variantes.json`, en orden: cada una dice en qué armas se ve (`objetos`), su tipo, el nombre, el efecto de fondo
(`ESTILOS` de `ao-recursos/src/aspectos.rs`), el color, el pedido y el texto de la tienda. Las nuevas van al final: el lugar en la lista es
su número. Cada hoja son 64 íconos (10 generaciones): 16 skins, 4 dibujos de cada una para elegir.
"""
import json
import os
import re
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
from PIL import Image, ImageDraw

import rediseno as R
from cuervo_pl import con_estilo
from faccion_pl import grilla

SAL = os.path.join(AQUI, 'pixellab', 'variantes')
LISTA = json.load(open(os.path.join(AQUI, 'variantes.json'), encoding='utf-8'))
POR_HOJA = 16
# Las que se volvieron a pedir, porque no parecían el arma o repetían la idea de otra.
OTRAS = {24: [2, 12, 13, 17, 24, 29, 40, 46, 48, 55, 62, 68, 72, 85, 90, 175], 25: [325, 330, 338, 356, 359, 361, 363, 365], 26: [215, 275, 287, 300, 302],
         27: [20, 46, 60, 97, 100, 111, 146, 152, 192, 204, 207, 219, 240, 243, 323, 327]}
CAB = ('Legendary fantasy RPG weapon icons, one single SLIM weapon each, clear silhouette, always diagonal: handle bottom left, head top right. '
       '8 icons per row: 4 of the first weapon, then 4 of the second.\n')
MAXIMO = 2000                       # letras que acepta PixelLab


def texto(h):
    """El pedido de la hoja, sacando de a poco lo que menos dice hasta que entra."""
    v = [LISTA[k]['pedido'] for k in de_la_hoja(h)]
    for corta in (lambda t: t, lambda t: re.sub(r'\b(an?|the|its) ', '', t), lambda t: re.sub(r'\b(one|very|small|shaped like|shaped as) ', lambda m: 'like ' if 'shaped' in m[0] else '', t),
                  lambda t: re.sub(r' (and|with) ', ', ', t), lambda t: t.rsplit(', ', 1)[0] if len(t) > 105 else t):
        v = [corta(t) for t in v]
        d = CAB + '\n'.join(f'Row {k + 1}: ' + '; then '.join(v[k * 2:k * 2 + 2]) for k in range(-(-len(v) // 2)))
        if len(d) <= MAXIMO:
            return d
    raise ValueError(f'la hoja {h} no entra: {len(d)}')


def hojas():
    return -(-len(LISTA) // POR_HOJA) + len(OTRAS)


def de_la_hoja(h):
    """Los lugares en la lista de las que van en esa hoja, en orden."""
    return OTRAS.get(h) or list(range(h * POR_HOJA, min((h + 1) * POR_HOJA, len(LISTA))))


def hoja(h, _hechas={}):
    if h not in _hechas:
        _hechas[h] = Image.open(os.path.join(SAL, f'{h}.png')).convert('RGBA')
    return _hechas[h]


def pedir(h):
    ims = con_estilo([R.img(g) for g in (24545, 24481, 24631, 24090)], texto(h), '32x32 pixel art RPG inventory icons, dark one pixel outline, crisp '
                     'shading, vivid colors, no background', 700 + h)
    grilla(ims[:64]).save(os.path.join(SAL, f'{h}.png'))


def ver(salida, cuales, z=4):
    w = Image.new('RGB', (8 * 32 * z + 8 * 8, len(cuales) * (8 * 32 * z + 16)), (90, 110, 80)); d = ImageDraw.Draw(w)
    for n, h in enumerate(cuales):
        for i in range(64):
            c, f = i % 8, i // 8; im = hoja(h).crop((c * 32, f * 32, c * 32 + 32, f * 32 + 32)).resize((32 * z, 32 * z), 0)
            x, y = c * (32 * z + 8), n * (8 * 32 * z + 16) + f * 32 * z; w.paste(im, (x, y), im)
            if i % 4 == 0 and i // 4 < len(de_la_hoja(h)):
                k = de_la_hoja(h)[i // 4]; d.text((x + 2, y + 2), f'{k} {LISTA[k]["nombre"]}', fill=(255, 255, 160))
    w.save(salida)


def main():
    os.makedirs(SAL, exist_ok=True)
    for h in [int(x) for x in sys.argv[1:]] or [h for h in range(hojas()) if not os.path.exists(os.path.join(SAL, f'{h}.png'))]:
        pedir(h); print(h, 'lista', flush=True)


if __name__ == '__main__':
    ver(sys.argv[2], [int(x) for x in sys.argv[3:]]) if sys.argv[1:2] == ['ver'] else main()
