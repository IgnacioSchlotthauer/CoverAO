"""P-314 (D-631): las skins de ropa, cascos y escudos, cada una para una prenda y sus mejoras.

    python3 aspectos_ropa.py             escribe cliente-editado/aspectos-ropa.txt, sus imágenes y sus productos en Dat/Tienda.dat
    python3 aspectos_ropa.py ver F [K]   las muestra puestas, caminando: `ropa`, `bajos`, `cascos` o `escudos`
    python3 tintes.py                    después: qué parte de cada una cambia de color (las reglas están en tintes.json)

No llama a PixelLab: usa lo que pidió `aspectos_ropa_pl.py`. Volver a correrlo reemplaza lo suyo. Para sumar una: agregarla al FINAL de su lista allá y
de `PRODUCTOS` acá (y los conjuntos, al final de `CONJUNTOS`), porque el número de un producto no cambia nunca. Sólo las ve el cliente nuevo (`ao-recursos/src/aspectos.rs`).
"""
import os
import re
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
import numpy as np
from PIL import Image, ImageDraw, ImageOps

import aspectos_armas as W
import aspectos_ropa_pl as P
import cuadros as Q
import faccion as F
import otra_altura as OA
import set_glacial as S

GRH0, ARCH0, NUM0 = 44001, 44000, 1001
PROD0, CONJ0 = 219, 300              # el primer producto suelto y el primer conjunto
LISTA = 'aspectos-ropa.txt'
INICIO = '; Una skin por prenda, casco y escudo (P-314, D-631). Las escribe tools/graficos_nuevos/aspectos_ropa.py.'
DIRS = ('north', 'east', 'south', 'west')

# (el objeto de `aspectos_ropa_pl.py`, los objetos donde se ve, nombre, descripción)
PRODUCTOS = [
    (357, (357, 1210), 'Túnica del Bosque Encantado', 'Seda esmeralda, hombreras de hojas vivas y una joya de ámbar.'),
    (1643, (1643, 1644), 'Túnica del Astrónomo', 'Un manto de noche cubierto de estrellas de oro.'),
    (1705, (1705, 1706), 'Túnica del Cónclave', 'Cuello de oro, cristales en los hombros y runas en el ruedo.'),
    (519, (519, 518), 'Túnica del Rey Sol', 'Rayos de oro en los hombros y un rubí en el pecho.'),
    (1091, (1091, 1907), 'Túnica del Espíritu', 'Velos blancos con un resplandor celeste en los bordes.'),
    (1231, (1231, 2046), 'Túnica del Cardenal', 'Carmesí, con esclavina blanca y estola de oro.'),
    (903, (903, 1017), 'Mortaja del Rey Liche', 'Un costillar de hueso y fuego verde en el ruedo.'),
    (1709, (1709, 1710), 'Manto del Ciervo Blanco', 'Piel blanca y dos astas que salen de los hombros.'),
    (497, (497, 493, 2047), 'Armadura del León Carmesí', 'Acero rojo con filos de oro y una capa larga.'),
    (237, (237, 369), 'Traje de la Luna Nueva', 'Cuero negro, bufanda y faja violetas.'),
    (1211, (1211, 1212), 'Armadura del Campeón de los Dioses', 'Oro y esmalte blanco, con alas en los hombros y un zafiro.'),
    (1217, (1217, 1216, 1218), 'Armadura de la Sierpe Negra', 'Escamas negras con grietas de lava y cuernos en los hombros.'),
    (876, (876, 877, 878), 'Armadura de la Ventisca', 'Escamas de nácar y cristales de hielo en los hombros.'),
    (195, (195, 243, 390, 392, 391, 393), 'Armadura del Torneo', 'Acero pulido y un tabardo azul con una flor de lis.'),
    (1627, (1627, 1628), 'Armadura del Grifo', 'Dos alas de oro en los hombros y una capa verde.'),
    (1982, (1982, 1983), 'Coraza de la Constelación', 'Estrellas de plata y una capa de cielo violeta.'),
    (601, (601,), 'Yelmo del León Carmesí', 'La cara de un león de oro y un penacho rojo.'),
    (1650, (1650,), 'Yelmo del Grifo', 'Pico y alas de oro.'),
    (1276, (1276,), 'Casco del Campeón de los Dioses', 'Dos alas de oro y un zafiro en la frente.'),
    (1079, (1079,), 'Casco de Odín', 'Cuernos con puntas de oro y runas en la banda.'),
    (1078, (1078,), 'Casco de la Sierpe Negra', 'La cabeza de un dragón negro.'),
    (1713, (1713,), 'Yelmo de la Luna Nueva', 'Negro, con una luna de plata y ojos violetas.'),
    (1985, (1985,), 'Yelmo de la Constelación', 'Azul de noche, con estrellas y un penacho violeta.'),
    (1266, (1266,), 'Casco del Oso Blanco', 'La cabeza de un oso polar sobre el acero.'),
    (991, (991,), 'Sombrero del Astrónomo', 'Azul, con estrellas y una luna de oro.'),
    (1206, (1206,), 'Sombrero del Cónclave', 'Violeta, con una corona de oro por banda.'),
    (1203, (1203,), 'Sombrero del Fénix', 'Plumas de fuego y una brasa al frente.'),
    (1984, (1984,), 'Mitra del Rey Sol', 'Blanca y dorada, con un rubí.'),
    (1656, (1656,), 'Sombrero del Bosque Encantado', 'Hojas vivas y una joya de ámbar.'),
    (1714, (1714,), 'Capucha del Rey Liche', 'Cuernos de hueso y fuego verde. Adentro no se ve nada.'),
    (1202, (1202,), 'Gorro del Ciervo Blanco', 'Piel blanca, musgo y dos astas.'),
    (1240, (1240,), 'Capelo del Cardenal', 'Rojo, de ala ancha, con cordón de oro.'),
    (999, (999,), 'Escudo del León Carmesí', 'Un león de oro sobre esmalte rojo.'),
    (1003, (1003, 1002), 'Pavés del Grifo', 'Alto, de acero, con un grifo de oro.'),
    (657, (657, 1662), 'Escudo del Torneo', 'Azul, con una flor de lis de oro.'),
    (1718, (1718,), 'Escudo del Campeón de los Dioses', 'Blanco y oro, con alas y un zafiro.'),
    (1986, (1986,), 'Escudo de la Constelación', 'Una luna y estrellas de plata.'),
    (1987, (1987,), 'Rodela del Eclipse', 'Un sol negro con un anillo que brilla.'),
    (1267, (1267,), 'Escudo de la Sierpe Negra', 'Escamas negras y un ojo rojo que mira.'),
    (1088, (1088,), 'Escudo de la Ventisca', 'Hielo pulido como un espejo.'),
    (1918, (1918,), 'Égida del Ciervo Blanco', 'Una cabeza de ciervo entre musgo y bayas.'),
    (1916, (1916,), 'Égida del Bosque Encantado', 'Una hoja con nervaduras de oro y una joya de ámbar.'),
    (658, (658, 1100, 1715, 1716, 1717), 'Escudo de la Melena Dorada', 'La cara de un león, de oro macizo.'),
    (1661, (133, 995, 1661), 'Escudo de la Luna Nueva', 'Una luna de plata sobre acero negro.'),
    (1268, (1268,), 'Escudo del Volcán', 'Roca negra con grietas de lava.'),
    (1917, (1917,), 'Égida de la Reina Élfica', 'Plata labrada, una esmeralda y enredaderas.'),
    (1358, (1358,), 'Escudo de la Calavera', 'Acero con púas y una calavera al medio.'),
    (404, (404, 1007), 'Escudo del Gladiador', 'Bronce con anillos grabados y una gema naranja.'),
]
# (nombre, las prendas): cuesta un 20 % menos que comprarlas sueltas
CONJUNTOS = [
    ('Conjunto del León Carmesí', (497, 601, 999)), ('Conjunto del Grifo', (1627, 1650, 1003)), ('Conjunto del Campeón de los Dioses', (1211, 1276, 1718)),
    ('Conjunto de la Sierpe Negra', (1217, 1078, 1267)), ('Conjunto de la Constelación', (1982, 1985, 1986)), ('Conjunto de la Luna Nueva', (237, 1713, 1661)),
    ('Conjunto de la Ventisca', (876, 1266, 1088)), ('Conjunto del Torneo', (195, 657)), ('Conjunto del Bosque Encantado', (357, 1656, 1916)),
    ('Conjunto del Ciervo Blanco', (1709, 1202, 1918)), ('Conjunto del Astrónomo', (1643, 991)), ('Conjunto del Cónclave', (1705, 1206)),
    ('Conjunto del Rey Sol', (519, 1984)), ('Conjunto del Rey Liche', (903, 1714)), ('Conjunto del Cardenal', (1231, 1240)),
]
OBJS = {k: o for k, o, _, _ in PRODUCTOS}
NOMBRE = {k: n for k, _, n, _ in PRODUCTOS}


def numero(k):
    """El `Cuerpo` (el de los bajos es el siguiente), `Casco` o `Escudo` de una skin."""
    if k in P.ROPA:
        return NUM0 + 2 * list(P.ROPA).index(k)
    return NUM0 + (list(P.CASCOS).index(k) if k in P.CASCOS else [*P.ESCUDOS, *P.ESCUDOS_DE_MAS].index(k))


# ------------------------------------------------------------------ la ropa puesta
LADO, PIE, CUELLO = 80, 68, 29      # el lienzo, la fila de abajo de la celda y la primera de la ropa, con la cabeza en la 15
# Cuadros que PixelLab dibujó mal de un lado: se usa el espejo del otro.
ESPEJO = {1705: 'east'}


def canales(x):
    return (x[..., k].astype(int) for k in range(3))


def piel(x):
    r, g, b = canales(x)
    return (x[..., 3] > 0) & (r > 200) & (g > 130) & (b > 80) & (r - b > 45) & (g - b > 12)


def sin_cabeza(x, d, k):
    """Saca la cabeza calva de PixelLab: el cliente dibuja la del personaje encima."""
    p = piel(x)
    if k == 1231 and d == 'north':      # la nuca le salió castaña, y la capa blanca, del color de la piel
        r, g, b = canales(x)
        capa = (x[..., 3] > 0) & (r > 150) & (r - b > 25) & (np.arange(LADO)[:, None] > CUELLO) & ~((r > 150) & (b < 60))
        L = (r * .3 + g * .59 + b * .11)[capa]
        x[capa, :3] = np.clip(np.interp(L, (L.min(), np.median(L), L.max()), (150, 214, 250))[:, None] * (.98, .99, 1.02), 0, 255)
        p = (x[..., 3] > 0) & (np.arange(LADO)[:, None] < CUELLO - 2)
    p &= (x[..., 2] > 125) | (k == 1231)                    # el oro de las alas no es piel
    p[:, :31] = p[:, 50:] = False
    filas = np.nonzero((p[:CUELLO + 4].sum(1) >= 4))[0]
    y0 = filas[0]; cuello = CUELLO + y0 - 16 + (1 if d in ('north', 'south') else 0)
    c = np.nonzero(p[y0:y0 + 9].sum(0) >= 2)[0]
    x[:cuello, c[0] - 1:c[-1] + 2] = 0
    p = piel(x); p[cuello + 3:] = False; p[:, :c[0] - 1] = False; p[:, c[-1] + 2:] = False
    x[p] = (38, 30, 28, 255)            # lo que asoma del cuello, en sombra
    # la nariz, la barba y los contornos que quedaron sueltos alrededor de la cabeza
    for q in piezas(x[..., 3] > 0)[1:]:
        if len(q) < 14:
            x[tuple(np.array(q).T)] = 0
    return cuello


def piezas(v):
    """Las partes sueltas de un dibujo (en las ocho direcciones), de mayor a menor."""
    falta, r = {tuple(p) for p in np.argwhere(v)}, []
    while falta:
        cola = [falta.pop()]; q = []
        while cola:
            y, x = cola.pop(); q.append((y, x))
            for v_ in ((y + e, x + f) for e in (-1, 0, 1) for f in (-1, 0, 1)):
                if v_ in falta:
                    falta.remove(v_); cola.append(v_)
        r.append(q)
    return sorted(r, key=len, reverse=True)


def retoque(x, k, d):
    r, g, b = canales(x); v = x[..., 3] > 0
    if k == 1627 and d != 'south':      # de costado y de espaldas la capa salía de un verde mucho más claro
        c = v & (g > r + 40) & (g > b + 40)
        x[c, :3] = (x[c, :3] * (.75, .74, 1.)).astype(np.uint8)
    if k == 1982 and d != 'south':
        c = v & (b > g + 45) & (r > g + 15)
        x[c, :3] = (x[c, :3] * (.72, .62, .74)).astype(np.uint8)
    if k in (237, 903, 1217):           # los negros no se leían sobre el pasto oscuro
        c = v & (x[..., :3].max(-1) >= 24)
        x[c, :3] = np.clip(x[c, :3] * 1.3 + 8, 0, 255).astype(np.uint8)


def altos(k, carpeta=P.SAL):
    """[(cuadros, cuello)] mirando al norte, este, sur y oeste: parado y caminando (6 de frente y de espaldas, 5 de costado, como los del juego)."""
    filas = {}
    for d in DIRS:
        fila = []
        for j in ('', '_1', '_2', '_3', '_4', '_5') if d in ('north', 'south') else ('', '_1', '_2', '_4', '_5'):
            im = Image.open(f'{carpeta}/{k}/{d}{j}.png').convert('RGBA')
            q = Image.new('RGBA', (LADO, LADO)); q.alpha_composite(im, ((LADO - im.width) // 2, (LADO - im.height) // 2))
            x = np.array(q); x[x[..., 3] < 128] = 0; x[x[..., 3] > 0, 3] = 255
            n = sin_cabeza(x, d, k); retoque(x, k, d); fila.append((Image.fromarray(x, 'RGBA'), n))
        filas[d] = fila
    if k in ESPEJO:
        de = ESPEJO[k]; filas[de] = [(ImageOps.mirror(im), n) for im, n in filas['west' if de == 'east' else 'east']]
    return [filas[d] for d in DIRS]


def bajos(filas):
    """La misma, diez filas más baja: salen de la ropa, nunca de lo que sube por encima del cuello."""
    r = []
    for fila in filas:
        n = min(c for _, c in fila)
        ys = [y + n for y in OA.filas([im.crop((0, n, LADO, LADO)) for im, _ in fila], margen=2)]
        r.append([(OA.cambiar(im, ys, True), c) for im, c in fila])
    return r


def celda(filas):
    """Los cuadros en celdas iguales: centradas y con los pies en la última fila."""
    v = np.stack([np.array(im)[..., 3] for f in filas for im, _ in f]).any(0)
    xs, ys = np.nonzero(v.any(0))[0], np.nonzero(v.any(1))[0]
    w = max(LADO // 2 - xs[0], xs[-1] + 1 - LADO // 2); y0 = ys[0]
    return [[im.crop((LADO // 2 - w, y0, LADO // 2 + w, PIE)) for im, _ in f] for f in filas]


def ropa(k, bajo):
    f = altos(k); return celda(bajos(f) if bajo else f)


# ------------------------------------------------------------------ cascos: qué dibujo de su hoja va mirando al norte, este, sur y oeste
# (dibujos, cuánto sube, filas de abajo que se borran). Los que tapan la cara apoyan en el cuello; los sombreros quedan en la frente.
CASCOS = {
    601: ((18, 12, 16, 17), 0, 0), 1650: ((18, 15, 10, 16), 0, 0), 1276: ((24, 34, 30, 36), 0, 0), 1079: ((50, 43, 45, 49), -10, 0),
    1078: ((9, 3, 0, 1), 0, 0), 1713: ((14, 27, 24, 25), 0, 0), 1985: ((30, 31, 28, 29), 0, 0), 1266: ((42, 43, 40, 41), 0, 0),
    991: ((2, 8, 5, 10), -9, 0), 1206: ((22, 27, 20, 21), -9, 3), 1203: ((48, 51, 45, 50), -9, 3), 1984: ((57, 63, 53, 59), -9, 4),
    1656: ((7, 1, 2, 9), -8, 0), 1714: ((33, 21, 35, 24), 0, 0), 1202: ((43, 41, 42, 44), 0, 0), 1240: ((62, 63, 60, 61), -10, 8),
}


def de_la_hoja(que, n, t=24):
    im = Image.open(f'{P.SAL}/puesto_{que}.png').convert('RGBA'); return im.crop((n % 8 * t, n // 8 * t, n % 8 * t + t, n // 8 * t + t))


def hoja_de(k):
    if k == 601:
        return 'casco601'
    es = k in P.CASCOS; return ('casco' if es else 'escudo') + str((list(P.CASCOS) if es else [*P.ESCUDOS, *P.ESCUDOS_DE_MAS]).index(k) // 4)


def casco(k):
    vistas, dy, borrar = CASCOS[k]; out = []
    for d, n in enumerate(vistas):
        im = F.limpiar(de_la_hoja(hoja_de(k), n)); x = np.array(im)
        ys = np.nonzero(x[..., 3].any(1))[0]; x[ys[-1] + 1 - borrar:] = 0
        if k == 1202:                   # la cara va por la abertura
            r, g, b = canales(x); hueco = (x[..., 3] > 0) & (r < 40) & (g < 40) & (b < 60) & (np.arange(24)[:, None] > 10)
            for q in piezas(hueco)[:1] if d else []:
                x[tuple(np.array(q).T)] = 0
        if k in (1078, 1713):           # muy oscuros
            c = (x[..., 3] > 0) & (x[..., :3].max(-1) >= 20); x[c, :3] = np.clip(x[c, :3] * 1.3 + 8, 0, 255).astype(np.uint8)
        im = Image.fromarray(x, 'RGBA'); b = im.getbbox(); c = im.crop(b)
        # el eje del casco, sin plumas ni alas: el medio de las filas de abajo
        m = np.nonzero(x[b[3] - 5:b[3], :, 3].any(0))[0]; eje = (m[0] + m[-1] + 1) / 2
        f = Image.new('RGBA', (32, 32)); f.alpha_composite(c, (max(0, min(32 - c.width, round(16 - eje + b[0]))), 32 - c.height + dy)); out.append([f])
    return out


# ------------------------------------------------------------------ escudos: (de frente, de costado, el dorso)
ESCUDOS = {
    999: (0, 4, 6), 1003: (17, 20, 22), 657: (34, 36, 38), 1718: (49, 52, 54), 1986: (0, 4, 6), 1987: (26, 28, 30), 1267: (42, 44, 47), 1088: (57, 60, 63),
    1918: (1, 4, 6), 1916: (18, 20, 23), 658: (34, 36, 39), 1661: (50, 52, 55), 1268: (2, 4, 7), 1917: (18, 20, 22), 1358: (34, 36, 39), 404: (50, 53, 54),
}


def escudo(k):
    """En el lugar del brazo de cada cuadro, como el del Cuervo."""
    frente, costado, dorso = (F.recortar(F.limpiar(de_la_hoja(hoja_de(k), n))) for n in ESCUDOS[k])
    if k in (1267, 1268):
        frente, costado = F.aclarar(frente, 1.3), F.aclarar(costado, 1.3)
    out = []
    for d, fila in enumerate(S.anim_frames(S.ESCUDOS[F.BASE_ESC])):
        nf = []
        for f in fila:
            o = Image.new('RGBA', (F.EW, F.EH)); b = f.getbbox() and (F.limpiar(f).getbbox() or f.getbbox())
            if b and d == 0:            # de espaldas asoma sólo el canto, nunca sobre la espalda (D-458)
                c = ImageOps.mirror(dorso).crop((0, 0, 5, dorso.height))
                o.alpha_composite(c, (max(0, b[2] - 4), max(0, min(F.EH - c.height, (b[1] + b[3] - c.height) // 2))))
            elif b:
                c = {1: dorso, 2: frente, 3: costado}[d]; cx, cy = (b[0] + b[2]) / 2 + 3, (b[1] + b[3]) / 2
                o.alpha_composite(c, (int(max(0, min(F.EW - c.width, round(cx - c.width / 2)))), int(max(0, min(F.EH - c.height, round(cy - c.height / 2))))))
            nf.append(o)
        out.append(nf)
    return out


# ------------------------------------------------------------------ verlas puestas
def figura(cuerpo, d, j, casco_=None, escudo_=None, bajo=False, lado=(72, 76)):
    """Como `partes` de `ao-client/src/mundo.rs`: escudo si mira al este, cuerpo, cabeza, escudo si no, casco."""
    im = Image.new('RGBA', lado); hy = -28 if bajo else -38; pie = lado[1] - 4

    def pegar(q, dy=0):
        if q:
            im.alpha_composite(q, ((lado[0] - q.width) // 2, max(0, pie - q.height + dy)), (0, max(0, q.height - pie - dy)))
    e = escudo_ and escudo_[d][j % len(escudo_[d])]; sube = -5 if bajo else 0
    if d == 1: pegar(e, -sube)
    pegar(cuerpo[d][j % len(cuerpo[d])]); pegar(Q.cabeza(20, d), hy)
    if d != 1: pegar(e, 3 - sube)
    pegar(casco_ and casco_[d][0], hy); return im


def ver(sal, que='ropa', z=2):
    ks = {'ropa': list(P.ROPA), 'bajos': list(P.ROPA), 'cascos': list(P.CASCOS), 'escudos': [*P.ESCUDOS, *P.ESCUDOS_DE_MAS]}[que]
    poses = ((2, 0), (2, 2), (2, 4), (1, 0), (1, 2), (1, 3), (0, 0), (0, 2), (3, 0), (3, 2)) if que in ('ropa', 'bajos') else ((2, 0), (1, 0), (0, 0), (3, 0), (2, 2), (3, 2))
    base = [[Q.cuerpo(1, d, j) for j in range(6)] for d in range(4)]; z = int(z); w, h = 72 * z, 76 * z; cols = 1 if que in ('ropa', 'bajos') else 2; filas = -(-len(ks) // cols)
    o = Image.new('RGB', (cols * len(poses) * w, filas * h), (74, 84, 74)); t = ImageDraw.Draw(o)
    for n, k in enumerate(ks):
        c = ropa(k, que == 'bajos') if k in P.ROPA else base
        for m, (d, j) in enumerate(poses):
            f = figura(c, d, j, casco(k) if k in P.CASCOS else None, escudo(k) if k in OBJS and k not in P.ROPA and k not in P.CASCOS else None, que == 'bajos')
            f = f.resize((w, h), 0); o.paste(f, ((n % cols * len(poses) + m) * w, n // cols * h), f)
        t.text((n % cols * len(poses) * w + 2, n // cols * h + 2), str(k), fill='yellow')
    o.save(sal); print(o.size)


# ------------------------------------------------------------------ lo que se escribe
def precio(k):
    n = W.nivel(min(Q.D.g(o, 'MINELV') for o in OBJS[k])); return {1: 250, 2: 350, 3: 450}[n] if k in P.ROPA else {1: 150, 2: 200, 3: 300}[n]


def main():
    g, ar = iter(range(GRH0, 50000)), iter(range(ARCH0, 50000)); lineas, puestos = [], []
    for f in os.listdir(f'{W.ED}/Graficos'):
        if re.fullmatch(r'4[4-9]\d{3}\.bmp', f):
            os.remove(f'{W.ED}/Graficos/{f}')

    def archivo(img):
        n = next(ar); W.guardar(img, n); return n

    def hoja(fr, nombre, anima=True):
        w, h = fr[0][0].size; img = Image.new('RGBA', (w * max(map(len, fr)), h * 4)); vistos, dirs, mias = {}, [], []
        for r, d in enumerate(fr):
            ids = []
            for j, f in enumerate(d):
                img.alpha_composite(f, (j * w, r * h)); b = f.tobytes()
                if b not in vistos:
                    vistos[b] = next(g); mias.append(f'{vistos[b]}=@,{j * w},{r * h},{w},{h},0 ; {nombre} {"NESO"[r]}{j + 1}')
                ids.append(vistos[b])
            if anima:
                n = next(g); mias.append(f'{n}=anim,1,' + ','.join(map(str, ids)) + f' ; {nombre} caminar {"NESO"[r]}')
            dirs.append(n if anima else ids[0])
        n = archivo(img); lineas.extend(x.replace('=@,', f'={n},') for x in mias); return ','.join(map(str, dirs))

    ic = Image.new('RGBA', (512, 32 * -(-len(PRODUCTOS) // 16))); icono = {}; n_ic = archivo(ic)
    for n, (k, _, nombre, _) in enumerate(PRODUCTOS):
        x, y = n % 16 * 32, n // 16 * 32; ic.alpha_composite(F.limpiar(P.icono(k)), (x, y)); icono[k] = next(g)
        lineas.append(f'{icono[k]}={n_ic},{x},{y},32,32,0 ; {nombre} (ícono)')
    W.guardar(ic, n_ic); out = [INICIO, '; Objetos=: en qué se ve cada una. El número de un producto no cambia: los nuevos se agregan al final de la lista del script.']
    p = os.path.join(W.DATOS, 'Tienda.dat'); s = open(p, encoding='cp1252', newline='').read().split(INICIO)[0].rstrip('\n') + '\n'
    assert max(int(x) for x in re.findall(r'(?m)^\[PRODUCTO(\d+)\]', s)) == PROD0 - 1; suelto = {}

    def producto(n, campos):
        out.extend([f'[PRODUCTO{n}]', *(f'{a}={b}' for a, b in campos.items()), ''])
    for prod, (k, objs, nombre, texto) in enumerate(PRODUCTOS, PROD0):
        m = numero(k); que = {}
        if k in P.ROPA:
            for bajo in (False, True):
                nom = nombre + (' (Bajos)' if bajo else ''); puestos.append(f'cuerpo {m + bajo}={hoja(ropa(k, bajo), nom)},0,{-28 if bajo else -38} ; {nom}')
            que = {'Tipo': 'Armadura', 'Cuerpo': m, 'CuerpoBajo': m + 1}
        elif k in P.CASCOS:
            puestos.append(f'casco {m}={hoja(casco(k), nombre, False)} ; {nombre}'); que = {'Tipo': 'Casco', 'Casco': m}
        else:
            puestos.append(f'escudo {m}={hoja(escudo(k), nombre)} ; {nombre}'); que = {'Tipo': 'Escudo', 'Escudo': m}
        producto(prod, {'Nombre': nombre, 'Tipo': que.pop('Tipo'), 'Precio': precio(k), 'Icono': icono[k], **que, 'Objetos': ','.join(map(str, objs)), 'Descripcion': texto})
        suelto[k] = prod
    assert prod < CONJ0
    for prod, (nombre, ks) in enumerate(CONJUNTOS, CONJ0):
        tema = nombre.removeprefix('Conjunto'); partes = [NOMBRE[k] for k in ks]    # "La armadura, el yelmo y el escudo."
        partes = [('la ' if re.match('(Túnica|Armadura|Coraza|Mortaja|Rodela|Égida|Capucha|Mitra)', p) else 'el ') + p[0].lower() + p[1:].removesuffix(tema) for p in partes]
        texto = ', '.join(partes[:-1]) + ' y ' + partes[-1]
        producto(prod, {'Nombre': nombre, 'Tipo': 'Conjunto', 'Precio': int(sum(map(precio, ks)) * .8 + 5) // 10 * 10, 'Icono': icono[ks[0]], 'Incluye': ','.join(str(suelto[k]) for k in ks),
                        'Descripcion': texto[0].upper() + texto[1:] + '.'})
    s = s.rstrip('\n') + '\n\n' + '\n'.join(out).rstrip('\n') + '\n'; s = re.sub(r'(?m)^NumProductos=\d+', f'NumProductos={prod}', s)
    open(p, 'w', encoding='cp1252', newline='').write(s)
    cab = ['; Las skins de ropa, cascos y escudos de la Tienda Legión (D-631): las escribe server-rs/tools/graficos_nuevos/aspectos_ropa.py. No se editan a mano.',
           '; Qué quiere decir cada renglón está en server-rs/crates/ao-recursos/src/aspectos.rs.']
    open(f'{W.ED}/{LISTA}', 'w', encoding='cp1252', newline='').write('\r\n'.join(cab + lineas + puestos) + '\r\n')
    print(len(lineas), 'gráficos;', len(puestos), 'puestos; productos hasta', prod)


if __name__ == '__main__':
    ver(*sys.argv[2:]) if sys.argv[1:2] == ['ver'] else main()
