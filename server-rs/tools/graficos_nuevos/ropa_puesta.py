"""P-265 (D-599): cada ropa se ve puesta como dice su nombre y su ícono, y no hay dos con el mismo cuerpo.

Las ropas que se sumaron para que hubiera una cada pocos niveles usaban el cuerpo de otra: el Ropaje del Merodeador era el de los
Pantalones Arabicos, cinco armaduras de cuero eran la misma. Acá cada una recibe un cuerpo del cliente original que nadie usaba, con el ícono
original de ese mismo cuerpo. Donde el cliente tiene el cuerpo para una sola altura, la otra sale de ahí (`otra_altura.py`). Sólo cuatro se
dibujaron (`ropa_puesta_pl.py`): el Manto del Bosque Ancestral, la Coraza de Escamas de Sierpe y (P-280) la Túnica del Archimago y el Cuero de
Basilisco.

    python3 ropa_puesta.py --datos       escribe NumRopaje y GrhIndex en datos-editados/Dat/obj.dat
    python3 alinear_cuerpos.py --aplicar endereza los cuerpos que ahora se visten y no caminaban derecho
    python3 ropa_puesta.py --cuerpos     escribe los cuerpos y los íconos nuevos en cliente-editado/
    python3 ropa_puesta.py --muestra F   antes y después de cada una
    python3 ropa_puesta.py --revisar     falla si dos ropas distintas que se consiguen se ven iguales

En ese orden; se puede volver a correr todo. No quedan libres para ropa los cuerpos desnudos, los de piel de orco (248, 249) ni los que se
confunden con el uniforme de una facción (78, 119, 127, 131, 259, 306, 319, 325, 408): 119, 131 y 319 los llevan ahora esos uniformes.

Una misma prenda se ve igual en altos y en bajos: los uniformes de facción y los conjuntos nuevos usaban un dibujo para cada altura.
"""
import json
import os
import re
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path[:0] = [AQUI, os.path.join(AQUI, '..')]
ARGS, sys.argv = sys.argv[1:], sys.argv[:1]
import numpy as np          # noqa: E402
from PIL import Image, ImageDraw  # noqa: E402

import alinear_cuerpos as AC  # noqa: E402
import aoidx as a           # noqa: E402
import emparejar as E       # noqa: E402
import guia_datos as D      # noqa: E402
import otra_altura as OA    # noqa: E402
import rediseno as R        # noqa: E402

MARCA = '(P-265)'
TABLA = os.path.join(AQUI, 'ropa_puesta.json')
OBJ = os.path.join(R.ED, '..', 'datos-editados', 'Dat', 'obj.dat')
NPC = os.path.join(R.ED, '..', 'datos-editados', 'Dat', 'NPCs.dat')
CUERPO0, ARCH_ICO, GRH0 = 557, 19999, 32733
# El número de un ícono es `Integer` del VB6 en `obj.dat` y en los paquetes: hasta acá.
TOPE = 32767
# Los cuadros y las animaciones de caminar sólo los lee el cliente nuevo, de `cuerpos-cliente.txt`. `aspectos.txt` usa del 40000 en adelante.
CLIENTE, CUADROS0, ARCHIVO0 = 'cuerpos-cliente.txt', 50000, 50000
# Lo que se dibujó con PixelLab no sale de ningún cuerpo del juego: el `.exe` viejo ve este.
PARECIDO = {'manto': 256, 'sierpe': 45, 'archimago': 280, 'basilisco': 244}
# (altos, bajos, cuerpo de los altos, cuerpo de los bajos, ícono)
#   cuerpo: un número, None = el de la otra altura, 'nombre' = dibujado
#   ícono: un número, None = el que tiene, 'cuerpo' = se arma con el dibujo puesto
ROPA = [
    # guerreros y demás clases de armadura pesada
    (1617, 1618, 162, None, 877),            # Cota de Mallas Reforzada
    (1619, 1620, 288, None, 30765),          # Cota de Escamas
    (1621, 1622, 82, 36, 31497),             # Coraza de Hierro
    (1623, 1624, 235, 236, 30977),           # Placas Pavonada
    (1625, 1626, 161, None, 876),            # Placas Templada
    (1627, 1628, 256, None, 'cuerpo'),       # Placas de la Guardia
    (1699, 1700, None, 239, 921),            # Placas Consagrada
    (1701, 1702, 265, None, 'cuerpo'),       # Placas Consagrada +1
    (390, 392, 355, None, None),             # Placas Completa +1
    (391, 393, 354, None, None),             # Placas Completa +2
    # asesinos y ladrones
    (998, 1761, 281, 552, 17509),            # Cuero Endurecido
    (1629, 1630, 301, 283, 30818),           # Cuero Reforzado
    (1631, 1632, 344, None, 'cuerpo'),       # Ropaje del Merodeador
    (1633, 1634, 294, 290, 'cuerpo'),        # Ropaje del Acechador
    (1603, 2045, 293, 289, 30605),           # Cuero Tachonado
    (1695, 1696, 'sierpe', None, 'cuerpo'),  # Coraza de Escamas de Sierpe
    (1635, 1636, 225, 224, 31030),           # Armadura de Sombras
    (237, 369, 48, None, None),              # Armadura de Asesino
    (1697, 1698, 287, None, 18379),          # Escamas de Wyvern
    (1139, 1908, 'basilisco', None, 'cuerpo'),    # Cuero de Basilisco
    # magos y clérigos
    (238, 2038, 49, None, 656),              # Túnica de Aprendiz
    (1615, 1616, 170, None, 'cuerpo'),       # Túnica de Novicio
    (239, 1762, 50, None, 'cuerpo'),         # Túnica Ceremonial
    (45, 1763, 35, None, 544),               # Túnica Infernal
    (1637, 1638, 261, None, 1008),           # Túnica del Peregrino
    (1639, 1640, 321, None, 'cuerpo'),       # Túnica de Seda Lunar
    (1641, 1642, 163, None, 894),            # Túnica del Erudito
    (1703, 1704, 341, None, 'cuerpo'),       # Túnica de Hechicero
    (1643, 1644, None, 323, 5340),           # Túnica del Sabio
    (1091, 1907, 269, None, 1011),           # Túnica del Velo Arcano
    (1090, 1092, None, 305, 19446),          # Túnica de Absorción Mágica
    (1231, 2046, 342, None, 'cuerpo'),       # Túnica de Clérigo
    (1705, 1706, 'archimago', None, 'cuerpo'),    # Túnica del Archimago
    # druidas
    (1707, 1708, None, 303, 'cuerpo'),       # Manto del Bosque
    (1709, 1710, 'manto', None, 'cuerpo'),   # Manto del Bosque Ancestral
    # conjuntos: los bajos llevan lo mismo que los altos
    (1767, 1768, 512, None, None), (1769, 1770, 514, None, None),                                    # Glacial
    (1776, 1777, 516, None, 'cuerpo'),                                                               # Silvestre
    (1788, 1789, 141, 67, 'cuerpo'), (1790, 1791, None, 525, 'cuerpo'), (1792, 1793, 526, None, 'cuerpo'),    # Volcánico
    (1799, 1800, 528, None, None), (1801, 1802, None, 347, 'cuerpo'), (1803, 1804, 532, None, 'cuerpo'),      # Celestial
    (1812, 1813, 534, None, 'cuerpo'), (1814, 1815, 536, None, 'cuerpo'),                            # Abisal
    (1980, 1981, 538, None, 'cuerpo'),                                                               # Cota Astral
    # facción: los bajos llevan la misma que los altos, y el ícono es el de lo que se ve
    # Caos de 1ª: guerreros, mercenario, túnicas, mago
    (1504, 1505, 77, None, None), (1512, 1513, 77, None, None), (1514, 1515, 77, None, None), (1516, 1517, 77, None, None),
    (1518, 1519, 134, None, 800),
    (1500, 1501, 119, None, 'cuerpo'), (1508, 1509, 119, None, 'cuerpo'), (1510, 1511, 119, None, 'cuerpo'), (1520, 1521, 119, None, 'cuerpo'),
    (1502, 1503, 129, None, 795),
    # Caos de 2ª
    (1526, 1527, 319, None, 5336), (1534, 1535, 319, None, 5336), (1536, 1537, 319, None, 5336), (1538, 1539, 319, None, 5336),
    (1540, 1541, 155, None, 869),
    (1522, 1523, 322, None, 5339), (1530, 1531, 322, None, 5339), (1532, 1533, 322, None, 5339), (1542, 1543, 322, None, 5339),
    (1524, 1525, 165, None, 'cuerpo'),
    # Imperial de 1ª
    (1548, 1549, 64, None, 'cuerpo'), (1556, 1557, 64, None, 'cuerpo'), (1558, 1559, 64, None, 'cuerpo'), (1560, 1561, 64, None, 'cuerpo'),
    (1562, 1563, 131, None, 'cuerpo'),
    (1544, 1545, 92, None, 759), (1552, 1553, 92, None, 759), (1554, 1555, 92, None, 759), (1564, 1565, 92, None, 759),
    (1546, 1547, 128, None, 794),
    # Imperial de 2ª
    (1570, 1571, 169, None, 'cuerpo'), (1578, 1579, 169, None, 'cuerpo'), (1580, 1581, 169, None, 'cuerpo'), (1582, 1583, 169, None, 'cuerpo'),
    (1584, 1585, 169, None, 'cuerpo'),
    (1566, 1567, 164, None, 893), (1574, 1575, 164, None, 893), (1576, 1577, 164, None, 893), (1586, 1587, 164, None, 893),
    (1568, 1569, 407, None, 29306),
    # Milicia
    (1588, 1589, 420, 421, None), (1590, 1591, None, 218, 31200), (1597, 1598, 217, None, 31201), (1592, 1593, None, 216, 31202),
    # asesinos de facción: el cuerpo 48 con los colores de cada una (`FACCION`), y cada uno con su ícono dibujado (P-73: sin recoloreos)
    (1550, 1551, 483, None, 32719), (1572, 1573, 485, None, 32720), (1506, 1507, 487, None, 32721),
    (1528, 1529, 489, None, 32722), (1599, 1600, 491, None, 32723), (1601, 1602, 493, None, 32724),
    (514, None, 125, None, 790),             # Vestido de Bruja (Drow): el ícono era un gorro de Navidad
    (1097, None, 251, None, None), (1099, None, 252, None, None),    # Vestimentas Tribales: estaban cruzadas con su ícono
]
# Los guardias llevan el uniforme de los jugadores de su clase.
NPCS = {13: 319, 188: 319, 189: 319, 190: 319, 110: 322, 191: 322, 192: 322}


# Se sumaron después: van al final para que los números de los demás no cambien.
AL_FINAL = [('basilisco', True), ('archimago', False)]


def nuevos():
    """[(de qué cuerpo sale, si es para bajos)]: en este orden se numeran desde CUERPO0."""
    r = []
    for al, ba, c_al, c_ba, _ in ROPA:
        for p in ([(c_al, False)] if isinstance(c_al, str) else []) + ([(c_al, True)] if c_ba is None and ba else []) + ([(c_ba, False)] if c_al is None else []):
            if p not in r + AL_FINAL:
                r.append(p)
    return r + AL_FINAL


NUEVOS = {p: CUERPO0 + k for k, p in enumerate(nuevos())}
PIE = 22                    # de la fila de PixelLab (lienzo de 80) a la de la celda del juego
CUELLO = {'manto': dict(north=26, east=26, south=26, west=26), 'sierpe': dict(north=25, east=26, south=26, west=26)}
ICONOS = {}                 # cuerpo -> su ícono armado
for _, _, _c, _b, _g in sorted(ROPA, key=lambda x: x[2] == 'basilisco'):     # el último ícono en sumarse, al final
    if _g == 'cuerpo':
        ICONOS.setdefault(_c or _b, GRH0 + len(ICONOS))


def destino():
    """objeto -> (cuerpo, ícono o None)"""
    r = {}
    for al, ba, c_al, c_ba, g in ROPA:
        g = ICONOS[c_al or c_ba] if g == 'cuerpo' else g
        r[al] = (NUEVOS[(c_ba, False)] if c_al is None else NUEVOS[(c_al, False)] if isinstance(c_al, str) else c_al, g)
        if ba:
            r[ba] = (NUEVOS[(c_al, True)] if c_ba is None else c_ba, g if g is not None else D.g(al, 'GRHINDEX'))
    return r


def puesta(i):
    m = re.search(r'\d+', str(D.OBJ[i].get('NUMROPAJE', ''))) if D.ranura(i) == 'Cuerpo' else None
    return destino()[i][0] if i in destino() else int(m[0]) if m else 0


def datos():
    t = open(OBJ, encoding='utf-16', newline='').read()
    n = 0
    for i, (cuerpo, g) in destino().items():
        m = re.search(rf'(?mi)^\[OBJ{i}\][^\n]*\n.*?(?=^\[|\Z)', t, re.S | re.M)
        s = v = m[0]
        for k, x in (('NumRopaje', cuerpo), ('GrhIndex', g)):
            if x is not None:
                s, c = re.subn(rf'(?mi)^({k}[ \t]*=)[^\r\n]*', rf'\g<1>{x}', s)
                assert c == 1, (i, k, c)
        n += s != v
        t = t.replace(v, s, 1)
    open(OBJ, 'wb').write(b'\xff\xfe' + t.encode('utf-16-le'))
    print(n, 'objetos cambiados de', len(destino()))
    t = open(NPC, encoding='cp1252', newline='').read()
    for i, cuerpo in NPCS.items():
        t, c = re.subn(rf'(?mis)(^\[NPC{i}\][^\n]*\n(?:(?!^\[).)*?^Body[ \t]*=)[^\r\n]*', rf'\g<1>{cuerpo}', t, count=1)
        assert c == 1, i
    open(NPC, 'w', encoding='cp1252', newline='').write(t)


# ------------------------------------------------------------------ los cuerpos
# En estas hojas las filas de costado están corridas: el cuadro pierde los pies y arrastra una raya de la figura de arriba.
# Además tienen los pies en la última fila, y los demás cuerpos unas filas más arriba: la cabeza quedaba despegada. Se suben estas.
SUBE = {36: 2, 82: 3, 67: 2, 141: 3}
CORRIDOS = tuple(SUBE)
# Piezas sueltas de los cuadros vecinos: hasta cuántos píxeles se borran (de costumbre, 4).
MOTAS = {165: 8, 305: 12, **dict.fromkeys((334, 394, 392, 395, 120, 400, 142, 101, 399, 398), 32)}
# Vestidos y trajes con restos casi negros pegados al borde.
BORDE = (391, 389, 388, 386, 399, 398)
# Cuerpos que no son de `ROPA` y sólo se limpian.
LIMPIAR = tuple(sorted({*BORDE, *MOTAS} - {165, 305}))


def pie(im):
    return im.getbbox()[3]


def reponer(b, d):
    """Los cuadros de costado de un cuerpo de `CORRIDOS`, enteros y con los pies a la altura de los de frente."""
    fr = a.grh_frames(a.CUERPOS[b][2])
    abajo = max(pie(a.frame_img(g)) for g in fr)
    r = []
    for g in a.grh_frames(a.CUERPOS[b][d]):
        q = a.G[g]
        x = a.bmp(q['archivo'])[q['y'] + 1:q['y'] + q['h'] + 1, q['x']:q['x'] + q['w']]
        im = Image.new('RGBA', (q['w'], q['h']))
        im.paste(Image.fromarray(x.copy(), 'RGBA'), (0, abajo - q['h']))
        r.append(im)
    return r


def sin_motas(im, chica=4, lejos=3):
    """Sin los puntitos sueltos que quedaron de los cuadros vecinos."""
    x = np.array(im)
    m = x[..., 3] > 0
    ps = AC.piezas(m)
    if len(ps) < 2:
        return im
    g = np.array(ps[0])
    for q in ps[1:]:
        if len(q) <= chica and min(np.abs(g - np.array(t)).max(1).min() for t in q) >= lejos:
            for y, k in q:
                x[y, k] = 0
    return Image.fromarray(x, 'RGBA')


def subir(im, n):
    """El dibujo `n` píxeles más arriba: el cliente apoya los cuadros por abajo."""
    q = Image.new('RGBA', (im.width, im.height + n))
    q.paste(im, (0, 0))
    y = min(n, q.getbbox()[1])
    return q.crop((0, y, q.width, q.height))


def correr(fila, cab):
    """Los cuadros con el torso siempre en el mismo lugar, como los deja `alinear_cuerpos.corregir`."""
    fr = [AC.lienzo(x) for x in fila]
    y0 = max(int(np.nonzero((fr[0][..., 3] > 0).any(1))[0].min()), AC.CY + cab[1] - 4)
    dx = [AC.corrido(fr[0], f, y0, y0 + 20) for f in fr]
    m = max(map(abs, dx))
    r = []
    for x, v in zip(fila, dx):
        q = Image.new('RGBA', (x.width + 2 * m, x.height))
        q.paste(x, (m + v, 0))
        r.append(q)
    return r


def derecho(fila, cab, tope):
    """`correr`, si el torso se va más de `tope`: al cambiar de altura a veces queda en el límite."""
    n = correr(fila, cab)
    return n if n[0].width - fila[0].width >= 2 * (tope - 1) else fila


def huecos(vacio, hasta):
    """Los agujeros encerrados (de 4 vecinos) de hasta `hasta` píxeles."""
    visto = ~np.pad(vacio, 1, constant_values=True)
    for y0, k0 in np.argwhere(~visto):
        if visto[y0, k0]:
            continue
        q, visto[y0, k0] = [(int(y0), int(k0))], True
        for y, k in q:
            for v, w in ((y + 1, k), (y - 1, k), (y, k + 1), (y, k - 1)):
                if 0 <= v < visto.shape[0] and 0 <= w < visto.shape[1] and not visto[v, w]:
                    visto[v, w] = True
                    q.append((v, w))
        if len(q) <= hasta:
            yield [(y - 1, k - 1) for y, k in q]


def tapar(x, hasta, color=None):
    """Rellena los agujeros encerrados de hasta `hasta` píxeles: con `color` o con el de los vecinos."""
    for q in list(huecos(x[..., 3] == 0, hasta)):
        cerca = {(y + v, k + w) for y, k in q for v in (-1, 0, 1) for w in (-1, 0, 1)} - set(map(tuple, q))
        c = color or np.median([x[y, k, :3] for y, k in cerca if x[y, k, 3]], axis=0).astype(int)
        for y, k in q:
            x[y, k] = (*c, 255)


def sin_borde(x):
    """Saca de afuera hacia adentro los píxeles casi negros."""
    while True:
        m = np.pad(x[..., 3] > 0, 1)
        fuera = ~(m[:-2, 1:-1] & m[2:, 1:-1] & m[1:-1, :-2] & m[1:-1, 2:])
        c = (x[..., 3] > 0) & (x[..., :3].max(-1) <= 9) & fuera
        if not c.any():
            return
        x[c] = 0


def teñir(x, cual, oscuro, claro, de=0, hasta=255):
    """Los píxeles de `cual` pasan a la escala de `oscuro` a `claro`, con la luz que tenían entre `de` y `hasta`."""
    luz = np.clip((x[..., :3] @ E.LUM - de) / (hasta - de), 0, 1)[..., None]
    x[..., :3][cual] = (np.array(oscuro) + (np.array(claro) - np.array(oscuro)) * luz)[cual].round()


def canales(x):
    return (x[..., k].astype(int) for k in range(3))


def retoque(b, d, j, x):
    """Los arreglos a mano de un cuadro: cuerpo, dirección (N, E, S, O) y número de cuadro desde 1."""
    r, g, z = canales(x)
    v = x[..., 3] > 0
    if b in BORDE:
        sin_borde(x)
    if b == 288:                                     # motas pegadas al pie y a la espalda
        for y, k in {(2, 1): ((39, 19), (39, 20)), (2, 6): ((39, 1), (39, 2)), (0, 2): ((33, 24), (34, 24)), (0, 4): ((33, 22), (34, 22))}.get((d, j), ()):
            x[y, k] = 0
    elif b == 265:                                   # neutral: sin el ruedo rojo
        c = v & (r > 90) & (g < 40) & (z < 40)
        teñir(x, c, (60, 60, 64), (150, 150, 156), 0, 90)
        x[v & (z > 100) & (r < 60) & (g < 60)] = 0
    elif b == 77:
        tapar(x, 3, (12, 12, 12))
        x[38:][v[38:] & (x[38:, :, :3].min(-1) > 200)] = 0
    elif b == 50:
        tapar(x, 4)
    elif b == 303:                                   # la pollera salmón, verde musgo
        c = v & (r - g > 25) & (r > 75) & (z > 30) & (r < 200) & (np.arange(x.shape[0])[:, None] > 20)
        teñir(x, c, (26, 40, 20), (104, 142, 74), 20, 130)
    elif b == 321:                                   # la esclavina azul, plateada; la cruz, una luna
        oro = v & (r > z + 20) & (g > z) & (np.arange(x.shape[0])[:, None] < 27)
        c = v & (z > r + 30) & (z > g + 20)
        teñir(x, c, (92, 112, 168), (214, 226, 246), 0, 120)
        if oro.sum() > 6 and d != 2:
            ys, xs = np.nonzero(oro)
            for _ in range(8):
                falta = np.argwhere(oro)
                if not len(falta):
                    break
                for y, k in falta:
                    cerca = [(y + e, k + f) for e in (-1, 0, 1) for f in (-1, 0, 1) if 0 <= y + e < x.shape[0] and 0 <= k + f < x.shape[1]]
                    cerca = [q for q in cerca if v[q] and not oro[q]]
                    if len(cerca) >= 2:
                        x[y, k, :3] = np.median([x[q][:3] for q in cerca], axis=0)
                        oro[y, k] = False
            if d == 0:
                cy, cx = (ys.min() + ys.max()) / 2, (xs.min() + xs.max()) / 2
                yy, xx = np.mgrid[:x.shape[0], :x.shape[1]]
                luna = v & ((yy - cy) ** 2 + (xx - cx) ** 2 <= 20) & ((yy - cy) ** 2 + (xx - cx - 2.4) ** 2 > 14)
                sombra = v & ((yy - cy - 1) ** 2 + (xx - cx + .6) ** 2 <= 20) & ((yy - cy - 1) ** 2 + (xx - cx - 1.8) ** 2 > 14) & ~luna
                x[..., :3][sombra] = (70, 84, 132)
                x[..., :3][luna] = (250, 250, 236)
    elif b == 347:                                   # la capa azul con cruz era de la Armada: dorada
        c = v & (z > r + 12) & (z > g + 8)
        teñir(x, c & (r < 120), (96, 62, 14), (236, 190, 76), 0, 60)
        x[..., :3][c & (r >= 120)] = (255, 250, 222)
    elif b == 322 and d == 2 and j in (3, 6):        # rayas del cuadro de al lado
        for q in AC.piezas(v)[1:]:
            if any(k in (0, x.shape[1] - 1) for _, k in q):
                for y, k in q:
                    x[y, k] = 0
    elif b == 322 and d == 0 and j in (2, 3, 5, 6):  # púas y borde de la capa que faltan de un lado: el espejo del otro
        xs = np.nonzero(v[14:].any(0))[0]
        eje = xs.min() + xs.max()
        for y in range(x.shape[0]):
            for k in range(x.shape[1]):
                e = eje - k
                if not v[y, k] and 0 <= e < x.shape[1] and v[y, e] and y < 14:
                    x[y, k] = x[y, e]
    elif b == 82 and (d, j) in ((1, 4), (3, 2)):     # raya negra detrás de la pierna
        x[slice(34, 39) if d == 1 else slice(33, 38), 5 if d == 1 else 19] = 0


# Asesinos de facción: (tela oscura, tela clara, adorno, faja). La misma tabla para todos los cuadros.
FACCION = {483: ((14, 20, 48), (84, 108, 176), (214, 218, 228), (40, 60, 132)),
           485: ((22, 34, 92), (110, 144, 232), (240, 196, 72), (26, 30, 70)),
           487: ((18, 14, 18), (86, 76, 82), (206, 28, 30), (150, 16, 22)),
           489: ((44, 6, 12), (190, 44, 42), (240, 196, 72), (24, 16, 20)),
           491: ((48, 28, 16), (176, 108, 52), (236, 228, 204), (190, 92, 26)),
           493: ((92, 40, 10), (244, 146, 52), (250, 226, 130), (84, 44, 20))}


def de_faccion(x, n):
    oscuro, claro, adorno, faja = map(np.array, FACCION[n])
    r, g, z = canales(x)
    v = x[..., 3] > 0
    am, az = v & (np.minimum(r, g) > z + 40), v & ((z > r + 25) | (r > g + 50))
    teñir(x, v & ~am & ~az, oscuro, claro, 34, 100)
    teñir(x, am, adorno * .55, adorno, 90, 200)
    teñir(x, az, faja * .6, faja * 1.15, 10, 60)


def limpio(b, cue, marcar=False):
    """([cuadros N, E, S, O] de un cuerpo del cliente con todo corregido, las direcciones que cambiaron).
    `marcar`: la piel queda con alfa 128, para sacarla del ícono."""
    if b in FACCION:
        filas, _ = limpio(48, cue)
        for f in filas:
            for j, im in enumerate(f):
                x = np.array(im)
                de_faccion(x, b)
                f[j] = Image.fromarray(x, 'RGBA')
        return filas, set(range(4))
    c = cue[b]
    crudos = [[R.img(g).convert('RGBA') for g in R.cuadros(c[d])] for d in range(4)]
    mal = {} if b in CORRIDOS or b in LIMPIAR and b != 394 else AC.problemas(c, lado=4)
    filas = []
    for d in range(4):
        f = reponer(b, d) if b in CORRIDOS and d in (1, 3) else AC.corregir(c, d, mal[d][0]) if d in mal else crudos[d]
        nueva = []
        for j, im in enumerate(f, 1):
            x = np.array(im)
            if marcar:
                x[piel(x) & (x[..., 3] > 0), 3] = 128
            retoque(b, d, j, x)
            nueva.append(sin_motas(Image.fromarray(x, 'RGBA'), MOTAS.get(b, 4), 2 if b in MOTAS else 3))
        if b in CORRIDOS and (b == 67 or d in (1, 3)):
            nueva = correr(nueva, c[4:6])
        if b in SUBE or b == 420 and d == 3:
            nueva = [subir(x, SUBE.get(b, 2)) for x in nueva]
        filas.append(nueva)
    return filas, {d for d in range(4) if any(x.size != y.size or x.tobytes() != y.tobytes() for x, y in zip(crudos[d], filas[d]))}


def parejos(b, cue, marcar=False):
    """Los cuadros N, E, S, O de un cuerpo, corregidos y en celdas del mismo tamaño."""
    c = cue[b]
    r = []
    for f in limpio(b, cue, marcar)[0]:
        W, H = max(x.width for x in f), max(x.height for x in f)
        W += W % 2
        fila = []
        for x in f:
            q = Image.new('RGBA', (W, H))
            q.paste(x, ((W - x.width) // 2, H - x.height))
            fila.append(q)
        r.append(fila)
    return r, [(R.GN.get(c[d]) or a.G[c[d]]).get('speed', 1) for d in range(4)], list(c[4:6])


def otra(filas, cab, b=None):
    """La misma ropa para la otra altura."""
    achicar = cab[1] < -32
    r = []
    for d, f in enumerate(filas):
        if not achicar:
            f = [Image.fromarray(np.pad(np.array(x), ((OA.FILAS, 0), (0, 0), (0, 0)))) for x in f]
        ys = OA.filas(f, range(30, 35) if (b, d) == (239, 2) else ())    # la guarda de la espada, de un píxel
        r.append([OA.cambiar(x, ys, achicar) for x in f])
    return r, [cab[0], cab[1] + (OA.FILAS if achicar else -OA.FILAS)]


def sin_cabeza(im, cuello):
    """Saca la cabeza calva de PixelLab: el cliente dibuja la suya encima. `cuello`: primera fila de la ropa."""
    x = np.array(im)
    x[x[..., 3] < 128] = 0
    x[x[..., 3] > 0, 3] = 255
    p = piel(x) & (x[..., 3] > 0)
    p[cuello + 4:] = False
    c = np.nonzero(p[:cuello - 2].any(0))[0]
    x[:cuello, c.min() - 1:c.max() + 2] = 0
    x[:cuello - 2] = 0
    x[p & (x[..., 3] > 0)] = (40, 30, 24, 255)      # lo que asoma del cuello, en sombra
    return Image.fromarray(x, 'RGBA')


def dibujado(nombre):
    """Los cuadros de PixelLab en la celda del juego: parado y caminando (6 de frente y de espaldas, 5 de costado)."""
    if nombre not in CUELLO:    # las de P-280, por el mismo camino que las skins
        import aspectos_ropa as AR
        return [[clarear(im.crop((20, PIE, 60, PIE + 46))) for im, _ in f] for f in AR.altos(nombre, os.path.join(AQUI, 'pixellab', 'ropa'))], [1, 1, 1, 1], [0, -38]
    r, alto = [], None
    for d in ('north', 'east', 'south', 'west'):
        fila = []
        for k in ('', '_1', '_2', '_3', '_4', '_5') if d in ('north', 'south') else ('', '_1', '_2', '_4', '_5'):
            im = Image.open(os.path.join(AQUI, 'pixellab', 'ropa', nombre, f'{d}{k}.png')).convert('RGBA')
            q = Image.new('RGBA', (80, 80))
            q.alpha_composite(im, ((80 - im.width) // 2, (80 - im.height) // 2))
            y0 = q.getbbox()[1]
            alto = y0 if not k else alto
            f = np.array(clarear(sin_cabeza(q, CUELLO[nombre][d] + y0 - alto).crop((20, PIE, 60, PIE + 46))))
            if d in MENTON[nombre]:
                f[4:6, MENTON[nombre][d]] = 0
            if nombre == 'sierpe':
                panza(f)
            fila.append(Image.fromarray(f, 'RGBA'))
        r.append(fila)
    if nombre == 'manto':       # hacia el este PixelLab le dibujó otra pierna: el espejo del oeste
        r[1] = [im.transpose(Image.Transpose.FLIP_LEFT_RIGHT) for im in r[3]]
    return r, [1, 1, 1, 1], [0, -38]


# De costado, lo que queda de la cara delante del cuello (columnas de las filas 4 y 5).
MENTON = {'sierpe': dict(east=slice(22, 26), west=slice(14, 17)), 'manto': dict(east=slice(23, 26), west=slice(13, 16))}


def panza(x):
    """Las escamas claras del pecho tenían el color de la piel: parecía una campera abierta. Quedan de hueso verdoso."""
    r, g, b = canales(x)
    c = (x[..., 3] > 0) & (r > 130) & (r > b + 25) & (g > 90)
    c[:, :17] = c[:, 24:] = False       # las manos quedan como están
    c[30:] = False
    teñir(x, c, (92, 92, 56), (172, 170, 118), 110, 215)


def clarear(f):
    """El contorno negro pasa al color de la ropa, más oscuro, como en los cuerpos del juego."""
    x = np.array(f).astype(float)
    m = x[..., 3] > 0
    v = x[..., :3]
    L = v @ E.LUM
    med, n = E.media_vecinos(v, m & (L >= 40))
    c = m & (L < 40) & (n > 0)
    v[c] = v[c] * .45 + med[c] * .4
    x[..., :3] = np.clip(v * 1.12, 2, 255)
    x[~m] = 0
    return Image.fromarray(x.astype(np.uint8), 'RGBA')


def armar(cue):
    """cuerpo nuevo -> (nombre, cuadros, velocidades, cabeza)"""
    r = {}
    nom = {c: re.sub(r',', ' ', D.OBJ[i]['NAME']) for i, (c, _) in reversed(destino().items())}
    for (b, bajos), n in NUEVOS.items():
        f, v, cab = dibujado(b) if isinstance(b, str) else parejos(b, cue)
        if bajos or not isinstance(b, str):
            f, cab = otra(f, cab, b)
        f = [derecho(x, cab, 3 if d in (0, 2) else 5) for d, x in enumerate(f)]
        r[n] = (nom[n], f, v, cab)
    return r


def piel(x):
    r, g, b = (x[..., k].astype(int) for k in range(3))
    return (r > 200) & (g > 130) & (b > 80) & (r - b > 45) & (g - b > 12)


def icono(b, cue):
    """El ícono de un cuerpo como los del juego: la ropa de frente, sin manos ni cuello, a su tamaño."""
    f, _, cab = dibujado(b) if isinstance(b, str) else parejos(b, cue, True)
    if cab[1] < -32:
        f, cab = otra(f, cab, b)
    x = np.array(f[2][0])
    x[piel(x) if isinstance(b, str) else x[..., 3] == 128] = 0
    im = Image.fromarray(x, 'RGBA')
    im = im.crop(im.getbbox())
    im = im.crop((0, 0, im.width, min(im.height, 32)))
    assert im.width <= 32, (b, im.size)
    o = Image.new('RGB', (32, 32))
    o.paste(im, ((32 - im.width) // 2, (32 - im.height) // 2), im)
    n = sum(b.encode()) if isinstance(b, str) else b
    r = E.clasico(o, n, **E.ROPA_SUAVE)
    # Los de uno o dos colores: con luz de arriba a la izquierda, como los clásicos, la que haga falta.
    y, k = np.mgrid[:32, :32] / 32
    for claro, luz in ((1, .5), (1, .7), (1, .9), (1, 1.1), (.8, 1.), (.65, 1.)):
        if E.colores(r) >= E.TONOS:
            break
        c = 255 * (np.array(o) / 255) ** claro * (1 + luz * (.44 - .68 * y - .32 * k))[..., None]
        c = np.clip(c, 0, 255).astype(np.uint8)
        r = E.clasico(Image.fromarray(c), n, **{**E.ROPA_SUAVE, 'suave': 1.7, 'contraste': 54.})
    return r


def reescribir(nombre, nuevas):
    mios = {l.split('=')[0].strip() for l in nuevas}
    quedan = [l for l in R.leer_lineas(nombre) if MARCA not in l and l.split('=')[0].strip() not in mios]
    open(os.path.join(R.ED, nombre), 'wb').write(('\r\n'.join(quedan + nuevas) + '\r\n').encode('cp1252'))


def cuerpos():
    """`ropa_puesta.json` guarda cómo era cada cuerpo del cliente antes de corregirlo: así se puede volver a correr."""
    cue = AC.cuerpos()
    de_antes = {int(b): v for b, v in json.load(open(TABLA, encoding='utf-8')).items()} if os.path.exists(TABLA) else {}
    cue.update({b: list(v) for b, v in de_antes.items()})
    libres = iter(range(CUADROS0, 65536))
    g_l, c_l, viejo_l = [], [], []
    de_donde = {n: PARECIDO.get(b, b) for (b, _), n in NUEVOS.items()}
    for k, (n, (nom, filas, vel, cab)) in enumerate(armar(cue).items()):
        W, H = max(f[0].width for f in filas), max(f[0].height for f in filas)
        hoja = Image.new('RGBA', (W * max(map(len, filas)), H * 4))
        ani = []
        for d, fila in enumerate(filas):
            ids = []
            for j, im in enumerate(fila):
                hoja.paste(im, (j * W, d * H))
                g = next(libres)
                ids.append(g)
                g_l.append(f'{g}={ARCHIVO0 + k},{j * W},{d * H},{im.width},{im.height},{R.color_mm(*R.a_rgb(im))} ; {nom} {"NESO"[d]}{j + 1} {MARCA}')
            g = next(libres)
            ani.append(g)
            g_l.append(f'{g}=anim,{vel[d]},{",".join(map(str, ids))} ; {nom} caminar {"NESO"[d]} {MARCA}')
        R.a_rgb(hoja)[0].save(os.path.join(R.ED, 'Graficos', f'{ARCHIVO0 + k}.bmp'))
        c_l.append(f'cuerpo {n}={",".join(map(str, ani))},{cab[0]},{cab[1]} ; {nom} {MARCA}')
        viejo_l.append(f'{n}={",".join(map(str, cue[de_donde[n]][:4]))},{cab[0]},{cab[1]} ; {nom} (para el exe viejo) {MARCA}')
    k = len(NUEVOS)
    tuyos = sorted({c for v in ROPA for c in v[2:4] if isinstance(c, int) and c < AC.PROPIO} | set(FACCION) | set(LIMPIAR))
    tocados = {}
    for b in tuyos:
        filas, toca = limpio(b, cue)
        ar = {d: filas[d] for d in sorted(toca)}
        if not ar:
            continue
        nom = next((D.OBJ[i]['NAME'] for i in D.OBJ if puesta(i) == b), f'Cuerpo {b}').replace(',', ' ')
        W, H = max(x.width for f in ar.values() for x in f), max(x.height for f in ar.values() for x in f)
        hoja = Image.new('RGBA', (W * max(map(len, ar.values())), H * len(ar)))
        c = list(cue[b])
        for r, (d, fila) in enumerate(ar.items()):
            ids = []
            for j, im in enumerate(fila):
                hoja.paste(im, (j * W, r * H))
                g = next(libres)
                ids.append(g)
                g_l.append(f'{g}={ARCHIVO0 + k},{j * W},{r * H},{im.width},{im.height},{R.color_mm(*R.a_rgb(im))} ; {nom} {"NESO"[d]}{j + 1} {MARCA}')
            v = (R.GN.get(c[d]) or a.G[c[d]]).get('speed', 1)
            c[d] = next(libres)
            g_l.append(f'{c[d]}=anim,{v},{",".join(map(str, ids))} ; {nom} caminar {"NESO"[d]} {MARCA}')
        R.a_rgb(hoja)[0].save(os.path.join(R.ED, 'Graficos', f'{ARCHIVO0 + k}.bmp'))
        k += 1
        tocados[b] = f'cuerpo {b}={",".join(map(str, c[:6]))} ; {nom} {MARCA}'
        # El `.exe` viejo lo sigue viendo como antes.
        if b >= len(a.CUERPOS) or list(cue[b][:6]) != list(a.CUERPOS[b])[:6]:
            viejo_l.append(f'{b}={",".join(map(str, cue[b][:6]))} ; {nom} {MARCA}')
        print('corregido', b, nom, ''.join('NESO'[d] for d in ar))
    c_l += tocados.values()
    with open(TABLA, 'w', encoding='utf-8') as f:
        f.write('{\n' + ',\n'.join(f'"{b}": {json.dumps(cue[b][:6])}' for b in tocados) + '\n}\n')
    hoja = Image.new('RGB', (256, -(-len(ICONOS) // 8) * 32))
    quien, i_l = {g: i for i, (_, g) in reversed(destino().items())}, []
    for k, (b, g) in enumerate(ICONOS.items()):
        assert g not in a.G and g <= TOPE, g
        im = icono(b, cue)
        x, y = k % 8 * 32, k // 8 * 32
        hoja.paste(im, (x, y))
        p = np.array(im).reshape(-1, 3)
        r_, g_, b_ = (int(v) for v in p[p.sum(1) > 0].mean(0))
        i_l.append(f'{g}={ARCH_ICO},{x},{y},32,32,{r_ + g_ * 256 + b_ * 65536} ; {D.OBJ[quien[g]]["NAME"]} (ícono) {MARCA}')
        print(b, D.OBJ[quien[g]]['NAME'], 'tonos', E.colores(im))
    hoja.save(os.path.join(R.ED, 'Graficos', f'{ARCH_ICO}.bmp'))
    reescribir('graficos-nuevos.txt', i_l)
    reescribir('cuerpos-nuevos.txt', viejo_l)
    cab = ['; D-599: la ropa puesta como la ve el cliente nuevo. Lo escribe server-rs/tools/graficos_nuevos/ropa_puesta.py --cuerpos;',
           '; el formato está en ao-recursos/src/aspectos.rs. El .exe viejo usa cuerpos-nuevos.txt.']
    open(os.path.join(R.ED, CLIENTE), 'wb').write(('\r\n'.join(cab + g_l + c_l) + '\r\n').encode('cp1252'))
    print(len(c_l), 'cuerpos y', len(ICONOS), 'íconos')
    print('\n'.join(c_l))


def vestidos():
    """cuerpo -> ropas distintas (altos y bajos juntos, sin la jerarquía de facción) que se consiguen."""
    r = {}
    for i, o in D.OBJ.items():
        if D.ranura(i) == 'Cuerpo' and D.obtenible(i) and 'Jerarqu' not in o['NAME']:
            m = re.search(r'\d+', str(o.get('NUMROPAJE', '')))
            r.setdefault(int(m[0]) if m else 0, {}).setdefault(re.sub(r'\s*\(Baj[oa]s\)', '', o['NAME']).strip(), i)
    return r


def antes():
    """El obj.dat de antes de repartir la ropa: objeto -> (cuerpo, ícono)."""
    import subprocess
    b = subprocess.run(['git', 'log', '--format=%H', '-1', '--grep=P-265, D-599'], cwd=AQUI, capture_output=True, text=True).stdout.strip()
    t = subprocess.run(['git', 'show', f'{b + "~1" if b else "HEAD"}:datos-editados/Dat/obj.dat'], cwd=os.path.join(R.ED, '..'), capture_output=True).stdout.decode('utf-16')
    r = {}
    for m in re.finditer(r'(?mi)^\[OBJ(\d+)\][^\n]*\n(.*?)(?=^\[|\Z)', t, re.S | re.M):
        g = {k: int((re.search(rf'(?mi)^{k}[ \t]*=[ \t]*(\d+)', m[2]) or [0, 0])[1]) for k in ('NumRopaje', 'GrhIndex')}
        r[int(m[1])] = (g['NumRopaje'], g['GrhIndex'])
    return r


def muestra(f, desde=0, hasta=None):
    from PIL import ImageFont
    letra = ImageFont.truetype('/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf', 14)
    cue, viejo = AC.cuerpos(), antes()
    cab = a.leer_ind(a.CLI + '/Init/cabezas.ind', 4)
    filas = [v for k, v in enumerate(ROPA) if k == 0 or v[2:] != ROPA[k - 1][2:]][desde:hasta]
    z, fw, fh = 2, 54, 66
    ancho = 230 + (32 + 6 + fw) * z * 2 + 40 + (32 + 6 + fw * 8) * z
    o = Image.new('RGBA', (ancho, len(filas) * (fh * z + 6) + 20), (60, 78, 54, 255))
    d = ImageDraw.Draw(o)

    def puesto(b, dr, k, bajos):
        c = cue[b]
        g = [R.img(x) for x in R.cuadros(c[dr])]
        g = g[k % len(g)]
        im = Image.new('RGBA', (fw, fh))
        im.alpha_composite(g, ((fw - g.width) // 2, max(0, fh - 3 - g.height)), (0, max(0, g.height - fh + 3)))
        h = a.frame_img(a.grh_frames(cab[301 if bajos and 301 < len(cab) and cab[301] else 20][dr])[0])
        im.alpha_composite(h, ((fw - h.width) // 2 + c[4], max(0, fh - 3 + c[5] - h.height)))
        return im.resize((fw * z, fh * z), 0)

    def ico(g, x, y):
        d.rectangle((x, y, x + 32 * z + 3, y + 32 * z + 3), fill=(0, 0, 0), outline=(120, 110, 80))
        im = E.recorte(R.GN.get(g) or a.G[g])
        o.paste(im.resize((im.width * z, im.height * z), 0), (x + 2, y + 2))
    d.text((235, 2), 'ANTES: altos y bajos', font=letra, fill=(255, 230, 120))
    d.text((235 + (38 + fw) * z * 2 + 40, 2), 'AHORA: ícono, altos (frente, caminando, costado, espalda) y bajos', font=letra, fill=(255, 230, 120))
    for n, (al, ba, *_) in enumerate(filas):
        y = 20 + n * (fh * z + 6)
        d.line((0, y - 3, ancho, y - 3), fill=(90, 110, 80))
        t = f"{al}/{ba or '-'} {D.OBJ[al]['NAME']} · nivel {D.g(al, 'MINELV')}".split()
        l, r = '', []
        for p in t:
            if len(l) + len(p) > 26:
                r.append(l)
                l = ''
            l = (l + ' ' + p).strip()
        for k, l in enumerate(r + [l]):
            d.text((6, y + 4 + k * 18), l, font=letra, fill=(255, 255, 255))
        x = 230
        for i in (al, ba):
            if i and viejo[i][0]:
                ico(viejo[i][1], x, y + 20)
                o.alpha_composite(puesto(viejo[i][0], 2, 0, i == ba), (x + 36 * z, y))
            x += (38 + fw) * z
        x += 40
        ico(D.g(al, 'GRHINDEX'), x, y + 20)
        x += 38 * z
        for i in (al, ba):
            for dr, k in ((2, 0), (2, 2), (1, 1), (0, 0)):
                if i:
                    o.alpha_composite(puesto(D.g(i, 'NUMROPAJE'), dr, k, i == ba), (x, y))
                x += fw * z
    o.convert('RGB').save(f)
    print(f, o.size)


def revisar():
    mal = [(c, v) for c, v in sorted(vestidos().items()) if len(v) > 1]
    for c, v in mal:
        print('MISMO CUERPO', c, ', '.join(f'{i} {n}' for n, i in v.items()))
    for i, (c, g) in destino().items():
        if D.g(i, 'NUMROPAJE') != c or g is not None and D.g(i, 'GRHINDEX') != g:
            mal.append(i)
            print('FALTA --datos', i, D.OBJ[i]['NAME'])
    print(f'{len(destino())} ropas repartidas, {len(NUEVOS)} cuerpos nuevos; {len(mal)} mal')
    return 1 if mal else 0


if __name__ == '__main__':
    if '--datos' in ARGS:
        datos()
    elif '--cuerpos' in ARGS:
        cuerpos()
    elif '--muestra' in ARGS:
        k = ARGS.index('--muestra')
        muestra(ARGS[k + 1], *map(int, ARGS[k + 2:]))
    elif '--revisar' in ARGS:
        sys.exit(revisar())
    else:
        print(__doc__)
