"""D-466: las armaduras pesadas de 2.ª jerarquía de la Armada (cuerpo 169, hoja original 8226) y de la
Milicia (497, hoja 19631, hecha sobre la misma) mostraban de costado y de espaldas pedazos sueltos de
la capa y las botas: los recortes de costado están corridos en la hoja original. Rearma los cuadros
con cada figura entera. La hoja 19631 se corrige en su lugar; la imperial va a una hoja nueva y
`cuerpos-nuevos.txt` reemplaza el cuerpo 169 (así no cambia nada en el servidor ni en el cliente viejo).
Uso: python3 -I faccion_cuerpos.py. Se puede volver a correr (la 19631 se guarda con
la disposición vieja en pixellab/faccion/19631-antes.png)."""
import os, re, shutil, sys
AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI); sys.path.insert(0, os.path.join(AQUI, '..'))
import numpy as np
from PIL import Image
import aoidx as a, rediseno as R
from prueba_pixellab import a_rgb, color_mm

ED = R.ED if hasattr(R, 'ED') else os.path.join(AQUI, '../../../cliente-editado')
W, H, CUERPO, ARCHIVO, GRH0, MARCA = 29, 47, 169, 19748, 17050, '(D-466)'
# fila de la hoja 8226 (arriba) -> fila de la 19631 (los dos en píxeles)
FILAS = {0: 94, 47: 0, 94: 141, 141: 47}


def figuras(x):
    """Cada figura de la hoja (componentes conexas de más de 40 píxeles), con sus píxeles."""
    m = x[..., 3] > 0; visto = np.zeros_like(m); out = []
    for y0, x0 in zip(*np.nonzero(m)):
        if visto[y0, x0]:
            continue
        pila, c = [(y0, x0)], []; visto[y0, x0] = True
        while pila:
            y, xx = pila.pop(); c.append((y, xx))
            for q in ((y + i, xx + j) for i in (-1, 0, 1) for j in (-1, 0, 1)):
                if 0 <= q[0] < m.shape[0] and 0 <= q[1] < m.shape[1] and m[q] and not visto[q]:
                    visto[q] = True; pila.append(q)
        if len(c) > 40:
            out.append(np.array(c))
    return out


def armar(x, molde):
    """Los cuadros N, E, S y O con los colores de `x`, recortados según las figuras de `molde`."""
    capa = (molde[..., 2].astype(int) > molde[..., 0].astype(int) + 60) & (molde[..., 3] > 0)
    filas = {'S': [], 'N': [], 'O': [], 'E': []}
    for c in figuras(molde):
        filas['SNOE'[min(3, (c[:, 0].min() + 6) // 47)]].append(c)
    out = {}
    for d, fs in filas.items():
        out[d] = []
        for c in sorted(fs, key=lambda c: c[:, 1].min()):
            y0, y1, x0 = c[:, 0].min(), c[:, 0].max(), c[:, 1].min(); ancho = c[:, 1].max() - x0 + 1
            if d in 'EO':  # el torso (sin la capa) al medio, los pies a la altura del frente
                t = c[(c[:, 0] >= y0 + 12) & (c[:, 0] < y0 + 24)]; t = t[~capa[t[:, 0], t[:, 1]]]
                dx = round(14 - (t[:, 1].min() + t[:, 1].max()) / 2); dx = min(max(dx, -x0), W - ancho - x0)
                dy = 44 - y1
            else:
                k = len(out[d]); dx, dy = max(-k * W, -x0), -{'S': 0, 'N': 46}[d]  # hay figuras de espaldas que arrancan en la 46
            assert c[:, 0].min() + dy >= 0 and c[:, 1].min() + dx >= 0
            f = np.zeros((H, W, 4), np.uint8); f[c[:, 0] + dy, c[:, 1] + dx] = x[c[:, 0], c[:, 1]]
            out[d].append(Image.fromarray(f, 'RGBA'))
        assert len(out[d]) == (5 if d in 'EO' else 6), (d, len(out[d]))
    return out


def hoja(fr):
    im = Image.new('RGBA', (W * 6, H * 4))
    for r, d in enumerate('NESO'):
        for k, f in enumerate(fr[d]):
            im.alpha_composite(f, (k * W, r * H))
    return im


def reescribir(nombre, nuevas):
    p = os.path.join(ED, nombre)
    v = [l for l in open(p, 'rb').read().decode('cp1252').splitlines() if not l.rstrip().endswith(MARCA)]
    open(p, 'wb').write(('\r\n'.join(v + nuevas) + '\r\n').encode('cp1252'))


def main():
    molde = R.bmp(8226); bmps = os.path.join(ED, 'Graficos')
    antes = os.path.join(AQUI, 'pixellab/faccion/19631-antes.png')
    if not os.path.exists(antes):
        Image.fromarray(R.bmp(19631), 'RGBA').save(antes)
    mil = np.array(Image.open(antes).convert('RGBA')); x = np.zeros_like(molde)
    for o, n in FILAS.items():  # la miliciana, de vuelta con la disposición de la 8226
        x[o:o + 47, :174] = mil[n:n + 47]
    x[~(molde[..., 3] > 0)] = 0
    falta = (molde[..., 3] > 0) & (x[..., 3] == 0); print('píxeles sin color en la miliciana:', int(falta.sum()))
    a_rgb(hoja(armar(x, molde)))[0].save(f'{bmps}/19631.bmp')
    imp = armar(molde, molde); a_rgb(hoja(imp))[0].save(f'{bmps}/{ARCHIVO}.bmp')
    n, lineas, anims = GRH0, [], []
    for r, d in enumerate('NESO'):
        ids = []
        for k, f in enumerate(imp[d]):
            rgb, op = a_rgb(f)
            lineas.append(f'{n}={ARCHIVO},{k * W},{r * H},{W},{H},{color_mm(rgb, op)} ; Armadura Imperial 2ª {d}{k + 1} {MARCA}'); ids.append(n); n += 1
        vel = a.G[a.CUERPOS[169][r]].get('speed', 1)
        lineas.append(f'{n}=anim,{vel},' + ','.join(map(str, ids)) + f' ; Armadura Imperial 2ª caminar {d} {MARCA}'); anims.append(n); n += 1
    usados = [g for g in range(GRH0, n) if g in a.G or (g in R.GN and not previo(g))]; assert not usados, usados
    reescribir('graficos-nuevos.txt', lineas)
    reescribir('cuerpos-nuevos.txt', [f'{CUERPO}=' + ','.join(map(str, anims)) + f',0,-40 ; Armadura Imperial 2ª, placas {MARCA}'])
    print('grhs', GRH0, '-', n - 1)


def previo(g):
    p = open(os.path.join(ED, 'graficos-nuevos.txt'), 'rb').read().decode('cp1252')
    return any(l.startswith(f'{g}=') and l.rstrip().endswith(MARCA) for l in p.splitlines())


if __name__ == '__main__':
    main()
