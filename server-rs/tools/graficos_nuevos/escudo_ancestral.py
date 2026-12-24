#!/usr/bin/env python3
"""D-458 (P-94): rehace los cuadros del escudo 49 (Égida del Árbol Ancestral).

Nació de la silueta del escudo 26 del juego ("Escudo azul", que ningún objeto usa): mirando al
norte ese escudo se dibuja entero sobre la espalda. Acá se usa la silueta del 23 (Escudo Mediano),
que de espaldas asoma sólo por el costado como todos los demás. Mismos GrhIndex y mismo archivo.

    python3 escudo_ancestral.py            # reescribe cliente-editado/Graficos/<archivo>.bmp
"""
import os
import re

from PIL import Image

import rediseno as R
import set_glacial as S

NUM, BASE, ICONO = 49, 23, 24624


def main():
    nuevos = R.escudo_desde_icono(BASE, R.icono_nuevo(ICONO))
    grhs = [R.cuadros(g) for g in R.anims_puestos('escudo', NUM)]
    defs = {}
    ruta = os.path.join(R.a.RAIZ, 'cliente-editado', 'graficos-nuevos.txt')
    for l in open(ruta, encoding='cp1252'):
        m = re.match(r'\s*(\d+)=(\d+),(\d+),(\d+),(\d+),(\d+)', l)
        if m:
            v = [int(x) for x in m.groups()]
            defs[v[0]] = v[1:]
    archivos = {defs[g][0] for fila in grhs for g in fila}
    assert len(archivos) == 1, archivos
    bmp = os.path.join(R.a.RAIZ, 'cliente-editado', 'Graficos', f'{archivos.pop()}.bmp')
    hoja = Image.open(bmp).convert('RGB')
    for fila, gf in zip(nuevos, grhs):
        assert len(fila) == len(gf), (len(fila), len(gf))
        for f, g in zip(fila, gf):
            _, x, y, w, h = defs[g]
            assert f.size == (w, h), (f.size, w, h)
            rgb, _ = S.a_rgb(f)
            hoja.paste(Image.fromarray(rgb.astype('uint8')) if not isinstance(rgb, Image.Image) else rgb, (x, y))
    hoja.save(bmp)
    print('listo', bmp)


if __name__ == '__main__':
    main()
