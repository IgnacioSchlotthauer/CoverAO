"""El pedido a PixelLab de las armas largas del Guerrero y el Mercenario (P-260, D-595). Las arma `largas.py`.

    python3 largas_pl.py

Una hoja de 64 íconos, ocho por fila: un arma por fila (10 generaciones).
"""
import os
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
import rediseno as R
from cuervo_pl import con_estilo
from faccion_pl import grilla

SAL = os.path.join(AQUI, 'pixellab', 'largas')
CAB = ('Set of medieval fantasy RPG inventory icons, all of them long two handed polearms. One single item per icon, big, centered, filling the icon, '
       'easy to recognize at a glance. Every polearm goes diagonally: end of the shaft at the bottom left, head at the top right. Muted old school '
       'colors.\n')
FILAS = [
    'partisan, plain wooden shaft, broad iron spear head with two small side wings',
    'halberd, wooden shaft, steel axe blade on one side, back hook and top spike, simple',
    'cavalry lance, dark wood shaft with a leather grip, long narrow polished steel point, small red pennant under the point',
    'war halberd, black iron shaft with steel rings, very big curved axe blade, long top spike, scratched steel',
    'guard spear, dark green shaft with golden rings, long bright steel leaf shaped point with a golden base',
    'infernal halberd, black shaft, jagged dark red blade with glowing orange cracks, curved horns, top spike',
    'astral spear, deep blue shaft with silver rings, crescent moon under a pale blue glowing crystal point, small stars',
    'trident, bronze shaft, three sharp bronze points, sea green cloth tied under the points',
]

if __name__ == '__main__':
    os.makedirs(SAL, exist_ok=True)
    d = CAB + '\n'.join(f'Row {k + 1}: {x}.' for k, x in enumerate(FILAS))
    grilla(con_estilo([R.img(g) for g in (24545, 24481, 24631, 24090)], d, '32x32 pixel art RPG inventory icons, dark one pixel outline, crisp '
                      'shading, limited palette, no background', 33)[:64]).save(os.path.join(SAL, 'hoja.png'))
    print('listo')
