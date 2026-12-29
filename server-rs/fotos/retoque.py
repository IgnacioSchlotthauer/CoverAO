"""Lo que PixelLab no acierta en una cabeza de 16×16 (D-588): los colores y los rasgos de la cara.

La forma (el pelo, el gorro, las orejas) queda como la dibujó. Encima:
- el pelo y la barba pasan al color medido en la foto, con sus claros y oscuros;
- las cejas, los ojos, la nariz, la boca, el bigote, la barba y los anteojos se dibujan siempre igual, en el
  lugar de los ojos de la cabeza de la que partió.
Los drow y los orcos conservan la cara de su raza: sólo cambia el color del pelo.
"""
import re

import numpy as np
from PIL import Image

LADO = 16
# De frente: la fila de los ojos y las columnas de cada uno.
FRENTE = {
    ('humano', 'corto'): (8, (4, 5, 6), (8, 9, 10)), ('humano', 'largo'): (7, (4, 5), (8, 9)), ('humano', 'pelado'): (7, (4, 5, 6), (8, 9, 10)),
    ('elfo', 'corto'): (8, (4, 5, 6), (8, 9, 10)), ('elfo', 'largo'): (8, (5, 6), (9, 10)), ('elfo', 'pelado'): (8, (4, 5, 6), (8, 9, 10)),
    ('enano', 'corto'): (5, (5, 6), (8, 9)), ('enano', 'largo'): (7, (4, 5), (8, 9)), ('enano', 'pelado'): (5, (5, 6), (8, 9)),
    ('gnomo', 'corto'): (7, (4, 5), (9, 10)), ('gnomo', 'largo'): (7, (5, 6), (9, 10)), ('gnomo', 'pelado'): (7, (4, 5), (9, 10)),
}
# De costado, mirando a la derecha: la fila, el blanco y el iris.
COSTADO = {
    ('humano', 'corto'): (8, 11, 12), ('humano', 'largo'): (7, 10, 11), ('humano', 'pelado'): (7, 12, 13),
    ('elfo', 'corto'): (8, 11, 12), ('elfo', 'largo'): (8, 11, 12), ('elfo', 'pelado'): (8, 12, 13),
    ('enano', 'corto'): (5, 9, 10), ('enano', 'largo'): (7, 11, 12), ('enano', 'pelado'): (5, 9, 10),
    ('gnomo', 'corto'): (8, 11, 12), ('gnomo', 'largo'): (7, 10, 11), ('gnomo', 'pelado'): (8, 11, 12),
}
IRIS = (('blue', (70, 110, 170)), ('green', (70, 120, 70)), ('gr[ae]y', (110, 120, 130)), ('hazel', (120, 90, 40)), ('amber', (150, 100, 30)),
        ('black', (35, 28, 25)), ('', (85, 50, 25)))
PIELES = {'very pale': (255, 224, 196), 'pale': (255, 213, 165), 'light tan': (240, 195, 150), 'tan': (222, 170, 120), 'olive': (205, 160, 110),
          'brown': (150, 95, 60), 'dark brown': (95, 58, 36)}
BARBAS = ('stubble', 'moustache', 'goatee', 'short beard', 'full beard')


def lum(c):
    return np.asarray(c, float) @ np.array([.299, .587, .114])


def tono(c, f):
    # El negro puro es transparente en los gráficos del juego.
    return np.clip(np.asarray(c, float) * f, 10, 255)


def color(s):
    """`#rrggbb`, o None."""
    m = re.fullmatch(r'#([0-9a-f]{6})', str(s).strip().lower())
    return np.array([int(m.group(1)[i:i + 2], 16) for i in (0, 2, 4)], float) if m else None


def tonos(p, minimo=1):
    """Los colores de unos píxeles, juntando los casi iguales: (cuántos, color), del más repetido al menos."""
    _, cual, n = np.unique(p // 20, axis=0, return_inverse=True, return_counts=True)
    return [(int(n[k]), np.median(p[cual.reshape(-1) == k], axis=0)) for k in n.argsort()[::-1] if n[k] >= minimo]


def misma_tinta(rgb, c, margen):
    """Los píxeles que son el color `c` más claro o más oscuro."""
    k = lum(rgb) / max(lum(c), 1)
    # Los labios pintados se parecen al pelo castaño, pero son mucho más rojos.
    rojo = (rgb[..., 0] + 8) / (rgb[..., 1] + 8) * (c[1] + 8) / (c[0] + 8)
    return (np.abs(rgb - c * k[..., None]).sum(2) < margen * np.maximum(k, .4)) & (k > .35) & (k < 1.6) & (rojo < 1.4)


class Vista:
    """Una de las cuatro direcciones, siempre mirando de frente o a la derecha."""

    def __init__(self, rgb, visible, pelo, r, c_piel, c_pelo, enano):
        self.rgb, self.visible, self.pelo = rgb, visible, pelo
        self.piel, self.c_pelo, self.enano = c_piel, c_pelo, enano
        self.gorro = r['headwear'] != 'none'
        self.barba = r['facial_hair'] if r['facial_hair'] in BARBAS else 'none'
        c = color(r.get('facial_hair_hex'))
        self.c_barba = c_pelo if c is None else c * .4 + c_pelo * .6 if r['hair_length'] != 'bald' and not self.gorro else c
        self.anteojos = r['glasses'].lower()
        c = color(r.get('glasses_color'))
        self.c_marco = np.array([30., 28, 28]) if c is None else np.clip(c, 22, 255)
        self.iris = next(v for k, v in IRIS if re.search(k, r['eye_color'].lower()))
        if lum(c_piel) < 100:
            self.iris = tono(self.iris, .4)
        self.blanco = np.array([250.] * 3) if lum(c_piel) > 130 else np.array([205.] * 3) + c_piel * .18
        self.suave = r['hair_length'] in ('medium', 'long') and self.barba == 'none'

    def poner(self, x, y, c, parte=1.):
        if 0 <= y < LADO and 0 <= x < LADO and self.visible[y, x]:
            self.rgb[y, x] = self.rgb[y, x] * (1 - parte) + np.asarray(c, float) * parte

    def limpiar(self, y, columnas, fondo):
        """Saca los rasgos que dibujó PixelLab. Devuelve el color de los labios, si los pintó."""
        labios, rojo = [], self.piel[0] / (self.piel[1] + 1)
        for yy in range(max(y - 2, 0), fondo + 1):
            for x in columnas(yy):
                if not (0 <= x < LADO and self.visible[yy, x]):
                    continue
                c = self.rgb[yy, x]
                if yy >= y + 2 and not self.pelo[yy, x] and c[0] > 90 and c[0] / (c[1] + 1) > 1.25 * rojo and c[0] > c[2] * 1.2:
                    labios.append(c.copy())
                arriba = yy < y
                if arriba and (self.gorro or self.pelo[yy, x] or np.abs(c - self.piel).sum() <= 60):
                    continue
                # Debajo de la boca puede haber pelo largo; el cuello queda en sombra.
                if yy > y + 5 and self.pelo[yy, x]:
                    continue
                self.poner(x, yy, self.piel if yy <= y + 5 else tono(self.piel, .85))
        return np.median(labios, axis=0) if labios and self.barba == 'none' else tono(self.piel, .68) * [1.05, .9, .88]

    def restos(self, y, columnas, fondo):
        """Al lado de la cara: ojos o sombra de barba que PixelLab dibujó corridos."""
        for yy in range(y - 1, fondo + 1):
            for x in columnas(yy):
                if not (0 <= x < LADO and self.visible[yy, x]):
                    continue
                c = self.rgb[yy, x]
                claro = lum(c) > lum(self.piel) * 1.25 and c.max() - c.min() < 60
                if claro and not self.gorro or self.barba == 'stubble' and yy > y + 1 and self.pelo[yy, x]:
                    self.poner(x, yy, self.piel)

    def ceja(self, x, y):
        if self.pelo[y, x] and lum(self.c_pelo) <= 120:
            return
        c = tono(self.c_pelo, .8 if lum(self.c_pelo) < 120 else .62)
        self.poner(x, y, c, .7 if self.suave else 1.)

    def ojo(self, x, y, iris):
        lente = self.blanco * .45 + self.piel * .55
        self.poner(x, y, self.iris if iris else lente if self.anteojos != 'none' else self.blanco)

    def marco(self, columnas, y):
        """El marco de los anteojos arriba y abajo de un ojo."""
        arriba, abajo = (1., 1.) if 'thick' in self.anteojos else (.6, .4)
        for x in columnas:
            if not self.pelo[y - 1, x]:
                self.poner(x, y - 1, self.c_marco, arriba)
            self.poner(x, y + 1, self.c_marco, abajo)
            if 'sun' in self.anteojos:
                self.poner(x, y, self.c_marco, .9)

    def pintar_barba(self, donde):
        for x, y in donde:
            self.poner(x, y, tono(self.c_barba, 1.12 if (x + y) % 3 == 0 else 1.), .3 if self.barba == 'stubble' else 1.)

    def frente(self, y, izq, der):
        x0, x1 = izq[0], der[-1]
        medio = list(range((x0 + x1) // 2, (x0 + x1 + 1) // 2 + 1))
        fondo = int(np.flatnonzero(self.visible[:, medio[0]])[-1])
        labio = self.limpiar(y, lambda _: range(x0, x1 + 1), fondo)
        self.restos(y, lambda _: (x0 - 2, x0 - 1, x1 + 1, x1 + 2), fondo)
        for ojo, i in ((izq, izq[-1] if len(izq) == 2 else izq[1]), (der, der[0] if len(der) == 2 else der[1])):
            for x in ojo:
                if self.anteojos == 'none':
                    self.ceja(x, y - 1)
                self.ojo(x, y, x == i)
        if self.enano:
            for yy in (y + 1, y + 2):
                for x in range(medio[0] - 1, medio[-1] + 2):
                    self.poner(x, yy, self.piel * [1., .86, .78])
        else:
            for x in medio:
                self.poner(x, y + 2, tono(self.piel, .84))
        borde = 1 if len(medio) == 1 else 0
        boca = range(medio[0] - borde, medio[-1] + borde + 1)
        for x in boca:
            self.poner(x, y + 4, labio)
        if self.barba != 'none':
            q = {(x, y + 3) for x in range(boca[0] - 1, boca[-1] + 2)} if self.barba != 'stubble' else set()
            if self.barba != 'moustache':
                q |= {(x, yy) for yy in range(y + 5, fondo + 1) for x in range(medio[0] - 1, medio[-1] + 2)}
            if self.barba == 'goatee':
                q |= {(boca[0] - 1, y + 4), (boca[-1] + 1, y + 4)}
            elif self.barba != 'moustache':
                q |= {(x, yy) for yy in range(y + 3, fondo + 1) for x in range(LADO) if not (yy <= y + 4 and x in boca)}
                q |= {(x, yy) for yy in (y + 1, y + 2) for x in (x0 - 1, x1 + 1)}
            if self.barba == 'full beard':
                q |= {(x0, y + 2), (x1, y + 2)}
            self.pintar_barba(q)
        if self.anteojos != 'none':
            self.marco(izq + der, y)
            for x in [*range(izq[-1] + 1, der[0]), x0 - 1, x1 + 1]:
                self.poner(x, y, self.c_marco)

    def costado(self, y, blanco, iris):
        def borde(yy):
            q = np.flatnonzero(self.visible[yy]) if yy < LADO else []
            return int(q[-1]) if len(q) else -1
        fondo = int(np.flatnonzero(self.visible[:, blanco])[-1])
        labio = self.limpiar(y, lambda yy: range(blanco - (yy < y), borde(yy) + 1), fondo)
        self.restos(y, lambda _: range(blanco - 4, blanco), fondo)
        for x in (blanco, iris):
            if self.anteojos == 'none':
                self.ceja(x, y - 1)
            self.ojo(x, y, x == iris)
        if self.enano:
            for yy in (y + 1, y + 2):
                for x in range(max(iris, borde(yy) - 2), borde(yy) + 1):
                    self.poner(x, yy, self.piel * [1., .86, .78])
        boca = (borde(y + 4) - 1, borde(y + 4))
        for x in boca:
            self.poner(x, y + 4, labio)
        if self.barba != 'none':
            q = {(x, y + 3) for x in range(borde(y + 3) - 2, borde(y + 3) + 1)} if self.barba != 'stubble' else set()
            if self.barba == 'goatee':
                q |= {(x, yy) for yy in range(y + 5, fondo + 1) for x in range(borde(yy) - 2, borde(yy) + 1)} | {(boca[0] - 1, y + 4)}
            elif self.barba != 'moustache':
                atras = max(blanco - 3, 0)
                q |= {(x, yy) for yy in range(y + 3, fondo + 1) for x in range(atras + (yy > y + 5), borde(yy) + 1) if not (yy == y + 4 and x in boca)}
                q |= {(x, yy) for yy in (y + 1, y + 2) for x in (atras, atras + 1)}
            self.pintar_barba(q)
        if self.anteojos != 'none':
            self.marco((blanco, iris), y)
            for x in range(blanco - 1, max(blanco - 5, -1), -1):
                if not self.visible[y, x] or self.pelo[y, x]:
                    break
                self.poner(x, y, self.c_marco, .85)


def sin_agujeros(a):
    """Rellena los píxeles transparentes sueltos adentro de una cabeza."""
    v = a[..., 3] > 127
    for y in range(1, LADO - 1):
        for x in range(1, LADO - 1):
            alrededor = [(y - 1, x), (y + 1, x), (y, x - 1), (y, x + 1)]
            if not v[y, x] and all(v[q] for q in alrededor):
                a[y, x] = np.median([a[q] for q in alrededor], axis=0)


def retocar(hoja, r, raza, forma):
    """`hoja`: la cabeza en 64×16 (norte, este, sur, oeste). `r`: lo que se ve en la foto (`dibujar.rasgos`)."""
    a = np.array(hoja.convert('RGBA'))
    for k in range(4):
        sin_agujeros(a[:, k * LADO:(k + 1) * LADO])
    visible = a[..., 3] > 127
    rgb = a[..., :3].astype(float)

    def vista(k):
        return slice(k * LADO, (k + 1) * LADO)
    centro = rgb[4:14, 2 * LADO + 4:2 * LADO + 11][visible[4:14, 2 * LADO + 4:2 * LADO + 11]]
    c_piel = np.array(PIELES.get(r['skin_color'].lower(), PIELES['pale']), float)
    if raza in ('humano', 'elfo', 'enano', 'gnomo') and len(centro):
        c_piel = min(tonos(centro, 3) or tonos(centro), key=lambda t: np.abs(t[1] - c_piel).sum() - min(t[0], 20))[1]
    pelo, c_pelo = np.zeros_like(visible), None
    if r['headwear'] == 'none' and forma != 'pelado':
        nuca = rgb[2:10, :LADO][visible[2:10, :LADO]]
        if len(nuca):
            c_pelo = tonos(nuca)[0][1]
            pelo = visible & misma_tinta(rgb, c_pelo, 60) & ~(misma_tinta(rgb, c_piel, 70) & (np.abs(rgb - c_piel).sum(2) <= np.abs(rgb - c_pelo).sum(2)))
            nuevo = color(r.get('hair_hex'))
            if nuevo is not None:
                rgb[pelo] = np.clip(nuevo * np.clip(lum(rgb[pelo]) / max(lum(c_pelo), 1), .55, 1.35)[:, None], 10, 255)
                c_pelo = nuevo
    elif raza in ('humano', 'elfo', 'enano', 'gnomo'):
        # Con gorro o velo: el pelo que asoma, para no taparlo.
        asoma = color(r.get('hair_hex'))
        if asoma is not None and lum(c_piel) - lum(asoma) > 60:
            pelo = visible & (lum(rgb) < lum(c_piel) * .6) & (rgb[..., 0] >= rgb[..., 2]) & (rgb[..., 0] < rgb[..., 1] * 2.2)
    if c_pelo is None:
        c_pelo = color(r.get('hair_hex'))
        c_pelo = np.array([60., 45, 35]) if c_pelo is None else c_pelo
    if (raza, forma) in FRENTE:
        def hacer(k, al_reves=False):
            s = (slice(None), vista(k))
            v = [x[s][:, ::-1] if al_reves else x[s] for x in (rgb, visible, pelo)]
            return Vista(*v, r, c_piel, c_pelo, raza == 'enano' and forma != 'largo')
        hacer(2).frente(*FRENTE[raza, forma])
        hacer(1).costado(*COSTADO[raza, forma])
        hacer(3, True).costado(*COSTADO[raza, forma])
    a[..., :3] = np.clip(np.rint(rgb), 0, 255).astype(np.uint8)
    a[~visible] = 0
    return Image.fromarray(a)
