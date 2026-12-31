"""P-336 (D-663): las 20 armas del Cofre de la Legión. Escribe los íconos y los objetos.

    python3 legion.py                    # cliente-editado/ (íconos) y obj.dat
    python3 legion.py --revisar          # sólo mira que todo esté como lo deja este programa
    python3 legion.py --muestra ARCHIVO  # las 20 en grande, con su nombre y en la mano

La lista está en `legion.json`: las 12 del 2 % (una por clase) y las 8 legendarias del 1 %. Los números salen de `docs-migracion/PLAN-COFRE-CREDITOS.md`:
2 más de golpe que la mejor de cada clase (el Ladrón, 1), o 1 más y un potenciador. No llama a PixelLab: los dibujos son de los que se pidieron para otras cosas y nadie
usaba. Los nudillos, que eran pocos, y algunos más van retocados acá mismo para no parecerse a una reliquia o a una skin. Después hay que correr
`armas_propias.py` (el dibujo en la mano) y `../brillo_armas.py`. Qué trae el cofre y con qué porcentaje está en `Dat/Cofres.dat`.
"""
import json
import os
import re
import sys

AQUI = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [AQUI, os.path.dirname(AQUI)]
ARGS, sys.argv = sys.argv[1:], sys.argv[:1]
from PIL import Image, ImageDraw  # noqa: E402
import aoidx as a  # noqa: E402
import faccion as F  # noqa: E402
import reliquias as RE  # noqa: E402
from prueba_pixellab import a_rgb, color_mm  # noqa: E402
from variantes_armas import sin_chispas  # noqa: E402

LISTA = json.load(open(os.path.join(AQUI, 'legion.json'), encoding='utf-8'))
ED, DAT = RE.ED, RE.DAT
MARCA, GRH0, ARCHIVO, NIVEL = '(D-663)', 17790, 20017, 50
POTENCIADOR = {**RE.POTENCIADOR, 6: 'Paraliza'}


# ------------------------------------------------------------------ retoques
CONTORNO, ORO = (8, 8, 14), ((120, 72, 14), (226, 164, 48), (255, 236, 150))


def luz(p):
    return (p[0] * 30 + p[1] * 59 + p[2] * 11) / 100


def gris(p, n=26):
    return max(p[:3]) - min(p[:3]) < n


def puntos(im):
    return [(x, y, im.getpixel((x, y))) for y in range(32) for x in range(32) if im.getpixel((x, y))[3]]


def pinta(im, pts, c):
    for q in pts:
        im.putpixel(q, (*c, 255))


def borra(im, si):
    for x, y, _ in puntos(im):
        if si(x, y):
            im.putpixel((x, y), (0, 0, 0, 0))


def tine(im, de, si, colores, lo, hi):
    """Pasa a `colores` (de la sombra a la luz) lo que elige `si`, mirando el dibujo `de`: así un cambio no arrastra al siguiente."""
    for x, y, p in puntos(de):
        if si(x, y, p):
            t = max(0, min(1, (luz(p) - lo) / (hi - lo))) * (len(colores) - 1); i = min(int(t), len(colores) - 2)
            im.putpixel((x, y), (*(round(u + (v - u) * (t - i)) for u, v in zip(colores[i], colores[i + 1])), 255))


def linea(p, q):
    n = max(abs(q[0] - p[0]), abs(q[1] - p[1])); return [(round(p[0] + (q[0] - p[0]) * t / n), round(p[1] + (q[1] - p[1]) * t / n)) for t in range(n + 1)]


def bordea(im, pts):
    for x, y in pts:
        for q in ((x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)):
            if 0 <= q[0] < 32 and 0 <= q[1] < 32 and not im.getpixel(q)[3]:
                pinta(im, [q], CONTORNO)


def leon(im):
    """Una cabeza de león en la guarda: sin ella era la espada de siempre, igual a la de una skin."""
    colores = {'m': (120, 56, 10), 'M': (206, 120, 28), 'y': (255, 214, 96), 'Y': (255, 240, 170), 'k': (60, 20, 8)}
    cara = '.mM.M.Mm. mMMMMMMMm MMyyyyyMM mMkyyykMm MMyyYyyMM mMMYkYMMm .mMYYYMm. ..mMkMm.. ...mMm...'.split()
    p = {(5 + i, 18 + j): c for j, fila in enumerate(cara) for i, c in enumerate(fila) if c != '.'}; bordea(im, p)
    for q, c in p.items():
        pinta(im, [q], colores[c])


def fina(im):
    """La hoja, un punto más angosta: se saca el medio y se corre el filo de abajo contra el de arriba."""
    de = im.copy(); borra(im, lambda x, y: x - y >= -5 and x + y >= 32)
    for x, y, p in puntos(de):
        if x - y >= -5 and x + y >= 34:
            im.putpixel((x - 1, y - 1), p)


def marmol(im):
    """El puño de piedra de los Puños del Titán, sin grietas: mármol claro con bandas de bronce."""
    de = im.copy()
    tine(im, de, lambda x, y, p: gris(p) and max(p[:3]) > 58, [(84, 72, 60), (168, 152, 124), (238, 228, 204)], 60, 150)
    tine(im, de, lambda x, y, p: not gris(p) and max(p[:3]) > 50, [(58, 28, 14), (150, 86, 32), (226, 150, 54), (255, 222, 130)], 32, 190)


def lira(im):
    """El guante, en verde de juglar y con una lira de tres cuerdas en lugar de las garras."""
    de = im.copy(); tine(im, de, lambda x, y, p: p[0] - p[2] >= 14 and p[0] < 140 and max(p[:3]) > 38, [(10, 34, 28), (18, 92, 66), (64, 170, 118)], 24, 95)
    borra(im, lambda x, y: x - y > 4)
    lados = linea((13, 9), (21, 1)) + linea((22, 1), (30, 9)); abajo = linea((21, 17), (29, 9)) + linea((13, 8), (22, 17)); marco = lados + abajo
    marco += [(x + 1, y) for x, y in lados[:9]] + [(x, y + 1) for x, y in linea((21, 17), (29, 9))]; bordea(im, marco)
    pinta(im, [(x, s - x) for s in (26, 30, 34) for x in range(12, 31) if 5 < 2 * x - s < 20], (255, 244, 196))
    pinta(im, marco, ORO[1]); pinta(im, lados[::2], ORO[2]); pinta(im, abajo[::2], (176, 116, 28))


def rayo(im):
    """La manopla de hierro, sin la cadena, en acero azul con púas de luz y un rayo en el dorso."""
    borra(im, lambda x, y: x >= 15 and y >= 21 or x >= 14 and y >= 27); de = im.copy()
    tine(im, de, lambda x, y, p: gris(p, 25) and max(p[:3]) > 24, [(20, 28, 56), (52, 78, 136), (140, 184, 236)], 22, 95)
    tine(im, de, lambda x, y, p: p[0] - p[2] > 24 and p[0] - p[1] > 40, [(130, 78, 0), (255, 206, 40), (255, 250, 190)], 15, 75)
    tine(im, de, lambda x, y, p: y >= 14 and p[0] - p[2] > 8 and max(p[:3]) > 38, [(96, 58, 10), (214, 152, 40), (255, 232, 140)], 35, 125)
    r = [(17, 8), (16, 9), (16, 10), (15, 10), (15, 11), (14, 12), (15, 12), (16, 12), (17, 12), (16, 13), (15, 14), (15, 15), (14, 15), (14, 16), (13, 17)]
    pinta(im, r, (255, 222, 70)); pinta(im, r[1::3], (255, 250, 200))


def llave(im):
    """La espada con forma de ganzúa: hoja de acero, oro en la anilla y los dientes, y una guarda para que se lea como espada."""
    de = im.copy(); hoja = lambda x, y, p: max(p[:3]) > 30 and -3 <= x - y < 18  # noqa: E731
    tine(im, de, hoja, [(84, 92, 112), (168, 180, 198), (240, 246, 252)], 30, 70)
    tine(im, de, lambda x, y, p: max(p[:3]) > 30 and not hoja(x, y, p), [(120, 70, 14), (224, 160, 44), (255, 238, 150)], 30, 70)
    g = linea((10, 14), (17, 21)); bordea(im, g); pinta(im, g, ORO[1]); pinta(im, g[:3], ORO[2]); pinta(im, g[-2:], ORO[0])


def orbe(im):
    """El fondo del aro dorado, de vidrio azul."""
    v = [(x, y) for x, y, p in puntos(im) if luz(p) < 40 and 18 <= x < 28 and 4 <= y < 13]; cx, cy = (sum(q[n] for q in v) / len(v) - 1.5 for n in (0, 1))
    for x, y in v:
        d = ((x - cx) ** 2 + (y - cy) ** 2) ** .5
        pinta(im, [(x, y)], next(c for r, c in ((1.2, (150, 214, 255)), (2.8, (84, 150, 232)), (4.4, (48, 96, 186)), (5.8, (28, 54, 124)), (99, (16, 28, 72))) if d < r))
    pinta(im, [(int(cx), int(cy))], (255, 255, 255))


def acero_negro(im):
    """La hoja gris del sable, negra y con el filo claro."""
    h = {(x, y) for x, y, p in puntos(im) if gris(p, 34) and luz(p) > 58 and x >= 13 and x + y >= 28 and -1 <= x - y and y < 19}
    for x, y in h:
        filo, lomo = not {(x + 1, y + 1), (x + 1, y)} <= h, (x - 1, y - 1) not in h
        pinta(im, [(x, y)], (214, 226, 244) if filo else (96, 104, 128) if lomo else (38, 42, 58) if (x - y) % 5 else (54, 60, 80))


def savia(im):
    """La gema amarilla, roja: con la amarilla se confundía con otra skin."""
    pinta(im, [(26, 5), (25, 6), (26, 6), (27, 6), (25, 7), (26, 7), (27, 7), (26, 8)], (206, 44, 28))
    pinta(im, [(25, 6), (26, 6)], (255, 150, 110)); pinta(im, [(27, 7), (26, 8)], (136, 18, 16))


# Carpeta de `pixellab/`, hoja, fila y columna del dibujo elegido, en el orden de la lista, y su retoque.
DIBUJO = [('variantes', 20, 7, 5, leon), ('variantes', 3, 5, 4, fina), ('variantes', 10, 7, 4), ('variantes', 1, 4, 4), ('reliquias', 2, 7, 7, marmol), ('reliquias', 2, 2, 2, lira),
          ('variantes', 21, 0, 3), ('variantes', 11, 4, 4), ('variantes', 0, 3, 4, llave), ('variantes', 26, 0, 7), ('variantes', 31, 1, 0, savia), ('variantes', 31, 4, 1),
          ('variantes', 27, 1, 0), ('variantes', 4, 6, 4), ('reliquias', 3, 1, 0, rayo), ('variantes', 27, 6, 0, orbe), ('variantes', 28, 1, 3), ('variantes', 12, 7, 0),
          ('variantes', 4, 2, 2, acero_negro), ('variantes', 42, 1, 4)]


def icono(k):
    d, h, f, c, *retoque = DIBUJO[k]
    im = sin_chispas(F.limpiar(Image.open(os.path.join(AQUI, 'pixellab', d, f'{h}.png')).convert('RGBA').crop((c * 32, f * 32, c * 32 + 32, f * 32 + 32))))
    for r in retoque:
        r(im)
    return im


def tira():
    t = Image.new('RGBA', (32 * 7, 32 * -(-len(LISTA) // 7)))
    for k in range(len(LISTA)):
        t.alpha_composite(icono(k), (k % 7 * 32, k // 7 * 32))
    return t


def bloque(k):
    """Las claves del objeto, en orden: las de una reliquia del mismo tipo, y las dos que son sólo de éstas."""
    r = LISTA[k]; t = r['tipo']; v = [('Name', r['nombre']), ('GrhIndex', GRH0 + k), ('ObjType', 46 if t == 'nudillos' else 2)]
    if t == 'arco':
        v += [('SubTipo', 4), ('Proyectil', 1), ('Municiones', 1), ('DosManos', 1)]
    v += [('MinHIT', r['hit'][0]), ('MaxHIT', r['hit'][1]), ('Valor', RE.VALOR[NIVEL]), ('MinELV', NIVEL), ('peso', RE.PESO[t])]
    if t in RE.ANIM:
        v += [('Anim', RE.ANIM[t])]
    if t == 'daga':
        v += [('Apuñala', 1)]
    if t == 'baculo':
        v += [('EfectoMagico', 14), ('CuantoAumento', r['dm'])]
    if 'potenciador' in r:
        v += [('Potenciador', '{},{}'.format(POTENCIADOR[r['potenciador'][0]], r['potenciador'][1]))]
    v += [('QuedaAlMorir', 1), ('SinMercado', 1), ('subastable', 1), ('Crucial', 1)]
    return v + [(f'CP{n + 1}', c) for n, c in enumerate(c for c in RE.CLASES if c not in r['clases'])] + [('Texto', r['texto'])]


def con_objetos(s):
    """`obj.dat` con las 20. Lo que otros programas le agregan a cada una (`Anim`, `AnimViejo`, `Brillo`) queda."""
    for k, r in enumerate(LISTA):
        m = re.search(rf'(?ms)^\[OBJ{r["obj"]}\]\r\n(.*?)(?=^\[|\Z)', s); v = bloque(k)
        if m:
            viejo = dict(re.findall(r'(?m)^(\w+)=([^\r\n]*)', m.group(1))); mias = {c for c, _ in v} | {f'CP{n}' for n in range(1, 19)} | {'Potenciador'}
            i = [c for c, _ in v].index('Anim') + 1 if 'AnimViejo' in viejo else 0
            v[i:i] = [('AnimViejo', viejo['AnimViejo'])] if i else []
            v = [(c, viejo.get(c, x) if c == 'Anim' else x) for c, x in v] + [(c, x) for c, x in viejo.items() if c not in mias | {'AnimViejo'}]
            s = s[:m.start()] + s[m.end():]
        s = s.rstrip('\r\n') + f'\r\n\r\n[OBJ{r["obj"]}]\r\n' + ''.join(f'{c}={x}\r\n' for c, x in v)
    return re.sub(r'(?m)^NumOBJs=\d+', lambda m: f'NumOBJs={max(int(m.group(0)[8:]), max(r["obj"] for r in LISTA))}', s, count=1)


def armar():
    p = f'{ED}/graficos-nuevos.txt'; t = open(p, encoding='cp1252', newline='').read(); ls = [x for x in t.split('\n') if x and MARCA not in x]
    q = f'{DAT}/obj.dat'; obj = open(q, encoding='utf-16', newline='').read(); mias = {r['obj'] for r in LISTA}
    ajenos = {int(g) for o, g in re.findall(r'(?ms)^\[OBJ(\d+)\][^\[]*?^GrhIndex=(\d+)', obj) if int(o) not in mias}
    ocupados = {int(x.split('=')[0]) for x in ls if x[:1].isdigit()} | set(a.G) | ajenos
    assert not ocupados & set(range(GRH0, GRH0 + len(LISTA))), 'algún número ya es de otro gráfico'
    for k, r in enumerate(LISTA):
        ls.append(f'{GRH0 + k}={ARCHIVO},{k % 7 * 32},{k // 7 * 32},32,32,{color_mm(*a_rgb(icono(k)))} ; {r["nombre"]} {MARCA}')
    return {p: ('cp1252', '\n'.join(ls) + '\n'), q: ('utf-16', con_objetos(obj))}


def muestra(salida, z=4):
    """Una lámina para mostrar: el ícono grande y el arma en la mano, de frente y de costado."""
    import armas_propias as AP
    from PIL import ImageFont
    fr, _ = a.body_frames(1); ancho, alto, cols = 430, 178, 4; w = Image.new('RGB', (ancho * cols, alto * -(-len(LISTA) // cols)), (58, 64, 58)); d = ImageDraw.Draw(w)
    try:
        letra = ImageFont.truetype('DejaVuSans.ttf', 14)
    except OSError:
        letra = ImageFont.load_default()
    for k, r in enumerate(LISTA):
        x0, y0 = k % cols * ancho, k // cols * alto; im = icono(k).resize((32 * z, 32 * z), 0); w.paste(im, (x0 + 10, y0 + 34), im)
        d.text((x0 + 10, y0 + 10), f'{r["nombre"]}{" *" if "potenciador" in r else ""}', fill=(255, 236, 150) if 'potenciador' in r else (240, 240, 240), font=letra)
        if r['tipo'] == 'nudillos':
            d.text((x0 + 170, y0 + 90), 'los nudillos no se ven\nen la mano', fill=(170, 176, 170), font=letra); continue
        p = AP.arma(r['obj'])
        for n, (dd, j) in enumerate(((2, 0), (1, 0))):
            q = Image.new('RGBA', (46, 60)); cu = fr[dd][j]; ar = p[dd][min(j, len(p[dd]) - 1)]
            for g in (cu, ar):
                q.alpha_composite(g, (max(0, (46 - g.width) // 2), max(0, 56 - g.height)))
            q = q.resize((46 * 5 // 2, 60 * 5 // 2), 0); w.paste(q, (x0 + 170 + n * 125, y0 + 24), q)
    d.text((x0 + ancho - 130, y0 + alto - 20), '* las legendarias', fill=(255, 236, 150), font=letra); w.save(salida)


def main():
    if ARGS[:1] == ['--muestra']:
        return muestra(ARGS[1])
    imagen = a_rgb(tira())[0]; b = f'{ED}/Graficos/{ARCHIVO}.bmp'; textos = armar()
    if ARGS[:1] == ['--revisar']:
        mal = [os.path.basename(p) for p, (cod, t) in textos.items() if RE.sin_orden(open(p, encoding=cod, newline='').read()) != RE.sin_orden(t)]
        if not os.path.exists(b) or Image.open(b).convert('RGB').tobytes() != imagen.tobytes():
            mal.append(os.path.basename(b))
        print(f'{len(LISTA)} armas de la Legión; desactualizados: {mal or 0}'); sys.exit(1 if mal else 0)
    imagen.save(b)
    for p, (cod, t) in textos.items():
        with open(p, 'wb') as f:
            f.write(b'\xff\xfe' + t.encode('utf-16-le') if cod == 'utf-16' else t.encode(cod))
    print(len(LISTA), 'armas de la Legión')


if __name__ == '__main__':
    main()
