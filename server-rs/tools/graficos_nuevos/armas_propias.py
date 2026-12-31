"""El dibujo en la mano de cada arma, sacado de su ícono (P-275, D-608).

    python3 armas_propias.py             # escribe cliente-editado/armas-cliente.txt, sus imágenes, armas-nuevas.txt y el Anim de obj.dat
    python3 armas_propias.py --revisar   # sólo mira que todo esté como lo deja este programa
    python3 armas_propias.py --muestra ARCHIVO DESDE HASTA

En el juego original 92 armas compartían 9 dibujos: con el Báculo del Deseo se veía el de un báculo de nivel 6. Acá 83 de
ellas tienen un número de animación propio y la que siempre lo usó se queda con el dibujo clásico. El cliente nuevo lee el
dibujo de `armas-cliente.txt`; el editor ve el de antes en `armas-nuevas.txt`. El `.exe` viejo sólo conoce las armas 1 a 32 y con
otra corta la lectura del paquete: el servidor le manda el número de `AnimViejo` (D-610). No gasta en PixelLab.
"""
import os
import re
import sys

AQUI = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [AQUI, os.path.dirname(AQUI)]
ARGS, sys.argv = sys.argv[1:], sys.argv[:1]
import numpy as np  # noqa: E402
from PIL import Image, ImageDraw  # noqa: E402
import aoidx as a  # noqa: E402
import aspectos_armas as W  # noqa: E402
import cuervo as C  # noqa: E402
import emparejar as E  # noqa: E402
import faccion as F  # noqa: E402
import guia_datos as D  # noqa: E402
import rediseno as R  # noqa: E402

F.girar = W.girar
ED, DATOS = W.ED, W.DATOS
CLIENTE, GRH0, ARCHIVO0, ANIM0 = 'armas-cliente.txt', 60000, 60000, 97
MARCA = '; Las 83 armas que compartían dibujo (P-275, D-608): acá, el de siempre. Las escribe tools/graficos_nuevos/armas_propias.py.'
# Animación que usaban: qué armas la dejan. No se cambia el orden ni se saca ninguna: el número sale de la posición.
ARMAS = {
    1: (19, 123, 124, 125, 159, 164, 398, 399, 401, 743, 748, 904, 906, 1144, 1148, 1663, 1664, 1691, 1692),
    4: (569, 744, 747, 984, 1665, 1666),
    6: (1248, 1251, 1609, 1610, 1611, 1675, 1676, 1677, 1678, 1680),
    7: (478, 479, 666, 709, 749, 899, 1001, 1612, 1613, 1681, 1682, 1683, 1684, 1685),
    8: (165, 365, 366, 367, 559, 746, 994, 1261, 1607, 1608, 1669, 1670, 1671, 1672, 1673, 1674, 1689, 1902),
    10: (1080, 1094, 1243, 1244, 1245, 1246, 1247, 1667, 1668, 1901),
    23: (710, 1693, 1694, 1900),
    25: (1690,),
    29: (1679,),
}
# Las reliquias (D-644), que nacen con dibujo propio. Van aparte para no correr los números de las otras.
RELIQUIAS = {4: (2091, 2092, 2093, 2094, 2113, 2115), 10: (2095, 2096), 8: (2097, 2098, 2099, 2100, 2117, 2118), 7: (2101, 2102, 2103, 2104, 2116),
             6: (2105, 2106, 2107, 2108, 2114)}
# La Lanza +1, que hasta D-647 se tiraba y no se veía en la mano.
LARGAS = {9: (742,)}
# Las del Cofre de la Legión (D-663). Las que vengan después van al final, para no correr los números de éstas.
LEGION = {4: (2124, 2125, 2126, 2127, 2132, 2136, 2137, 2142), 7: (2130, 2143), 8: (2131, 2141), 6: (2133, 2134, 2135, 2139, 2140)}
BASE_DE = {o: b for t in (ARMAS, RELIQUIAS, LARGAS, LEGION) for b, os_ in t.items() for o in os_}
ANIM = {o: ANIM0 + k for k, o in enumerate(BASE_DE)}
# El ícono, con el mango abajo a la izquierda y la punta arriba a la derecha.
T = Image.Transpose
GIRO = {**dict.fromkeys((748,), T.FLIP_TOP_BOTTOM), **dict.fromkeys((164, 19, 743, 1690), T.ROTATE_180),
        **dict.fromkeys((123, 746, 749, 1683, 1251, 1248, 1611), T.FLIP_LEFT_RIGHT),
        **dict.fromkeys((479,), T.ROTATE_270), **dict.fromkeys((1001, 899, 1612, 1613), T.ROTATE_90)}
DERECHAS = (1900, 666)  # su ícono está parado
FORMA = {1681: 709, 1684: 1682, 1685: 478}  # el ícono trae flecha o está de frente: la forma de otro arco con sus colores
# Para el `.exe` viejo, las otras armas nuevas: por cómo empieza el nombre (D-610).
PARECIDA = (('Báculo', 6), ('Cayado', 6), ('Arco', 7), ('Daga', 8), ('Kris', 8), ('Puñal', 8), ('Espada', 4), ('Alfanje', 4),
            ('Alabarda', 3), ('Partesana', 9), ('Tridente', 9), ('Lanza', 9))
TIPO = {9: 'lanza', 1: 'espada', 4: 'espada', 6: 'baculo', 7: 'arco', 8: 'daga', 10: 'hacha', 23: 'baculo', 25: 'daga', 29: 'baculo'}
# Animación del juego que da la pose, dónde va la mano (parte del largo), escala a lo ancho y tope a cada lado.
# Achicadas en D-638 para que midan como las del juego.
MANO = dict(espada=(1, .13, .60, 6), daga=(8, .17, .52, 5), hacha=(1, .11, .62, 9), maza=(1, .11, .62, 8), ballesta=(1, .11, .56, 8),
            baculo=(23, 0, .62, 9), arco=(7, 0, .50, 8), lanza=(23, 0, .72, 9))


def tipo(o):
    n = D.OBJ[o]['NAME']
    if n.startswith('Ballesta'):
        return 'ballesta'
    if n.startswith(('Maza', 'Martillo')):
        return 'maza'
    return 'hacha' if n.startswith('Hacha') else TIPO[BASE_DE[o]]


def icono(o):
    g = D.g(o, 'GRHINDEX'); x = np.array(E.recorte(R.GN.get(g) or a.G[g]).convert('RGB'))
    im = Image.fromarray(np.dstack([x, np.where(x.max(-1) > 12, 255, 0).astype(np.uint8)]), 'RGBA')
    return im.transpose(GIRO[o]) if o in GIRO else im


def dibujo(o):
    return R.a_rampa(icono(FORMA[o]), R.rampa(icono(o), 9, .1, 1.0)) if o in FORMA else icono(o)


def extremos(im, derecha):
    ys, xs = np.nonzero(np.array(im)[:, :, 3]); p = np.stack([xs, ys], 1).astype(float)
    t = p @ (np.array([0., -1.]) if derecha else np.array([1., -1.]) / 2 ** .5)
    return p[t <= np.percentile(t, 1) + 2].mean(0), p[t >= np.percentile(t, 99) - 2].mean(0)


def arma(o):
    base, mano, ancho, tope = MANO[tipo(o)]; im = dibujo(o); pie, punta = extremos(im, o in DERECHAS)
    return C.en_la_mano(lambda *_: im, base, tuple(pie + (punta - pie) * mano), tuple(punta), ancho, tope)


def bases():
    """Las cuatro animaciones de cada arma de la base, para el `.exe` viejo."""
    t = open(os.path.join(a.RAIZ, 'Cliente', 'Init', 'armas.dat'), encoding='cp1252').read(); r = {}
    for b in (*ARMAS, *LARGAS):
        s = re.search(rf'(?is)\[ARMA{b}\](.*?)(?=\n\[|\Z)', t).group(1)
        r[b] = [int(re.search(rf'(?im)^Dir{k}=(\d+)', s).group(1)) for k in (1, 2, 3, 4)]
    return r


def armar():
    """Lo que tiene que decir cada archivo: textos por nombre e imágenes por número."""
    g = iter(range(GRH0, 65536)); lineas, armas, imagenes = [], [], {}
    for k, o in enumerate(BASE_DE):
        nombre = D.OBJ[o]['NAME'].strip(); fr = arma(o); w, h = fr[0][0].size; ar = ARCHIVO0 + k; vistos, dirs = {}, []
        img = Image.new('RGBA', (w * max(map(len, fr)), h * 4)); imagenes[ar] = img
        for r, fila in enumerate(fr):
            ids = []
            for j, f in enumerate(fila):
                img.alpha_composite(f, (j * w, r * h)); b = f.tobytes()
                if b not in vistos:
                    vistos[b] = next(g); lineas.append(f'{vistos[b]}={ar},{j * w},{r * h},{w},{h},0 ; {nombre} {"NESO"[r]}{j + 1}')
                ids.append(vistos[b])
            n = next(g); dirs.append(n); lineas.append(f'{n}=anim,1,' + ','.join(map(str, ids)) + f' ; {nombre} caminar {"NESO"[r]}')
        armas.append(f'arma {ANIM[o]}=' + ','.join(map(str, dirs)) + f' ; {nombre}')
    cab = ['; El dibujo en la mano de las armas que lo compartían (P-275, D-608). Lo lee sólo el cliente nuevo.',
           '; Lo escribe server-rs/tools/graficos_nuevos/armas_propias.py: no se edita a mano.']
    viejas = open(f'{ED}/armas-nuevas.txt', encoding='cp1252', newline='').read(); fin = '\r\n' if '\r\n' in viejas else '\n'
    viejas = viejas.split(MARCA)[0].rstrip() + fin; bs = bases()
    assert not [n for n in re.findall(r'(?m)^(\d+)=', viejas) if int(n) >= ANIM0], 'alguna arma nueva usa uno de estos números'
    viejas += fin.join([MARCA] + [f'{ANIM[o]}=' + ','.join(map(str, bs[b])) + f' ; {D.OBJ[o]["NAME"].strip()}' for o, b in BASE_DE.items()]) + fin
    p = os.path.join(DATOS, 'obj.dat'); obj = open(p, encoding='utf-16', newline='').read()
    for o, b in BASE_DE.items():
        def cambia(m):
            t, n = re.subn(r'(?im)^(Anim=)(\d+)', lambda x: x.group(1) + str(ANIM[o]), m.group(0)); assert n == 1, (o, n); return t
        obj, n = re.subn(rf'(?ms)^\[OBJ{o}\].*?(?=^\[|\Z)', cambia, obj, count=1); assert n == 1, o
    viejo = dict(BASE_DE)
    for o in D.OBJ:
        if D.ranura(o) in ('Arma', 'Armas') and D.g(o, 'ANIM') > 32 and o not in viejo:
            viejo[o] = next(n for p_, n in PARECIDA if D.OBJ[o]['NAME'].startswith(p_))
    for o, b in viejo.items():
        def anota(m):
            t = re.sub(r'(?im)^AnimViejo=.*\r?\n', '', m.group(0)); t, n = re.subn(r'(?im)^Anim=\d+(\r?\n)', lambda x: f'{x.group(0)}AnimViejo={b}{x.group(1)}', t)
            assert n == 1, (o, n); return t
        obj, n = re.subn(rf'(?ms)^\[OBJ{o}\].*?(?=^\[|\Z)', anota, obj, count=1); assert n == 1, o
    return {f'{ED}/{CLIENTE}': ('cp1252', '\n'.join(cab + lineas + armas) + '\n'), f'{ED}/armas-nuevas.txt': ('cp1252', viejas), p: ('utf-16', obj)}, imagenes


def escribir():
    textos, imagenes = armar()
    for f in os.listdir(f'{ED}/Graficos'):
        if re.fullmatch(r'6[01]\d{3}\.bmp', f):
            os.remove(f'{ED}/Graficos/{f}')
    for n, img in imagenes.items():
        W.guardar(img, n)
    for p, (cod, t) in textos.items():
        with open(p, 'wb') as f:
            f.write(b'\xff\xfe' + t.encode('utf-16-le') if cod == 'utf-16' else t.encode(cod))
    print(len(imagenes), 'armas con dibujo propio')


def revisar():
    textos, imagenes = armar(); mal = [os.path.basename(p) for p, (cod, t) in textos.items() if not os.path.exists(p) or open(p, encoding=cod, newline='').read() != t]
    for n, img in imagenes.items():
        p = f'{ED}/Graficos/{n}.bmp'
        if not os.path.exists(p) or np.array(Image.open(p).convert('RGB')).tobytes() != np.array(W.a_rgb(img)[0]).tobytes():
            mal.append(f'{n}.bmp')
    usos = {}
    for i in D.OBJ:
        if D.ranura(i) in ('Arma', 'Armas') and D.obtenible(i):
            usos.setdefault(D.g(i, 'ANIM'), []).append(i)
    rep = {k: v for k, v in usos.items() if len(v) > 1}
    print(f'{len(BASE_DE)} armas; desactualizados: {mal or 0}; dibujos compartidos: {rep or 0}')
    return 1 if mal or rep else 0


def muestra(salida, desde, hasta, z=2):
    fr, _ = a.body_frames(1); w, h, cols = 46, 60, 3; os_ = list(BASE_DE)[desde:hasta]
    q = Image.new('RGB', ((w * 6 * z + 76) * cols, h * -(-len(os_) // cols) * z), (90, 110, 80)); d_ = ImageDraw.Draw(q)
    for n, o in enumerate(os_):
        p = arma(o); x0, y0 = n % cols * (w * 6 * z + 76), n // cols * h * z; ic = dibujo(o).resize((64, 64), 0); q.paste(ic, (x0, y0 + 20), ic)
        d_.text((x0 + 2, y0 + 2), f'{o} {D.OBJ[o]["NAME"]}'[:26].encode('ascii', 'replace').decode(), fill=(255, 255, 255))
        for m, (d, j) in enumerate(((2, 0), (2, 2), (1, 0), (1, 2), (3, 0), (0, 0))):
            im = Image.new('RGBA', (w, h)); cu = fr[d][j]; ar = p[d][min(j, len(p[d]) - 1)]
            capas = [(cu, (w - cu.width) // 2, h - 4 - cu.height), (ar, (w - ar.width) // 2, h - 4 - ar.height)]
            for g, x, y in capas if d else capas[::-1]:
                im.alpha_composite(g, (max(0, x), max(0, y)))
            im = im.resize((w * z, h * z), 0); q.paste(im, (x0 + 66 + m * w * z, y0), im)
    q.save(salida)


if __name__ == '__main__':
    if ARGS[:1] == ['--revisar']:
        sys.exit(revisar())
    muestra(ARGS[1], int(ARGS[2]), int(ARGS[3])) if ARGS[:1] == ['--muestra'] else escribir()
