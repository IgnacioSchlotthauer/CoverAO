"""P-312 (D-630): qué parte de cada skin de la Tienda Legión cambia de color.

    python3 -I tintes.py                         escribe cliente-editado/tintes.txt
    python3 -I tintes.py --revisar               dice si está al día y si a alguna skin le falta su zona
    python3 -I tintes.py grupos salida.png 1087 …  el dibujo en grande, con sus colores separados en grupos numerados
    python3 -I tintes.py poner 1087 '{"grupos": [0, 4]}'  anota la zona de una skin en `tintes.json`
    python3 -I tintes.py ver salida.png 1087 …     cómo queda en los siete colores, en la mano y en el ícono

Las zonas están en `tintes.json`, por clave: un número es el `Arma=` de `Dat/Tienda.dat`; `escudo59`, `casco62` y `cuerpo542`, los demás.

    "1087": {"grupos": [2, 5], "mas": [[20, 2, 27, 9]], "menos": [[0, 20, 12, 31]], "caja": [[16, 0, 31, 15]]}

`grupos` son los colores que se tiñen (ver `grupos`), `caja` los limita a esos rectángulos del dibujo (x0, y0, x1, y1, con los bordes),
`mas` agrega todo lo que hay en un rectángulo y `menos` lo saca. El contorno negro no se tiñe nunca. En las armas el dibujo es el ícono de
32x32: la zona se lleva a la mano igual que el arma (`aspectos_armas.py`). En los escudos, cascos y ropas es cada cuadro, y un rectángulo
puede valer sólo para algunos rumbos: [0, 40, 31, 46, "EO"].

En la ropa y los sombreros (P-328) cambia toda la tela del color principal con sus sombras; el oro, el acero, el cuero, la piel y el pelo quedan.
`"familia": true` suma, después de elegir los grupos, los puntos del mismo tono que quedaron afuera, y `"tambien": [{"grupos": [2], "caja": …}]`,
más grupos con su propia caja (en un rumbo sin caja no suma nada). `--revisar` falla si queda sin teñir más del 5 % de su color, salvo que
la regla diga por qué: `"queda": "sombra del acero"`.

No llama a PixelLab ni cambia ninguna imagen. Cómo se tiñe está en `ao-recursos/src/tinte.rs`, y `tenir` hace lo mismo acá para mirarlo.
"""
import json
import os
import re
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
import numpy as np
from PIL import Image, ImageDraw

import aspectos as V
import aspectos_armas as W
import aspectos_armas_pl as P
import cuervo as C
import faccion as F
import variantes_armas as VA

ED = F.ED
REGLAS, SALIDA = os.environ.get('TINTES_JSON') or os.path.join(AQUI, 'tintes.json'), f'{ED}/tintes.txt'
OSCURO = 40  # hasta acá, el contorno
# De la sombra a la luz de cada color, en el orden de `tinte::RAMPAS`.
NOMBRES = ('Rojo', 'Dorado', 'Verde', 'Azul', 'Violeta', 'Blanco', 'Negro')
RAMPAS = (((92, 8, 14), (214, 44, 40), (255, 170, 150)), ((110, 62, 8), (240, 178, 48), (255, 244, 180)), ((10, 72, 24), (70, 190, 80), (200, 255, 190)),
          ((14, 36, 110), (60, 120, 240), (180, 225, 255)), ((54, 14, 92), (170, 80, 225), (240, 200, 255)), ((120, 126, 146), (212, 218, 232), (255, 255, 255)),
          ((14, 14, 20), (52, 52, 66), (150, 152, 176)))
LISTAS = ('graficos-nuevos.txt', 'armas-nuevas.txt', 'escudos-nuevos.txt', 'cascos-nuevos.txt', 'cuerpos-nuevos.txt', 'aspectos.txt', 'aspectos-ropa.txt', 'aspectos-armas2.txt', 'monturas.txt')


def leer(n):
    p = f'{ED}/{n}'; return open(p, encoding='cp1252').read().replace('\r', '').split('\n') if os.path.exists(p) else []


def numeros():
    """Los cuadros {gráfico: (archivo, x, y, ancho, alto)}, las animaciones y dónde está cada skin: {clave: [norte, este, sur, oeste]}."""
    cuadros, anims, donde = {}, {}, {}
    for lista, pre in (('armas-nuevas.txt', ''), ('escudos-nuevos.txt', 'escudo'), ('cascos-nuevos.txt', 'casco'), ('cuerpos-nuevos.txt', 'cuerpo')):
        for l in leer(lista):
            m = re.match(r'(\d+)=([^;]*)', l)
            if m:
                donde[pre + m[1]] = [int(x) for x in m[2].split(',')[:4]]
    for lista in ('graficos-nuevos.txt', 'aspectos.txt', 'aspectos-ropa.txt', 'aspectos-armas2.txt', 'monturas.txt'):
        for l in leer(lista):
            m = re.match(r'(\d+)=([^;]*)', l)
            if not m:
                m = re.match(r'(arma|escudo|casco|cuerpo) (\d+)=([^;]*)', l)
                if m:
                    donde[('' if m[1] == 'arma' else m[1]) + m[2]] = [int(x) for x in m[3].split(',')[:4]]
                continue
            v = m[2].strip().split(',')
            if v[0] == 'anim':
                anims[int(m[1])] = [int(x) for x in v[2:]]
            else:
                cuadros[int(m[1])] = tuple(int(x) for x in v[:5])
    return cuadros, anims, donde


def productos():
    """{clave: (nombre, descripción)} de todo lo que se vende o se vendió y se puede llevar puesto."""
    t = open(os.path.join(W.DATOS, 'Tienda.dat'), encoding='cp1252').read().replace('\r', ''); out = {}
    for b in t.split('[PRODUCTO')[1:]:
        g = lambda k: (re.search(rf'(?m)^{k}=(.*)$', b) or [0, ''])[1].strip()
        for campo, pre in (('Arma', ''), ('Escudo', 'escudo'), ('Casco', 'casco'), ('Cuerpo', 'cuerpo'), ('CuerpoBajo', 'cuerpo')):
            if g(campo):
                out[pre + g(campo)] = (g('Nombre'), g('Descripcion'))
    return out


class Mundo:
    def __init__(self):
        self.cuadros, self.anims, self.donde = numeros(); self.hojas = {}

    def hoja(self, archivo):
        if archivo not in self.hojas:
            x = np.array(Image.open(f'{ED}/Graficos/{archivo}.bmp').convert('RGB')); self.hojas[archivo] = np.dstack([x, np.where(x.any(2), 255, 0).astype(np.uint8)])
        return self.hojas[archivo]

    def pasos(self, clave):
        """Los cuadros de cada rumbo, como números de gráfico."""
        return [self.anims.get(n, [n]) for n in self.donde[clave]]

    def cuadro(self, grh):
        ar, x, y, w, h = self.cuadros[grh]; return self.hoja(ar)[y:y + h, x:x + w]


PREVIAS = {v[1]: k.split('-') for k, v in json.load(open(os.path.join(AQUI, 'aspectos.json'))).items() if not k.endswith('escudo')}
CUERVO = {65: 'espada', 66: 'baculo', 67: 'daga'}


def icono(n):
    if n >= VA.ARMA0:
        return VA.icono(n - VA.ARMA0)
    if n >= W.ARMA0:
        return W.icono(n - W.ARMA0)
    return C.icono(CUERVO[n]) if n in CUERVO else V.icono(*PREVIAS[n])


def en_mano(n, ico):
    """Los cuadros del arma `n` hechos con otro dibujo, por el mismo camino que el suyo."""
    if n >= VA.ARMA0:
        return VA.en_mano(n - VA.ARMA0, ico)
    if n >= W.ARMA0:
        orig, W.icono = W.icono, lambda _: ico
        try:
            return W.arma(n - W.ARMA0)
        finally:
            W.icono = orig
    if n in CUERVO:
        t = CUERVO[n]; base, a_, b_, ancho, tope = C.MANO[t]
    else:
        t = PREVIAS[n][1]; base, a_, b_, ancho, tope = V.MANO[t]
    return C.en_la_mano(lambda *_: ico, base, a_, b_, ancho, tope)


# ------------------------------------------------------------------ los colores del dibujo, en grupos
def lab(rgb):
    x = np.asarray(rgb, float) / 255; x = np.where(x > 0.04045, ((x + 0.055) / 1.055) ** 2.4, x / 12.92)
    x = x @ np.array([[0.4124, 0.2126, 0.0193], [0.3576, 0.7152, 0.1192], [0.1805, 0.0722, 0.9505]]) / np.array([0.9505, 1, 1.089])
    f = np.where(x > 0.008856, np.cbrt(x), 7.787 * x + 16 / 116)
    return np.stack([116 * f[..., 1] - 16, 500 * (f[..., 0] - f[..., 1]), 200 * (f[..., 1] - f[..., 2])], -1) * np.array([0.55, 1, 1])


def centros(px, k=8):
    """Los colores del dibujo sin el contorno, de más a menos usado."""
    p = lab(px); c = [p[np.argmax(((p - p.mean(0)) ** 2).sum(1))]]
    while len(c) < k:
        d = np.min([((p - q) ** 2).sum(1) for q in c], axis=0)
        if d.max() < 40:
            break
        c.append(p[np.argmax(d)])
    c = np.array(c)
    for _ in range(30):
        q = ((p[:, None] - c) ** 2).sum(2).argmin(1); c = np.array([p[q == i].mean(0) if (q == i).any() else c[i] for i in range(len(c))])
    q = ((p[:, None] - c) ** 2).sum(2).argmin(1); orden = sorted((i for i in range(len(c)) if (q == i).any()), key=lambda i: -(q == i).sum())
    return [[int(v) for v in np.round(px[q == i].mean(0))] for i in orden]


def dibujos(m, clave):
    """Lo que se mira para elegir: el ícono, o los cuadros distintos de una pieza que no es un arma."""
    if clave.isdigit():
        return [np.array(icono(int(clave)))]
    return [m.cuadro(g) for g in dict.fromkeys(g for d in m.pasos(clave) for g in d)]


def visibles(x):
    return (x[:, :, 3] > 0) & (x[:, :, :3].max(2) > OSCURO)


def en_cajas(forma, cajas):
    m = np.zeros(forma, bool)
    for x0, y0, x1, y1 in cajas:
        m[max(0, y0):y1 + 1, max(0, x0):x1 + 1] = True
    return m


def zona(x, regla):
    """Los puntos de `x` que se tiñen."""
    v = visibles(x); q = ((lab(x[:, :, :3])[:, :, None] - lab(regla['centros'])) ** 2).sum(3).argmin(2); m = np.isin(q, regla.get('grupos', []))
    if regla.get('caja'):
        m &= en_cajas(m.shape, regla['caja'])
    m |= en_cajas(m.shape, regla.get('mas', []))
    return m & ~en_cajas(m.shape, regla.get('menos', [])) & v


def clases(x):
    """Qué es cada punto (-1 nada, 0 contorno, 1 piel, 2 oro, 3 cuero, 4 negro, 5 gris, 6 blanco, 7 color), su tono en grados y su croma."""
    r, g, b = (x[..., k].astype(int) for k in range(3)); mx, mn = np.maximum(np.maximum(r, g), b), np.minimum(np.minimum(r, g), b); s = (mx - mn) / np.maximum(mx, 1)
    lb = lab(x[..., :3]); tono, croma = np.degrees(np.arctan2(lb[..., 2], lb[..., 1])) % 360, np.hypot(lb[..., 1], lb[..., 2]); d = np.maximum(mx - mn, 1).astype(float)
    h = np.where(mx == r, ((g - b) / d) % 6, np.where(mx == g, (b - r) / d + 2, (r - g) / d + 4)) * 60; c = np.full(x.shape[:2], 7)
    c[(croma < 9) | (s < .14)] = 5; c[(c == 5) & (mx >= 205)] = 6; c[(c == 5) & (mx < 80)] = 4; calido = (h >= 12) & (h <= 62) & (c == 7)
    c[calido & (mx < 175)] = 3; c[calido & (mx >= 175) & (s >= .45) | calido & (h >= 36) & (s >= .6) & (mx >= 120)] = 2; c[calido & (mx >= 175) & (s < .45)] = 1
    c[mx <= OSCURO] = 0; c[x[..., 3] == 0] = -1
    return c, tono, croma


def del_mismo_tono(m, zs):
    """{gráfico: puntos de color del tono de lo que ya se tiñe}: los tramos de 10° con el 6 % o más, y uno a cada lado."""
    d = {g: clases(m.cuadro(g)) for g in zs}; t = np.concatenate([d[g][1][z & (d[g][2] > 10)] for g, z in zs.items()]); n = np.histogram(t, 36, (0, 360))[0]
    tramos = [(i + k) % 36 for i in range(36) if n[i] >= .06 * max(1, len(t)) for k in (-1, 0, 1)]
    return {g: (c == 7) & (croma > 12) & np.isin((tono // 10).astype(int) % 36, tramos) for g, (c, tono, croma) in d.items()}


def del_rumbo(regla, d):
    """La regla con los rectángulos que valen para el rumbo `d` (N, E, S, O)."""
    return {k: [q[:4] for q in v if len(q) < 5 or 'NESO'[d] in q[4]] if k in ('caja', 'mas', 'menos') else v for k, v in regla.items()}


def zonas_en_mano(n, ico, z):
    """La zona del ícono en cada cuadro: se lleva a la mano un dibujo rojo donde se tiñe y azul donde no."""
    x = np.array(ico); luz = np.where(x[:, :, :3].max(2) > OSCURO, 230, 30).astype(np.uint8); m = np.zeros_like(x); m[:, :, 3] = x[:, :, 3]
    m[:, :, 0] = np.where(z, luz, 0); m[:, :, 2] = np.where(z, 0, luz); m[x[:, :, 3] == 0] = 0
    return [[np.array(f)[:, :, 0].astype(int) > np.array(f)[:, :, 2] for f in fila] for fila in en_mano(n, Image.fromarray(m, 'RGBA'))]


def mascaras(m, clave, regla):
    """[(gráfico, zona)] de todos los cuadros de una skin."""
    out = {}
    if clave.isdigit():
        ico = icono(int(clave)); z = zonas_en_mano(int(clave), ico, zona(np.array(ico), regla))
        for fila, ids in zip(z, m.pasos(clave)):
            for f, g in zip(fila, ids):
                c = m.cuadro(g); h, w = min(f.shape[0], c.shape[0]), min(f.shape[1], c.shape[1]); q = np.zeros(c.shape[:2], bool); q[:h, :w] = f[:h, :w]
                out[g] = q & visibles(c) | out.get(g, False)
    else:
        for d, ids in enumerate(m.pasos(clave)):
            for g in dict.fromkeys(ids):
                out.setdefault(g, zona(m.cuadro(g), del_rumbo(regla, d)))
        if regla.get('familia'):
            out = {g: out[g] | z for g, z in del_mismo_tono(m, out).items()}
        for mas in regla.get('tambien', []):
            for d, ids in enumerate(m.pasos(clave)):
                q = del_rumbo({'centros': regla['centros'], **mas}, d)
                if q.get('caja') != []:
                    out.update({g: out[g] | zona(m.cuadro(g), q) for g in dict.fromkeys(ids)})
    return out


def es_ropa(clave):
    """Una ropa, un sombrero o un casco; no una montura."""
    return clave.startswith('casco') or clave.startswith('cuerpo') and int(clave[6:]) < 1100 and int(clave[6:]) not in range(624, 630)


def sin_tenir(m, zs):
    """Qué parte del color de la pieza queda como estaba, de 0 a 1."""
    suyo = del_mismo_tono(m, zs); n = sum(int((suyo[g] | z).sum()) for g, z in zs.items()); return sum(int((suyo[g] & ~z).sum()) for g, z in zs.items()) / max(1, n)


# ------------------------------------------------------------------ teñir, igual que `tinte::tenir_zona`
def tenir(x, z, color, ropa=False):
    """`x` RGBA con la zona `z` del `color` (1 a 7). En la `ropa`, que es casi todo lo que se ve, el color pedido va en la tela más común y la
    luz no llega tan clara: si no, el rojo de una tela blanca sale salmón."""
    if not z.any():
        return x
    x = x.copy(); y = (x[:, :, :3].astype(int) @ np.array([299, 587, 114])) // 1000; v = np.sort(y[z]); n = len(v)
    lo, hi = int(v[n * 5 // 100]), int(v[n * 95 // 100])
    if hi - lo < 60:
        lo, hi = (lo + hi) // 2 - 30, (lo + hi) // 2 + 30
    a, b, c = (np.array(q) for q in RAMPAS[color - 1])
    if ropa:
        medio = max(lo + (hi - lo) * 140 // 256, int(v[n // 2])); hi = max(hi, medio + 30); c = b + (c - b) // 2
        t = np.where(y < medio, (y - lo) * 140 // (medio - lo), 140 + (y - medio) * 116 // (hi - medio))
    else:
        t = (y - lo) * 256 // (hi - lo)
    t = np.clip(t, 0, 256)[:, :, None]
    r = np.where(t < 140, a + (b - a) * t // 140, b + (c - b) * (t - 140) // 116)
    x[z, :3] = np.clip(r, 0, 255).astype(np.uint8)[z]
    return x


# ------------------------------------------------------------------ para mirar
def img(x, z=1):
    i = Image.fromarray(x, 'RGBA'); return i.resize((i.width * z, i.height * z), 0)


def grupos(m, salida, claves):
    """Cada fila: el dibujo en grande con su cuadrícula y, al lado, qué puntos tiene cada grupo."""
    pr, regl = productos(), json.load(open(REGLAS)) if os.path.exists(REGLAS) else {}; filas = []
    for k in claves:
        ds = dibujos(m, k); px = np.concatenate([d[visibles(d)][:, :3] for d in ds]); cs = regl.get(k, {}).get('centros') or centros(px)
        d = ds[0] if k.isdigit() else m.cuadro(m.pasos(k)[2][0]); h, w = d.shape[:2]; z = 320 // max(h, w)
        f = Image.new('RGB', (1500, h * z + 34), (70, 80, 70)); t = ImageDraw.Draw(f); t.text((4, 2), f'{k}: {pr[k][0]} | {pr[k][1]}', fill=(255, 255, 160))
        f.paste(img(d, z), (22, 24), img(d, z))
        for i in range(0, w, 4):
            t.line((22 + i * z, 24, 22 + i * z, 24 + h * z), fill=(100, 112, 100)); t.text((22 + i * z + 1, 12), str(i), fill=(200, 200, 200))
        for i in range(0, h, 4):
            t.line((22, 24 + i * z, 22 + w * z, 24 + i * z), fill=(100, 112, 100)); t.text((4, 24 + i * z), str(i), fill=(200, 200, 200))
        q = ((lab(d[:, :, :3])[:, :, None] - lab(cs)) ** 2).sum(3).argmin(2); s = 4 if max(h, w) <= 36 else 3
        for i, c in enumerate(cs):
            x0, y0 = 360 + i % 7 * (w * s + 14), 24 + i // 7 * (h * s + 22); o = d.copy(); o[:, :, :3] = o[:, :, :3] // 5; g = (q == i) & visibles(d); o[g, :3] = np.maximum(d[g, :3], 60)
            f.paste(img(o, s), (x0, y0 + 14), img(o, s)); t.rectangle((x0, y0, x0 + 24, y0 + 11), fill=tuple(c)); t.text((x0 + 28, y0), f'grupo {i}: {int(g.sum())}', fill=(255, 255, 255))
        filas.append(f)
    pegar(filas, salida)


def poner(m, k, regla):
    regl = json.load(open(REGLAS)) if os.path.exists(REGLAS) else {}; assert k in m.donde and set(regla) <= {'grupos', 'caja', 'mas', 'menos', 'familia', 'tambien', 'queda'}, (k, regla)
    cs = regl.get(k, {}).get('centros') or centros(np.concatenate([d[visibles(d)][:, :3] for d in dibujos(m, k)])); regl[k] = {'centros': cs, **regla}
    if k.startswith('cuerpo') and (1000 < int(k[6:]) < 1150 or int(k[6:]) in (624, 626, 628)):  # la de los bajos es el mismo dibujo con menos filas (`aspectos_ropa.py`)...
        q = regl[f'cuerpo{int(k[6:]) + 1}'] = dict(regl[k])
        if int(k[6:]) > 1100 or int(k[6:]) < 1000:  # ...y en las monturas, más chico
            from monturas import BAJOS
            f = lambda b: [round(v * BAJOS) if isinstance(v, int) else v for v in b]; q.update({c: [f(b) for b in regla[c]] for c in ('caja', 'mas', 'menos') if c in regla})
    orden = sorted(regl, key=lambda k: (not k.isdigit(), int(k) if k.isdigit() else 0, k))
    open(REGLAS, 'w').write('{\n' + ',\n'.join(f'"{k}": {json.dumps(regl[k])}' for k in orden) + '\n}\n')


def pegar(filas, salida):
    o = Image.new('RGB', (max(f.width for f in filas), sum(f.height + 6 for f in filas))); y = 0
    for f in filas:
        o.paste(f, (0, y)); y += f.height + 6
    o.save(salida)


def ver(m, salida, claves):
    """Cada fila: la zona marcada, el dibujo y los siete colores; abajo, puesto en la mano."""
    import aoidx as a
    pr, regl = productos(), json.load(open(REGLAS)); filas = []; cuerpo = a.body_frames(1)[0]
    for k in claves:
        r = regl[k]; arma = k.isdigit(); base = np.array(icono(int(k))) if arma else m.cuadro(m.pasos(k)[2][0]); ms = mascaras(m, k, r); z = zona(base, r) if arma else ms[m.pasos(k)[2][0]]; e = 4 if arma else 3
        h, w = base.shape[:2]; f = Image.new('RGB', (9 * 150 + 10, h * e + 170), (70, 80, 70)); t = ImageDraw.Draw(f)
        vis = sum(int(visibles(m.cuadro(g)).sum()) for g in ms); pct = 100 * sum(int(q.sum()) for q in ms.values()) // max(1, vis)
        t.text((4, 2), f'{k}: {pr[k][0]} | {pr[k][1]} | se tiñe {pct} % de lo que se ve en la mano', fill=(255, 255, 160)); marca = base.copy(); marca[~z, :3] //= 4; marca[z, :3] = (255, 0, 255)
        for c in range(9):
            x0 = 6 + c * 150; d = marca if c == 0 else base if c == 1 else tenir(base, z, c - 1, es_ropa(k)); f.paste(img(d, e), (x0, 18), img(d, e))
            t.text((x0, h * e + 20), ('zona', 'original', *NOMBRES)[c], fill=(255, 255, 255))
            for j, rumbo in enumerate((2, 1) if c % 2 or not k.startswith('cuerpo') else (0, 3)):
                g = m.pasos(k)[rumbo][1 % len(m.pasos(k)[rumbo])]; p = m.cuadro(g); p = tenir(p, ms[g], c - 1, es_ropa(k)) if c > 1 else p; o = Image.new('RGBA', (46, 62)); b = cuerpo[rumbo][min(1, len(cuerpo[rumbo]) - 1)]
                if not k.startswith('cuerpo'):
                    o.alpha_composite(b, ((46 - b.width) // 2, 58 - b.height))
                y = 58 - p.shape[0] if arma or k.startswith(('cuerpo', 'escudo')) else 6
                o.alpha_composite(Image.fromarray(p, 'RGBA'), (max(0, (46 - p.shape[1]) // 2), max(0, y)))
                o = o.resize((46 * 2, 62 * 2), 0).crop((14, 0, 86, 124)); f.paste(o, (x0 + j * 73, h * e + 36), o)
        filas.append(f)
    pegar(filas, salida)


# ------------------------------------------------------------------ el archivo
def una(clave_y_regla):
    return mascaras(Mundo(), *clave_y_regla)


def texto(m, regl):
    """Un renglón por imagen: el archivo, su tamaño y, de a filas, cuántos puntos no y cuántos sí. Y las skins sin nada para teñir."""
    from multiprocessing import Pool
    por, vacias, ropas = {}, [], set()
    with Pool() as p:
        todas = p.map(una, regl.items(), 4)
    for k, ms in zip(regl, todas):
        if not any(z.any() for z in ms.values()):
            vacias.append(k)
        elif es_ropa(k) and not regl[k].get('familia') and not regl[k].get('queda') and sin_tenir(m, ms) > .05:
            vacias.append(f'{k} deja sin teñir el {100 * sin_tenir(m, ms):.0f} % de su color')
        for g, z in ms.items():
            ar, x, y, w, h = m.cuadros[g]; ropas |= {ar} if es_ropa(k) else set(); q = por.setdefault(ar, np.zeros(m.hoja(ar).shape[:2], bool)); q[y:y + h, x:x + w] |= z
    out = ['; Qué parte de cada skin cambia de color (P-312, D-630): lo escribe server-rs/tools/graficos_nuevos/tintes.py. No se edita a mano.',
           '; archivo=ancho,alto,puntos: de a filas, cuántos quedan como están y cuántos se tiñen, y así hasta el último que se tiñe.',
           '; Con un asterisco, la ropa: ver `pintar` en ao-recursos/src/tinte.rs.']
    for ar, q in sorted(por.items()):
        v = q.reshape(-1).astype(int); corte = np.flatnonzero(np.diff(np.concatenate([[0], v, [0]]))); largos = np.diff(np.concatenate([[0], corte]))
        out.append(f'{ar}{"*" if ar in ropas else ""}={q.shape[1]},{q.shape[0]},' + ' '.join(map(str, largos)))
    return '\r\n'.join(out) + '\r\n', vacias


def main():
    m = Mundo(); arg = sys.argv[1:]
    if arg[:1] == ['grupos']:
        return grupos(m, arg[1], arg[2:])
    if arg[:1] == ['ver']:
        return ver(m, arg[1], arg[2:])
    if arg[:1] == ['poner']:
        return poner(m, arg[1], json.loads(arg[2]))
    regl = json.load(open(REGLAS)); faltan = [f'{k} ({n})' for k, (n, _) in productos().items() if k not in regl]; t, vacias = texto(m, regl)
    if faltan or vacias:
        sys.exit(f'Skins sin zona: {", ".join(faltan)}. Con la zona vacía o incompleta: {", ".join(vacias)}.')
    if arg == ['--revisar']:
        if not os.path.exists(SALIDA) or open(SALIDA, encoding='cp1252', newline='').read() != t:
            sys.exit('cliente-editado/tintes.txt no está al día: correr tintes.py')
        return print(len(regl), 'skins con su zona')
    open(SALIDA, 'w', encoding='cp1252', newline='').write(t); print(len(regl), 'skins,', len(t) // 1024, 'KB')


if __name__ == '__main__':
    main()
