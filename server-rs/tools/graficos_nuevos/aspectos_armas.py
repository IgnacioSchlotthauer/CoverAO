"""P-254 (D-596): los gráficos y los productos de los aspectos de cada arma.

    python3 -I aspectos_armas.py                      escribe cliente-editado/aspectos.txt, sus imágenes y Dat/Tienda.dat
    python3 -I aspectos_armas.py ver salida.png 0 64  mira puestos los del 0 al 63

No llama a PixelLab: usa las hojas de `pixellab/aspectos_armas/` y la lista de `aspectos_armas_pl.py`. Volver a correrlo reemplaza lo suyo.

Van en su propio archivo (ver `ao-recursos/src/aspectos.rs`): en los índices del juego los números son de 16 bits y casi no quedan libres. Sólo
los ve el cliente nuevo.
"""
import os
import re
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
import json

import numpy as np
from PIL import Image

import aoidx as a
import aspectos as V
import aspectos_armas_pl as P
import cuervo as C
import faccion as F
from prueba_pixellab import a_rgb

ED = F.ED
DATOS = os.path.join(ED, '..', 'datos-editados', 'Dat')
GRH0, ARCH0, ARMA0, PROD0 = 40001, 40000, 1001, 58
GRH_PREVIAS = 48001                 # las de FAMILIAS y CUERVO, achicadas (D-638): para el cliente nuevo le ganan a las de `armas-nuevas.txt`
# El dibujo elegido de los cuatro de cada arma (sin esto, el segundo).
ELEGIDO = {1: 2, 3: 3, 5: 3, 7: 2, 8: 2, 9: 3, 15: 2, 27: 2, 29: 2, 34: 3, 36: 0, 37: 0, 38: 2, 45: 3, 47: 2, 48: 0, 50: 2, 64: 2, 66: 3, 67: 0, 69: 2, 73: 2,
           77: 2, 78: 2, 79: 3, 81: 2, 84: 2, 89: 2, 90: 0, 94: 3, 101: 2, 102: 3, 103: 3, 104: 0, 105: 3, 106: 2, 108: 0, 112: 0, 113: 0, 114: 0, 116: 0,
           117: 2, 118: 0, 119: 3, 121: 0, 122: 2, 124: 0, 127: 0, 128: 5, 129: 5, 130: 2, 131: 6, 132: 4, 133: 1,
           134: 1}
# Lo que no va como los demás de su tipo: el punto del ícono que va en la mano, la punta, la escala a lo ancho y el tope a cada lado.
BALLESTA = (1, (5, 26), (28, 3), 0.56, 8)
MANO = {108: BALLESTA, 113: BALLESTA}
# Los aspectos que ya había por tipo de arma, ahora cada uno en un arma: animación de `armas.dat`, ícono, objetos, nombre, color y nivel.
FAMILIAS = {
    'viajero': (100, 1, '9FD0FF', dict(espada=(164, 743), hacha=(159,), maza=(1663,), lanza=(656, 742), daga=(15, 165, 365, 366, 367, 746), baculo=(1251,),
                                        arco=(479,))),
    'capitan': (200, 2, 'FF5058', dict(espada=(403,), hacha=(1243,), maza=(1144, 1148), lanza=(2053,), daga=(559,), baculo=(710,), arco=(1684,))),
    'fenix': (400, 3, 'FFA030', dict(espada=(1988,), hacha=(2056,), maza=(1692,), lanza=(2057,), daga=(1991,), baculo=(1989,), arco=(1990,))),
}
CUERVO = {'espada': ((978,), 65, 12813), 'baculo': ((1250,), 66, 12814), 'daga': ((1967,), 67, 12815)}


def objetos():
    t = open(os.path.join(DATOS, 'obj.dat'), encoding='utf-16').read().replace('\r', ''); o = {}
    for m in re.finditer(r'(?m)^\[OBJ(\d+)\][^\n]*\n(.*?)(?=^\[|\Z)', t, re.S | re.M):
        g = lambda k: (re.search(rf'(?im)^{k}=([^\n]*)', m.group(2)) or [0, ''])[1].strip()
        o[int(m.group(1))] = (g('Name'), int(g('MinELV') or 0))
    return o


def nombre_base(n):
    """Sin la mejora ni lo que dice entre paréntesis: "Báculo de Roble (DM +2)" es "Báculo de Roble"."""
    return re.sub(r'\s*(\(.*\)|\+\d+)\s*$', '', n)


def icono(k):
    h = next((h for h, (filas, _) in P.OTRAS.items() if k in filas), None)
    if h:
        n = list(P.OTRAS[h][0]).index(k) * 8 + ELEGIDO.get(k, 0)
    else:
        h, j = divmod(k, P.POR_HOJA); n = j * 4 + ELEGIDO.get(k, 1)
    im = P.hoja(h); return F.limpiar(im.crop((n % 8 * 32, n // 8 * 32, n % 8 * 32 + 32, n // 8 * 32 + 32)))


def girar(ico, a_, b_, A, B, ancho, tope, espejo=1):
    """`F.girar`, igual pero de una vez para todos los puntos: acá son miles de cuadros."""
    x = np.array(ico).astype(float); h, w = x.shape[:2]; a_, b_ = np.array(a_, float), np.array(b_, float)
    li = np.hypot(*(b_ - a_)); ui = (b_ - a_) / li; vi = np.array([-ui[1], ui[0]])
    ld = np.hypot(*(B - A)); ud = (B - A) / ld; vd = np.array([-ud[1], ud[0]])
    yy, xx, sy, sx = np.meshgrid(np.arange(F.AH), np.arange(F.AW), np.arange(4), np.arange(4), indexing='ij')
    px, py = xx - 0.375 + sx / 4 - A[0], yy - 0.375 + sy / 4 - A[1]
    t, s = px * ud[0] + py * ud[1], px * vd[0] + py * vd[1]
    q = [a_[c] + ui[c] * (t * li / ld) + vi[c] * (espejo * s / ancho) for c in (0, 1)]
    j, i = np.round(q[0]).astype(int), np.round(q[1]).astype(int)
    va = (np.abs(s) <= tope) & (i >= 0) & (i < h) & (j >= 0) & (j < w); i, j = i.clip(0, h - 1), j.clip(0, w - 1); va &= x[i, j, 3] > 0
    out = np.zeros((F.AH, F.AW, 4), np.uint8)
    for y, z in zip(*np.nonzero(va.sum((2, 3)) >= 7)):
        c = x[i[y, z][va[y, z]], j[y, z][va[y, z]], :3]; claros = c[c.max(axis=1) > 40]
        out[y, z, :3] = np.median(claros if len(claros) >= 6 else c, axis=0); out[y, z, 3] = 255
    return F.contorno(F.limpiar(Image.fromarray(out, 'RGBA')))


F.girar = girar


def arma(k):
    return en_mano(P.ARMAS[k][0], icono(k), k in MANO)


def en_mano(tipo, ico, ballesta=False):
    base, a_, b_, ancho, tope = BALLESTA if ballesta else V.MANO[tipo]
    if tipo == 'arco' and not ballesta:  # la cuerda va del lado de arriba, como en los arcos de `aspectos.py`
        ys, xs = np.nonzero(np.array(ico)[:, :, 3])
        if (xs + ys).mean() < 31:
            ico = ico.transpose(Image.TRANSVERSE)
    return C.en_la_mano(lambda *_: ico, base, a_, b_, ancho, tope)


def ver(salida, de, hasta, z=2):
    fr, c = a.body_frames(1); W, H, COLS = 46, 60, 3; ks = range(de, min(hasta, len(P.ARMAS))); filas = -(-len(ks) // COLS)
    w = Image.new('RGB', ((W * 6 * z + 76) * COLS, H * filas * z), (90, 110, 80))
    for n, k in enumerate(ks):
        q = arma(k); x0, y0 = n % COLS * (W * 6 * z + 76), n // COLS * H * z; i = icono(k).resize((64, 64), 0); w.paste(i, (x0, y0 + 20), i)
        for m, (d, j) in enumerate(((2, 0), (2, 2), (1, 0), (1, 2), (3, 0), (0, 0))):
            im = Image.new('RGBA', (W, H)); b = fr[d][j]; p = q[d][min(j, len(q[d]) - 1)]
            capas = [(b, (W - b.width) // 2, H - 4 - b.height), (p, (W - p.width) // 2, H - 4 - p.height)]
            for g, x, y in capas if d != 0 else capas[::-1]:
                im.alpha_composite(g, (max(0, x), max(0, y)))
            im = im.resize((W * z, H * z), 0); w.paste(im, (x0 + 66 + m * W * z, y0), im)
    w.save(salida)


def guardar(img, n):
    """BMP de 8 bits si le alcanzan los colores (casi un tercio de lo que pesa en 24)."""
    rgb = a_rgb(img)[0]; px = np.array(rgb).reshape(-1, 3); colores, ind = np.unique(px, axis=0, return_inverse=True)
    if len(colores) <= 256:
        p = Image.new('P', rgb.size); p.putdata(ind.reshape(-1).tolist()); p.putpalette(colores.astype(np.uint8).tobytes()); rgb = p
    rgb.save(f'{ED}/Graficos/{n}.bmp')


def cuadros(fr, nombre, g):
    """Los renglones de la caminata de un arma (`@` donde va el número de la imagen), sus cuatro animaciones y la imagen."""
    w, h = fr[0][0].size; img = Image.new('RGBA', (w * max(map(len, fr)), h * 4)); vistos = {}; dirs = []; lineas = []
    for r, d in enumerate(fr):
        ids = []
        for j, f in enumerate(d):
            img.alpha_composite(f, (j * w, r * h)); b = f.tobytes()
            if b not in vistos:
                vistos[b] = next(g); lineas.append(f'{vistos[b]}=@,{j * w},{r * h},{w},{h},0 ; {nombre} {"NESO"[r]}{j + 1}')
            ids.append(vistos[b])
        n = next(g); dirs.append(n); lineas.append(f'{n}=anim,1,' + ','.join(map(str, ids)) + f' ; {nombre} caminar {"NESO"[r]}')
    return lineas, dirs, img


def nivel(lvl):
    return 1 if lvl <= 20 else 2 if lvl < 40 else 3


def main():
    obj = objetos(); lineas = []; armas = []; productos = []; g = iter(range(GRH0, 65536)); ar = iter(range(ARCH0, 65536)); usados = set()
    for f in os.listdir(f'{ED}/Graficos'):
        if re.fullmatch(r'4[0-3]\d{3}\.bmp', f):
            os.remove(f'{ED}/Graficos/{f}')

    def archivo(img):
        n = next(ar); guardar(img, n); return n

    def ponerla(n, fr, nombre, g=g):
        l, dirs, img = cuadros(fr, nombre, g); n_ar = archivo(img); lineas.extend(x.replace('=@,', f'={n_ar},') for x in l)
        armas.append(f'arma {n}=' + ','.join(map(str, dirs)) + f' ; {nombre}')

    ims = [icono(k) for k in range(len(P.ARMAS))]; hoja = Image.new('RGBA', (512, 32 * -(-len(ims) // 16)))
    for k, im in enumerate(ims):
        hoja.alpha_composite(im, (k % 16 * 32, k // 16 * 32))
    n_ic = archivo(hoja); prev = iter(range(GRH_PREVIAS, 50000))
    previas = json.load(open(os.path.join(AQUI, 'aspectos.json')))
    for fam, (precio, nv, color, cada) in FAMILIAS.items():
        for tipo, objs in cada.items():
            ic, anim = previas[f'{fam}-{tipo}']; ponerla(anim, V.arma(fam, tipo), f'{fam} {tipo}', prev); nombre = f'{nombre_base(obj[objs[0]][0])} {V.DUENO[fam]}'
            armas.append(f'brillo {anim}={nv},{color} ; {nombre}')
            productos.append((min(obj[o][1] for o in objs), tipo, nombre, precio, ic, anim, objs, V.TEXTO[fam][tipo].replace(' Brilla al caminar.', ''), nv))
    for tipo, (objs, anim, ic) in CUERVO.items():
        ponerla(anim, C.arma(tipo), f'cuervo {tipo}', prev); nombre = f'{nombre_base(obj[objs[0]][0])} del Cuervo'; armas.append(f'brillo {anim}=2,40D8C8 ; {nombre}')
        texto = {'espada': 'La guarda son dos alas abiertas.', 'baculo': 'Madera negra con un cuervo de plata que sostiene un cristal.',
                 'daga': 'Una pluma de acero.'}[tipo]
        productos.append((obj[objs[0]][1], tipo, nombre, 300, ic, anim, objs, texto, 2))
    for k, (tipo, objs, nombre, color, _) in enumerate(P.ARMAS):
        assert all(o in obj for o in objs) and not usados & set(objs), (nombre, objs); usados |= set(objs)
        ic = next(g); lineas.append(f'{ic}={n_ic},{k % 16 * 32},{k // 16 * 32},32,32,0 ; {nombre} (ícono)')
        ponerla(ARMA0 + k, arma(k), nombre); nv = nivel(min(obj[o][1] for o in objs)); armas.append(f'brillo {ARMA0 + k}={nv},{color} ; {nombre}')
        productos.append((min(obj[o][1] for o in objs), tipo, nombre, {1: 200, 2: 300, 3: 400}[nv], ic, ARMA0 + k, objs, P.TEXTOS[k], nv))
    cab = ['; Los aspectos de la Tienda Legión (D-596): los escribe server-rs/tools/graficos_nuevos/aspectos_armas.py. No se editan a mano.',
           '; Qué quiere decir cada renglón está en server-rs/crates/ao-recursos/src/aspectos.rs.']
    open(f'{ED}/aspectos.txt', 'w', encoding='cp1252', newline='').write('\r\n'.join(cab + lineas + armas) + '\r\n')
    print(len(lineas), 'gráficos;', len(armas), 'renglones de armas'); tienda(productos)


INICIO = '; Un aspecto por arma (P-254, D-596). Los escribe tools/graficos_nuevos/aspectos_armas.py.'
SE_FUE = 'Hasta=2026-12-28'
A_MANO = 776    # de este número en adelante, los productos escritos a mano junto a los colgantes: los programas no los cuentan


def ultimo(s, a_mano=False):
    """El producto más alto de los que escriben estos programas; con `a_mano`, de todos."""
    return max(n for n in map(int, re.findall(r'(?m)^\[PRODUCTO(\d+)\]', s)) if a_mano or n < A_MANO)


def tienda(productos):
    """Los productos por arma, y los de tipo de arma que dejan de venderse (quien los tenga los sigue usando)."""
    p = os.path.join(DATOS, 'Tienda.dat'); s = open(p, encoding='cp1252', newline='').read().split(INICIO)[0].rstrip('\n') + '\n'
    viejos = [1, 4, 7, 8, 10] + [n for n in range(31, 58) if n not in (38, 46, 54)]
    for n in viejos:
        a_, resto = s.split(f'[PRODUCTO{n}]\n', 1); m = re.search(r'\n\n|\n?\Z', resto); b = resto[:m.start()]
        b = '\n'.join(x for x in b.split('\n') if not x.startswith(('Hasta=', 'Destacado='))) + '\n' + SE_FUE
        s = f'{a_}[PRODUCTO{n}]\n{b}' + resto[m.start():]
    out = [INICIO, '; Objetos=: en qué armas se ve. El número de cada producto no cambia: los nuevos se agregan al final de la lista del script.']
    n = PROD0

    def producto(**k):
        nonlocal n
        out.append(f'[PRODUCTO{n}]'); out.extend(f'{x}={y}' for x, y in k.items()); out.append(''); n += 1
    producto(Nombre='Conjunto del Cuervo', Tipo='Conjunto', Precio=750, Icono=12810, Incluye='2,5,6', Destacado=1,
             Descripcion='La armadura, el escudo y el yelmo del Cuervo.')
    producto(Nombre='Conjunto del Cuervo Sabio', Tipo='Conjunto', Precio=600, Icono=12812, Incluye='3,9', Descripcion='El manto y la capucha del Cuervo.')
    for lvl, tipo, nombre, precio, ic, anim, objs, texto, nv in productos:
        producto(Nombre=nombre, Tipo='Arma', Precio=precio, Icono=ic, Arma=anim, Objetos=','.join(map(str, objs)), Descripcion=texto)
    s = s.rstrip('\n') + '\n\n' + '\n'.join(out).rstrip('\n') + '\n'
    s = re.sub(r'(?m)^NumProductos=\d+', f'NumProductos={n - 1}', s)
    open(p, 'w', encoding='cp1252', newline='').write(s); print('productos hasta', n - 1)


if __name__ == '__main__':
    ver(sys.argv[2], int(sys.argv[3]), int(sys.argv[4])) if sys.argv[1:2] == ['ver'] else main()
