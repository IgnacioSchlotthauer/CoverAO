"""Los dibujos del juego como los ve el cliente nuevo, para los programas de esta carpeta: los del cliente original más los de `cliente-editado/`."""
import os
import re
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [AQUI, os.path.join(AQUI, '..')]
_args, sys.argv = sys.argv, sys.argv[:1]
import guia_datos as D  # noqa: E402

sys.argv = _args
from PIL import Image  # noqa: E402

import aoidx as a  # noqa: E402
import tintes as T  # noqa: E402

M = T.Mundo()
for _l in T.leer('cuerpos-cliente.txt'):
    _m = re.match(r'(cuerpo )?(\d+)=([^;]*)', _l)
    if not _m:
        continue
    _v = _m[3].strip().split(',')
    if _m[1]:
        M.donde['cuerpo' + _m[2]] = [int(x) for x in _v[:4]]
    elif _v[0] == 'anim':
        M.anims[int(_m[2])] = [int(x) for x in _v[2:]]
    else:
        M.cuadros[int(_m[2])] = tuple(int(x) for x in _v[:5])


def cuadro(grh, paso=0):
    f = M.anims.get(grh) or ([grh] if grh in M.cuadros else a.grh_frames(grh)); g = f[paso % len(f)]
    return Image.fromarray(M.cuadro(g).copy(), 'RGBA') if g in M.cuadros else a.frame_img(g)


def cuerpo(n, rumbo=2, paso=0):
    """El cuerpo `n` (`NumRopaje`) mirando al norte, este, sur u oeste (0 a 3)."""
    return cuadro((M.donde.get(f'cuerpo{n}') or a.CUERPOS[n])[rumbo], paso)


def ropaje(objeto):
    return int(re.search(r'\d+', D.OBJ[objeto]['NUMROPAJE'])[0])


def sur(objeto):
    return cuerpo(ropaje(objeto))


def cabeza(n=20, rumbo=2):
    return a.frame_img(a.grh_frames(a.leer_ind(a.CLI + '/Init/cabezas.ind', 4)[n][rumbo])[0])
