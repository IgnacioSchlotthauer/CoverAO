"""P-212: la versión para bajos (enanos y gnomos) de las ropas de tienda que sólo estaban para altos, y la
versión para altos de la Armadura Bruñida, que sólo estaba para bajos. El dibujo es el de la otra versión: los
cuerpos de los bajos llevan la cabeza 10 píxeles más abajo, así que se sacan (o se repiten) 10 filas de cada
cuadro, las que menos se notan, y los pies quedan donde estaban. No usa PixelLab.

`python3 -I otra_altura.py` escribe en cliente-editado/ los BMP 19831-19841, sus gráficos y los cuerpos
546-556. Volver a correrlo reemplaza lo suyo. `--muestra archivo.png` sólo los dibuja al lado del original."""
import os, sys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import aoidx as a
from prueba_pixellab import a_rgb, color_mm, OUT
import numpy as np
from PIL import Image

FILAS = 10
MARCA = '(P-212)'
# cuerpo de origen, nombre de la ropa nueva
QUE = [(350, 'Cota de Mallas +1 (Bajos)'), (93, 'Ropaje Reforzado (Bajos)'), (258, 'Pantalones Arabicos (Bajos)'),
       (38, 'Coraza Clerical (Bajos)'), (257, 'Pantalones Arabicos Rojos (Bajos)'), (98, 'Armadura de Placas Azul (Bajos)'),
       (281, 'Armadura de Cuero Tachonado (Bajos)'), (307, 'Túnica de Clérigo (Bajos)'), (107, 'Armadura de Placas Roja (Bajos)'),
       (94, 'Cotas de Bandas Ocre (Bajos)'), (110, 'Armadura Bruñida')]
CUERPO0, ARCH0 = 546, 19831
# (cuerpo, dirección): filas que no se tocan. Las letras de la capa de la Ocre.
CUIDAR = {(94, 0): range(12, 29)}


def filas(cuadros, cuidar=(), margen=4):
    """Las FILAS filas que menos se distinguen de la de abajo en todos los cuadros, nunca dos seguidas."""
    t = np.stack([np.array(c.convert('RGBA')).astype(float) for c in cuadros])
    t[..., :3] *= t[..., 3:] / 255
    vivas = np.nonzero(t[..., 3].any(axis=(0, 2)))[0]
    y0, y1 = vivas[0] + margen, vivas[-1] - margen
    costo = np.abs(t[:, 1:] - t[:, :-1]).sum(axis=(0, 2, 3))
    # Repartidas: cada una sale de su propio tramo, así no se come sólo las piernas o sólo el pecho.
    bordes = np.linspace(y0, y1, FILAS + 1)
    elegidas = []
    for i in range(FILAS):
        cand = [y for y in range(int(np.ceil(bordes[i])), int(np.ceil(bordes[i + 1]))) if y not in cuidar and (not elegidas or y > elegidas[-1] + 1)]
        if cand:
            elegidas.append(min(cand, key=lambda y: costo[y]))
    resto = sorted((y for y in range(int(y0), int(y1)) if y not in elegidas and y not in cuidar), key=lambda y: costo[y])
    return sorted(elegidas + resto[:FILAS - len(elegidas)])


def cambiar(cuadro, ys, achicar):
    v = np.array(cuadro.convert('RGBA'))
    if achicar:
        r = np.delete(v, ys, axis=0)
        r = np.concatenate([np.zeros((len(ys),) + v.shape[1:], v.dtype), r])
    else:
        r = np.repeat(v, [2 if y in ys else 1 for y in range(len(v))], axis=0)
        assert not r[:len(ys), :, 3].any(), 'se corta arriba'
        r = r[len(ys):]
    return Image.fromarray(r, 'RGBA')


def hechos():
    for k, (base, nombre) in enumerate(QUE):
        fr, c = a.body_frames(base)
        achicar = c[5] == -38
        nuevos = []
        for r, d in enumerate(fr):
            ys = filas(d, CUIDAR.get((base, r), ()))
            nuevos.append([cambiar(f, ys, achicar) for f in d])
        yield k, nombre, fr, c, nuevos, -28 if achicar else -38


def muestra(p):
    W = Image.new('RGBA', (26 * 3 * 14, 46 * 3 * len(QUE)), (70, 90, 60, 255))
    for k, _, fr, _, nuevos, _ in hechos():
        x = 0
        for quien in (fr, nuevos):
            for d, j in ((2, 0), (2, 2), (1, 0), (1, 2), (0, 0), (3, 1)):
                f = quien[d][j].convert('RGBA').resize((78, 138), 0)
                W.alpha_composite(f, (x, k * 138)); x += 78
            x += 78
    W.save(p)


def reescribir(nombre, nuevas):
    p = os.path.join(OUT, nombre)
    quedan = [l for l in open(p, encoding='cp1252').read().splitlines() if MARCA not in l]
    open(p, 'w', encoding='cp1252', newline='\r\n').write('\n'.join(quedan + nuevas) + '\n')


def main():
    usados = set(a.G)
    for l in open(os.path.join(OUT, 'graficos-nuevos.txt'), encoding='cp1252'):
        if MARCA not in l and l.split('=')[0].strip().isdigit():
            usados.add(int(l.split('=')[0]))
    libres = (n for n in range(15562, 32000) if n not in usados)
    g_l, c_l = [], []
    for k, nombre, _, c, nuevos, cabeza in hechos():
        hoja = Image.new('RGBA', (6 * 26, 4 * 46)); caminar = []
        for r, d in enumerate(nuevos):
            ids = []
            for j, im in enumerate(d):
                hoja.alpha_composite(im, (j * 26, r * 46))
                n = next(libres); ids.append(n); crgb, op = a_rgb(im)
                g_l.append(f'{n}={ARCH0 + k},{j * 26},{r * 46},26,46,{color_mm(crgb, op)} ; {nombre} {"NESO"[r]}{j + 1} {MARCA}')
            n = next(libres); caminar.append(n)
            g_l.append(f'{n}=anim,{a.G[c[r]].get("speed", 1)},' + ','.join(map(str, ids)) + f' ; {nombre} caminar {"NESO"[r]} {MARCA}')
        a_rgb(hoja)[0].save(f'{OUT}/Graficos/{ARCH0 + k}.bmp')
        c_l.append(f'{CUERPO0 + k}=' + ','.join(map(str, caminar)) + f',{c[4]},{cabeza} ; {nombre} {MARCA}')
    reescribir('graficos-nuevos.txt', g_l); reescribir('cuerpos-nuevos.txt', c_l)
    print('\n'.join(c_l))


if __name__ == '__main__':
    muestra(sys.argv[2]) if sys.argv[1:2] == ['--muestra'] else main()
