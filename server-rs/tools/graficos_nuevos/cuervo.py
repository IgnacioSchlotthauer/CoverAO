"""El primer conjunto de la tienda (D-550, punto 1.6 de docs-migracion/PLAN-PREMIUM.md): el del Cuervo.

Correr con `python3 -I cuervo.py` desde esta carpeta (Cliente/ del repo, Pillow y numpy). No llama a
PixelLab: usa lo guardado en `pixellab/cuervo/` (los pedidos están en `cuervo_pl.py` y el costo en
`pixellab/cuervo/costos_pixellab.log`). Registra todo en cliente-editado/ y deja los números en
`cuervo.json`, de donde salen los productos de `Dat/Tienda.dat`. Volver a correrlo reemplaza lo suyo.

Todo está dibujado desde cero, porque se vende: nada parte de un gráfico del cliente. Del juego se toma
sólo dónde va cada cosa: a qué altura está el cuello, dónde está la mano en cada paso y cuánto la tapa el
cuerpo.

* Cuerpos (altos y bajos, con la caminata): PixelLab dibuja al personaje entero, calvo; acá se le saca la
  cabeza, que el cliente dibuja aparte. El de los bajos es el mismo con menos filas.
* Yelmo, capucha y escudo: las vistas de PixelLab a su tamaño.
* Espada, báculo y daga en la mano: el dibujo del ícono girado hasta el eje de la mano.
* También los íconos de los servicios de la tienda.
"""
import json, os, sys
AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
import numpy as np
from PIL import Image, ImageOps
import aoidx as a
import faccion as F
import rediseno as R
import set_glacial as S
from prueba_pixellab import a_rgb, color_mm

ED = F.ED
PLD = os.path.join(AQUI, 'pixellab', 'cuervo')
HUECOS = [(12810, 12916), (12422, 12499), (15524, 15650)]  # números que el cliente no usa
ARCH0, ARCH_FIN = 19820, 19849
CUERPO0, CASCO0, ESCUDO0, ARMA0 = 542, 62, 58, 65
MARCA = '(D-550)'
DIRS = ('north', 'east', 'south', 'west')

# ------------------------------------------------------------------ íconos: (hoja, dibujo)
ICONOS = {
    'conjunto': ('cuervo_iconos', 49), 'armadura': ('cuervo_iconos', 51), 'manto': ('cuervo_iconos', 58),
    'espada': ('cuervo_iconos', 4), 'baculo': ('cuervo_iconos', 11), 'daga': ('cuervo_iconos', 19),
    'yelmo': ('cuervo_iconos', 27), 'capucha': ('cuervo_iconos', 32), 'escudo': ('cuervo_iconos', 40),
    'nombre': ('servicios_iconos', 0), 'lugar': ('servicios_iconos', 12), 'boveda': ('servicios_iconos', 16),
    'atajos': ('servicios_iconos', 25), 'creditos': ('servicios_iconos', 51),
}
NOMBRES = {'conjunto': 'Conjunto del Cuervo', 'armadura': 'Armadura del Cuervo', 'manto': 'Manto del Cuervo',
           'espada': 'Espada del Cuervo', 'baculo': 'Báculo del Cuervo', 'daga': 'Daga del Cuervo', 'yelmo': 'Yelmo del Cuervo',
           'capucha': 'Capucha del Cuervo', 'escudo': 'Escudo del Cuervo', 'nombre': 'Cambio de nombre', 'lugar': 'Lugar para un personaje',
           'boveda': 'Pestaña de bóveda', 'atajos': 'Conjuntos de atajos', 'creditos': 'Créditos'}


def dibujo(hoja, k, t=32):
    im = Image.open(os.path.join(PLD, hoja + '.png')).convert('RGBA')
    return im.crop((k % 8 * t, k // 8 * t, k % 8 * t + t, k // 8 * t + t))


def icono(p):
    return F.limpiar(dibujo(*ICONOS[p]))


# ------------------------------------------------------------------ cuerpos
BW, BH = 40, 46      # el cuadro: el cliente lo centra y apoya abajo, como los de 26x46
PIE = 22             # de la fila de PixelLab (lienzo de 80) a la del cuadro
CUELLO = 29          # primera fila que no es cabeza, en el lienzo
FUERA = 8            # filas de menos en los bajos (su cabeza va 10 más abajo; 2 las come el cuello)


def cuadros_pl(cual):
    """Norte, este, sur y oeste: parado y caminando (6 cuadros de frente y de espaldas y 5 de costado, como
    los del juego, así el arma y el escudo van al mismo paso)."""
    out = []
    for d in DIRS:
        # el este de la armadura salió con una mancha detrás: es el oeste espejado
        de, espejo = ('west', True) if d == 'east' and cual == 'armadura' else (d, False)
        q = Image.new('RGBA', (80, 80)); q.alpha_composite(Image.open(f'{PLD}/{cual}/{de}.png').convert('RGBA'), (8, 8))
        fila = [q] + [Image.open(f'{PLD}/{cual}/{de}_{k}.png').convert('RGBA') for k in ((1, 2, 3, 4, 5) if d in ('north', 'south') else (1, 2, 4, 5))]
        out.append([ImageOps.mirror(i) for i in fila] if espejo else fila)
    return out


def sin_cabeza(im):
    x = np.array(im); x[x[:, :, 3] < 128] = 0; x[x[:, :, 3] > 0, 3] = 255
    r, g, b = (x[:, :, k].astype(int) for k in range(3))
    piel = (x[:, :, 3] > 0) & (r > 110) & (r - b > 22) & (r >= g) & (g >= b - 4)
    piel[CUELLO + 6:] = False
    ys, xs = np.nonzero(piel); x0, x1 = xs.min() - 1, xs.max() + 1
    # la cabeza y su contorno: sus columnas, hasta el cuello. A los costados quedan las plumas
    x[:CUELLO, x0:x1 + 1] = 0
    x[:CUELLO - 8] = 0
    x[piel & (x[:, :, 3] > 0)] = (22, 20, 26, 255)  # el cuello, en sombra
    return F.limpiar(Image.fromarray(x, 'RGBA'))


def corto(im):
    x = np.array(im); desde, hasta = CUELLO - 8, PIE + 44
    c = x[desde:hasta]; idx = np.unique(np.round(np.linspace(0, len(c) - 1, len(c) - FUERA)).astype(int))
    o = np.zeros_like(x); o[hasta - len(idx):hasta] = c[idx]
    return Image.fromarray(o, 'RGBA')


def cuerpo(cual, bajo):
    out = []
    for fila in cuadros_pl(cual):
        nf = []
        for f in fila:
            f = F.aclarar(sin_cabeza(f), 1.18)  # sobre el pasto oscuro no se leía
            f = corto(f) if bajo else f
            o = Image.new('RGBA', (BW, BH)); o.alpha_composite(f.crop((40 - BW // 2, PIE, 40 + BW // 2, PIE + BH)), (0, 0)); nf.append(o)
        out.append(nf)
    return out


# ------------------------------------------------------------------ yelmo y capucha: norte, este, sur, oeste
# (dibujo, dx, dy): de costado, corridos hacia la frente para que no asome el pelo; de frente, el eje
# en el del cuerpo (P-248: estaban 1 px a la izquierda y se notaba sobre la montura)
CASCOS = {'yelmo': [(3, 0, 0), (6, 2, 0), (0, 1, 0), (4, -2, 0)], 'capucha': [(51, 1, 0), (54, 2, 0), (48, 0, 0), (57, -2, 0)]}


def sin_puntas(f, n=3):
    """La capucha de frente sin las puntas del cuello (`n` píxeles por lado): sobre una montura flotaban."""
    x = np.array(f); op = x[:, :, 3] > 0; c = np.nonzero(op.any(0))[0]; l, r = c.min() + n, c.max() - n
    for k in np.nonzero(op.any(1))[0]:
        o = np.nonzero(op[k])[0]; izq, der = o.min() < l, o.max() > r
        x[k, :l] = 0; x[k, r + 1:] = 0
        for lado, col in ((izq, l), (der, r)):
            if lado: x[k, col] = (1, 1, 1, 255)
    return Image.fromarray(x, 'RGBA')


def casco(p):
    out = []
    for k, dx, dy in CASCOS[p]:
        im = F.aclarar(F.limpiar(dibujo('cuervo_cabeza', k, 24)), 1.2); b = im.getbbox(); c = im.crop(b)
        f = Image.new('RGBA', (F.CW + 8, F.CH)); f.alpha_composite(c, (b[0] + 4 + dx, F.CH - c.height + dy))
        out.append([sin_puntas(f) if p == 'capucha' and len(out) == 2 else f])
    return out


# ------------------------------------------------------------------ escudo: en el lugar del brazo de cada cuadro
ESCUDO = dict(frente=3, costado=5, dorso=6)


def escudo():
    frente, costado, dorso = (F.recortar(F.limpiar(dibujo('cuervo_escudo', ESCUDO[k], 24))) for k in ('frente', 'costado', 'dorso'))
    out = []
    for d, fila in enumerate(S.anim_frames(S.ESCUDOS[F.BASE_ESC])):
        nf = []
        for f in fila:
            o = Image.new('RGBA', (F.EW, F.EH)); b = f.getbbox() and (F.limpiar(f).getbbox() or f.getbbox())
            if b and d == 0:  # de espaldas asoma sólo el canto, nunca sobre la espalda (D-458)
                c = ImageOps.mirror(dorso).crop((0, 0, 5, dorso.height))
                o.alpha_composite(c, (max(0, b[2] - 4), max(0, min(F.EH - c.height, (b[1] + b[3] - c.height) // 2))))
            elif b:
                c = {1: dorso, 2: frente, 3: costado}[d]; cx, cy = (b[0] + b[2]) / 2 + 3, (b[1] + b[3]) / 2
                o.alpha_composite(c, (int(max(0, min(F.EW - c.width, round(cx - c.width / 2)))), int(max(0, min(F.EH - c.height, round(cy - c.height / 2))))))
            nf.append(o)
        out.append(nf)
    return out


# ------------------------------------------------------------------ armas: (animación del juego que da la mano,
# guarda y punta en el ícono, escala a lo ancho y tope a cada lado). Ver `faccion.MANO`.
MANO = {'espada': (1, (5, 26), (30, 2), 0.60, 6), 'daga': (8, (7, 24), (27, 1), 0.52, 5), 'baculo': (23, (1, 30), (28, 5), 0.62, 9)}  # achicadas en D-638


def arma(tipo):
    base, a_, b_, ancho, tope = MANO[tipo]; ico = F.aclarar(icono(tipo), 1.35 if tipo == 'baculo' else 1.0)
    return en_la_mano(lambda k, n: ico, base, a_, b_, ancho, tope)


def tapada(o, f, n=1):
    """Sólo lo que asoma: donde el arma del juego se ve en ese cuadro."""
    x = np.array(o); x[~F.dilatada(F.mayor(f), n)] = 0  # sin los píxeles sueltos del original
    return F.limpiar(Image.fromarray(x, 'RGBA'))


def en_la_mano(ico, base, a_, b_, ancho, tope):
    """El ícono (`ico(cuadro, cuántos)`) llevado a la mano en cada cuadro de la animación `base` del juego."""
    fr = S.anim_frames(S.ARMAS[base])
    if base == 23:
        return vara(ico, fr, a_, b_, ancho, tope)
    if base == 7:
        return arco(ico, fr, a_, b_, ancho, tope)
    menor, mayor = {1: (18, 24), 8: (9, 13)}[base]; out = []
    for fila in fr:
        ejes = [F.eje(f, 'espada') if f.getbbox() else None for f in fila]
        sanos = [k for k, e in enumerate(ejes) if e is not None and menor <= np.hypot(*(e[1] - e[0])) <= mayor]; nf = []
        for k, f in enumerate(fila):
            i = ico(k, len(fila)); o = Image.new('RGBA', (F.AW, F.AH))
            if k in sanos:
                o = F.girar(i, a_, b_, *ejes[k], ancho, tope)
            elif f.getbbox() and sanos:  # el cuerpo la tapa: la pose del cuadro más cercano, sólo donde asoma
                j = min(sanos, key=lambda s: abs(s - k)); A, B = ejes[j]
                g, h = F.mayor(f).getbbox(), F.mayor(fila[j]).getbbox()
                v = np.array([(g[0] + g[2] - h[0] - h[2]) / 2, float(g[1] - h[1])])
                o = tapada(F.girar(i, a_, b_, A + v, B + v, ancho, tope), f)
            nf.append(o)
        out.append(nf)
    return out


def vara(ico, fr, a_, b_, ancho, tope):
    """Báculos y lanzas, del pie a la cabeza (26 de largo)."""
    out = []; ys, xs = np.mgrid[0:F.AH, 0:F.AW]
    for d, fila in enumerate(fr):
        ejes = [F.eje(f, 'baculo') for f in fila]; nf = []
        for k, f in enumerate(fila):
            i = ico(k, len(fila)); A, B = ejes[k] if ejes[k] is not None else ejes[1]; u = (A - B) / np.hypot(*(A - B))
            if d == 3:  # al oeste el cuerpo tapa el pie
                if k == 0:
                    v = B - ejes[1][1]; A, B = ejes[1][0] + v, ejes[1][1] + v; u = (A - B) / np.hypot(*(A - B))
                o = np.array(F.girar(i, a_, b_, B + u * 26, B, ancho, tope, -1)); o[(xs - B[0]) * u[0] + (ys - B[1]) * u[1] > 20] = 0
                nf.append(Image.fromarray(o, 'RGBA'))
            elif d == 0 and k < 3:  # de espaldas asoma la cabeza sobre el hombro
                if k == 0:
                    b0, b1 = fila[0].getbbox(), F.mayor(fila[1]).crop((0, 0, 40, 12)).getbbox()
                    A, B = (p + np.array([(b0[0] + b0[2] - b1[0] - b1[2]) / 2, 0.0]) for p in ejes[1])
                o = np.array(F.girar(i, a_, b_, A, B, ancho, tope))
                abajo = (ys > B[1] + 10) & (abs(xs - B[0] - (A - B)[0] * (ys - B[1]) / (A - B)[1]) < 4)
                o[abajo & ~F.dilatada(f, 1)] = 0; nf.append(Image.fromarray(o, 'RGBA'))
            elif d == 0:  # y en los otros, sólo el pie
                nf.append(tapada(F.girar(i, a_, b_, A, A - u * 26, ancho, tope), f))
            else:
                nf.append(F.girar(i, a_, b_, A, B, ancho, tope))
        out.append(nf)
    return out


def arco(ico, fr, a_, b_, ancho, tope):
    """El arco, derecho, con la empuñadura donde la tiene el del juego y la cuerda del lado del cuerpo."""
    m = np.array(ico(0, 1))[:, :, 3] > 0; d_ = np.subtract(b_, a_).astype(float); d_ /= np.hypot(*d_)
    fondo = max(abs((x - a_[0]) * -d_[1] + (y - a_[1]) * d_[0]) for y, x in zip(*np.nonzero(m))) * ancho; out = []
    for d, fila in enumerate(fr):
        nf = []; lado = -1 if d == 3 else 1
        for k, f in enumerate(fila):
            x0, y0, x1, y1 = F.mayor(f).getbbox(); x0 += F.OX; x1 += F.OX - 1; y0 += F.OY; y1 += F.OY - 1
            entero = y1 - y0 >= 16 and d != 0; largo = 25
            x = (x1 if lado > 0 else x0) - lado * fondo; cy = (y0 + y1) / 2 if entero else y1 - largo / 2
            o = F.girar(ico(k, len(fila)), a_, b_, np.array([x, cy + largo / 2]), np.array([x, cy - largo / 2]), ancho, tope, lado)
            nf.append(o if entero else tapada(o, f, 2))
        out.append(nf)
    return out


# ------------------------------------------------------------------ registro
def main():
    libres = [n for x, y in HUECOS for n in range(x, y + 1)]; previo = os.path.join(AQUI, 'cuervo.json')
    mios = set(json.load(open(previo))['grhs']) if os.path.exists(previo) else set()
    ajenos = {n for n in R.GN if n in set(libres)}
    assert ajenos <= mios, sorted(ajenos - mios)[:5]
    assert not [n for n in libres if n in a.G]
    pos = {'g': 0, 'ar': ARCH0}; lineas = []; res = {'iconos': {}}
    d_bmp = os.path.join(ED, 'Graficos')
    for n in range(ARCH0, ARCH_FIN + 1):
        if os.path.exists(f'{d_bmp}/{n}.bmp'):
            os.remove(f'{d_bmp}/{n}.bmp')

    def nuevo():
        pos['g'] += 1; return libres[pos['g'] - 1]

    def archivo(img):
        n = pos['ar']; pos['ar'] += 1; assert n <= ARCH_FIN; a_rgb(img)[0].save(f'{d_bmp}/{n}.bmp'); return n

    ims = {p: icono(p) for p in ICONOS}; h = Image.new('RGBA', (32 * len(ims), 32))
    for k, im in enumerate(ims.values()):
        h.alpha_composite(im, (k * 32, 0))
    n_ar = archivo(h)
    for k, (p, im) in enumerate(ims.items()):
        n = res['iconos'][p] = nuevo()
        lineas.append(f'{n}={n_ar},{k * 32},0,32,32,{color_mm(*a_rgb(im))} ; {NOMBRES[p]} (ícono) {MARCA}')

    def hoja(fr, nombre, vel):
        """Una hoja por pieza; los cuadros repetidos comparten número."""
        w, h = fr[0][0].size; img = Image.new('RGBA', (w * max(map(len, fr)), h * 4)); vistos = {}; out = []
        for r, d in enumerate(fr):
            for k, f in enumerate(d):
                img.alpha_composite(f, (k * w, r * h))
        n_ar = archivo(img)
        for r, d in enumerate(fr):
            ids = []
            for k, f in enumerate(d):
                b = f.tobytes()
                if b not in vistos:
                    n = vistos[b] = nuevo()
                    lineas.append(f'{n}={n_ar},{k * w},{r * h},{w},{h},{color_mm(*a_rgb(f))} ; {nombre} {"NESO"[r]}{k + 1} {MARCA}')
                ids.append(vistos[b])
            if vel is None:
                out.append(ids[0]); continue
            n = nuevo(); out.append(n)
            lineas.append(f'{n}=anim,{vel[r]},' + ','.join(map(str, ids)) + f' ; {nombre} caminar {"NESO"[r]} {MARCA}')
        return ','.join(map(str, out))

    vel = lambda anim: [a.G[g].get('speed', 1) for g in anim]
    listas = {'cuerpos-nuevos.txt': [], 'cascos-nuevos.txt': [], 'escudos-nuevos.txt': [], 'armas-nuevas.txt': []}
    n = CUERPO0
    for p in ('armadura', 'manto'):
        for bajo in (False, True):
            nom = NOMBRES[p] + (' (Bajos)' if bajo else '')
            listas['cuerpos-nuevos.txt'].append(f'{n}={hoja(cuerpo(p, bajo), nom, vel(a.CUERPOS[1][:4]))},0,{-28 if bajo else -38} ; {nom} {MARCA}')
            res[p + ('_bajo' if bajo else '')] = n; n += 1
    for k, p in enumerate(('yelmo', 'capucha')):
        listas['cascos-nuevos.txt'].append(f'{CASCO0 + k}={hoja(casco(p), NOMBRES[p] + " (puesto)", None)} ; {NOMBRES[p]} {MARCA}'); res[p] = CASCO0 + k
    listas['escudos-nuevos.txt'].append(f'{ESCUDO0}={hoja(escudo(), NOMBRES["escudo"] + " (en el brazo)", vel(S.ESCUDOS[F.BASE_ESC][:4]))} ; {NOMBRES["escudo"]} {MARCA}'); res['escudo'] = ESCUDO0
    for k, p in enumerate(('espada', 'baculo', 'daga')):
        listas['armas-nuevas.txt'].append(f'{ARMA0 + k}={hoja(arma(p), NOMBRES[p] + " (en la mano)", vel(S.ARMAS[MANO[p][0]][:4]))} ; {NOMBRES[p]} {MARCA}'); res[p] = ARMA0 + k
    for nom, l in [('graficos-nuevos.txt', lineas), *listas.items()]:
        reescribir(nom, l)
    res['grhs'] = libres[:pos['g']]; res['archivos'] = [ARCH0, pos['ar'] - 1]
    json.dump(res, open(previo, 'w'), indent=0)
    print({x: y for x, y in res.items() if x != 'grhs'}, pos['g'], 'gráficos')


def reescribir(nombre, nuevas, marca=MARCA):
    p = os.path.join(ED, nombre)
    antes = open(p, 'rb').read(); fin = '\r\n' if b'\r\n' in antes else '\n'
    v = [l for l in antes.decode('cp1252').splitlines() if not l.rstrip().endswith(marca)]
    usados = {l.split('=')[0].strip() for l in v if l[:1].isdigit()}
    assert not [l for l in nuevas if l.split('=')[0] in usados], nombre
    open(p, 'wb').write((fin.join(v + nuevas) + fin).encode('cp1252'))


def baculo():
    """`cuervo.py baculo`: rehace sólo el báculo en la mano (D-590), que mirando al oeste no se veía. Reusa sus números."""
    p = os.path.join(ED, 'graficos-nuevos.txt'); nom = NOMBRES['baculo']
    ls = [l for l in open(p, encoding='cp1252', newline='').read().split('\r\n') if l]
    mias = [l for l in ls if f'; {nom} ' in l and '(ícono)' not in l]
    nums = sorted({int(l.split('=')[0]) for l in mias}); n_ar = next(l.split('=')[1].split(',')[0] for l in mias if '=anim' not in l)
    usados = set(a.G) | a.nombrados() | {int(l.split('=')[0]) for l in ls if l[:1].isdigit()}
    nums = iter(nums + [n for n in range(32700, 20000, -1) if n not in usados])
    fr = arma('baculo'); w, h = fr[0][0].size; img = Image.new('RGBA', (w * max(map(len, fr)), h * 4)); nuevas, vistos, anim = [], {}, []
    for r, d in enumerate(fr):
        ids = []
        for k, f in enumerate(d):
            img.alpha_composite(f, (k * w, r * h)); b = f.tobytes()
            if b not in vistos:
                n = vistos[b] = next(nums)
                nuevas.append(f'{n}={n_ar},{k * w},{r * h},{w},{h},{color_mm(*a_rgb(f))} ; {nom} (en la mano) {"NESO"[r]}{k + 1} {MARCA}')
            ids.append(vistos[b])
        n = next(nums); anim.append(n); v = a.G[S.ARMAS[23][r]].get('speed', 1)
        nuevas.append(f'{n}=anim,{v},' + ','.join(map(str, ids)) + f' ; {nom} (en la mano) caminar {"NESO"[r]} {MARCA}')
    a_rgb(img)[0].save(f'{ED}/Graficos/{n_ar}.bmp')
    open(p, 'w', encoding='cp1252', newline='').write('\r\n'.join([l for l in ls if l not in mias] + nuevas) + '\r\n')
    p = os.path.join(ED, 'armas-nuevas.txt'); t = open(p, encoding='cp1252', newline='').read(); k = f'{ARMA0 + 1}='
    fin = '\r\n' if '\r\n' in t else '\n'
    t = [f'{k}{",".join(map(str, anim))} ; {nom} {MARCA}' if l.startswith(k) else l for l in t.split(fin)]
    open(p, 'w', encoding='cp1252', newline='').write(fin.join(t)); print(len(nuevas), 'gráficos; antes', len(mias))


if __name__ == '__main__':
    baculo() if sys.argv[1:] == ['baculo'] else main()
