"""P-314 (P-274, D-633), P-316 (D-640) y P-335 (D-657, D-659): las monturas y las barcas nuevas, las que se consiguen jugando y las que son skins.

    python3 monturas.py                  escribe cliente-editado/monturas.txt y sus imágenes, los cuerpos del .exe viejo, los íconos, los objetos y los productos
    python3 monturas.py ver F [altos|bajos|barcas] [aumento] [cuáles]   las muestra caminando, con un personaje arriba
    python3 tintes.py                    después: qué parte de cada skin cambia de color

No llama a PixelLab: usa lo que pidieron `monturas_pl.py` (los íconos y las barcas) y `monturas2_pl.py` (los animales). Volver a correrlo reemplaza lo suyo.
"""
import json
import os
import re
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
ARGS = sys.argv[1:]     # `emparejar.py` se queda con los argumentos al importarlo
import numpy as np
from PIL import Image, ImageDraw, ImageOps

import aspectos_armas as W
import cuadros as Q
import guia_datos as D
import emparejar as EM
import faccion as F
import monturas2_pl as M2
import monturas_pl as P

DIRS = ('north', 'east', 'south', 'west')
BAJOS = .88                          # cuánto miden las de enanos y gnomos: los de esas razas también son más chicos


# ------------------------------------------------------------------ las monturas
# P-318: el animal solo, con la silla vacía. Arriba, el cliente nuevo sienta al propio personaje (`ao-client/src/montado.rs`).
LADO, PIE = M2.LIENZO, M2.LIENZO - 6     # el lienzo de `monturas2_pl.py` y la fila del piso
SILLA = (LADO // 2 - 10, LADO // 2 + 7)  # entre qué columnas está el asiento, visto de costado
# De costado, dónde mirar para que la silla no se mueva entre un cuadro y otro; de frente y de espaldas, el pecho y el anca.
FIJO = {'east': (LADO // 2 - 16, LADO // 2 + 14, 0, 26), 'south': (LADO // 2 - 14, LADO // 2 + 15, 8, 34), 'north': (LADO // 2 - 14, LADO // 2 + 15, 0, 26)}


def suelto(x):
    """Saca lo que quedó flotando lejos del animal: chispas y puntos."""
    v = x[..., 3] > 0; g = np.zeros(v.shape, int); n = 0; tam = {}
    for a in zip(*np.nonzero(v)):
        if g[a]:
            continue
        n += 1; g[a] = n; pila = [a]; tam[n] = 0
        while pila:
            y, c = pila.pop(); tam[n] += 1
            for yy in range(max(0, y - 2), min(v.shape[0], y + 3)):
                for cc in range(max(0, c - 2), min(v.shape[1], c + 3)):
                    if v[yy, cc] and not g[yy, cc]:
                        g[yy, cc] = n; pila.append((yy, cc))
    x = x.copy(); x[(g > 0) & (g != max(tam, key=tam.get))] = 0; return x


def leer(k, d):
    r = []
    for j in range(M2.PASOS):
        x = np.array(Image.open(f'{M2.SAL}/{k}/{d}_{j}.png').convert('RGBA')); x[x[..., 3] < 128] = 0; x[x[..., 3] > 0, 3] = 255
        if (k, d) == ('pesadilla', 'north'):
            x[x[..., :3].min(-1) > 170] = 0        # unos puntos blancos que no son del fuego
        if k in M2.SOLAS:
            retocar(k, d, x)
        r.append(mover(suelto(x), CORRE_SILLA.get(k, 0) if d == 'east' else 0, 0))
    return r


# Cuánto se corre el dibujo de costado para que la silla quede debajo del jinete.
CORRE_SILLA = {'rinoceronte': 8, 'escorpion': 5}
# El asiento, en píxeles desde el piso, donde un ala o las astas pasan por encima de la silla y no se lo puede medir.
ASIENTO = {'guiverno': 54, 'alce': 61}


def retocar(k, d, x):
    """Lo que PixelLab agregó al animar, y lo que taparía al que va arriba."""
    m = LADO // 2; f = piso(x); c = x[..., :3].astype(int); gris = (c.max(-1) - c.min(-1) < 26) & (c.max(-1) > 70)
    if (k, d) == ('escorpion', 'south'):
        x[:f - 46, m - 17:m + 18] = 0          # el arranque de la cola, que está detrás del jinete
    elif (k, d) == ('fenix', 'south'):
        x[:f - 60][gris[:f - 60]] = 0          # humo
    elif (k, d) == ('fenix', 'east'):
        x[:f - 30, :m - 25][gris[:f - 30, :m - 25]] = 0     # un trazo suelto junto a la cola
    elif (k, d) == ('fenix', 'north'):
        x[:f - 84, m - 20:m + 20] = 0          # la cresta: delante del pájaro va el jinete


def asiento(x):
    """La fila más honda del asiento, visto de costado."""
    v = x[..., 3] > 0; return int(max(v[:, c].argmax() for c in range(*SILLA)))


def mover(x, dx, dy):
    o = np.zeros_like(x); h, w = x.shape[:2]; o[max(0, dy):h + min(0, dy), max(0, dx):w + min(0, dx)] = x[max(0, -dy):h - max(0, dy), max(0, -dx):w - max(0, dx)]; return o


def cuanto(a, b, caja):
    """Cuánto hay que correr `b` para que lo de la `caja` caiga donde está en `a`."""
    x0, x1, y0, y1 = caja; A = a[y0:y1, x0:x1].astype(int); mejor = None
    for dy in range(-7, 8):
        for dx in range(-6, 7):
            B = b[y0 - dy:y1 - dy, x0 - dx:x1 - dx].astype(int); e = np.abs(A - B).sum() + 400 * (abs(dx) + abs(dy))
            if mejor is None or e < mejor[0]:
                mejor = e, dx, dy
    return mejor[1:]


def correr(x, dy, filas):
    """Sube o baja lo que está arriba de `filas` y saca o repite ahí las que hagan falta: el piso no se mueve."""
    a, b = filas; n = abs(dy)
    if not n:
        return x
    ys = {int(round(a + (b - a) * (i + .5) / n)) for i in range(n)}; assert len(ys) == n, (dy, filas)
    orden = [y for y in range(LADO) for _ in range((0 if dy > 0 else 2) if y in ys else 1)]
    orden = [-1] * dy + orden if dy > 0 else orden[n:]
    o = np.concatenate([x, np.zeros((1, LADO, 4), np.uint8)])[orden]; assert len(o) == LADO; return o


def piso(x):
    return int(np.nonzero((x[..., 3] > 0).any(1))[0][-1]) + 1


# Donde PixelLab agregó humo, llamas o una cola que salta: de esta fila para arriba (contando desde el asiento) queda el primer
# cuadro, y para abajo no vale nada que salga de su contorno, salvo en las últimas filas: las patas.
CABEZA = {('pesadilla', 'north'): (2, 16), ('grifo', 'south'): (2, 60), ('behemot', 'south'): (8, 16), ('draco', 'south'): (4, 16), ('leon', 'south'): (4, 9)}


def como_el_primero(a, x, fila, patas):
    x = x.copy(); v = a[..., 3] > 0; cerca = v | np.roll(v, 1, 1) | np.roll(v, -1, 1); x[:fila] = a[:fila]; x[fila:PIE - patas][~cerca[fila:PIE - patas]] = 0
    cols = np.nonzero(v[fila:].any(0))[0]; x[fila:, :cols[0] - 1] = 0; x[fila:, cols[-1] + 2:] = 0; return Image.fromarray(suelto(x), 'RGBA')


def con_cola(s, n, y):
    """De frente, la punta de la cola asoma por detrás para el mismo lado que se la ve ir de espaldas."""
    x = np.array(ImageOps.mirror(n)); m = LADO // 2; x[:y + 22] = 0; x[:, m - 17:m + 18] = 0; o = Image.fromarray(mover(x, 0, -12), 'RGBA'); o.alpha_composite(s); return o


def altos(k):
    """({rumbo: cuadros}, la fila del asiento): en todos, la silla y el piso quedan en el mismo lugar."""
    r = {}; y = None
    for d in ('east', 'north', 'south'):
        x = leer(k, d); x = [mover(q, 0, PIE - piso(q)) for q in x]; ref = x[0]
        if y is None:
            y = PIE - ASIENTO[k] if k in ASIENTO else asiento(ref)
        x0, x1, a, b = FIJO[d]; caja = x0, x1, y - 8 + a, y - 8 + b; r[d] = []
        for q in x:
            dx, dy = cuanto(ref, q, caja); r[d].append(Image.fromarray(correr(mover(q, dx, 0), dy, (PIE - 24, PIE - 5)), 'RGBA'))
    for d in ('north', 'south'):
        if (k, d) in CABEZA:
            r[d] = [como_el_primero(np.array(r[d][0]), np.array(i), y + CABEZA[k, d][0], CABEZA[k, d][1]) for i in r[d]]
    if k == 'draco':
        r['south'] = [con_cola(s, n, y) for s, n in zip(r['south'], r['north'])]
    r['west'] = [ImageOps.mirror(i) for i in r['east']]; return r, y


def achicar(im, f):
    """Cada punto nuevo es el color que más se repite en lo que tapa: no inventa colores ni bordes borrosos."""
    x = np.asarray(im).astype(int); H, W = x.shape[:2]; h, w = round(H * f), round(W * f); n = 6; o = np.zeros((h, w, 4), np.uint8)
    g = x[((np.arange(h * n) + .5) / (h * n) * H).astype(int)][:, ((np.arange(w * n) + .5) / (w * n) * W).astype(int)]
    for i, j in np.argwhere(g[..., 3].reshape(h, n, w, n).mean((1, 3)) >= 127):
        b = g[i * n:i * n + n, j * n:j * n + n].reshape(-1, 4); b = b[b[:, 3] > 127][:, :3]
        o[i, j, :3] = b[(np.abs(b[:, None] - b[None]).sum(2) < 40).sum(1).argmax()]; o[i, j, 3] = 255
    return Image.fromarray(o, 'RGBA')


# Cuánto más arriba (o más abajo) que visto de costado queda la cadera del que va sentado, de espaldas y de frente.
AJUSTE = {}
# Cuánto se hunde el que va sentado en el asiento.
HUNDE = 2


def montura(k, bajo=False):
    """(cuadros del norte, este, sur y oeste en celdas iguales, a qué altura del piso va la cadera del jinete en cada rumbo)."""
    r, y = altos(k); pie, f = PIE, BAJOS if bajo else 1
    if bajo:
        r = {d: [achicar(i, f) for i in q] for d, q in r.items()}; pie = round(PIE * f)
    v = np.stack([np.array(i)[..., 3] for q in r.values() for i in q]).any(0); m = v.shape[1] // 2; xs, ys = np.nonzero(v.any(0))[0], np.nonzero(v.any(1))[0]
    w = max(m - xs[0], xs[-1] + 1 - m); n, s = AJUSTE.get(k, (0, 0)); silla = PIE - y - HUNDE
    return [[i.crop((m - w, ys[0], m + w, pie)) for i in r[d]] for d in DIRS], [round(a * f) for a in (silla + n, silla, silla + s, silla)]


# ------------------------------------------------------------------ las barcas
def barca_quieta(k):
    L = P.L; hoja = Image.open(f'{P.SAL}/barcos.png').convert('RGBA'); cel = lambda c, f: hoja.crop((c * L, f * L, c * L + L, f * L + L))
    if k == 'dragon':
        return [cel(3, 1), cel(0, 0), cel(1, 0), ImageOps.mirror(cel(0, 0))]
    if k == 'elfica':
        x = np.array(cel(3, 3)); r, b = x[..., 0].astype(int), x[..., 2].astype(int); c = (x[..., 3] > 0) & (b > r + 40) & (b > x[..., 1].astype(int) + 10)     # de espaldas no se ve el cristal
        x[c, :3] = (x[c, :3] @ np.array([.3, .4, .2]))[:, None].astype(np.uint8); return [Image.fromarray(x, 'RGBA'), cel(0, 2), cel(3, 2), ImageOps.mirror(cel(0, 2))]
    r = [P.vista(k, d) for d in DIRS]
    return [velas_claras(i) for i in r] if k == 'pirata' else [llamas(i) for i in r] if k == 'fantasma' else r


def velas_claras(im):
    """Los pliegues más oscuros de las velas negras eran iguales al contorno: se separan, para que se vean y se puedan teñir."""
    x = np.array(im); c = x[..., :3].astype(int); m = (x[..., 3] > 0) & (c.max(-1) - c.min(-1) < 14) & (c.max(-1) > 21) & (c.max(-1) < 48); x[m, :3] = (c[m] * .6 + 28).astype(np.uint8); return Image.fromarray(x, 'RGBA')


def llamas(im):
    """El fuego vino de un verde solo: el borde queda más oscuro y el medio, casi blanco."""
    x = np.array(im); r, g, b = (x[..., k].astype(int) for k in range(3)); m = (x[..., 3] > 0) & (g > 150) & (g > r + 25) & (g > b + 25); q = np.pad(m, 2)
    def adentro(q):
        return q & np.roll(q, 1, 0) & np.roll(q, -1, 0) & np.roll(q, 1, 1) & np.roll(q, -1, 1)
    u = adentro(q); d = adentro(u); u, d = u[2:-2, 2:-2], d[2:-2, 2:-2]
    x[m & ~u, :3] = (62, 178, 84); x[u & ~d, :3] = (134, 240, 134); x[d, :3] = (218, 255, 206); return Image.fromarray(x, 'RGBA')


def barca(k):
    """Cuatro cuadros por rumbo: se mece, como las del juego. De frente se inclina y de costado cabecea."""
    r = []
    for d, im in enumerate(barca_quieta(k)):
        x = np.array(im); x[x[..., 3] < 128] = 0; x[x[..., 3] > 0, 3] = 255; im = Image.fromarray(x, 'RGBA'); x0, y0, x1, y1 = im.getbbox(); m = (x0 + x1) // 2; w = max(m - x0, x1 - m) + 3
        q = Image.new('RGBA', (2 * w, y1 - y0 + 2)); q.alpha_composite(im.crop((x0, y0, x1, y1)), (w - (m - x0), 2)); x = np.array(q); H, W = x.shape[:2]; fila = []
        for s in (0, 1, 0, -1):
            o = np.zeros_like(x)
            if d in (0, 2):
                for y in range(H):
                    o[y] = np.roll(x[y], int(round(2 * s * (H - 1 - y) / H)), 0)
            else:
                for c in range(W):
                    n = int(round(1.4 * s * (c - W / 2) / (W / 2))); o[max(0, n):H + min(0, n), c] = x[max(0, -n):H - max(0, n), c]
            fila.append(Image.fromarray(o, 'RGBA'))
        r.append(fila)
    return r


# ------------------------------------------------------------------ lo que se escribe
GRH0, ARCH0, LISTA = 46001, 46000, 'monturas.txt'
MARCA = '(D-633)'
# Las que se consiguen jugando. El cuerpo es propio; el `.exe` viejo ve ahí la montura o la barca de siempre que se le parece.
OBJ0, CUERPO0, ICO0, ARCH_ICO = 2080, 624, 32761, 20010
COMPRA = {  # nombre, los cuerpos que ve el .exe viejo (altos, bajos), nivel, skill, golpe, defensa, precio
    'corcel': ('Corcel de Batalla', (416, 415), 34, 85, 32, (40, 42), 1200000),
    'oso': ('Oso de Guerra', (416, 415), 40, 100, 34, (43, 46), 2000000),
    'leon': ('León Blanco', (416, 415), 46, 100, 36, (47, 50), 3500000)}
FABRICA = {  # nombre, cuerpo viejo, navegación, carpintería, madera, golpe y defensa
    'drakar': ('Drakar', 84, 48, 50, 15000, 22),
    'carabela': ('Carabela', 85, 60, 72, 25000, 40),
    'fragata': ('Fragata de Guerra', 86, 75, 90, 32000, 60)}
# Las skins: se ven sobre cualquier montura o barca. El número de un producto no cambia: los nuevos se agregan al final.
MONT0, BARC0, PROD0 = 1101, 1151, 340
SKINS = [('ciervo', 'Ciervo Sagrado', 500, 'Un ciervo blanco de astas doradas, con un manto de hojas.'),
         ('lobo', 'Lobo de la Escarcha', 500, 'Un lobo gigante con cristales de hielo en el lomo.'),
         ('grifo', 'Grifo Real', 600, 'Cabeza de águila, cuerpo de león y las alas plegadas.'),
         ('pesadilla', 'Pesadilla', 600, 'Un caballo negro con la crin y los cascos en llamas.'),
         ('draco', 'Draco', 700, 'Un dragón sin alas, con cuernos y montura de cuero.'),
         ('pirata', 'Barco Pirata', 400, 'Velas negras con una calavera y un mascarón de oro.'),
         ('cisne', 'Barca del Cisne', 400, 'Una barca blanca con cuello de cisne y corona.'),
         ('elfica', 'Navío Élfico', 500, 'Casco de plata, velas de hoja y un cristal en la proa.'),
         ('fantasma', 'Barco Fantasma', 500, 'Un casco podrido, velas rotas y fuego verde.'),
         ('dragon', 'Barco Dragón', 600, 'Casco de escamas de jade, cabeza de dragón y vela roja.')]
# Las que se consiguen jugando, también como skin (P-316): con el mismo cuerpo.
TAMBIEN = [('corcel', 400, 'Caballo de guerra con barda de acero. También se consigue jugando, en el establo.'),
           ('oso', 450, 'Un oso pardo con placas de hierro. También se consigue jugando, en el establo.'),
           ('leon', 500, 'Melena blanca y arnés de oro. También se consigue jugando, en el establo.'),
           ('drakar', 300, 'Escudos en la borda y vela a rayas. También la hace un carpintero.'),
           ('carabela', 350, 'Dos mástiles y una estrella azul en la vela. También la hace un carpintero.'),
           ('fragata', 400, 'Tres mástiles y una fila de cañones. También la hace un carpintero.')]
# P-341: éstas dejaron de venderse el 30/12/2026, porque ya son monturas del juego. El que las compró las conserva.
SIN_VENTA = {'corcel', 'oso', 'leon'}
# Las premium: lo que corren está en `ao-protocol/src/cuerpos.rs`, por el número de cuerpo.
PMONT0, PBARC0 = 1121, 1171
CORRE, NAVEGA = 'Corre apenas más que la montura que uses: hasta un 4 %.', 'Navega un 5 % más rápido que las otras.'
PREMIUM = [('pegaso', 'Pegaso', 1000, f'Un corcel blanco con alas de puntas doradas. {CORRE}'),
           ('tigre', 'Tigre de la Tormenta', 1000, f'Un tigre negro con rayas de relámpago. {CORRE}'),
           ('behemot', 'Behemot de Lava', 1000, f'Una bestia de piedra con lava entre las grietas. {CORRE}'),
           ('osario', 'Dragón de Hueso', 1000, f'Un esqueleto de dragón con fuego violeta en las costillas. {CORRE}'),
           ('leviatan', 'Leviatán', 800, f'Casco de serpiente marina y velas que brillan. {NAVEGA}'),
           ('solar', 'Galera del Sol', 800, f'Casco de oro y un sol en la vela. {NAVEGA}'),
           ('glaciar', 'Barco de Hielo', 800, f'Casco de cristales de hielo y velas de escarcha. {NAVEGA}'),
           ('infernal', 'Barco Infernal', 800, f'Hierro negro con lava y una calavera con cuernos en la proa. {NAVEGA}')]
CUAL_ICONO = {'jabali': 1, 'huargo': 2, 'guiverno': 0, 'pantera': 3, 'rinoceronte': 2, 'fenix': 3, 'oso': 1, 'leon': 1, 'lobo': 1, 'carabela': 1, 'fantasma': 1, 'cisne': 1, 'dragon': 1, 'pegaso': 1, 'tigre': 1, 'behemot': 1, 'osario': 1, 'leviatan': 1, 'solar': 3, 'glaciar': 3}
# P-335: van al final para no cambiar los números de lo que ya estaba. Las de `NUEVAS` se consiguen jugando y no están a la venta como skin; las de `SKINS2`, sólo como skin.
OBJ1, CUERPO1, ICO1, MONT1 = 2119, 633, 17476, 1111
ARCH_ICO1 = 20016
NUEVAS = {  # nombre, para quién (nombre, RazaTipo, en qué tamaño va, el cuerpo que ve el .exe viejo), nivel, skill, golpe, defensa, precio (0: lo deja un jefe)
    'jabali': ('Jabalí Acorazado', (('Bajos', 2, True, 382),), 20, 50, 30, (30, 30), 410000),
    'huargo': ('Huargo de Guerra', (('Orcos', 3, False, 413),), 28, 70, 32, (40, 40), 700000),
    'unicornio': ('Unicornio (RM +10)', (('Bajos', 2, True, 382),), 34, 85, 30, (30, 30), 0),
    'guiverno': ('Guiverno', (('Altos', 1, False, 383), ('Bajos', 2, True, 382)), 50, 100, 38, (50, 50), 0)}
SKINS2 = [('alce', 'Alce de las Cumbres', 500, 'Astas anchas con nieve, melena gris y una manta azul.'),
          ('pantera', 'Pantera de las Sombras', 500, 'Negra, con runas violetas y arnés de plata.'),
          ('rinoceronte', 'Rinoceronte Rúnico', 600, 'Placas de piedra con runas que brillan y la punta del cuerno de oro.'),
          ('escorpion', 'Escorpión del Desierto', 600, 'Ocho patas, dos pinzas y el aguijón por encima del jinete.'),
          ('fenix', 'Fénix', 700, 'Plumas de brasa, alas plegadas y una cola larga de fuego.')]
INICIO = '; Skins de monturas y barcas (P-314, D-633). Las escribe tools/graficos_nuevos/monturas.py.'
RACIAL = {False: 'Altos', True: 'Bajos'}


def icono(k):
    cuales, hoja = (P.ICONO, f'{P.SAL}/iconos') if k in P.ICONO else (P.ICONO2, f'{P.SAL}/iconos2') if k in P.ICONO2 else (M2.ICONO, f'{M2.SAL}/iconos3')
    c, f = list(cuales).index(k), CUAL_ICONO.get(k, 0); return F.limpiar(Image.open(f'{hoja}.png').crop((c * 32, f * 32, c * 32 + 32, f * 32 + 32)))


def reescribir(nombre, nuevas):
    mios = {l.split('=')[0] for l in nuevas}; t = open(f'{W.ED}/{nombre}', encoding='cp1252', newline='').read().replace('\r', '').rstrip('\n').split('\n')
    t = [l for l in t if MARCA not in l and l.split('=')[0].strip() not in mios] + nuevas; open(f'{W.ED}/{nombre}', 'w', encoding='cp1252', newline='').write('\r\n'.join(t) + '\r\n')


def unicornio():
    """El del juego (cuerpo 317), que sólo estaba para razas altas, achicado como las demás. Trae su jinete dibujado."""
    return [[achicar(Q.cuerpo(317, d, j), BAJOS) for j in range(6)] for d in range(4)], round(Q.a.CUERPOS[317][5] * BAJOS)


def main():
    g, ar = iter(range(GRH0, 50000)), iter(range(ARCH0, 50000)); lineas, puestos, viejos = [], [], []
    for f in os.listdir(f'{W.ED}/Graficos'):
        if re.fullmatch(r'4[6-9]\d{3}\.bmp', f):
            os.remove(f'{W.ED}/Graficos/{f}')

    def poner(cuerpo, fr, silla, nombre, cabeza=0):
        """Una imagen por cuerpo: una fila por rumbo. Los cuadros que se repiten van una vez."""
        ar_, dirs, vistos, col = next(ar), [], {}, max(len({f.tobytes() for f in d}) for d in fr); w = max(d[0].width for d in fr); h = max(d[0].height for d in fr); img = Image.new('RGBA', (w * col, h * 4))
        for r, d in enumerate(fr):
            ids, fw, fh = [], *d[0].size; c = 0
            for f in d:
                b = (r, f.tobytes())
                if b not in vistos:
                    vistos[b] = next(g); img.paste(f, (c * w, r * h)); lineas.append(f'{vistos[b]}={ar_},{c * w},{r * h},{fw},{fh},0 ; {nombre} {"NESO"[r]}{c + 1}'); c += 1
                ids.append(vistos[b])
            n = next(g); dirs.append(n); lineas.append(f'{n}=anim,1,' + ','.join(map(str, ids)) + f' ; {nombre} caminar {"NESO"[r]}')
        W.guardar(img, ar_); puestos.append(f'cuerpo {cuerpo}={",".join(map(str, dirs))},0,{-silla[2] - 21 if silla else cabeza} ; {nombre}')
        if silla:
            puestos.append(f'silla {cuerpo}={",".join(map(str, silla))}')

    dibujadas = SKINS + PREMIUM; skin_ico = Image.new('RGBA', (32 * len(dibujadas), 32)); n_ico = next(ar); ico, suyo = {}, {}
    for n, (k, nombre, _, _) in enumerate(dibujadas):
        skin_ico.alpha_composite(icono(k), (n * 32, 0)); ico[k] = next(g); lineas.append(f'{ico[k]}={n_ico},{n * 32},0,32,32,0 ; {nombre} (ícono)')
    W.guardar(skin_ico, n_ico)
    objetos, cuerpo, obj = [], CUERPO0, OBJ0; tira = Image.new('RGB', (32 * 6, 32)); ico_l = []; cajas = {b: ','.join(map(str, Q.a.CUERPOS[b][:6])) for b in (84, 85, 86, 415, 416)}
    for n, k in enumerate([*COMPRA, *FABRICA]):
        nombre = (COMPRA.get(k) or FABRICA[k])[0]; suyo[k] = nombre, cuerpo; ico[k] = ICO0 + n; im = EM.clasico(W.a_rgb(icono(k))[0], ICO0 + n, **EM.FUERTE); tira.paste(im, (n * 32, 0)); m = np.array(im); m = m[m.any(2)].mean(0).astype(int)
        ico_l.append(f'{ICO0 + n}={ARCH_ICO},{n * 32},0,32,32,{m[0] + m[1] * 256 + m[2] * 65536} ; {nombre} (ícono) {MARCA}')
        if k in COMPRA:
            _, viejo, nivel, skill, golpe, defensa, precio = COMPRA[k]
            for bajo in (False, True):
                nom = f'{nombre} ({RACIAL[bajo]})'; poner(cuerpo, *montura(k, bajo), nom); viejos.append(f'{cuerpo}={cajas[viejo[bajo]]} ; {nom} {MARCA}')
                objetos.append((obj, [f'Name={nom}', f'GrhIndex={ICO0 + n}', f'NumRopaje={cuerpo}', 'ObjType=44', f'Valor={precio}', f'MinSkill={skill}', f'MinELV={nivel}', f'MinHIT={golpe}', f'MaxHIT={golpe}',
                                      f'MINDEF={defensa[0]}', f'MAXDEF={defensa[1]}', 'NoSeCae=1', 'Crucial=1', f'RazaTipo={2 if bajo else 1}'])); cuerpo += 1; obj += 1
        else:
            _, viejo, nav, carp, madera, x = FABRICA[k]; poner(cuerpo, barca(k), None, nombre); viejos.append(f'{cuerpo}={cajas[viejo]} ; {nombre} {MARCA}')
            objetos.append((obj, [f'Name={nombre}', f'GrhIndex={ICO0 + n}', f'NumRopaje={cuerpo}', 'ObjType=31', f'SkCarpinteria={carp}', f'Madera={madera}', 'Valor=0', f'MinSkill={nav}', f'MinHIT={x}',
                                  f'MaxHIT={x}', f'MINDEF={x}', f'MAXDEF={x}', 'Subastable=1', 'Crucial=1', 'NoSeCae=1'])); cuerpo += 1; obj += 1
    tira.save(f'{W.ED}/Graficos/{ARCH_ICO}.bmp')
    out = [INICIO]; mc, bc = MONT0, BARC0
    for prod, (k, nombre, precio, texto) in enumerate(SKINS + [(k, suyo[k][0], p, t) for k, p, t in TAMBIEN] + PREMIUM, PROD0):
        if k == PREMIUM[0][0]:
            mc, bc = PMONT0, PBARC0
        out += [f'[PRODUCTO{prod}]', f'Nombre={nombre}', f'Tipo={"Montura" if k in P.MONTURAS else "Barca"}', f'Precio={precio}', f'Icono={ico[k]}']
        if k in suyo:
            out += [f'Cuerpo={suyo[k][1]}'] + ([f'CuerpoBajo={suyo[k][1] + 1}'] if k in P.MONTURAS else [])
        elif k in P.MONTURAS:
            for bajo in (False, True):
                poner(mc + bajo, *montura(k, bajo), nombre + (' (Bajos)' if bajo else ''))
            out += [f'Cuerpo={mc}', f'CuerpoBajo={mc + 1}']; mc += 2
        else:
            poner(bc, barca(k), None, nombre); out.append(f'Cuerpo={bc}'); bc += 1
        out += [f'Descripcion={texto}', *(['Hasta=2026-12-30'] if k in SIN_VENTA else []), '']
    # P-335
    n_ico = next(ar); tira = Image.new('RGBA', (32 * len(SKINS2), 32)); cuerpo, obj, mc = CUERPO1, OBJ1, MONT1; ico2 = Image.new('RGB', (32 * len(NUEVAS), 32))
    for n, (k, nombre, precio, texto) in enumerate(SKINS2):
        prod += 1; tira.alpha_composite(icono(k), (n * 32, 0)); ico[k] = next(g); lineas.append(f'{ico[k]}={n_ico},{n * 32},0,32,32,0 ; {nombre} (ícono)')
        for bajo in (False, True):
            poner(mc + bajo, *montura(k, bajo), nombre + (' (Bajos)' if bajo else ''))
        out += [f'[PRODUCTO{prod}]', f'Nombre={nombre}', 'Tipo=Montura', f'Precio={precio}', f'Icono={ico[k]}', f'Cuerpo={mc}', f'CuerpoBajo={mc + 1}', f'Descripcion={texto}', '']; mc += 2
    W.guardar(tira, n_ico)
    for n, (k, (nombre, quienes, nivel, skill, golpe, defensa, precio)) in enumerate(NUEVAS.items()):
        grh = int(D.OBJ[1351]['GRHINDEX']) if k == 'unicornio' else ICO1 + n
        if k != 'unicornio':
            im = EM.clasico(W.a_rgb(icono(k))[0], grh, **EM.FUERTE); ico2.paste(im, (n * 32, 0)); m = np.array(im); m = m[m.any(2)].mean(0).astype(int)
            ico_l.append(f'{grh}={ARCH_ICO1},{n * 32},0,32,32,{m[0] + m[1] * 256 + m[2] * 65536} ; {nombre} (ícono) {MARCA}')
        for quien, raza, bajo, viejo in quienes:
            nom = f'{nombre} ({quien})'; v = ','.join(map(str, Q.a.CUERPOS[viejo][:6])); viejos.append(f'{cuerpo}={v} ; {nom} {MARCA}')
            poner(cuerpo, *(unicornio()[0], None, nom, unicornio()[1]) if k == 'unicornio' else (*montura(k, bajo), nom))
            objetos.append((obj, [f'Name={nom}', f'GrhIndex={grh}', f'NumRopaje={cuerpo}', 'ObjType=44', f'Valor={precio}', f'MinSkill={skill}', f'MinELV={nivel}', f'MinHIT={golpe}', f'MaxHIT={golpe}',
                                  f'MINDEF={defensa[0]}', f'MAXDEF={defensa[1]}', *(['ResistenciaMagica=10'] if k == 'unicornio' else []), 'NoSeCae=1', 'Crucial=1', f'RazaTipo={raza}'])); cuerpo += 1; obj += 1
    ico2.save(f'{W.ED}/Graficos/{ARCH_ICO1}.bmp')
    p = os.path.join(W.DATOS, 'Tienda.dat'); s = open(p, encoding='cp1252', newline='').read().split(INICIO)[0].rstrip('\n') + '\n'
    assert W.ultimo(s) < PROD0
    s = re.sub(r'(?m)^NumProductos=\d+', f'NumProductos={prod}', s + '\n' + '\n'.join(out).rstrip('\n') + '\n'); open(p, 'w', encoding='cp1252', newline='').write(s)
    cab = ['; Las monturas y barcas que dibujamos nosotros (D-633): las escribe server-rs/tools/graficos_nuevos/monturas.py. No se editan a mano.',
           '; Las que se consiguen jugando (cuerpos 624 a 637) el .exe viejo las ve como en cuerpos-nuevos.txt. El formato está en server-rs/crates/ao-recursos/src/aspectos.rs.']
    open(f'{W.ED}/{LISTA}', 'w', encoding='cp1252', newline='').write('\r\n'.join(cab + lineas + puestos) + '\r\n')
    reescribir('graficos-nuevos.txt', ico_l); reescribir('cuerpos-nuevos.txt', viejos); datos(objetos); print(len(lineas), 'gráficos;', len(puestos), 'cuerpos; objetos hasta', obj - 1, '; productos hasta', prod)


def datos(objetos):
    """Los objetos en obj.dat, las monturas que se venden en el establo (NPC147) y las barcas en la carpintería. Lo que deja un jefe se escribe a mano en NPCs.dat."""
    p = os.path.join(W.DATOS, 'obj.dat'); b = open(p, 'rb').read(); assert b[:2] == b'\xff\xfe'; t = b[2:].decode('utf-16-le')
    for n, ls in objetos:       # cada uno en su lugar, sin tocar lo que haya entre medio
        b = '\r\n'.join([f'[OBJ{n}]', *ls]) + '\r\n'; t, k = re.subn(r'(?m)^\[OBJ%d\]\r\n(?:[^\r\n]+\r\n)*' % n, lambda _: b, t); t = t if k else t.rstrip('\r\n') + '\r\n\r\n' + b
    ultimo = max(int(x) for x in re.findall(r'(?m)^\[OBJ(\d+)\]', t))
    t, k = re.subn(r'(?im)^(NumOBJs)=\d+', r'\g<1>=%d' % max(ultimo, objetos[-1][0]), t); assert k == 1; open(p, 'wb').write(b'\xff\xfe' + t.encode('utf-16-le'))
    nombre = {n: ls[0].removeprefix('Name=') for n, ls in objetos}; monturas = [n for n, ls in objetos if 'ObjType=44' in ls and 'Valor=0' not in ls]; barcas = [n for n, ls in objetos if 'ObjType=31' in ls]
    p = os.path.join(W.DATOS, 'NPCs.dat'); q = open(p, 'rb').read().decode('cp1252'); m = re.search(r'(?m)^\[NPC147\]\n(?:(?!\[).*\n)*', q); s = m.group(0)
    items = [x for x in re.findall(r"(?m)^(?:'(.*)\n)?Obj\d+=(\d+)-(\d+)\n", s) if int(x[1]) not in nombre] + [(nombre[n], str(n), '100') for n in monturas]
    ini, fin = re.search(r'(?m)^NROITEMS=\d+\n', s), max(x.end() for x in re.finditer(r'(?m)^Obj\d+=.*\n', s))
    s = s[:ini.start()] + f'NROITEMS={len(items)}\n' + ''.join((f"'{c}\n" if c else '') + f'Obj{i}={o}-{a}\n' for i, (c, o, a) in enumerate(items, 1)) + s[fin:]; open(p, 'wb').write((q[:m.start()] + s + q[m.end():]).encode('cp1252'))
    p = os.path.join(W.DATOS, 'ObjCarpintero.dat'); q = open(p, 'rb').read().decode('cp1252'); fl = '\r\n' if '\r\n' in q else '\n'
    for n in barcas:
        q = re.sub(r"(?m)^\[Obj\d+\][^\n]*\n(?:'.*\n)?Index=%d\r?(?:\n|\Z)(?:\r?\n)*" % n, '', q)
    k = max(int(x) for x in re.findall(r'(?mi)^\[Obj(\d+)\]', q)); q = q.rstrip('\r\n') + fl + ''.join(f"{fl}[Obj{k + i}] ' {nombre[n]}{fl}Index={n}{fl}" for i, n in enumerate(barcas, 1))
    q, c = re.subn(r'(?mi)^(NumObjs)=\d+', r'\g<1>=%d' % (k + len(barcas)), q); assert c == 1; open(p, 'wb').write(q.encode('cp1252'))


def doblada(q, cadera):
    """Lo mismo que `ao-client/src/montado.rs`: cuánto se corre hacia adelante cada fila de la pierna."""
    muslo = cadera * 2 // 5 + 1; return q + 1 if q < muslo else muslo - (q - muslo) // 4


def montado(animal, d, silla, ropa, cabeza=20):
    """El animal con un personaje arriba, como lo dibuja el cliente: (dibujo, columna del medio)."""
    b = np.array(Q.cuerpo(ropa, d, 0)); h, w = b.shape[:2]; hy = Q.a.CUERPOS[ropa][5]; cad = 11 if hy > -34 else 17; W2, H2 = 200, 170; o = Image.new('RGBA', (W2, H2)); sube = silla[d] - cad; x0, y0 = (W2 - w) // 2, H2 - h - sube; hip = h - cad
    pon = lambda im: o.alpha_composite(im, ((W2 - im.width) // 2, H2 - im.height)); fila = lambda a, n, dx=0: o.alpha_composite(Image.fromarray(b[a:n].copy(), 'RGBA'), (x0 + dx, y0 + a)) if n > a else None
    if d != 2:
        pon(animal)
    if d in (0, 2):
        fila(0, min(h, hip + (6 if d == 2 else 3)))
    else:
        fila(0, hip)
        for q in range(cad):
            fila(hip + q, hip + q + 1, doblada(q, cad) * (1 if d == 1 else -1))
    c = Q.cabeza(cabeza, d); o.alpha_composite(c, ((W2 - c.width) // 2, H2 + hy - sube - c.height))
    if d == 2:
        pon(animal)
    return o


def ver(sal, que='altos', z=2, cuales=''):
    ks = cuales.split(',') if cuales else list(P.BARCAS) if que == 'barcas' else list(P.MONTURAS); poses = [(2, 0), (2, 2), (2, 5), (1, 0), (1, 2), (1, 5), (0, 0), (0, 2), (0, 5), (3, 3)]; z = int(z); w, h = 126, 124
    o = Image.new('RGBA', (w * len(poses), h * (len(ks) + (que != 'barcas'))), (74, 84, 74, 255)); t = ImageDraw.Draw(o); ropas = [b for b in map(Q.ropaje, (519, 1643, 497, 195, 357, 466, 240, 1646)) if b < len(Q.a.CUERPOS) and (Q.a.CUERPOS[b][5] > -34) == (que == 'bajos')]
    for n, k in enumerate(ks + ([] if que == 'barcas' else ['416'])):
        if k == '416':
            b = 415 if que == 'bajos' else 416; fr, silla = [[Q.cuerpo(b, d, j) for j in range(6)] for d in range(4)], None
        else:
            fr, silla = (barca(k), None) if que == 'barcas' else montura(k, que == 'bajos')
        for m, (d, j) in enumerate(poses):
            f = fr[d][j % len(fr[d])]; x, y = m * w, (n + 1) * h - 2
            if silla:
                f = montado(f, d, silla, ropas[n % len(ropas)])
            o.alpha_composite(f.crop(((f.width - w) // 2, max(0, f.height - h + 2), (f.width + w) // 2, f.height)), (x, y - min(f.height, h - 2)))
            if k == '416':
                c = Q.cabeza(20, d); o.alpha_composite(c, (x + (w - c.width) // 2, y + Q.a.CUERPOS[b][5] - c.height))
        t.text((2, n * h + 2), f'{k} {silla or ""}', fill='yellow')
    o.resize((o.width * z, o.height * z), 0).save(sal); print(o.size)


if __name__ == '__main__':
    if ARGS[:1] == ['ver']:
        ver(*ARGS[1:])
    else:
        main()
