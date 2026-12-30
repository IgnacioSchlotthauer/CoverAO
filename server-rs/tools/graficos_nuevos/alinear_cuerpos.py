#!/usr/bin/env python3
"""P-248: cuerpos que se corren o quedan cortados al caminar.

En muchas hojas del cliente original el paso entre cuadros no coincide con el ancho de la celda de
`graficos.ind`: el cuerpo se desliza unos píxeles en cada cuadro (la Túnica de Clérigo del Caos de 2.ª,
6 px) y lo que sobra se corta o aparece en el cuadro siguiente. Los cuerpos nuevos hechos sobre esas
hojas heredaron el defecto.

    python3 alinear_cuerpos.py                 mide todo lo que se viste y dice qué está mal
    python3 alinear_cuerpos.py --muestra F.png  antes y después, sin escribir nada
    python3 alinear_cuerpos.py --aplicar        escribe cuadros, animaciones y cuerpos corregidos
    python3 alinear_cuerpos.py --revisar        falla si quedó alguno (para después de sumar equipo)

`Cliente/` no se toca: cada cuerpo original corregido se reemplaza con su línea en `cuerpos-nuevos.txt`
(como el 169, D-466) y gráficos nuevos en huecos del cliente; los propios conservan sus números. Cada
cuadro se recorta de la hoja con todo lo que le pertenece, se corre para que el torso no se mueva y se
guarda en una hoja nueva (`Graficos/19860.bmp` en adelante). Después de volver a generar un set o las
armaduras de facción, correrlo otra vez.
"""
import os, re, sys
from collections import deque
from concurrent.futures import ProcessPoolExecutor
import numpy as np
from PIL import Image, ImageDraw

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [AQUI, os.path.join(AQUI, '..')]
ARGS, sys.argv = sys.argv[1:], sys.argv[:1]
import aoidx as a          # noqa: E402
import guia_datos as G     # noqa: E402
import rediseno as R       # noqa: E402

MARCA = '(P-248)'
ARCH0, ARCH_FIN = 19860, 19929
ARCH2, ARCH2_FIN = 20000, 20039   # los que se sumaron con P-265
PROPIO = 483               # del 483 en adelante los cuerpos son nuestros
# barcas y túnicas de criatura: no llevan el torso en el lugar de siempre. A las monturas (el jinete está
# bien puesto en todos los cuadros) sólo se les sacan los puntitos sueltos.
FUERA = {84, 85, 86, 291, 292, 446, 451, *range(624, 638)}   # las monturas y barcas nuestras las acomoda `monturas.py`
MONTURAS = {317, 381, 382, 383, 384, 412, 413, 415, 416}
DIRS = 'NESO'
N, CX, CY = 200, 84, 120   # lienzo de medida: la celda de 32x32 del personaje empieza en (CX, CY)


def cuerpos():
    c = {n: list(v) for n, v in enumerate(a.CUERPOS) if v}
    c.update(R.lista_ind('cuerpos-nuevos.txt'))
    # Los que sólo ve el cliente nuevo (D-599).
    for ln in R.leer_lineas('cuerpos-cliente.txt'):
        if m := re.match(r'cuerpo (\d+)=([-\d,]+)', ln):
            c[int(m[1])] = [int(x) for x in m[2].split(',')]
    return c


def se_visten(cue):
    us = {}
    for i, o in G.OBJ.items():
        m = re.search(r'\d+', str(o.get('NUMROPAJE', '')))
        if m and (int(m[0]) in MONTURAS or str(o.get('OBJTYPE', '')).strip() == '3' and str(o.get('SUBTIPO', '0')).strip() in ('', '0')):
            us.setdefault(int(m[0]), o['NAME'])
    return {n: us.get(n, '(aspecto)') for n in cue if (n in us or n >= PROPIO) and n not in FUERA and len(cue[n]) >= 6 and all(cue[n][:4])}


def rect(g):
    d = R.GN.get(g) or a.G[g]
    return d['archivo'], d['x'], d['y'], d['w'], d['h']


def lienzo(im):
    k = np.zeros((N, N, 4), float)
    x, y = CX - im.width // 2 + 16, CY - im.height + 32
    k[y:y + im.height, x:x + im.width] = np.array(im, float)
    return k


def corrido(A, B, y0, y1):
    """Píxeles que hay que correr B en x para que su torso coincida en color con el de A."""
    p, best = A[y0:y1, 40:160], None
    mp = p[..., 3] > 0
    for dy in (-2, -1, 0, 1, 2):
        for dx in range(-8, 9):
            q = B[y0 - dy:y1 - dy, 40 - dx:160 - dx]; mq = q[..., 3] > 0; u = mp | mq
            e = np.where((mp & mq)[..., None], np.abs(p - q)[..., :3], 160).sum(-1)[u].sum() / max(1, u.sum()) + .4 * (abs(dx) + abs(dy))
            if best is None or e < best[0]:
                best = (e, dx)
    return best[1]


def medir(c, d):
    fr = [lienzo(R.img(g)) for g in R.cuadros(c[d])]
    ys = np.nonzero((fr[0][..., 3] > 0).any(1))[0]; y0 = max(int(ys.min()), CY + c[5] - 4)
    return [corrido(fr[0], f, y0, y0 + 20) for f in fr]


def piezas(m):
    """Partes sueltas de una máscara (de 8 vecinos): listas de (fila, columna), la mayor primero."""
    visto, out = np.zeros_like(m), []
    for y0, x0 in zip(*np.nonzero(m)):
        if visto[y0, x0]:
            continue
        q, comp = deque([(int(y0), int(x0))]), []; visto[y0, x0] = True
        while q:
            p, r = q.popleft(); comp.append((p, r))
            for i in (-1, 0, 1):
                for j in (-1, 0, 1):
                    u, v = p + i, r + j
                    if 0 <= u < m.shape[0] and 0 <= v < m.shape[1] and m[u, v] and not visto[u, v]:
                        visto[u, v] = True; q.append((u, v))
        out.append(comp)
    return sorted(out, key=len, reverse=True)


def nuestra(ar):
    """Una hoja hecha por nosotros: cada celda se dibujó aparte y no sigue en la de al lado."""
    return os.path.exists(os.path.join(R.ED, 'Graficos', f'{ar}.bmp'))


def restos(m, x, w, propia, punto=3):
    """Partes que no son de la prenda: tiritas del cuadro de al lado en el borde de la celda (columnas
    `x`..`x+w`) y puntitos (hasta `punto` píxeles) lejos del cuerpo."""
    ps = piezas(m)
    if len(ps) < 2:
        return []
    cuerpo = np.zeros_like(m)
    for p, r in ps[0]:
        cuerpo[max(0, p - 2):p + 3, max(0, r - 2):r + 3] = True
    out = []
    for q in ps[1:]:
        i, e = min(r for _, r in q), max(r for _, r in q); borde = i <= x or e >= x + w - 1
        lejos = not any(cuerpo[p, r] for p, r in q)
        if lejos and (len(q) <= punto or len(q) <= 14 and (i >= x + w - 2 or e <= x + 1)) or propia and borde and e - i < 3:
            out.append(q)
    return out


def tiritas(c, d):
    """Píxeles de restos en el borde de la celda, en el peor cuadro."""
    peor = 0
    for g in R.cuadros(c[d]):
        m = np.array(R.img(g))[..., 3] > 0
        peor = max(peor, sum(len(q) for q in restos(m, 0, m.shape[1], nuestra(rect(g)[0])) if len(q) > 3))
    return peor


def cortado(c, d):
    """Píxeles del cuadro pegados al borde de la celda que siguen del otro lado en la hoja."""
    peor = 0
    for g in R.cuadros(c[d]):
        ar, x, y, w, h = rect(g); s = R.bmp(ar)[..., 3] > 0
        if nuestra(ar):
            continue
        for borde, afuera in ((x, x - 1), (x + w - 1, x + w)):
            if 0 <= afuera < s.shape[1]:
                peor = max(peor, int((s[y:y + h, borde] & s[y:y + h, afuera]).sum()))
    return peor


def problemas(c, montura=False, lado=5):
    out = {}
    if montura:
        for d in range(4):
            gs = R.cuadros(c[d]); n = sum(len(q) for g in gs for q in restos(np.array(R.img(g))[..., 3] > 0, 0, rect(g)[3], False, 14))
            if n:
                out[d] = ([0] * len(gs), n)
        return out
    for d in range(4):
        dx = medir(c, d); corte = max(cortado(c, d), tiritas(c, d)); ran = max(dx) - min(dx)
        if ran >= (3 if d in (0, 2) else lado) or corte >= 5:
            out[d] = (dx, corte)
    return out


def recortar(c, d, montura=False):
    """Los cuadros de una dirección, cada uno con todo lo suyo: [(imagen, x de su celda original)]."""
    gs = R.cuadros(c[d]); rs = [rect(g) for g in gs]; out = [None] * len(gs)
    for clave in {(r[0], r[2], r[4]) for r in rs}:
        ks = [k for k, r in enumerate(rs) if (r[0], r[2], r[4]) == clave]
        ar, y, h = clave; s = R.bmp(ar)[y:y + h]; m = s[..., 3] > 0; propia = montura or nuestra(ar)
        centros = []
        for k in ks:
            _, x, _, w, _ = rs[k]; z = m[:, x:x + w]; ys = np.nonzero(z.any(1))[0]
            xs = np.nonzero(z[ys.min():ys.min() + 16])[1]; centros.append(x + float(np.median(xs)))
        ancho = max(rs[k][3] for k in ks)
        # la hoja puede seguir con cuadros que no son de esta animación: dos centros más, sin dueño
        paso = float(np.median(np.diff(sorted(centros)))) if len(centros) > 1 else ancho
        todos = centros + [min(centros) - paso, max(centros) + paso]
        duenio = np.full(m.shape, -1)
        for comp in piezas(m):
            xs = [r for _, r in comp]; varios = sum(min(xs) <= cx <= max(xs) for cx in todos) > 1
            for p, r in comp:
                x = r if varios else sum(xs) / len(xs)
                i = int(np.argmin([abs(x - cx) for cx in todos]))
                if i < len(ks) and abs(r - todos[i]) <= ancho:
                    duenio[p, r] = i
        for i, k in enumerate(ks):
            z = s.copy(); x, w = rs[k][1], rs[k][3]
            if propia:
                z[:, :x] = 0; z[:, x + w:] = 0
            else:
                z[duenio != i] = 0
            for q in restos(z[..., 3] > 0, x, w, propia and not montura, 14 if montura else 3):
                for p, r in q:
                    z[p, r] = 0
            out[k] = (z, x, w)
    return out


def corregir(c, d, dx, montura=False):
    """Cuadros nuevos de la dirección `d` corridos según `dx`, en una celda pareja de ancho par."""
    pz, lados = recortar(c, d, montura), []
    for (z, x, w), v in zip(pz, dx):
        xs = np.nonzero((z[..., 3] > 0).any(0))[0]
        izq = int(xs.min()) - x + 16 - w // 2 + v; lados.append((izq, izq + int(xs.max() - xs.min()), int(xs.min()), int(xs.max())))
    medio = max(max(16 - i, e - 15) for i, e, _, _ in lados)
    out = []
    for (z, x, w), (i, e, p, q) in zip(pz, lados):
        f = np.zeros((z.shape[0], 2 * medio, 4), z.dtype); o = i - 16 + medio
        f[:, o:o + q - p + 1] = z[:, p:q + 1]; out.append(Image.fromarray(f, 'RGBA'))
    return out


def analizar():
    cue = cuerpos(); vis = se_visten(cue); ns = sorted(vis)
    with ProcessPoolExecutor() as ex:
        mal = {n: p for n, p in zip(ns, ex.map(problemas, [cue[n] for n in ns], [n in MONTURAS for n in ns], chunksize=4)) if p}
    return cue, vis, mal


def pegar(f, c, d, cab):
    im = Image.new('RGBA', (152, 124), (74, 92, 66, 255)); x, y = 60, 90
    for g, px, py in ((f, x, y), (cab, x + c[4], y + c[5])):
        X, Y = px - g.width // 2 + 16, py - g.height + 32
        im.alpha_composite(g, (max(X, 0), max(Y, 0)), (max(-X, 0), max(-Y, 0)))
    return im.convert('RGB')


def muestra(cue, vis, mal, sal, z=2):
    cab = a.leer_ind(a.CLI + '/Init/cabezas.ind', 4)[1]; filas = []
    for n, p in mal.items():
        for d, (dx, corte) in p.items():
            c = cue[n]; viejo = [R.img(g) for g in R.cuadros(c[d])]; nuevo = corregir(c, d, dx, n in MONTURAS)
            caja = (10, 5, 142, 124) if n in MONTURAS else (50, 58, 102, 124)
            ver = lambda fs: [pegar(f, c, d, R.img(cab[d])).crop(caja) for f in fs]  # noqa: E731
            filas.append((f'{n} {vis[n][:40]} {DIRS[d]} {dx} corte {corte}', ver(viejo), ver(nuevo)))
    fw, fh = 52 * 12 * z + 20, 66 * z + 14
    O = Image.new('RGB', (fw, fh * len(filas)), (20, 20, 20)); dr = ImageDraw.Draw(O)
    for i, (t, v, w) in enumerate(filas):
        dr.text((2, i * fh + 1), t.encode('ascii', 'replace').decode(), fill=(255, 255, 255))
        for j, g in enumerate(v + w):
            O.paste(g.resize((52 * z, 66 * z), 0), (j * 52 * z + (10 if j >= len(v) else 0), i * fh + 13))
    O.save(sal); print(sal, O.size)


def aplicar(cue, vis, mal):
    from set_glacial import celdas, hoja
    del_cliente = {n for n in mal if any(g > 32767 for g in cue[n][:4])}
    assert not del_cliente, f'los cuerpos {sorted(del_cliente)} son de cuerpos-cliente.txt: se corrigen en ropa_puesta.py'
    lineas = R.leer_lineas('graficos-nuevos.txt')
    usados = set(a.G) | set(R.GN)
    libres = (n for n in range(29999, 0, -1) if n not in usados)
    ocupados = {v['archivo'] for v in R.GN.values() if 'archivo' in v}
    archs = (n for r in (range(ARCH0, ARCH_FIN + 1), range(ARCH2, ARCH2_FIN + 1)) for n in r if n not in ocupados)
    reemplazo, nuevas, cuerpo = {}, [], {}
    for n, p in mal.items():
        c, ds = cue[n], sorted(p); filas = [corregir(c, d, p[d][0], n in MONTURAS) for d in ds]; ar = next(archs)
        W, H = celdas(filas); R.a_rgb(hoja(filas))[0].save(os.path.join(R.ED, 'Graficos', f'{ar}.bmp'))
        nom, nuevo = vis[n].replace(',', ' '), list(c)
        for r, d in enumerate(ds):
            ids = []
            for k, (f, g) in enumerate(zip(filas[r], R.cuadros(c[d]))):
                reg = f'={ar},{k * W},{r * H},{f.width},{f.height},{R.color_mm(*R.a_rgb(f))}'
                if n >= PROPIO and g in R.GN:
                    reemplazo[g] = reg
                else:
                    g = next(libres); nuevas.append(f'{g}{reg} ; {nom} {DIRS[d]}{k + 1} {MARCA}')
                ids.append(g)
            if ids != R.cuadros(c[d]):
                vel = (R.GN.get(c[d]) or a.G[c[d]]).get('speed', 1); g = next(libres)
                nuevas.append(f"{g}=anim,{vel},{','.join(map(str, ids))} ; {nom} caminar {DIRS[d]} {MARCA}"); nuevo[d] = g
        if nuevo != list(c):
            cuerpo[n] = f"{n}={','.join(map(str, nuevo[:6]))} ; {nom} {MARCA}"
    sal = []
    for l in lineas:
        m = re.match(r'\s*(\d+)=\d', l); g = int(m[1]) if m else None
        sal.append(f"{g}{reemplazo[g]} ;{l.split(';', 1)[1]}" if g in reemplazo else l)
    open(os.path.join(R.ED, 'graficos-nuevos.txt'), 'wb').write(('\r\n'.join(sal + nuevas) + '\r\n').encode('cp1252'))
    viejas = [l for l in R.leer_lineas('cuerpos-nuevos.txt') if not (re.match(r'\s*(\d+)=', l) and int(re.match(r'\s*(\d+)=', l)[1]) in cuerpo)]
    open(os.path.join(R.ED, 'cuerpos-nuevos.txt'), 'wb').write(('\r\n'.join(viejas + list(cuerpo.values())) + '\r\n').encode('cp1252'))
    print(f'{len(mal)} cuerpos, {len(nuevas)} gráficos nuevos, {len(reemplazo)} cuadros propios corregidos')


if __name__ == '__main__':
    cue, vis, mal = analizar()
    if '--muestra' in ARGS:
        muestra(cue, vis, mal, ARGS[ARGS.index('--muestra') + 1])
    elif '--aplicar' in ARGS:
        aplicar(cue, vis, mal)
    else:
        for n, p in mal.items():
            print(n, vis[n], ' '.join(f'{DIRS[d]} {dx} corte {k}' for d, (dx, k) in p.items()))
        print(f'{len(vis)} cuerpos medidos, {len(mal)} corridos o cortados')
        sys.exit(1 if mal and '--revisar' in ARGS else 0)
