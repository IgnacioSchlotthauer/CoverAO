"""Arma los dungeons a pie de nivel 36 a 50 (P-130, D-526) con los gráficos que el juego ya traía.

    python3 server-rs/tools/dungeons_nuevos.py                 # escribe en datos-editados/
    python3 server-rs/tools/dungeons_nuevos.py --salida DIR    # escribe en DIR (para mirarlos antes)

- **Cripta de los Olvidados** (853, 854 y 855): muertos vivos. Entrada en el Bosque Desconocido (72).
- **Cavernas del Coloso** (856, 857 y 858): bestias. Entrada en el Sendero del Este (280).
- **Fuerte Krip-Bhûrz** (748): ya existía, vacío; se lo puebla con demonios.

Los pisos se dibujan en bloques de 4×4 casillas: cada familia de gráficos trae un bloque por cada forma
de borde, y el bloque sale de mirar los ocho vecinos. Los planos son listas de rectángulos, con un azar de
semilla fija en los bordes de las cavernas: correrlo dos veces da lo mismo.
"""
import os
import random
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import csmio  # noqa: E402

RAIZ = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
EDITADOS = os.path.join(RAIZ, 'datos-editados')
ORIGINAL = os.path.join(RAIZ, 'Servidor')
BLANCO = 0xFFFFFF
LADO = 25  # bloques por lado

# ------------------------------------------------------------------ familias de gráficos
# Por cada forma de borde, el primer GRH del bloque de 4×4 y las casillas que se caminan
# (filas de arriba abajo, '.' se camina).
#   N: pared con el piso abajo (se ve de frente) · S: piso arriba · O: piso a la derecha · E: piso a la
#   izquierda · dos letras: esquina que entra · e??: esquina que sale (sólo toca el piso en diagonal)
LLENO, NADA = ('....',) * 4, ('####',) * 4
SUR, OESTE, ESTE = ('....', '....', '####', '####'), ('###.',) * 4, ('.###',) * 4


def clasica(piso, primero, orden, sur=SUR, oeste=OESTE, este=ESTE, no=None, ne=None):
    """Las familias de paredes: `orden` da el desplazamiento de cada forma desde `primero`."""
    f = {k: primero + 16 * v for k, v in orden.items()}
    f['piso'] = piso
    camina = {
        'piso': LLENO, 'N': NADA, 'S': sur, 'O': oeste, 'E': este,
        'NO': oeste, 'NE': este,
        'SO': no or ('....', '....', '##..', '##..') if sur is SUR else NADA,
        'SE': ne or ('....', '....', '..##', '..##') if sur is SUR else NADA,
        'eNO': NADA, 'eNE': NADA,
        'eSO': ('###.', '###.', '####', '####') if sur is SUR else NADA,
        'eSE': ('.###', '.###', '####', '####') if sur is SUR else NADA,
    }
    return {k: (g, camina[k]) for k, g in f.items()}


PANTEON = {'N': 0, 'S': 1, 'O': 2, 'E': 3, 'NO': 4, 'NE': 5, 'SO': 6, 'SE': 7, 'eNO': 8, 'eNE': 9, 'eSO': 10, 'eSE': 11}
FAMILIAS = {
    # Panteón (825 y 826): piedra clara y tierra.
    'cripta': clasica(27286, 27094, PANTEON),
    # Mazmorras del Castillo Maldito (827 y 829): ladrillo negro.
    'castillo': clasica(27494, 27302, PANTEON),
    # Dungeon Fârzhé y Catacumbas (754 y 40): cueva de roca naranja.
    'cueva': {
        'piso': (8151, LLENO), 'N': (8024, NADA), 'S': (8056, NADA), 'O': (8040, NADA), 'E': (8072, NADA),
        'NO': (7960, ('####', '####', '###.', '###.')), 'NE': (7976, ('####', '####', '.###', '.###')),
        'SO': (7992, ('...#', '####', '####', '####')), 'SE': (8008, ('#...', '####', '####', '####')),
        'eNO': (7928, NADA), 'eNE': (7944, NADA), 'eSO': (8169, NADA), 'eSE': (8185, NADA),
    },
}
# Roca partida sobre el vacío (GRH 13938 a 14145, sin usar en ningún mapa): acá los bordes son del piso.
ABISMO = {
    'eNO': (13938, ('####', '####', '##..', '##..')), 'eNE': (13954, ('####', '####', '..##', '..##')),
    'SE': (13970, ('....', '....', '..##', '..##')), 'SO': (13986, ('....', '....', '##..', '##..')),
    'eSO': (14002, ('##..', '##..', '####', '####')), 'eSE': (14018, ('..##', '..##', '####', '####')),
    'NE': (14034, ('..##', '..##', '....', '....')), 'NO': (14050, ('##..', '##..', '....', '....')),
    'N': (14066, ('####', '####', '....', '....')), 'O': (14082, ('##..',) * 4),
    'S': (14098, ('....', '....', '####', '####')), 'E': (14114, ('..##',) * 4), 'piso': (14130, LLENO),
}
# Puertas: (bloque de 4×4, casillas que se caminan).
PUERTAS = {
    ('cripta', 'N'): (7003, ('####', '####', '####', '#..#')),
    ('cripta', 'S'): (7019, ('....', '....', '#..#', '####')),
    ('cueva', 'N'): (8088, ('####', '####', '#..#', '....')),
}
OSCURO = 27506  # la fila de piso que se pierde en lo negro (827)


def forma_de_pared(piso, c, r):
    """Qué bloque de pared va en (c, r), o None si no toca el piso."""
    def p(dc, dr):
        return (c + dc, r + dr) in piso
    n, s, o, e = p(0, -1), p(0, 1), p(-1, 0), p(1, 0)
    if (n and s) or (o and e):
        raise ValueError(f'pared de un solo bloque en {c},{r}')
    rectas = {(0, 1, 0, 0): 'N', (1, 0, 0, 0): 'S', (0, 0, 0, 1): 'O', (0, 0, 1, 0): 'E',
              (0, 1, 0, 1): 'NO', (0, 1, 1, 0): 'NE', (1, 0, 0, 1): 'SO', (1, 0, 1, 0): 'SE'}
    if n or s or o or e:
        k = rectas[int(n), int(s), int(o), int(e)]
        # Una diagonal suelta del lado contrario no tiene bloque que la dibuje.
        malas = {'N': [(-1, -1), (1, -1)], 'S': [(-1, 1), (1, 1)], 'O': [(-1, -1), (-1, 1)],
                 'E': [(1, -1), (1, 1)], 'NO': [(-1, -1)], 'NE': [(1, -1)], 'SO': [(-1, 1)], 'SE': [(1, 1)]}[k]
        if any(p(*d) for d in malas):
            raise ValueError(f'diagonal suelta en {c},{r}')
        return k
    d = [k for k, v in (('eNO', p(1, 1)), ('eNE', p(-1, 1)), ('eSO', p(1, -1)), ('eSE', p(-1, -1))) if v]
    if len(d) > 1:
        raise ValueError(f'dos esquinas en {c},{r}')
    return d[0] if d else None


def forma_de_piso(piso, c, r):
    """Abismo: qué bloque de piso va en (c, r) según qué vecinos faltan."""
    def f(dc, dr):
        return (c + dc, r + dr) not in piso
    n, s, o, e = f(0, -1), f(0, 1), f(-1, 0), f(1, 0)
    if (n and s) or (o and e):
        raise ValueError(f'puente de un solo bloque en {c},{r}')
    if n or s:
        return ('e' if o or e else '') + ('N' if n else 'S') + ('O' if o else 'E' if e else '')
    if o or e:
        return 'O' if o else 'E'
    d = [k for k, v in (('NO', f(-1, -1)), ('NE', f(1, -1)), ('SO', f(-1, 1)), ('SE', f(1, 1))) if v]
    if len(d) > 1:
        raise ValueError(f'dos muescas en {c},{r}')
    return d[0] if d else 'piso'


def rectangulos(*rs):
    return {(c, r) for c0, r0, c1, r1 in rs for c in range(c0, c1 + 1) for r in range(r0, r1 + 1)}


def crecer(plano, semilla, n, quietos=frozenset()):
    """Le agrega a un plano `n` bloques sueltos en los bordes: las cámaras cuadradas quedan irregulares."""
    rng = random.Random(semilla)
    piso = set(plano)

    def sirve(c, r):
        try:
            for i in (-1, 0, 1):
                for j in (-1, 0, 1):
                    if (c + i, r + j) not in piso:
                        forma_de_pared(piso, c + i, r + j)
        except ValueError:
            return False
        return True
    for _ in range(4000):
        if not n:
            break
        c, r = rng.choice(sorted(piso))
        i, j = rng.choice(((1, 0), (-1, 0), (0, 1), (0, -1)))
        q = (c + i, r + j)
        if q in piso or q in quietos or not (2 <= q[0] <= 22 and 3 <= q[1] <= 21):
            continue
        piso.add(q)
        if sirve(*q):
            n -= 1
        else:
            piso.remove(q)
    return piso


# ------------------------------------------------------------------ armado de un piso
class Piso:
    def __init__(self, base, nombre, familia, piso, semilla, borde=None):
        self.m = csmio.leer(ruta_mapa(base))
        for k, _ in csmio.SECCIONES:
            setattr(self.m, k, [])
        self.m.l1 = [0] * 10000
        csmio.poner_nombre(self.m, nombre)
        d = self.m.dat
        d[64] = 0                              # pelea entre jugadores permitida, como los demás dungeons
        d[66:70] = b'No  '                     # sin restricción
        d[102:118] = b'BOSQUE'.ljust(16)       # terreno (INFRAMUNDO lo mandaría a otra pestaña del mapa)
        d[86:102] = b'DUNGEON'.ljust(16)
        d[138:142] = b'\0' * 4                 # sin cartel con el nombre dibujado
        self.rng = random.Random(semilla)
        self.piso, self.familia = piso, familia
        self.libre = set()                     # casillas que se caminan
        self.formas = {}
        self.ocupado = set()
        for c in range(LADO):
            for r in range(LADO):
                if familia == 'abismo':
                    k = forma_de_piso(piso, c, r) if (c, r) in piso else None
                    tabla = ABISMO
                else:
                    k = 'piso' if (c, r) in piso else forma_de_pared(piso, c, r)
                    tabla = FAMILIAS[familia]
                if k:
                    self.formas[c, r] = k
                    self.bloque(c, r, *tabla[k])

    def bloque(self, c, r, grh, camina):
        for j in range(4):
            for i in range(4):
                self.poner1(c * 4 + i + 1, r * 4 + j + 1, grh + j * 4 + i, camina[j][i] == '.')

    def poner1(self, x, y, grh, camina):
        self.m.l1[(y - 1) * 100 + x - 1] = grh
        (self.libre.add if camina else self.libre.discard)((x, y))

    def puerta(self, c, r, lado, a):
        """Una puerta en la pared (c, r). `a` = (mapa, x, y) adonde lleva."""
        if self.familia == 'castillo':
            pal = 'N' if lado == 'N' else 'S'
            for j in range(4):
                for i in range(4):
                    fondo = (j == 3) if pal == 'N' else (j < 2)
                    borde = (j == 3) if pal == 'N' else (j == 2)
                    g = OSCURO + i if borde else (27494 + j * 4 + i if fondo else 0)
                    camina = (j >= 2 if pal == 'N' else j < 3) and (borde or fondo or i in (1, 2))
                    self.poner1(c * 4 + i + 1, r * 4 + j + 1, g, camina)
            y = r * 4 + 3
        else:
            g, cam = PUERTAS[self.familia, lado]
            self.bloque(c, r, g, cam)
            y = r * 4 + (4 if lado == 'N' else 3)
        self.salida([(c * 4 + 2, y), (c * 4 + 3, y)], a)
        self.formas[c, r] = 'puerta'

    def salida(self, casillas, a):
        for x, y in casillas:
            self.libre.add((x, y))
            self.m.salidas.append((x, y, *a))
        for x, y in casillas:
            self.ocupado |= {(x + i, y + j) for i in range(-3, 4) for j in range(-4, 5)}

    def antorchas(self, n, s, o, e, radio, cada=2):
        """Antorchas en las paredes; (n, s, o, e) son los GRH para cada orientación."""
        for (c, r), k in sorted(self.formas.items()):
            if (c + r) % cada:
                continue
            x, y = c * 4 + 1, r * 4 + 1
            if k == 'N':
                self.adorno(x, y + 2, n, luz=radio)
                self.adorno(x + 3, y + 2, n, luz=radio)
            elif k == 'S':
                self.adorno(x, y + 2, s, luz=radio)
                self.adorno(x + 3, y + 2, s, luz=radio)
            elif k == 'O':
                self.adorno(x + 2, y + 3, o)
                self.luz(x + 3, y + 3, radio)
            elif k == 'E':
                self.adorno(x + 1, y + 3, e)
                self.luz(x, y + 3, radio)

    def adorno(self, x, y, grh, capa=3, luz=0, tapa=False):
        getattr(self.m, f'capa{capa}').append((x, y, grh))
        if luz:
            self.luz(x, y, luz)
        if tapa:
            self.libre.discard((x, y))
            self.ocupado.add((x, y))

    def luz(self, x, y, radio, color=BLANCO):
        self.m.luces.append((x, y, color, radio))

    def sueltos(self, lista):
        """Reparte adornos al azar por el piso: (grh, capa, tapa, cuántos)."""
        lugares = sorted(p for p in self.libre if self.despejado(*p, 1))
        for grh, capa, tapa, n in lista:
            for _ in range(n):
                x, y = self.rng.choice(lugares)
                if (x, y) in self.ocupado or (tapa and not self.despejado(x, y, 2)):
                    continue
                self.adorno(x, y, grh, capa, tapa=tapa)
                self.ocupado |= {(x + i, y + j) for i in (-1, 0, 1) for j in (-1, 0, 1)}

    def despejado(self, x, y, d):
        return all((x + i, y + j) in self.libre for i in range(-d, d + 1) for j in range(-d, d + 1))

    def criaturas(self, lista, lejos_de=(), minimo=9):
        """Reparte criaturas: (número, cuántas), separadas entre sí y lejos de las entradas."""
        lugares = sorted(p for p in self.libre - self.ocupado if self.despejado(*p, 1)
                         and all(max(abs(p[0] - x), abs(p[1] - y)) >= minimo for x, y in lejos_de)
                         and 12 <= p[0] <= 89 and 10 <= p[1] <= 91)
        puestas = [(x, y) for x, y, _ in self.m.npcs]
        pedidas = [n for n, k in lista for _ in range(k)]
        self.rng.shuffle(pedidas)
        for n in pedidas:
            # El más separado de unos cuantos al azar: quedan repartidas por todo el piso.
            cand = [self.rng.choice(lugares) for _ in range(12)]
            x, y = max(cand, key=lambda p: min([abs(p[0] - q[0]) + abs(p[1] - q[1]) for q in puestas] or [99]))
            puestas.append((x, y))
            self.m.npcs.append((x, y, n))

    def cerrar(self):
        self.m.bloqueos = [(x, y) for x in range(1, 101) for y in range(1, 101) if (x, y) not in self.libre]
        vistos, cola = set(), [self.m.salidas[0][:2]]
        while cola:
            p = cola.pop()
            if p in vistos or p not in self.libre:
                continue
            vistos.add(p)
            cola += [(p[0] + 1, p[1]), (p[0] - 1, p[1]), (p[0], p[1] + 1), (p[0], p[1] - 1)]
        for x, y, *_ in self.m.npcs + self.m.salidas:
            assert (x, y) in vistos, f'{csmio.nombre(self.m)}: {x},{y} no se alcanza'
        return self.m


def ruta_mapa(n):
    e = os.path.join(EDITADOS, 'Maps', f'mapa{n}.csm')
    return e if os.path.exists(e) else os.path.join(ORIGINAL, 'Maps', f'mapa{n}.csm')


# ------------------------------------------------------------------ criaturas nuevas
ESQUELETO, ZOMBI, FUEGO, FANTASMA, ESPECTRO, VAMPIRESA, VAMPIRO = 627, 628, 629, 630, 631, 632, 633
BESTIA, ARANA, LAGARTO, OGRO, GUSANO, GARRAS, GIGANTE, COLOSO, BRASA = 634, 635, 636, 637, 638, 639, 640, 641, 642
MOMIA, HOMBRE_LAGARTO, MATRIARCA, GOLEM, DEMONIO, ABISAL = 576, 606, 578, 577, 543, 572
ROJA, AZUL, AMARILLA, VERDE, VIOLETA, ORO = 38, 37, 36, 39, 166, 388

# número: (nombre, datos). Los que repiten claves van en orden de aparición en el archivo.
# Experiencia y oro siguen la proporción de las criaturas de su nivel (2,4 de experiencia por punto de
# vida, 2,8 si tira hechizos, y un cuarto de eso en oro), para no acelerar la subida (D-506).
CRIATURAS = {
    ESQUELETO: dict(nombre='Esqueleto Guardián', familia='NoMuerto', body=440, hp=5000, golpe=(150, 205), pa=240, pe=180,
                    defensa=20, sonidos={3: 499}, items=[(ROJA, 5, 20), (387, 1, 10), (1905, 1, 8), (1625, 1, 1), (1626, 1, 1), (1661, 1, 1)]),
    ZOMBI: dict(nombre='Zombi Putrefacto', familia='NoMuerto', body=448, hp=7300, golpe=(60, 160), pa=160, pe=90,
                veneno=2, sonidos={2: 33}, items=[(VIOLETA, 3, 25), (ROJA, 5, 20), (1905, 1, 10), (1649, 1, 1), (1673, 1, 1)]),
    FUEGO: dict(nombre='Fuego Fatuo', familia='NoMuerto', body=471, hp=6800, golpe=(80, 200), pa=200, pe=190,
                hechizos=[93, 94], sonidos={3: 509}, items=[(AZUL, 5, 25), (VERDE, 1, 10), (1655, 1, 2), (1641, 1, 1), (1642, 1, 1)]),
    FANTASMA: dict(nombre='Fantasma', familia='NoMuerto', body=435, hp=12000, golpe=(90, 209), pa=200, pe=200,
                   hechizos=[94], sonidos={3: 500}, items=[(AZUL, 5, 25), (AMARILLA, 2, 15), (1905, 1, 15), (1643, 1, 1), (1644, 1, 1), (993, 1, 1)]),
    ESPECTRO: dict(nombre='Espectro Encadenado', familia='NoMuerto', body=436, hp=13500, golpe=(120, 217), pa=230, pe=170,
                   sonidos={3: 501}, items=[(ROJA, 5, 20), (ORO, 1, 12), (1905, 1, 15), (1635, 1, 1), (1636, 1, 1), (1692, 1, 1)]),
    VAMPIRESA: dict(nombre='Vampiresa', familia='NoMuerto', body=438, hp=17000, golpe=(130, 235), pa=230, pe=190,
                    hechizos=[94, 9], sonidos={3: 502}, items=[(AZUL, 5, 25), (VERDE, 2, 15), (ORO, 2, 15), (1905, 1, 20), (1693, 1, 1), (1206, 1, 1), (1713, 1, 1)]),
    VAMPIRO: dict(nombre='Conde Varkhul', familia='NoMuerto', body=434, hp=130000, golpe=(285, 345), pa=240, pe=150,
                  defensa=10, hechizos=[25, 9, 63], sonidos={1: 495, 3: 496}, reaparece=30, exp=700000, oro=165000, miedo=10,
                  items=[(VERDE, 5, 25), (AMARILLA, 5, 25), (ORO, 8, 30), (1905, 3, 60), (1821, 1, 6), (1819, 1, 6), (1817, 1, 8),
                         (1814, 1, 5), (1815, 1, 5), (2005, 1, 6)]),
    BESTIA: dict(nombre='Bestia de las Cavernas', body=411, hp=5200, golpe=(130, 195), pa=230, pe=190,
                 sonidos={2: 503}, items=[(27, 3, 25), (ROJA, 5, 20), (1667, 1, 1), (1633, 1, 1), (1634, 1, 1)]),
    ARANA: dict(nombre='Viuda Negra', body=376, hp=6500, golpe=(100, 208), pa=220, pe=170, veneno=3, sonidos={1: 29, 2: 34},
                items=[(VIOLETA, 5, 30), (VERDE, 1, 10), (1674, 1, 1), (1915, 1, 1)]),
    LAGARTO: dict(nombre='Guardia Lagarto', body=223, hp=6400, golpe=(150, 246), pa=270, pe=190, defensa=30,
                  sonidos={3: 504}, items=[(ROJA, 5, 20), (387, 1, 10), (1662, 1, 1), (1244, 1, 2), (1685, 1, 1)]),
    OGRO: dict(nombre='Ogro Cavernario', familia='Gigante', body=460, hp=8600, golpe=(130, 250), pa=250, pe=140, defensa=20,
               sonidos={2: 189, 3: 122}, items=[(27, 3, 25), (386, 3, 20), (1906, 1, 12), (1668, 1, 1), (1266, 1, 1), (1916, 1, 1)]),
    GUSANO: dict(nombre='Gusano Gigante', body=449, hp=16000, golpe=(90, 183), pa=210, pe=70, defensa=10, veneno=3,
                 sonidos={3: 505}, items=[(VIOLETA, 5, 25), (193, 10, 25), (1697, 1, 1), (1698, 1, 1), (1003, 1, 1)]),
    GARRAS: dict(nombre='Desgarrador', body=441, hp=20000, golpe=(160, 269), pa=260, pe=180, defensa=20,
                 sonidos={1: 506}, items=[(ROJA, 10, 25), (ORO, 2, 15), (1807, 1, 1), (1994, 1, 2), (1139, 1, 1), (1908, 1, 1)]),
    GIGANTE: dict(nombre='Gigante Rompehuesos', familia='Gigante', body=439, hp=23000, golpe=(170, 271), pa=260, pe=120, defensa=30,
                  sonidos={3: 507}, items=[(ROJA, 10, 25), (ORO, 2, 15), (1906, 1, 30), (1078, 1, 1), (1917, 1, 1), (2004, 1, 1)]),
    COLOSO: dict(nombre='Coloso de Zafiro', familia='Gigante', body=372, hp=140000, golpe=(290, 360), pa=230, pe=60, defensa=40,
                 hechizos=[78], reaparece=30, exp=800000, oro=190000, miedo=10,
                 sonidos={1: 497, 3: 498}, items=[(ROJA, 15, 30), (VERDE, 5, 25), (ORO, 10, 30), (1906, 3, 60), (1818, 1, 6), (1816, 1, 8), (1820, 1, 6),
                        (1812, 1, 5), (1813, 1, 5), (2004, 1, 6)]),
    BRASA: dict(nombre='Brasa Viva', familia='Demonio', body=467, hp=18000, golpe=(120, 299), pa=210, pe=180,
                hechizos=[94, 15], sonidos={3: 508}, items=[(AZUL, 5, 25), (AMARILLA, 3, 20), (ORO, 2, 15), (1203, 1, 1), (1797, 1, 1), (2002, 1, 1)]),
}


def texto_npc(n, d):
    exp = d.get('exp') or round(d['hp'] * (2.8 if d.get('hechizos') else 2.4), -2)
    oro = d.get('oro') or round(exp * 0.24, -1)
    L = [f'[NPC{n}]', f"Name={d['nombre']}"]
    if d.get('familia'):
        L.append(f"Familia={d['familia']}")
    L += ['NpcType=0', f"Body={d['body']}", 'Heading=3', 'Movement=3', 'Alineacion=2', 'Hostile=1', 'Attackable=1']
    if d.get('reaparece'):
        L += [f"ReapareceMin={d['reaparece']}", 'PosOrig=1']
    if d.get('veneno'):
        L.append(f"Veneno={d['veneno']}")
    L += [f'GiveEXP={int(exp)}', f'GiveGLD={int(oro)}', f"MinHP={d['hp']}", f"MaxHP={d['hp']}",
          f"MaxHIT={d['golpe'][1]}", f"MinHIT={d['golpe'][0]}", f"DEF={d.get('defensa', 0)}",
          f"PoderAtaque={d['pa']}", f"PoderEvasion={d['pe']}"]
    L += [f'SND{k}={v}' for k, v in sorted(d.get('sonidos', {}).items())]
    if d.get('hechizos'):
        L += [f"LanzaSpells={len(d['hechizos'])}"] + [f'Sp{i}={h}' for i, h in enumerate(d['hechizos'], 1)]
    L += [f"miedo={d.get('miedo', 7)}", f"NROITEMS={len(d['items'])}"]
    L += [f'Obj{i}={o}-{c}-{p}' for i, (o, c, p) in enumerate(d['items'], 1)]
    return '\n'.join(L) + '\n'


TITULO = "'**************************** DUNGEONS DE NIVEL 36 A 50 (D-526) ****************************\n"


def npcs_dat(salida):
    s = open(os.path.join(EDITADOS, 'Dat/NPCs.dat'), encoding='cp1252', newline='').read()
    s = s.split(TITULO)[0].rstrip('\n') + '\n\n'
    s += TITULO + "' Las arma tools/dungeons_nuevos.py: cambiarlas ahí.\n"
    s += '\n'.join(texto_npc(n, d) for n, d in sorted(CRIATURAS.items()))
    s, k = re.subn(r'(?mi)^NumNPCs=\d+', f'NumNPCs={max(CRIATURAS)}', s)
    assert k == 1
    open(os.path.join(salida, 'Dat/NPCs.dat'), 'w', encoding='cp1252', newline='').write(s)


# ------------------------------------------------------------------ los pisos
CRIPTA, CAVERNAS = (853, 854, 855), (856, 857, 858)
CARTELES = (2027, 2028)  # los pone tools/carteles_entradas.py
ENTRADA_CRIPTA, ENTRADA_CAVERNAS = (72, 74, 27), (280, 22, 60)
HUESOS = [(962, 2, False, 7), (748, 2, False, 6), (746, 2, False, 8)]


def cripta_1():
    p = Piso(826, 'Cripta de los Olvidados', 'cripta', rectangulos(
        (10, 19, 14, 21), (12, 16, 12, 18), (9, 11, 15, 15), (7, 13, 8, 13), (3, 11, 6, 15), (16, 13, 17, 13), (18, 11, 21, 15),
        (4, 16, 4, 17), (3, 18, 7, 21), (20, 16, 20, 17), (17, 18, 21, 21), (12, 9, 12, 10), (8, 5, 16, 8), (4, 9, 4, 10),
        (3, 3, 5, 8), (6, 6, 7, 6), (20, 9, 20, 10), (19, 3, 21, 8), (17, 6, 18, 6)), 853)
    p.puerta(12, 22, 'S', (ENTRADA_CRIPTA[0], ENTRADA_CRIPTA[1], ENTRADA_CRIPTA[2] + 3))
    p.puerta(12, 4, 'N', (CRIPTA[1], 50, 86))
    p.antorchas(1873, 1874, 1875, 1876, 2)
    tumbas(p, [(13, 74, 31, 86), (69, 74, 87, 86), (13, 46, 27, 62), (75, 46, 87, 62)])
    for x, y in ((40, 50), (61, 50), (40, 60), (61, 60)):
        p.adorno(x, y, 492, luz=3, tapa=True)
    p.adorno(51, 54, 1130, tapa=True)
    p.sueltos(HUESOS)
    p.criaturas([(ESQUELETO, 11), (ZOMBI, 9), (FUEGO, 6), (MOMIA, 3)], [(50, 90)], 12)
    return p.cerrar()


def cripta_2():
    p = Piso(826, 'Cripta de los Olvidados (Osario)', 'cripta', rectangulos(
        (4, 4, 5, 18), (19, 4, 20, 18), (4, 4, 20, 5), (4, 17, 20, 18), (3, 3, 6, 5), (18, 3, 21, 5), (3, 17, 6, 20), (18, 17, 21, 20),
        (8, 8, 16, 14), (6, 11, 7, 11), (17, 11, 18, 11), (12, 19, 12, 20), (10, 21, 14, 21)), 854)
    p.puerta(12, 22, 'S', (CRIPTA[0], 50, 22))
    p.puerta(12, 7, 'N', (CRIPTA[2], 50, 86))
    p.antorchas(1873, 1874, 1875, 1876, 2)
    tumbas(p, [(37, 37, 45, 57), (57, 37, 65, 57), (15, 15, 25, 21), (77, 15, 87, 21)])
    for x, y in ((47, 36), (54, 36), (47, 56), (54, 56)):
        p.adorno(x, y, 492, luz=3, tapa=True)
    p.sueltos([(962, 2, False, 10), (748, 2, False, 14), (746, 2, False, 14)])
    p.criaturas([(FANTASMA, 10), (ESPECTRO, 9), (VAMPIRESA, 5), (MOMIA, 3)], [(50, 88)], 12)
    return p.cerrar()


def cripta_3():
    p = Piso(829, 'Cripta de los Olvidados (Trono)', 'castillo', rectangulos(
        (11, 20, 13, 21), (12, 17, 12, 19), (8, 13, 16, 16), (3, 13, 5, 17), (6, 14, 7, 14), (19, 13, 21, 17), (17, 14, 18, 14),
        (12, 11, 12, 12), (7, 3, 17, 10), (4, 9, 4, 12), (3, 4, 4, 8), (5, 6, 6, 6), (20, 9, 20, 12), (20, 4, 21, 8), (18, 6, 19, 6)), 855)
    p.puerta(12, 22, 'S', (CRIPTA[1], 50, 35))
    p.antorchas(1853, 1854, 1855, 1856, 3)
    # El salón del trono: gárgolas en fila y dos braseros junto al Conde.
    for y in (20, 28, 36):
        for x in (36, 65):
            p.adorno(x, y, 92, tapa=True)
    for x in (45, 56):
        p.adorno(x, 17, 492, luz=4, tapa=True)
        p.adorno(x, 40, 492, luz=4, tapa=True)
    for x in (38, 45, 56, 63):
        p.adorno(x, 60, 1933, luz=3, tapa=True)
    tumbas(p, [(14, 54, 23, 68), (78, 54, 87, 68)])
    p.sueltos([(962, 2, False, 9), (748, 2, False, 10), (746, 2, False, 10)])
    p.m.npcs.append((50, 20, VAMPIRO))
    p.ocupado |= {(x, y) for x in range(40, 62) for y in range(13, 30)}
    p.criaturas([(VAMPIRESA, 9), (ESPECTRO, 6), (FANTASMA, 4), (GOLEM, 3)], [(50, 86)], 12)
    return p.cerrar()


def tumbas(p, zonas):
    """Lápidas en hileras, con pasillos de tres casillas."""
    for x0, y0, x1, y1 in zonas:
        for y in range(y0, y1 + 1, 5):
            for x in range(x0, x1 + 1, 4):
                if p.despejado(x, y, 1) and (x, y) not in p.ocupado and p.rng.random() < 0.8:
                    p.adorno(x, y, p.rng.choice((484, 485, 258, 1127, 1128)), tapa=True)


ROCAS = [(7146, 3, True, 5), (7154, 3, True, 5), (7148, 3, True, 4), (2227, 3, True, 4), (2225, 3, False, 5), (962, 2, False, 5),
         (746, 2, False, 6)]


def caverna(nombre, numero, plano, sur, norte):
    # Al lado de la puerta la pared queda derecha.
    piso = crecer(plano, numero, 32, {(norte[0] + i, r) for i in (-1, 0, 1) for r in (1, 2)})
    p = Piso(754, nombre, 'cueva', piso, numero)
    p.salida([(x, 94) for x in range(49, 53)], sur)
    p.puerta(norte[0], 2, 'N', norte[1])
    # Vetas para los mineros, como en las otras cuevas.
    vetas = sorted(q for q in p.libre if p.despejado(*q, 1))
    for obj, cuantas in ((188, 5), (232, 4), (228, 3)):
        for _ in range(cuantas):
            x, y = p.rng.choice(vetas)
            if (x, y) not in p.ocupado and p.despejado(x, y, 2):
                p.m.objetos.append((x, y, obj, 1))
                p.libre.discard((x, y))
                p.ocupado |= {(x + i, y + j) for i in range(-2, 3) for j in range(-2, 3)}
    p.sueltos(ROCAS)
    return p


def cavernas_1():
    p = caverna('Cavernas del Coloso', 856, rectangulos(
        (12, 19, 12, 25), (10, 16, 14, 18), (7, 17, 9, 17), (3, 15, 6, 19), (4, 12, 4, 14), (3, 8, 7, 11), (15, 17, 17, 17),
        (18, 14, 21, 19), (20, 11, 20, 13), (17, 7, 21, 10), (10, 9, 14, 13), (12, 14, 12, 15), (8, 10, 9, 10), (15, 9, 16, 9),
        (4, 3, 9, 5), (5, 6, 5, 7), (15, 3, 20, 4), (18, 5, 18, 6), (10, 4, 14, 4)),
        (ENTRADA_CAVERNAS[0], ENTRADA_CAVERNAS[1], ENTRADA_CAVERNAS[2] + 1), (7, (CAVERNAS[1], 50, 91)))
    p.criaturas([(BESTIA, 10), (ARANA, 8), (LAGARTO, 7), (HOMBRE_LAGARTO, 4)], [(50, 92)], 14)
    return p.cerrar()


def cavernas_2():
    p = caverna('Cavernas del Coloso (Nidos)', 857, rectangulos(
        (12, 20, 12, 25), (9, 18, 15, 20), (16, 19, 18, 19), (19, 16, 21, 20), (20, 12, 20, 15), (17, 8, 21, 11), (14, 10, 16, 10),
        (9, 8, 13, 12), (11, 13, 11, 14), (9, 15, 13, 15), (6, 19, 8, 19), (3, 16, 5, 20), (4, 12, 4, 15), (3, 7, 6, 11),
        (7, 9, 8, 9), (4, 5, 4, 6), (3, 3, 10, 4), (11, 3, 14, 3), (15, 3, 19, 5), (18, 6, 18, 7)),
        (CAVERNAS[0], 30, 15), (17, (CAVERNAS[2], 48, 91)))
    p.criaturas([(OGRO, 9), (GUSANO, 9), (MATRIARCA, 4), (LAGARTO, 4)], [(50, 92)], 14)
    return p.cerrar()


def cavernas_3():
    piso = rectangulos((11, 21, 12, 25), (8, 18, 15, 21), (3, 13, 6, 20), (6, 19, 8, 20), (17, 13, 20, 20), (15, 19, 17, 20),
                       (4, 10, 5, 13), (3, 6, 7, 10), (7, 7, 9, 8), (18, 10, 19, 13), (16, 6, 20, 10), (14, 7, 16, 8), (9, 3, 14, 11),
                       (11, 11, 12, 18), (10, 14, 13, 16))
    puentes = rectangulos((11, 10, 12, 25), (9, 4, 14, 9), (6, 19, 8, 20), (15, 19, 17, 20), (4, 10, 5, 13), (18, 10, 19, 13),
                          (7, 7, 9, 8), (14, 7, 16, 8), (9, 18, 14, 20))
    piso = gastar(piso, 858, 22, puentes)
    p = Piso(829, 'Cavernas del Coloso (Abismo)', 'abismo', piso, 858)
    p.salida([(47, 94), (48, 94), (49, 94), (50, 94)], (CAVERNAS[1], 70, 15))
    for x, y in ((42, 22), (55, 22), (42, 38), (55, 38), (42, 78), (55, 78)):
        if p.despejado(x, y, 1):
            p.adorno(x, y, 492, luz=4, tapa=True)
    p.sueltos([(7151, 3, True, 7), (7147, 3, True, 7), (7149, 3, True, 4), (748, 2, False, 8), (962, 2, False, 8), (746, 2, False, 8)])
    p.m.npcs.append((48, 24, COLOSO))
    p.ocupado |= {(x, y) for x in range(38, 60) for y in range(14, 34)}
    p.criaturas([(GARRAS, 9), (GIGANTE, 7), (GOLEM, 4), (GUSANO, 3)], [(48, 92)], 14)
    # Resplandor en los bordes del abismo.
    for (c, r), k in sorted(p.formas.items()):
        if k != 'piso' and (c * 7 + r * 3) % 4 == 0:
            p.luz(c * 4 + 2, r * 4 + 2, 3, 0x3C78FF)
    return p.cerrar()


def gastar(piso, semilla, n, fijos):
    """Le come bordes al azar a la roca, sin cortar el paso ni dejar formas sin dibujo."""
    rng = random.Random(semilla)

    def sirve(q):
        # Dos bloques vecinos con el borde de un lado en uno y del otro en el siguiente dejan un paso cortado.
        for c, r in q:
            for i in (-1, 1):
                if (c + 1, r) in q and (c, r + i) not in q and (c + 1, r - i) not in q:
                    return False
                if (c, r + 1) in q and (c + i, r) not in q and (c - i, r + 1) not in q:
                    return False
        libre = set()
        try:
            for c, r in q:
                camina = ABISMO[forma_de_piso(q, c, r)][1] if r < LADO else LLENO
                libre |= {(c * 4 + i, r * 4 + j) for j in range(4) for i in range(4) if camina[j][i] == '.'}
        except ValueError:
            return False
        vistos, cola = set(), [(11 * 4 + 3, 25 * 4)]
        while cola:
            a = cola.pop()
            if a in vistos or a not in libre:
                continue
            vistos.add(a)
            cola += [(a[0] + 1, a[1]), (a[0] - 1, a[1]), (a[0], a[1] + 1), (a[0], a[1] - 1)]
        return len(vistos) == len(libre)
    assert sirve(piso), 'plano sin dibujo'
    lista = sorted(piso - fijos)
    for _ in range(1500):
        if not n:
            break
        q = piso - {rng.choice(lista)}
        if len(q) < len(piso) and sirve(q):
            piso, n = q, n - 1
    return piso


# ------------------------------------------------------------------ entradas y fuerte
def limpiar(m, cx, cy, dx, arriba, abajo):
    """Saca árboles, objetos y criaturas del lugar donde va una entrada."""
    def cae(x, y, alto=0):
        return abs(x - cx) <= dx and -arriba <= y - cy <= abajo + alto
    for k, alto in (('capa2', 0), ('capa3', 5), ('capa4', 5), ('objetos', 5), ('triggers', 0), ('npcs', 0), ('luces', 0)):
        setattr(m, k, [t for t in getattr(m, k) if not cae(t[0], t[1], alto) or (k == 'objetos' and t[2] in CARTELES)])
    m.bloqueos = [b for b in m.bloqueos if not cae(b[0], b[1], 5)]


def entrada_cripta():
    n, x, y = ENTRADA_CRIPTA
    m = csmio.leer(ruta_mapa(n))
    m.salidas = [s for s in m.salidas if s[2] not in CRIPTA]
    limpiar(m, x, y, 8, 8, 6)
    # El mausoleo del Cementerio Abandonado (768), con su patio.
    m.capa2.append((x, y + 2, 745))
    paredes = [(i, j) for i in range(-2, 3) for j in range(-4, 0)] + [(-2, 0), (-1, 0), (1, 0), (2, 0), (-2, 1), (-1, 1), (1, 1), (2, 1),
                                                                    (-1, 2), (1, 2)]
    m.bloqueos += [(x + i, y + j) for i, j in paredes]
    for i, j in ((-5, 3), (5, 3), (-5, -3), (5, -3)):
        m.capa3.append((x + i, y + j, 492))
        m.luces.append((x + i, y + j, BLANCO, 2))
        m.bloqueos.append((x + i, y + j))
    for i, j, g in ((-7, 0, 484), (-7, 4, 1127), (7, 0, 485), (7, 4, 258), (-7, -4, 1128), (7, -4, 484)):
        m.capa3.append((x + i, y + j, g))
        m.bloqueos.append((x + i, y + j))
    m.salidas += [(x, y, CRIPTA[0], 50, 86), (x, y + 1, CRIPTA[0], 50, 86)]
    return n, m


def entrada_cavernas():
    n, x, y = ENTRADA_CAVERNAS
    m = csmio.leer(ruta_mapa(n))
    m.salidas = [s for s in m.salidas if s[2] not in CAVERNAS]
    limpiar(m, x, y, 6, 5, 3)
    # La boca de roca de las cuevas (281).
    m.capa2.append((x, y, 7233))
    m.bloqueos += [(x + i, y + j) for i, j in ((-3, -2), (-3, -1), (-3, 0), (-2, -3), (-2, -2), (-2, -1), (-2, 0), (-1, -3), (-1, -2),
                                             (-1, -1), (0, -3), (0, -2), (0, -1), (1, -3), (1, -2), (1, -1), (2, -3), (2, -2),
                                             (2, -1), (2, 0), (3, -2), (3, -1), (3, 0))]
    m.salidas += [(x + i, y, CAVERNAS[0], 50, 91) for i in (-1, 0, 1)]
    return n, m


FUERTE = 748


def fuerte():
    """El Fuerte Krip-Bhûrz (Estrecho Glaciar 213, por barco) estaba construido y vacío: lo toman demonios."""
    m = csmio.leer(ruta_mapa(FUERTE))
    p = Piso.__new__(Piso)
    p.m, p.rng, p.ocupado = m, random.Random(FUERTE), set()
    m.npcs = [t for t in m.npcs if t[2] not in (DEMONIO, ABISAL, BRASA)]
    tapadas = {(b[0], b[1]) for b in m.bloqueos}
    zonas = {'trono': (42, 39, 56, 48), 'patio': (22, 34, 79, 57), 'frente': (22, 65, 78, 71), 'ronda': (12, 21, 90, 78)}
    for zona, lista in (('trono', [(ABISAL, 3)]), ('patio', [(DEMONIO, 7), (BRASA, 6), (ABISAL, 2)]),
                        ('frente', [(DEMONIO, 3), (BRASA, 5)]), ('ronda', [(BRASA, 5), (DEMONIO, 4)])):
        x0, y0, x1, y1 = zonas[zona]
        otras = [z for k, z in zonas.items() if k != zona and z[0] >= x0 and z[2] <= x1]
        p.libre = {(x, y) for x in range(x0, x1 + 1) for y in range(y0, y1 + 1)
                   if (x, y) not in tapadas and not any(a <= x <= c and b <= y <= d for a, b, c, d in otras)}
        if zona == 'ronda':  # el camino de ronda, no la lava de los costados ni los puentes
            p.libre = {(x, y) for x, y in p.libre if 21 <= y <= 24 or 77 <= y <= 79 or 12 <= x <= 15 or 85 <= x <= 88}
        p.criaturas(lista, [(50, 92)], 14)
    return FUERTE, m


# Escalones que quedaban mal adentro de un mismo dungeon: (mapa, {criatura: (cuántas quedan, qué va en las demás)}).
#   849 mezclaba cuervos y murciélagos de nivel 2 y 5 con cíclopes de 27: queda de 12 a 18, con su nivel recomendado.
#   144 y 145, el fondo de Veriil, pasaban de 35 a 57 al cruzar una puerta: 144 queda de 35 a 48, casi todo de 39, y el oro de 145 lo
#   siguen cuidando un Golem de piedra y el de oro.
RETOQUES = [
    (849, {500: (0, 508), 533: (3, 502), 584: (0, 534)}),
    (144, {552: (0, MOMIA), 561: (0, MOMIA), 579: (0, 577)}),
    (145, {552: (1, 577), 561: (0, MATRIARCA), 550: (0, MOMIA)}),
    # D-533: los que mezclaban criaturas de 25 niveles de diferencia en el mismo piso.
    #   117, la Caverna del Pirata: piratas de 42 y 46 con arañas de 23. Queda de 39 a 46.
    (117, {510: (0, 636), 551: (0, 638), 554: (0, 630)}),
    #   209 a 211, Zero: de 39 a 48, de 43 a 51 y de 51 a 65, con el Gran Dragón Negro.
    (209, {584: (0, 616)}),
    (210, {586: (0, 631), 581: (0, 577)}),
    (211, {MATRIARCA: (0, 596)}),
    #   232, el fondo de Cristal, y 250, la Caverna del Dragón: 60 y 66 con protectores de 23 y chamanes de 31.
    (232, {589: (0, 585)}),
    (250, {603: (0, 585)}),
    #   756 y 757, Fârzhé: hombres lobo y demonios de 40 a 45 con brujas de 32.
    (756, {550: (0, MATRIARCA)}),
    (757, {550: (0, MATRIARCA)}),
]


def retocar(n, cambios):
    m = csmio.leer(ruta_mapa(n))
    vistos = {}
    for i, (x, y, k) in enumerate(m.npcs):
        if k in cambios:
            vistos[k] = vistos.get(k, 0) + 1
            if vistos[k] > cambios[k][0]:
                m.npcs[i] = (x, y, cambios[k][1])
    return n, m


def map_dat(salida):
    """El servidor carga `NumMaps` mapas: 851 en el original."""
    s = open(os.path.join(ORIGINAL, 'Dat/Map.dat'), encoding='cp1252', newline='').read()
    # El 859 es la sede de los clanes (clanes_datos.py).
    s, k = re.subn(r'NumMaps=\d+', f'NumMaps={max(CRIPTA + CAVERNAS) + 1}', s)
    assert k == 1
    open(os.path.join(salida, 'Dat/Map.dat'), 'w', encoding='cp1252', newline='').write(s)


def main():
    if '--retoques' in sys.argv:
        # Sólo los escalones: no vuelve a armar los dungeons ni toca NPCs.dat.
        for n, m in (retocar(*r) for r in RETOQUES):
            csmio.escribir(m, os.path.join(EDITADOS, 'Maps', f'mapa{n}.csm'))
            print(n, csmio.nombre(m), len(m.npcs), 'criaturas')
        return
    salida = sys.argv[sys.argv.index('--salida') + 1] if '--salida' in sys.argv else EDITADOS
    for d in ('Maps', 'Dat'):
        os.makedirs(os.path.join(salida, d), exist_ok=True)
    mapas = dict(zip(CRIPTA + CAVERNAS, (f() for f in (cripta_1, cripta_2, cripta_3, cavernas_1, cavernas_2, cavernas_3))))
    mapas.update([entrada_cripta(), entrada_cavernas(), fuerte()] + [retocar(*r) for r in RETOQUES])
    for n, m in mapas.items():
        csmio.escribir(m, os.path.join(salida, 'Maps', f'mapa{n}.csm'))
        print(n, csmio.nombre(m), len(m.npcs), 'criaturas')
    npcs_dat(salida)
    map_dat(salida)


if __name__ == '__main__':
    main()
