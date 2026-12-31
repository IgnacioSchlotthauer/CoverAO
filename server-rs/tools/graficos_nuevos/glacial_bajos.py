"""Armadura de Escamas Glaciales (Bajos): el cuerpo corto (enanos y gnomos) de la armadura de la
prueba de PixelLab (cuerpo 510). No llama a PixelLab: recolorea el cuerpo 254 (la versión para
bajos del 281, el cuerpo del que salió el 510; es el de la Armadura de Cuero Endurecido (Bajos))
con la paleta del 510: escamas celestes, piernas hielo claro, botas y mangas azul noche y las
manos de piel.

Correr con `python3 -I glacial_bajos.py` desde esta carpeta (necesita Cliente/, Pillow y numpy).
Registra en cliente-editado/ el archivo 19147.bmp, los gráficos 23867-23890 (en el mismo hueco
que la prueba de PixelLab) y el cuerpo 511 (sigue al 510). Volver a correrlo reemplaza lo suyo.
"""
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import aoidx as a, recolor
from recolor import ramp
from prueba_pixellab import a_rgb, color_mm, OUT
import numpy as np
from PIL import Image

BASE, CUERPO, ARCH = 254, 511, 19147
GRH0, GRH_FIN = 23867, 23899
NOMBRE = 'Armadura de Escamas Glaciales (Bajos)'
ESCAMAS = ramp('24507a', '3a74a4', '5ea0cc', '7cb6da', '92cae6', 'b4def2', 'd4f0fa')
PIERNAS = ramp('3a74a4', '5ea0cc', '92cae6', 'b4def2', 'd4f0fa')
NAVY = ramp('0a0e1c', '141c34', '202c4c', '2e3e66')
MANO = 3  # filas de piel que quedan al final de cada brazo


def mangas(orig, rec):
    """Los brazos (piel) van con mangas azul noche como en el 510; quedan de piel las últimas
    MANO filas de cada brazo (la mano)."""
    o = np.array(orig.convert('RGBA')); r = np.array(rec)
    piel = np.zeros(o.shape[:2], bool)
    for y, x in zip(*np.nonzero(o[:, :, 3])):
        piel[y, x] = recolor.clase(*o[y, x, :3]) == 'piel'
    visto = np.zeros_like(piel)
    for y0, x0 in zip(*np.nonzero(piel)):
        if visto[y0, x0]: continue
        comp, pila = [], [(y0, x0)]; visto[y0, x0] = True
        while pila:
            y, x = pila.pop(); comp.append((y, x))
            for dy in (-1, 0, 1):
                for dx in (-1, 0, 1):
                    yy, xx = y + dy, x + dx
                    if 0 <= yy < piel.shape[0] and 0 <= xx < piel.shape[1] and piel[yy, xx] and not visto[yy, xx]:
                        visto[yy, xx] = True; pila.append((yy, xx))
        fondo = max(y for y, _ in comp)
        if len(comp) <= 4:  # píxeles sueltos: el cuello (arriba) queda; los del pecho, escamas
            if min(y for y, _ in comp) > 3:
                for y, x in comp: r[y, x, :3] = ESCAMAS[2]
            continue
        for y, x in comp:
            if y <= fondo - MANO:
                lum = recolor.lum(*o[y, x, :3]); r[y, x, :3] = NAVY[min(len(NAVY) - 1, int(lum * len(NAVY)))]
    return Image.fromarray(r, 'RGBA')


def main():
    fr, c = a.body_frames(BASE)
    todos = [f for d in fr for f in d]
    rec = recolor.recolor_frames(todos, {'marron': (ESCAMAS, 0.8), 'amarillo': PIERNAS, 'gris': NAVY, 'rojo': NAVY})
    rec = [mangas(o, r) for o, r in zip(todos, rec)]
    W = max(f.width for f in todos); H = max(f.height for f in todos)
    hoja = Image.new('RGBA', (6 * W, 4 * H))
    g = [GRH0]; lineas = []

    def nuevo():
        n = g[0]; g[0] += 1; assert n <= GRH_FIN and n not in a.G, n; return n
    i = 0; caminar = []
    for r, d in enumerate(fr):
        ids = []
        for k, f in enumerate(d):
            im = rec[i]; i += 1
            hoja.alpha_composite(im, (k * W, r * H))
            n = nuevo(); ids.append(n); crgb, op = a_rgb(im)
            lineas.append(f'{n}={ARCH},{k * W},{r * H},{f.width},{f.height},{color_mm(crgb, op)} ; {NOMBRE} {"NESO"[r]}{k + 1}')
        n = nuevo(); caminar.append(n)
        lineas.append(f'{n}=anim,{a.G[c[r]].get("speed", 1)},' + ','.join(map(str, ids)) + f' ; {NOMBRE} caminar {"NESO"[r]}')
    a_rgb(hoja)[0].save(f'{OUT}/Graficos/{ARCH}.bmp')
    cuerpo_l = f'{CUERPO}={caminar[0]},{caminar[1]},{caminar[2]},{caminar[3]},{c[4]},{c[5]} ; {NOMBRE}'

    def reescribir(nombre, nuevas, es_mio):
        p = os.path.join(OUT, nombre)
        viejas = open(p, encoding='cp1252').read().splitlines()
        quedan = []
        for l in viejas:
            t = l.strip()
            try: num = int(t.split('=')[0]) if t and t[0] not in "';#[" and '=' in t else None
            except ValueError: num = None
            if num is None or not es_mio(num): quedan.append(l)
        open(p, 'w', encoding='cp1252', newline='\r\n').write('\n'.join(quedan + nuevas) + '\n')
    reescribir('graficos-nuevos.txt', lineas, lambda n: GRH0 <= n <= GRH_FIN)
    reescribir('cuerpos-nuevos.txt', [cuerpo_l], lambda n: n == CUERPO)
    print({'grh': [GRH0, g[0] - 1], 'cuerpo': CUERPO, 'archivo': ARCH, 'caminar': caminar})


if __name__ == '__main__':
    main()
