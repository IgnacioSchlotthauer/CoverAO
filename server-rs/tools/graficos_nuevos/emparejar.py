"""P-246 (D-598): los íconos nuevos se parecen a los clásicos.

    python3 emparejar.py                mide los íconos de los objetos: clásicos contra nuevos
    python3 emparejar.py --muestra F    antes y después, sin escribir nada
    python3 emparejar.py --aplicar      escribe las hojas y sus líneas en graficos-nuevos.txt
    python3 emparejar.py --revisar      falla si algún ícono nuevo de un objeto quedó afuera

Los clásicos tienen muchos tonos, sombra suave y el borde de su propio color. Los nuevos salían con unos diez colores planos, contorno negro
y casi el doble de contraste: al lado de los otros parecían de otro juego. Acá cada uno se aclara en el contorno, se suaviza y baja de contraste
hasta lo que mide un clásico. Los números de gráfico (GrhIndex) no cambian y las hojas de antes tampoco: `emparejar.json` guarda de dónde sale
cada ícono, así se puede volver a correr. Los aspectos de la tienda no pasan por acá: ahí el detalle es a propósito.

La ropa que era un muñeco en pose o no se entendía, y lo que quedaba igual a otro, está vuelto a dibujar (`emparejar_pl.py`).
"""
import json
import os
import re
import statistics as st
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [AQUI, os.path.join(AQUI, '..')]
ARGS, sys.argv = sys.argv[1:], sys.argv[:1]
import numpy as np          # noqa: E402
from PIL import Image, ImageDraw  # noqa: E402

import aoidx as a           # noqa: E402
import guia_datos as D      # noqa: E402
import rediseno as R        # noqa: E402
from emparejar_pl import LUGAR, SAL  # noqa: E402

TABLA = os.path.join(AQUI, 'emparejar.json')
LISTA = os.path.join(R.ED, 'graficos-nuevos.txt')
HOJA0, HOJA_FIN = 19671, 19699
TONOS = 70                  # con menos que estos, un ícono nuevo no pasa por clásico
LUM = np.array([.3, .59, .11])
FUERTE = dict(contraste=54., brillo=100., suave=1.7, contorno=.8)
ROPA_SUAVE = dict(contraste=46., brillo=86., suave=1.15, contorno=.45)
# Trofeos y accesorios que caen de criaturas: no los cuenta `guia_datos.obtenible`.
# Los que hacen otros scripts, que ya los dejan como tienen que ser: habilidades.py, monturas.py y ropa_puesta.py (se ven como la ropa puesta).
AJENAS = (20009, 20010, 19999)
CAIDOS = (736, *range(1903, 1907), *range(1997, 2012))
# De las cuatro propuestas de cada ropa, la elegida (sin nombrar: la primera) y, para los "(Bajos)" que comparten dibujo, de quién.
ELEGIDA = {1705: 3, 1632: 2, 1697: 3, 1619: 1, 1717: 1}
COMPARTE = {1630: (1629, 2), 1624: (1623, 2)}
# Los dibujos de enanos y gnomos que salieron igual de altos que los otros.
PETISOS = (1761, 1630, 1698, 1620, 1763, 1640, 1632, 1706, 1762, 1618, 1624, 1626, 1696)


# ------------------------------------------------------------------ el filtro
def corr(x, dy, dx):
    r = np.zeros_like(x)
    H, W = x.shape[:2]
    r[max(0, dy):H + min(0, dy), max(0, dx):W + min(0, dx)] = x[max(0, -dy):H - max(0, dy), max(0, -dx):W - max(0, dx)]
    return r


def media_vecinos(x, val):
    s, n = np.zeros_like(x), np.zeros(x.shape[:2])
    for dy in (-1, 0, 1):
        for dx in (-1, 0, 1):
            if dy or dx:
                s += corr(x * val[..., None], dy, dx)
                n += corr(val.astype(float), dy, dx)
    return s / np.maximum(n, 1)[..., None], n


def scale2(x):
    """Agranda al doble sin serrucho en las diagonales."""
    H, W = x.shape[:2]
    P = np.pad(x, ((1, 1), (1, 1), (0, 0)), mode='edge')
    ar, iz, de, ab = P[:-2, 1:-1], P[1:-1, :-2], P[1:-1, 2:], P[2:, 1:-1]

    def eq(p, q):
        return (np.abs(p - q).sum(2) < 30)[..., None]
    c = ~eq(ar, ab) & ~eq(iz, de)
    o = np.zeros((H * 2, W * 2, x.shape[2]))
    o[0::2, 0::2] = np.where(c & eq(iz, ar), iz, x)
    o[0::2, 1::2] = np.where(c & eq(ar, de), de, x)
    o[1::2, 0::2] = np.where(c & eq(iz, ab), iz, x)
    o[1::2, 1::2] = np.where(c & eq(ab, de), de, x)
    return o


def gauss(x, s):
    r = int(3 * s + .5)
    k = np.exp(-np.arange(-r, r + 1) ** 2 / (2 * s * s))
    k /= k.sum()
    for eje in (0, 1):
        x = np.apply_along_axis(lambda v: np.convolve(v, k, 'same'), eje, x)
    return x


def clasico(im, semilla, contraste, brillo, suave, contorno):
    x = np.array(im.convert('RGB')).astype(float)
    m = x.sum(2) > 0
    H, W = m.shape
    P = np.pad(m, 1)
    borde = m & ~(P[:-2, 1:-1] & P[2:, 1:-1] & P[1:-1, :-2] & P[1:-1, 2:])
    # 1. el contorno negro toma el color de al lado, más oscuro
    L = x @ LUM
    med, n = media_vecinos(x, m & ~(borde & (L < 60)))
    c = borde & (L < 60) & (n > 0) & (med @ LUM > L + 18)
    x[c] = x[c] * (1 - contorno) + med[c] * .62 * contorno
    # 2. las rayas negras de adentro, igual pero menos
    L = x @ LUM
    med, n = media_vecinos(x, m & (L >= 26))
    c = m & ~c & (L < 26) & (n > 1)
    x[c] = x[c] * .55 + med[c] * .36
    # 3. tonos intermedios: se agranda, se esfuma y se vuelve a achicar
    g = gauss(scale2(scale2(np.dstack([x * m[..., None], m * 255.]))), suave).reshape(H, 4, W, 4, 4).mean((1, 3))
    al = g[..., 3] / 255
    y = g[..., :3] / np.maximum(al, .02)[..., None]
    y = y * .72 + np.where(m[..., None], x, y) * .28
    vis = al > .42
    # 4. el contraste y el brillo de un clásico, sin blancos puros
    L = y @ LUM
    k = min(1, (contraste / max(L[vis].std(), 1)) ** .85)
    N = L[vis].mean() + (brillo - L[vis].mean()) * .25 + (L - L[vis].mean()) * k
    N = np.maximum(np.where(N > 185, 185 + (N - 185) * .45, N), 10)
    y *= (N / np.maximum(L, 6))[..., None].clip(0, 3)
    # 5. luz de arriba a la izquierda y un grano apenas visible
    yy, xx = np.mgrid[0:H, 0:W]
    y *= (1.07 - .16 * (xx + yy) / (H + W))[..., None]
    y *= 1 + gauss(np.random.default_rng(semilla).normal(0, 1, (H, W, 1)), .6) * .075
    y *= (.62 + .38 * np.clip((al - .4) / .5, 0, 1))[..., None]
    return Image.fromarray(np.where(vis[..., None], np.clip(y, 4, 255), 0).astype(np.uint8))


# ------------------------------------------------------------------ de dónde sale cada uno
def lineas():
    return open(LISTA, encoding='cp1252', newline='').read().split('\r\n')


def recorte(d):
    x = R.bmp(d['archivo'])[d['y']:d['y'] + d['h'], d['x']:d['x'] + d['w']]
    im = Image.fromarray(x.copy(), 'RGBA')
    b = Image.new('RGB', im.size)
    b.paste(im, (0, 0), im)
    return b


def colores(im):
    x = np.array(im)
    return len({tuple(c // 8) for c in x[x.sum(2) > 0]})


def redibujada(i):
    j, v = COMPARTE.get(i, (i, ELEGIDA.get(i, 0)))
    h, n = LUGAR[j]
    k = n // 2 * 8 + n % 2 * 4 + v
    im = Image.open(os.path.join(SAL, f'{h}.png')).convert('RGBA').crop((k % 8 * 32, k // 8 * 32, k % 8 * 32 + 32, k // 8 * 32 + 32))
    if i == 1703:            # la runa del pecho parecía una letra P: queda un rombo
        x = np.array(im)
        rojo = (x[..., 0] > 90) & (x[..., 1] < 60) & (x[..., 3] > 0)
        yy, xx = np.nonzero(rojo)
        cy, cx = round(yy.mean()), round(xx.mean())
        tinta = x[rojo][0].copy()
        x[rojo] = x[cy + 5, cx]
        for dy in range(-2, 3):
            for dx in range(-2, 3):
                if abs(dy) + abs(dx) == 2 or not dy and not dx:
                    x[cy + dy, cx + dx] = tinta
        im = Image.fromarray(x)
    if i in PETISOS:
        c = im.crop(im.getbbox())
        c = c.resize((min(32, round(c.width * 1.04)), round(c.height * .86)), Image.LANCZOS)
        im = Image.new('RGBA', (32, 32))
        im.paste(c, ((32 - c.width) // 2, 32 - c.height - 1), c)
    b = Image.new('RGB', im.size)
    im.putalpha(im.getchannel('A').point(lambda p: 255 if p > 110 else 0))
    b.paste(im, (0, 0), im)
    return b


def objetos():
    """grh nuevo -> objetos que lo usan de ícono (lo que se lleva en el inventario)."""
    r = {}
    for i in D.OBJ:
        g = D.g(i, 'GRHINDEX')
        if g in R.GN and 'frames' not in R.GN[g] and R.GN[g]['archivo'] not in AJENAS and (i in CAIDOS or D.obtenible(i)):
            r.setdefault(g, []).append(i)
    return r


def trabajo(tabla):
    """(grh, objeto, ícono de antes, ícono de ahora) de todo lo que hay que emparejar."""
    r = []
    for g, us in sorted(objetos().items()):
        d = tabla.get(g) or {k: R.GN[g][k] for k in ('archivo', 'x', 'y', 'w', 'h')}
        antes = recorte(d)
        nueva = next((i for i in us if i in LUGAR or i in COMPARTE), None)
        if nueva is None and colores(antes) >= TONOS:
            continue         # ya tiene los tonos de un clásico
        tabla[g] = d
        cuerpo = any(D.ranura(i) == 'Cuerpo' for i in us)
        r.append((g, us[0], antes, clasico(redibujada(nueva) if nueva else antes, g, **(ROPA_SUAVE if cuerpo else FUERTE))))
    return r


def leer_tabla():
    if not os.path.exists(TABLA):
        return {}
    return {int(k): dict(zip(('archivo', 'x', 'y', 'w', 'h'), v)) for k, v in json.load(open(TABLA, encoding='utf-8')).items()}


def aplicar():
    tabla = leer_tabla()
    tr = trabajo(tabla)
    L = lineas()
    pos = {int(m[1]): i for i, l in enumerate(L) if (m := re.match(r'(\d+)=', l))}
    for h in range(0, len(tr), 64):
        ar = HOJA0 + h // 64
        assert ar <= HOJA_FIN
        S = Image.new('RGB', (256, 256))
        for k, (g, _, _, im) in enumerate(tr[h:h + 64]):
            x, y = k % 8 * 32, k // 8 * 32
            assert im.size == (32, 32), (g, im.size)
            S.paste(im, (x, y))
            p = np.array(im).reshape(-1, 3)
            r_, g_, b_ = (int(v) for v in p[p.sum(1) > 0].mean(0))
            nombre = L[pos[g]].split(' ; ', 1)[1].replace(' [P-246]', '')
            L[pos[g]] = f'{g}={ar},{x},{y},32,32,{r_ + g_ * 256 + b_ * 65536} ; {nombre} [P-246]'
        S.save(os.path.join(R.ED, 'Graficos', f'{ar}.bmp'))
    open(LISTA, 'w', encoding='cp1252', newline='').write('\r\n'.join(L))
    with open(TABLA, 'w', encoding='utf-8') as f:
        f.write('{\n' + ',\n'.join(f'"{g}": {json.dumps(list(d.values()))}' for g, d in sorted(tabla.items())) + '\n}\n')
    print(len(tr), 'íconos emparejados en', (len(tr) + 63) // 64, 'hojas')


def medir():
    def m(im):
        x = np.array(im).astype(float)
        v = x.sum(2) > 0
        P = np.pad(v, 1)
        b = v & ~(P[:-2, 1:-1] & P[2:, 1:-1] & P[1:-1, :-2] & P[1:-1, 2:])
        L = x @ LUM
        return colores(im), L[b].mean(), L[v].std(), L[v].mean()
    tabla, viejos, grupos = leer_tabla(), {}, {}
    for i in D.OBJ:
        g, t = D.g(i, 'GRHINDEX'), D.ranura(i)
        if t and D.obtenible(i) and g in a.G and g not in R.GN and 'frames' not in a.G[g]:
            viejos.setdefault(t, {})[g] = m(recorte(a.G[g]))
    for g, i, antes, ahora in trabajo(dict(tabla)):
        grupos.setdefault(D.ranura(i) or 'otros', []).append((m(antes), m(ahora)))
    print(f'{"":10} {"":8} cant  tonos  borde  contraste  brillo')
    for t, v in sorted(grupos.items()):
        for n, x in (('clásico', list(viejos.get(t, {}).values())), ('antes', [p for p, _ in v]), ('ahora', [q for _, q in v])):
            if x:
                print(f'{t:10} {n:8} {len(x):4}', *(f'{st.median(c):8.0f}' for c in zip(*x)))


def muestra(f, z=2, cols=22):
    c = 32 * z + 6
    tr = sorted(trabajo(leer_tabla()), key=lambda v: (D.ranura(v[1]) or 'z', D.g(v[1], 'MINELV'), v[1]))
    o = Image.new('RGB', (cols * c, -(-len(tr) // cols) * (2 * c + 6)), (30, 26, 22))
    d = ImageDraw.Draw(o)
    for k, (_, _, *par) in enumerate(tr):
        for j, im in enumerate(par):
            x, y = k % cols * c, k // cols * (2 * c + 6) + j * c
            d.rectangle((x, y, x + 32 * z + 2, y + 32 * z + 2), fill=(0, 0, 0), outline=(70, 60, 40))
            o.paste(im.resize((im.width * z, im.height * z), 0), (x + 1, y + 1))
    o.save(f)


def revisar():
    tabla = leer_tabla()
    mal = [f'{us[0]} {D.OBJ[us[0]].get("NAME")} (grh {g})' for g, us in sorted(objetos().items())
           if not HOJA0 <= R.GN[g]['archivo'] <= HOJA_FIN and colores(recorte(R.GN[g])) < TONOS]
    for m in mal:
        print('FALTA emparejar', m)
    print(f'íconos emparejados: {len(tabla)}; faltan {len(mal)}')
    return 1 if mal else 0


if __name__ == '__main__':
    if '--aplicar' in ARGS:
        aplicar()
    elif '--revisar' in ARGS:
        sys.exit(revisar())
    elif '--muestra' in ARGS:
        muestra(ARGS[ARGS.index('--muestra') + 1])
    else:
        medir()
