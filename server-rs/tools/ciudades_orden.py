#!/usr/bin/env python3
"""Orden de las ciudades (D-539, P-162 a P-166).

Un oficio por local, con mostrador, muebles propios y su cartel; un establo por ciudad; nombres cortos
para los comerciantes y los vendedores de magia vestidos con el mejor equipo de su clase.

    python3 tools/ciudades_orden.py --aplicar          # NPCs.dat, obj.dat (carteles) y los mapas
    python3 tools/ciudades_orden.py --aplicar 1 34     # sólo esos mapas
    python3 tools/ciudades_orden.py --revisar          # todos los comerciantes se alcanzan (error si no)

Los mapas se arman siempre desde los del commit BASE, así que se puede correr las veces que haga falta.
"""
import collections
import json
import os
import re
import subprocess
import sys
from pathlib import Path

AQUI = Path(__file__).resolve().parent
sys.path.insert(0, str(AQUI))
import csmio  # noqa: E402

RAIZ = AQUI.parents[1]
BASE = '022f649'
MUEBLES = json.loads((AQUI / 'graficos_nuevos' / 'muebles.json').read_text())
# Muebles que ya tenía el juego: clave -> (gráfico, baldosas).
MUEBLES |= {
    'biblioteca': (26936, 3), 'estante_libros': (26934, 1), 'ropero': (26938, 1), 'vinos': (29312, 3),
    'escritorio': (26932, 2), 'comoda': (21001, 1), 'tocador': (21005, 1), 'chimenea': (21004, 2),
    'mesa_larga': (678, 7), 'barril': (12308, 2), 'cofre': (17502, 1), 'yunque': (600, 1),
    'maceta': (653, 1), 'columna': (19309, 1), 'antorcha': (0, 1), 'silla': (586, 1), 'bolsas': (580, 1),
    'balde': (595, 1), 'olla': (592, 1), 'caballo': (19031, 1), 'cerca': (630, 4), 'cerca_v': (629, 1),
    'poste': (5753, 1), 'cristales': (7160, 1), 'cruz': (16761, 1), 'reja': (154, 3),
}
ALFOMBRA = 21002  # capa 2
LUCES_DE_PARED = set(range(29659, 29672))  # quedan cuando se vacía un local
CAMAS = ((524, 2), (21003, 2), (26930, 2))
ANTORCHAS = {1324, 1325, 1326, 1327}  # objetos: ídem

# ------------------------------------------------------------------ carteles nuevos (obj.dat)
CARTELES = {
    'establo': (2030, 'cartel_establo', 'Establo. Caballos y otras monturas para tus viajes.'),
    'subastas': (2031, 'cartel_subastas', 'Casa de subastas. Vende lo tuyo y puja por lo de los demás.'),
    'clanes': (2032, 'cartel_clanes', 'Clanes. Funda el tuyo, guarda en su bóveda y organiza a su gente.'),
    'general': (2033, 'cartel_general', 'Almacén general. Runas, ropa y herramientas para empezar.'),
    'taberna': (2034, 'cartel_taberna', 'Taberna. Bebidas para el camino.'),
    'armas': (2035, 'cartel_armas', 'Armas de excelente calidad, forjadas con los mejores metales.'),
    'intendencia': (2036, 'cartel_intendencia', 'Intendencia. Equipo de facción para quienes se lo ganaron.'),
}
# Los que ya estaban en el juego.
CARTEL = {k: v[0] for k, v in CARTELES.items()} | {
    'comidas': 259, 'sastreria': 33, 'alquimia': 59, 'carpinteria': 61, 'magia': 221, 'pesca': 222,
    'banco': 258, 'templo': 260, 'armaduras': 134, 'mineria': 209, 'veterinaria': 859,
}

# ------------------------------------------------------------------ comerciantes
MAGIA = {47: 2, 154: 1, 156: 9, 157: 6, 61: 18, 104: 7}  # NPC -> clase
GENERAL, SOPORTE, CAZA = 51, 46, 31
BANCO, CLANES, ALMACEN, CABALLOS, SUBASTAS = 24, 643, 80, 147, 164
# El vendedor de la Tienda Legión (D-550): un puesto al aire libre cerca de donde deja la runa.
TIENDA = 658
PUESTO_TIENDA = {1: (52, 43), 34: (41, 86), 59: (45, 45), 62: (66, 44), 151: (56, 74), 184: (57, 44), 194: (56, 81),
                 180: (33, 71), 20: (52, 61)}
CARPINTERO, MINERO = 44, 48


def nombre_corto(num, nombre):
    """Nombre nuevo de un comerciante, o `None` si queda igual."""
    fijos = {47: 'Magia Mago', 154: 'Magia Clérigo', 156: 'Magia Paladín', 157: 'Magia Bardo',
             61: 'Magia Nigromante', 104: 'Magia Druida', CAZA: 'Manuales', SOPORTE: 'Magia Soporte',
             GENERAL: 'Magia General', CLANES: 'Clanes', ALMACEN: 'General', CABALLOS: 'Caballos',
             SUBASTAS: 'Subastas', 14: 'Pociones', 50: 'Bebidas', 15: 'Bebidas', 43: 'Bebidas'}
    if num in fijos:
        return fijos[num]
    if 'Gremio' in nombre:  # los del Battle
        return None
    for viejo, nuevo in (('Herrero de Armaduras', 'Armaduras'), ('Herrero de Armas', 'Armas'), ('Sastre', 'Sastre'),
                         ('Pirata de ', 'Pirata'), ('Intendente Mayor', 'Intendente Mayor'), ('Intendente', 'Intendente')):
        if nombre.startswith(viejo):
            return nuevo if nuevo != nombre else None
    return None


# Qué comerciante es cada uno, por el principio de su nombre en NPCs.dat del commit BASE.
OFICIOS = {'armas': ('Herrero de Armas',), 'armaduras': ('Herrero de Armaduras', 'Herrero Armaduras'), 'sastre': ('Sastre',),
           'carpintero': ('Carpintero',), 'minero': ('Minero',), 'pociones': ('Alquimista',), 'comidas': ('Comidas',),
           'bebidas': ('Tabernero',), 'pescador': ('Pescador',), 'general': ('Vendedor General',), 'banco': ('Banquero',),
           'clanes': ('Maestre de Clanes',), 'caballos': ('Vendedor de Caballos',), 'subastas': ('Subastador',)}

# Lo que va contra la pared del fondo en cada tipo de local, en orden de preferencia.
STOCK = {
    'banco': ('caja_fuerte', 'boveda', 'caja_fuerte', 'monedas', 'cofre'),
    'clanes': ('escudos', 'armadura', 'escudos', 'armadura'),
    'magia': ('estante_libros', 'biblioteca', 'orbe', 'biblioteca', 'atril', 'cristal', 'estante_libros'),
    'pociones': ('pociones', 'alquimia', 'pociones', 'olla', 'estante_libros'),
    'sastre': ('telas', 'telar', 'telas', 'maniqui_rojo', 'maniqui_azul', 'ropero'),
    'armas': ('armero', 'forja', 'armero', 'escudos', 'yunque'),
    'armaduras': ('armadura', 'yunque', 'forja', 'armadura', 'escudos', 'armadura', 'armadura'),
    'carpintero': ('tablones', 'banco_madera', 'tablones', 'silla', 'banco_madera'),
    'minero': ('mineral', 'mineral', 'balde', 'mineral'),
    'general': ('mercancias', 'cajones', 'mercancias', 'barril', 'bolsas', 'balde'),
    'comidas': ('cajones', 'comida', 'pescado', 'cajones', 'olla', 'bolsas'),
    'bebidas': ('vinos', 'barril', 'vinos', 'barril', 'balde'),
    'subastas': ('caja_fuerte', 'monedas', 'atril_remate', 'cofre', 'armero', 'maniqui_azul', 'maceta'),
    'pescador': ('pescado', 'barril', 'pescado', 'balde'),
    'intendencia': ('armadura', 'escudos', 'armero', 'armadura', 'escudos', 'armadura'),
    'casa': ('chimenea', 'estante_libros', 'ropero', 'comoda', 'tocador', 'vinos', 'maceta'),
}
# Los muebles que se usan son objetos: el herrero funde en la fragua y forja en el yunque.
FRAGUA_NUEVA = 2037
MOSTRADOR = {MUEBLES[k][0] for k in ('mostrador_izq', 'mostrador_centro', 'mostrador_der')}
UTILES = {'forja': FRAGUA_NUEVA, 'yunque': 384}
# Lo propio de cada vendedor de magia por clase.
TEMA = {47: 'cristal', 154: 'altar', 156: 'escudos', 157: 'laud', 61: 'altar_oscuro', 104: 'plantas', CAZA: 'blanco'}


# ------------------------------------------------------------------ mapas
def ruta(n, carpeta='datos-editados'):
    d = RAIZ / carpeta / 'Maps'
    for f in (f'mapa{n}.csm', f'Mapa{n}.csm'):
        if (d / f).exists():
            return d / f
    return None


def leer_base(n):
    p = ruta(n)
    if p:
        rel = p.relative_to(RAIZ).as_posix()
        r = subprocess.run(['git', 'show', f'{BASE}:{rel}'], cwd=RAIZ, capture_output=True)
        if r.returncode == 0:
            t = AQUI / f'.base{n}.csm'
            t.write_bytes(r.stdout)
            try:
                return csmio.leer(t)
            finally:
                t.unlink()
    return csmio.leer(ruta(n, 'Servidor'))


_NOMBRES = None


def nombres_base():
    global _NOMBRES
    if _NOMBRES is None:
        t = subprocess.run(['git', 'show', f'{BASE}:datos-editados/Dat/NPCs.dat'], cwd=RAIZ, capture_output=True,
                           check=True).stdout.decode('cp1252').replace('\r', '')
        _NOMBRES = {int(a): m.group(1).strip() for a, b in re.findall(r'(?ms)^\[NPC(\d+)\](.*?)(?=^\[NPC|\Z)', t)
                    if (m := re.search(r'(?mi)^Name=(.*)$', b))}
    return _NOMBRES


class Ciudad:
    """Un mapa y las operaciones para acomodarlo. Las coordenadas son las del juego."""

    def __init__(self, n):
        self.n, self.m = n, leer_base(n)
        self.puestos = []
        self.base_npcs = list(self.m.npcs)
        self.casas = 0

    # --- sacar
    def vaciar(self, x0, y0, x1, y1, capas=(2, 3), bloqueos=True, objetos=True):
        """Saca muebles, alfombras, bloqueos y objetos de un rectángulo (no las puertas ni los comerciantes)."""
        d = lambda r: x0 <= r[0] <= x1 and y0 <= r[1] <= y1
        for c in capas:
            setattr(self.m, f'capa{c}', [r for r in getattr(self.m, f'capa{c}') if not d(r) or r[2] in LUCES_DE_PARED])
        puertas = {(o[0], o[1]) for o in self.m.objetos if es_puerta(o[2])}
        if bloqueos:
            self.m.bloqueos = [b for b in self.m.bloqueos if not d(b) or (b[0], b[1]) in puertas]
        if objetos:
            self.m.objetos = [o for o in self.m.objetos if not d(o) or es_puerta(o[2]) or o[2] in ANTORCHAS]

    def quitar_npc(self, num, x=None, y=None):
        n = len(self.m.npcs)
        self.m.npcs = [r for r in self.m.npcs if r[2] != num or (x is not None and (r[0], r[1]) != (x, y))]
        assert len(self.m.npcs) < n, (self.n, 'no está el NPC', num, x, y)

    # --- poner
    def bloquear(self, x, y):
        if (x, y) not in {(b[0], b[1]) for b in self.m.bloqueos}:
            self.m.bloqueos.append((x, y))

    def liberar(self, *pos):
        self.m.bloqueos = [b for b in self.m.bloqueos if (b[0], b[1]) not in pos]

    def mueble(self, clave, x, y, bloquea=True):
        """El mueble ocupa de `x` (la baldosa de más a la izquierda) a `x + baldosas - 1`, en la fila `y`."""
        grh, n = MUEBLES[clave] if isinstance(clave, str) else clave
        if clave in UTILES:
            self.m.objetos.append((x + (n - 1) // 2, y, UTILES[clave], 1))
        else:
            self.m.capa3.append((x + (n - 1) // 2, y, grh))
        if bloquea:
            for i in range(n):
                self.bloquear(x + i, y)

    def alfombra(self, x, y, grh=ALFOMBRA):
        self.m.capa2.append((x, y, grh))

    def mostrador(self, x0, x1, y):
        for x in range(x0, x1 + 1):
            self.mueble('mostrador_izq' if x == x0 else 'mostrador_der' if x == x1 else 'mostrador_centro', x, y)

    def npc(self, num, x, y, sacar=True):
        """Pone al comerciante `num` en `(x, y)`; con `sacar`, es el único de esa clase en el mapa."""
        if sacar:
            self.m.npcs = [r for r in self.m.npcs if r[2] != num]
        assert not [r for r in self.m.npcs if (r[0], r[1]) == (x, y)], (self.n, 'ya hay un NPC en', x, y)
        self.liberar((x, y))
        self.m.npcs.append((x, y, num))
        self.puestos.append((num, x, y))

    def cartel(self, x, y, cual):
        """Cambia (o pone) el cartel de `(x, y)`."""
        sin = lambda l: [r for r in l if (r[0], r[1]) != (x, y)]
        self.m.objetos = sin(self.m.objetos)
        self.m.capa3 = [r for r in self.m.capa3 if (r[0], r[1]) != (x, y) or r[2] not in (547, 551, 552, 553)]
        self.m.objetos.append((x, y, CARTEL[cual], 1))
        self.bloquear(x, y)

    def sin_cartel(self, x, y):
        self.m.objetos = [r for r in self.m.objetos if (r[0], r[1]) != (x, y)]
        self.liberar((x, y))

    def fila(self, y, **muebles):
        """`fila(30, pociones=50, alquimia=54)`: varios muebles contra la misma pared."""
        for k, x in muebles.items():
            for xi in x if isinstance(x, (tuple, list)) else (x,):
                self.mueble(k, xi, y)

    def cerca(self, x0, x1, y):
        for i, x in enumerate(range(x0, x1 + 1)):
            self.mueble('cerca_a' if i % 2 == 0 else 'cerca_b', x, y)

    def cerca_v(self, x, y0, y1):
        for y in range(y0, y1 + 1):
            self.mueble('cerca_v', x, y)

    def establo(self, x, y, xv, yv, x0, x1, izq=None, der=None, caballos=(), heno=(), bebedero=None, montura=None):
        """Caballeriza con el frente en la fila `y` (7 baldosas desde `x`) y un corral adelante, cerrado por
        una cerca de `x0` a `x1` en la fila `yv + 1`; el vendedor atiende en `(xv, yv)` detrás del mostrador.
        `izq`/`der` son `(x, y0, y1)` de las cercas de costado (donde no hay pared)."""
        self.mueble('establo', x, y)
        for yy in (y - 1, y - 2):
            for xx in range(x, x + 7):
                self.bloquear(xx, yy)
        if xv - 2 >= x0:
            self.cerca(x0, xv - 2, yv + 1)
        self.mostrador(xv - 1, xv + 1, yv + 1)
        if xv + 2 <= x1:
            self.cerca(xv + 2, x1, yv + 1)
        for lado in (izq, der):
            if lado:
                self.cerca_v(*lado)
        for cx, cy in caballos:
            self.mueble('caballo', cx, cy)
        for cx, cy in heno:
            self.mueble('heno', cx, cy)
        if bebedero:
            self.mueble('bebedero', *bebedero)
        if montura:
            self.mueble('montura', *montura)
        self.npc(CABALLOS, xv, yv)

    def oficio(self, cual, x=None, y=None):
        """El número del comerciante de ese oficio que ya tiene la ciudad (el primero, o el de `(x, y)`)."""
        for r in self.base_npcs:
            if any(nombres_base().get(r[2], '').startswith(o) for o in OFICIOS[cual]) and (x is None or (r[0], r[1]) == (x, y)):
                return r[2]
        raise KeyError((self.n, cual))

    def estantes(self, tipo, x0, x1, y, libres=(), giro=0):
        """Llena la pared del fondo (fila `y`, de `x0` a `x1`) con lo del oficio, sin tapar las columnas `libres`."""
        cola = list(STOCK[tipo][giro:] + STOCK[tipo][:giro]) * 4
        x = x0
        while x <= x1:
            hueco = 0
            while x + hueco <= x1 and x + hueco not in libres:
                hueco += 1
            if not hueco:
                x += 1
                continue
            i = next((i for i, k in enumerate(cola) if MUEBLES[k][1] <= hueco), None)
            if i is None:
                x += 1
                continue
            k = cola.pop(i)
            self.mueble(k, x, y)
            x += MUEBLES[k][1]

    def local(self, tipo, x0, x1, y, fondo=1, num=None, centro=None, ancho=None, vaciar=True, giro=0):
        """Un local: estantes contra la pared (fila `y`), el vendedor `fondo` filas más adelante y el mostrador
        delante de él. `fondo=0`: el vendedor está entre los estantes. `num`: uno o varios comerciantes."""
        nums = [num if num is not None else self.oficio(tipo)] if not isinstance(num, (list, tuple)) else list(num)
        yv = y + fondo
        if vaciar:
            self.vaciar(x0, y, x1, yv + 1)
        centro = (x0 + x1) // 2 if centro is None else centro
        ancho = ancho or min(5, x1 - x0 + 1)
        if len(nums) == 1:
            cols = [centro]
        else:
            paso = 4
            cols = [centro - paso * (len(nums) - 1) // 2 + paso * i for i in range(len(nums))]
            ancho = max(ancho, cols[-1] - cols[0] + 3)
        self.estantes(tipo, x0, x1, y, cols if fondo == 0 else (), giro)
        for k, x in zip(nums, cols):
            self.npc(k, x, yv)
        a = max(x0, (cols[0] + cols[-1]) // 2 - (ancho - 1) // 2)
        self.mostrador(a, min(x1, a + ancho - 1), yv + 1)

    def herreria(self, yunque):
        """El yunque a la vista, para los locales donde detrás del mostrador no se vería; los tapados se sacan."""
        tapados = {(r[0], r[1] - 1) for r in self.m.capa3 if r[2] in MOSTRADOR} | {(r[0], r[1] - 1) for r in self.m.npcs}
        self.m.objetos = [r for r in self.m.objetos if r[2] != 384 or (r[0], r[1]) not in tapados]
        self.m.objetos.append((*yunque, 384, 1))
        self.bloquear(*yunque)

    def puesto_magia(self, num, x, y):
        """El puesto de una clase: lo suyo detrás, el vendedor y un mostrador de tres baldosas."""
        k = TEMA[num]
        self.mueble(k, x - (MUEBLES[k][1] - 1) // 2, y - 1)
        self.npc(num, x, y)
        self.mostrador(x - 1, x + 1, y + 1)

    def puesto_tienda(self, x, y):
        """El puesto de la Tienda Legión: 4 x 2 baldosas desde `(x, y)`, que tienen que estar libres."""
        z = {(a, b) for a in range(x, x + 4) for b in (y, y + 1)}
        mal = z & ({(r[0], r[1]) for k in (self.m.bloqueos, self.m.objetos, self.m.npcs, self.m.salidas, self.m.capa3) for r in k})
        assert not mal, (self.n, 'ocupado', sorted(mal))
        self.mueble('maniqui_azul', x, y)
        self.npc(TIENDA, x + 2, y)
        self.mueble('cofre', x, y + 1)
        self.mostrador(x + 1, x + 3, y + 1)

    def casa(self, x, y):
        """Una cabaña sin comercio (7 x 4), amueblada como vivienda."""
        self.vaciar(x, y, x + 6, y + 3)
        self.casas += 1
        k = self.casas % 3
        self.fila(y, ropero=x, comoda=x + 6)
        self.mueble(('estante_libros', 'tocador', 'maceta')[k], x + 4, y)
        self.mueble(CAMAS[k], x + 1, y + 2)
        self.mueble('mesa', x + 3, y + 2)

    def vivienda(self, x0, y0, x1, y1):
        """Una casa grande sin comercio: muebles contra la pared, la mesa al medio y la cama contra el costado.
        Cada una arranca la lista de muebles en otro lado, así no son todas iguales."""
        self.vaciar(x0, y0, x1, y1)
        self.casas += 1
        k = self.casas % 5
        self.estantes('casa', x0, x1, y0, giro=k)
        self.alfombra((x0 + x1) // 2, y0 + 4)
        self.mueble('mesa', (x0 + x1) // 2, y0 + 3)
        self.mueble(CAMAS[k % 3], x1 - 1 if k % 2 else x0, y0 + 4)

    def mover(self, x, y, nx, ny):
        """Corre un NPC (un guardia) que quedaría arriba de un mueble."""
        i = next(i for i, r in enumerate(self.m.npcs) if (r[0], r[1]) == (x, y))
        self.m.npcs[i] = (nx, ny, self.m.npcs[i][2])

    def cabana(self, x, y, tipo, vendedores=(), mostrador=True):
        """Local en una cabaña de madera (interior de 7 x 4 desde `(x, y)`, puerta en `(x + 5, y + 4)`).
        `tipo` son los muebles de la pared del fondo: `[(mueble, columna)]`."""
        self.vaciar(x, y, x + 6, y + 3)
        for k, dx in tipo:
            self.mueble(k, x + dx, y)
        for num, dx in vendedores:
            self.npc(num, x + dx, y)
        if vendedores and mostrador:
            self.mostrador(x + 1, x + 5, y + 1)


_OBJ = None


def objeto(n):
    """Los campos (en minúscula) del objeto `n` de obj.dat."""
    global _OBJ
    if _OBJ is None:
        t = (RAIZ / 'datos-editados/Dat/obj.dat').read_text(encoding='utf-16')
        _OBJ = {int(a): {k.lower(): v.strip() for k, v in re.findall(r'(?m)^(\w+)=(.*)$', b)}
                for a, b in re.findall(r'(?ms)^\s*\[OBJ(\d+)\](.*?)(?=^\s*\[OBJ|\Z)', t)}
    return _OBJ.get(n, {})


def es_puerta(obj):
    return objeto(obj).get('objtype') == '6'


def con_llave(obj):
    return es_puerta(obj) and objeto(obj).get('llave') == '1'


def sin_llave(obj):
    """La misma puerta, cerrada pero sin llave. La 856 apunta a dos objetos que ya no son puertas (los pisó la
    runa 854): en ese caso, otra con el mismo dibujo."""
    i = int(objeto(obj)['indexcerrada'])
    if es_puerta(i):
        return i
    return next(k for k, v in sorted(_OBJ.items()) if v.get('objtype') == '6' and v.get('llave') == '0' and v.get('abierta') == '1'
                and v.get('grhindex') == objeto(obj)['grhindex'] and es_puerta(int(v['indexabierta'])))


# ------------------------------------------------------------------ por dónde se camina
def es_agua(m, x, y, c2):
    g = m.l1[(y - m.tam[3]) * (m.tam[0] - m.tam[1] + 1) + x - m.tam[1]]
    return (1505 <= g <= 1520 or 5665 <= g <= 5680 or 13547 <= g <= 13562) and (x, y) not in c2


def caminar(m, desde, llaves=False):
    """`{(x, y): anterior}` de todo lo que se alcanza a pie; las puertas se abren, salvo las que tienen llave."""
    x1, x0, y1, y0 = m.tam
    bl = {(b[0], b[1]) for b in m.bloqueos}
    c2 = {(r[0], r[1]) for r in m.capa2}
    paso = {(o[0] + d, o[1]) for o in m.objetos if es_puerta(o[2]) and (llaves or not con_llave(o[2])) for d in (0, -1)}
    libre = lambda t: x0 <= t[0] <= x1 and y0 <= t[1] <= y1 and (t not in bl or t in paso) and not es_agua(m, *t, c2)
    ant = {t: None for t in desde if libre(t)}
    cola = collections.deque(ant)
    while cola:
        x, y = cola.popleft()
        for a, b in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            t = (x + a, y + b)
            if t not in ant and libre(t):
                ant[t] = (x, y)
                cola.append(t)
    return ant


_LLEGADAS = None
_ORIGENES = collections.defaultdict(set)


def llegadas(n):
    """Dónde aparece la gente en el mapa `n`: salidas de los demás mapas y punto de hogar."""
    global _LLEGADAS
    if _LLEGADAS is None:
        _LLEGADAS = collections.defaultdict(set)
        for l in (RAIZ / 'docs-migracion/MUNDO-SALIDAS.csv').read_text(encoding='utf-8').splitlines()[1:]:
            _LLEGADAS[int(l.split(',')[1])].add(int(l.split(',')[0]))
        _ORIGENES.update({k: set(v) for k, v in _LLEGADAS.items()})
    if isinstance(next(iter(_LLEGADAS[n]), None), int):
        pos = set()
        for o in _LLEGADAS[n]:
            # El piso de arriba de una casa: si sólo se entra desde acá, volver no es llegar (en Orac tapaba cuatro locales con llave).
            if _ORIGENES[o] == {n}:
                continue
            p = ruta(o) or ruta(o, 'Servidor')
            pos |= {(s[3], s[4]) for s in csmio.leer(p).salidas if s[2] == n and o != n}
        _LLEGADAS[n] = pos
    t = (RAIZ / 'datos-editados/Dat/Ciudades.Dat').read_text(encoding='cp1252')
    hogar = {(int(x), int(y)) for x, y, k in re.findall(r'(?i)X=(\d+)\s+Y=(\d+)\s+MAPA=(\d+)', t) if int(k) == n}
    return _LLEGADAS[n] | hogar


def cliente_de(m, ant, x, y, radio=3):
    """La baldosa más cercana desde donde se le puede comprar al de `(x, y)`: bajo el mismo techo y a no más
    de `radio` pasos (lo que pide el servidor)."""
    tr = {(a, b): t for a, b, t in m.triggers if t >= 20}
    op = [(abs(a - x) + abs(b - y), (a, b)) for a in range(x - radio, x + radio + 1) for b in range(y - radio, y + radio + 1)
          if 0 < abs(a - x) + abs(b - y) <= radio and (a, b) in ant and tr.get((a, b)) == tr.get((x, y))]
    return min(op, default=(None, None))


def comerciantes(m):
    """`(x, y, num)` de los que atienden: venden, guardan, subastan, curan o llevan los clanes."""
    fijos = {BANCO, CLANES, SUBASTAS, 5, 121}
    return [r for r in m.npcs if r[2] in fijos or r[2] in _venden()]


_VENDEN = None


def _venden():
    global _VENDEN
    if _VENDEN is None:
        t = (RAIZ / 'datos-editados/Dat/NPCs.dat').read_text(encoding='cp1252')
        _VENDEN = {int(a) for a, b in re.findall(r'(?ms)^\[NPC(\d+)\](.*?)(?=^\[NPC|\Z)', t) if re.search(r'(?mi)^Comercia=1', b)}
    return _VENDEN


def abrir_puertas(c):
    """Los locales no pueden estar cerrados con llave: cambia por la puerta sin llave las que separan a un
    comerciante de la calle. Las casas particulares siguen cerradas."""
    m = c.m
    for x, y, num in comerciantes(m):
        if cliente_de(m, caminar(m, llegadas(c.n)), x, y)[1]:
            continue
        ant = caminar(m, llegadas(c.n), llaves=True)
        t = cliente_de(m, ant, x, y)[1]
        camino = set()
        while t:
            camino.add(t)
            t = ant[t]
        for i, o in enumerate(m.objetos):
            if con_llave(o[2]) and ({(o[0], o[1]), (o[0] - 1, o[1])} & camino):
                m.objetos[i] = (o[0], o[1], sin_llave(o[2]), *o[3:])
                print('   puerta sin llave en', c.n, (o[0], o[1]))


def revisar(n, m=None):
    """Errores de la ciudad `n`: comerciantes a los que no se llega, llegadas tapadas, lugares que se perdieron."""
    m = m or csmio.leer(ruta(n))
    base, nom, err = leer_base(n), nombres_base(), []
    bl = {(b[0], b[1]) for b in m.bloqueos}
    ini = llegadas(n)
    err += [f'llegada tapada {t}' for t in sorted(ini) if t in bl and t not in {(b[0], b[1]) for b in base.bloqueos}]
    ant = caminar(m, ini)
    vistos = collections.Counter(r[2] for r in comerciantes(m))
    for x, y, num in comerciantes(m):
        d, _ = cliente_de(m, ant, x, y)
        if d is None:
            err.append(f'no se llega a {nom.get(num)} en {(x, y)}')
        if vistos[num] > 1:
            err.append(f'{nom.get(num)} repetido en {(x, y)}')
        if (x, y) in bl:
            err.append(f'{nom.get(num)} sobre un bloqueo en {(x, y)}')
    # El yunque es bajo: detrás de un mostrador o de un vendedor no se ve.
    tapa = lambda k: {(r[0], r[1] - 1) for r in k.capa3 if r[2] in MOSTRADOR} | {(r[0], r[1] - 1) for r in k.npcs}
    utiles = lambda k: {objeto(o[2])['objtype'] for o in k.objetos if objeto(o[2]).get('objtype') in ('10', '27', '28')
                        and (o[2] == FRAGUA_NUEVA or (o[0], o[1]) not in tapa(k))}
    err += [f"falta {dict([('10', 'el foro'), ('27', 'un yunque'), ('28', 'una fragua')])[t]}" for t in sorted(utiles(base) - utiles(m))]
    pos = collections.Counter((r[0], r[1]) for r in m.npcs)
    err += [f'dos NPC en {t}' for t, k in pos.items() if k > 1]
    err += [f'{nom.get(r[2])} sobre un bloqueo en {(r[0], r[1])}' for r in m.npcs
            if (r[0], r[1]) in bl and tuple(r) not in {tuple(b) for b in base.npcs}]
    falta = collections.Counter(r[2] for r in base.npcs) - collections.Counter(r[2] for r in m.npcs)
    err += [f'AVISO falta {nom.get(k)} ({k}) x{v}' for k, v in falta.items()]
    # Zonas que antes se caminaban y ahora no (los corrales y el lado de adentro de los mostradores son chicos).
    perdido = {t for t in caminar(base, ini) if t not in ant and t not in bl}
    while perdido:
        zona, cola = set(), [perdido.pop()]
        while cola:
            x, y = cola.pop()
            zona.add((x, y))
            for t in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
                if t in perdido:
                    perdido.discard(t)
                    cola.append(t)
        corral = any((x + a, y) in zona for x, y, g in m.capa3 if g == MUEBLES['caballo'][0] for a in (-1, 1))
        if len(zona) > 25 and not corral:
            err.append(f'zona perdida de {len(zona)} baldosas cerca de {min(zona)}')
    a = {(s[0], s[1]) for s in base.salidas if (s[0], s[1]) in caminar(base, ini)}
    err += [f'salida tapada {t}' for t in sorted(a) if t not in ant]
    return err


# ------------------------------------------------------------------ ciudades
def ullathorpe(c):
    # Banco: la bóveda detrás del banquero y, al lado, la mesa de los clanes.
    c.vaciar(68, 36, 77, 39)
    c.fila(36, caja_fuerte=68, boveda=69, cofre=72, escudos=75)
    c.npc(BANCO, 70, 37); c.mostrador(68, 72, 38)
    c.npc(CLANES, 76, 37); c.mueble('mesa_guerra', 75, 38)
    # Mercado: un puesto en cada esquina de la fuente.
    c.vaciar(43, 52, 46, 64); c.vaciar(60, 52, 63, 64)
    c.fila(52, vinos=43, mercancias=61)
    c.npc(c.oficio('bebidas'), 45, 54); c.mostrador(43, 46, 55); c.mueble('barril', 43, 54)
    c.npc(ALMACEN, 62, 54); c.mostrador(60, 63, 55)
    c.fila(59, cajones=43, pescado=45, banco_madera=60, tablones=62)
    c.npc(c.oficio('comidas'), 45, 61); c.mostrador(43, 46, 62); c.mueble('comida', 43, 60)
    c.npc(c.oficio('carpintero'), 62, 61); c.mostrador(60, 63, 62)
    # Alquimia y sastrería.
    c.vaciar(70, 52, 76, 58); c.vaciar(78, 53, 83, 58)
    c.fila(52, pociones=(70, 75), alquimia=72)
    c.npc(c.oficio('pociones'), 73, 54); c.mostrador(71, 75, 55); c.mueble('olla', 70, 57)
    c.fila(53, telas=(78, 82), telar=80)
    c.npc(c.oficio('sastre'), 81, 54); c.mostrador(79, 83, 55); c.mueble('maniqui_rojo', 78, 55); c.mueble('maniqui_azul', 83, 58)
    # Herrería: la forja en el medio, armas a la izquierda y armaduras a la derecha; el minero, aparte.
    c.vaciar(70, 72, 74, 73); c.vaciar(70, 74, 83, 77)
    c.fila(72, mineral=(70, 73))
    c.npc(c.oficio('minero'), 72, 73); c.mostrador(70, 73, 74)
    c.fila(74, armero=76, forja=79, armadura=(82, 83))
    c.npc(c.oficio('armas'), 77, 75); c.mostrador(76, 78, 76); c.mueble('yunque', 80, 76); c.npc(c.oficio('armaduras'), 82, 75); c.mostrador(81, 83, 76)
    # Magia, al lado del mercado (era una casa vacía); la vieja queda de vivienda.
    c.cabana(58, 75, [('estante_libros', 0), ('biblioteca', 2), ('cristal', 6)], [(GENERAL, 1), (SOPORTE, 5)])
    c.cartel(61, 81, 'magia')
    c.cabana(42, 75, [('caja_fuerte', 0), ('cofre', 1), ('atril_remate', 2), ('monedas', 4)], [(SUBASTAS, 3)])
    c.cartel(43, 81, 'subastas')
    # Establo, entre el templo y el banco.
    c.vaciar(58, 30, 66, 43); c.vaciar(59, 47, 59, 47)
    c.establo(59, 34, 62, 41, 58, 66, izq=(57, 41, 42), caballos=((59, 37), (63, 38), (65, 36)),
              heno=((64, 40),), bebedero=(60, 39), montura=(58, 41))
    c.cartel(60, 43, 'establo')


def nix(c):
    c.vaciar(16, 41, 30, 43); c.mover(23, 41, 23, 43)
    c.estantes('banco', 16, 23, 41); c.estantes('clanes', 26, 30, 41)
    c.npc(BANCO, 18, 42); c.mostrador(16, 20, 43)
    c.npc(CLANES, 28, 42); c.mueble('mesa_guerra', 27, 43)
    # La herrería junta armas y armaduras; en la cabaña que queda libre va el almacén, sobre la calle principal.
    c.vaciar(63, 28, 81, 30)
    c.local('armas', 63, 70, 28, 0, centro=66, vaciar=False); c.local('armaduras', 74, 81, 28, 0, centro=78, vaciar=False)
    c.cartel(74, 35, 'armas'); c.cartel(70, 35, 'armaduras')
    c.local('general', 38, 44, 30, 0); c.cartel(37, 36, 'general')
    c.local('sastre', 50, 56, 30, 0)
    c.local('carpintero', 37, 43, 42, 0); c.local('pociones', 47, 53, 42, 0); c.local('minero', 57, 63, 42, 0)
    c.local('subastas', 67, 73, 42, 0); c.cartel(68, 48, 'subastas')
    c.local('magia', 38, 44, 60, 0, (GENERAL, SOPORTE)); c.cartel(39, 67, 'magia')
    c.local('pescador', 38, 44, 74, 0)
    # Los intendentes tenían que compartir la cabaña del carpintero.
    a, b = [r[2] for r in c.base_npcs if nombres_base()[r[2]].startswith('Intendente')]
    c.local('intendencia', 50, 56, 58, 0, (a, b)); c.cartel(57, 64, 'intendencia')
    # Establo en el campo cercado del sur.
    c.vaciar(66, 72, 82, 85); c.vaciar(81, 88, 81, 88); c.vaciar(73, 91, 73, 91)
    c.cerca(66, 82, 72)
    c.establo(71, 77, 74, 84, 67, 81, izq=(66, 73, 85), der=(82, 73, 85), caballos=((69, 79), (73, 80), (78, 79), (80, 82)),
              heno=((79, 76), (68, 76)), bebedero=(70, 82), montura=(76, 83))
    c.cartel(71, 87, 'establo')
    for x, y in ((14, 18), (56, 15), (67, 15), (78, 15), (25, 27), (60, 58), (71, 58)):
        c.casa(x, y)


def banderbill(c):
    c.npc(121, 18, 12)  # la veterinaria estaba en la calle, afuera del templo
    c.local('general', 85, 90, 43, 1); c.cartel(85, 52, 'general')
    c.quitar_npc(SUBASTAS)
    c.local('armas', 51, 60, 56, 2, centro=55)
    c.local('magia', 85, 91, 59, 1, (GENERAL, SOPORTE))
    c.local('pociones', 24, 31, 77, 2); c.local('minero', 33, 39, 77, 2)
    c.local('sastre', 46, 53, 77, 2); c.local('carpintero', 55, 61, 77, 2)
    c.local('armaduras', 68, 78, 77, 2, centro=71)
    # La casa grande de la magia: un puesto por clase a los dos lados del pasillo.
    c.vaciar(81, 77, 91, 89)
    for num, x, y in ((47, 82, 79), (154, 90, 79), (61, 82, 83), (156, 90, 83), (104, 82, 87), (157, 90, 87), (CAZA, 86, 87)):
        c.puesto_magia(num, x, y)
    # Establo en el parque del norte, sobre la calle de las casas.
    c.vaciar(60, 9, 70, 16)
    c.establo(62, 12, 65, 15, 60, 70, izq=(59, 13, 16), der=(71, 13, 16), caballos=((61, 14), (68, 14)),
              heno=((69, 12),), bebedero=(62, 15), montura=(67, 15))
    c.cartel(69, 17, 'establo')
    for x, y, y1 in ((62, 22, 30), (73, 22, 30), (84, 22, 30), (10, 37, 43), (21, 37, 43), (10, 56, 64), (21, 56, 64),
                     (32, 56, 64), (10, 77, 83)):
        c.vivienda(x + 1, y, x + 7, y1)
    # El mesón: cada uno detrás de su mostrador.
    c.npc(c.oficio('comidas'), 70, 45); c.mostrador(69, 71, 46)
    c.fila(43, vinos=77); c.npc(c.oficio('bebidas'), 77, 45); c.mostrador(76, 78, 46)


def distrito_real(c):
    c.vaciar(16, 23, 34, 25)
    c.estantes('banco', 16, 23, 23); c.npc(BANCO, 19, 24); c.mostrador(17, 21, 25)
    c.estantes('clanes', 28, 34, 23); c.npc(CLANES, 31, 24); c.mueble('mesa_guerra', 30, 25)
    c.fila(30, monedas=(12, 17), cofre=(15, 16), caja_fuerte=14)
    c.quitar_npc(SOPORTE)  # ya está en Banderbill Central; acá quedaba suelto en el jardín
    c.vaciar(18, 74, 32, 76)
    c.npc(SUBASTAS, 25, 75); c.mostrador(23, 27, 76)
    c.fila(75, atril_remate=22, caja_fuerte=28, monedas=29, armadura=(20, 31), cofre=21)


def arghal(c):
    c.local('magia', 29, 38, 16, 1, (GENERAL, SOPORTE)); c.cartel(31, 26, 'magia')
    c.local('general', 57, 66, 16, 1); c.cartel(59, 26, 'general')
    c.local('carpintero', 71, 75, 16, 1); c.local('minero', 76, 80, 16, 1)
    c.cartel(73, 26, 'carpinteria'); c.cartel(78, 26, 'mineria')
    c.vivienda(15, 16, 24, 21)
    c.local('subastas', 44, 51, 21, 1); c.cartel(45, 30, 'subastas')
    c.local('sastre', 11, 18, 38, 1); c.local('pociones', 20, 27, 38, 1)
    c.local('armaduras', 69, 76, 42, 1); c.local('armas', 78, 85, 42, 1); c.cartel(79, 53, 'armas')
    # Banco: se entra por arriba; la bóveda a la izquierda de la puerta y los clanes a la derecha.
    c.mover(74, 68, 74, 74)
    c.vaciar(74, 68, 84, 71)
    c.estantes('banco', 74, 77, 68); c.npc(BANCO, 75, 69); c.mostrador(74, 76, 70)
    c.estantes('clanes', 82, 84, 68); c.npc(CLANES, 83, 69); c.mueble('mesa_guerra', 82, 70)
    c.vaciar(35, 26, 41, 34)
    c.establo(35, 29, 38, 32, 35, 41, izq=(34, 28, 33), der=(42, 30, 33), caballos=((36, 31), (40, 31)),
              bebedero=(40, 32), heno=((35, 32),))
    c.cartel(36, 34, 'establo')


def arghal_oeste(c):
    for x, y, x1, y1 in ((66, 16, 75, 21), (81, 19, 90, 24), (66, 64, 75, 69), (81, 66, 90, 71)):
        c.vivienda(x, y, x1, y1)


def suramei(c):
    c.local('pociones', 18, 29, 20, 2)
    c.local('subastas', 79, 88, 19, 1); c.cartel(86, 26, 'subastas')
    c.vaciar(38, 32, 49, 35)
    c.estantes('banco', 38, 43, 32); c.npc(BANCO, 40, 34); c.mostrador(38, 42, 35)
    c.estantes('clanes', 45, 49, 32); c.npc(CLANES, 47, 34); c.mueble('mesa_guerra', 46, 35)
    c.local('magia', 20, 27, 39, 0, (GENERAL, SOPORTE))
    c.local('bebidas', 18, 23, 56, 1); c.local('comidas', 24, 29, 56, 1)
    c.fila(61, mesa=(19, 27)); c.cartel(20, 68, 'taberna')
    # El almacén estaba en la calle: comparte el salón grande con la sastrería.
    c.local('sastre', 62, 67, 54, 2); c.local('general', 68, 73, 54, 2); c.cartel(66, 68, 'general')
    c.local('armas', 79, 86, 50, 1); c.cartel(80, 60, 'armas')
    c.local('minero', 79, 88, 72, 2)
    c.vaciar(18, 77, 27, 90)
    c.local('carpintero', 18, 24, 81, 1); c.mueble('tablones', 18, 78)
    c.local('armaduras', 55, 59, 85, 1)
    c.vaciar(34, 77, 49, 90)
    for num, x, y in ((47, 36, 79), (154, 47, 79), (61, 36, 83), (156, 47, 83), (104, 36, 87), (157, 47, 87), (CAZA, 42, 87)):
        c.puesto_magia(num, x, y)
    # Establo en el parque, sobre la avenida.
    c.vaciar(55, 15, 66, 26)
    c.establo(57, 18, 60, 23, 56, 64, izq=(55, 17, 24), der=(65, 17, 24), caballos=((58, 20), (62, 21), (57, 22)),
              heno=((63, 19),), bebedero=(62, 23), montura=(57, 23))
    c.cartel(56, 25, 'establo')


def illiandor(c):
    c.vaciar(63, 48, 69, 50)
    c.estantes('banco', 63, 66, 48); c.estantes('clanes', 67, 69, 48)
    c.npc(BANCO, 64, 49); c.mostrador(63, 65, 50); c.npc(CLANES, 68, 49); c.mueble('mesa_guerra', 67, 50)
    for tipo, x, y in (('carpintero', 26, 17), ('minero', 54, 17), ('armaduras', 26, 31), ('armas', 41, 31), ('comidas', 33, 43),
                       ('subastas', 18, 59), ('sastre', 30, 59), ('pociones', 41, 59)):
        c.local(tipo, x, x + 6, y, 0)
    c.local('general', 41, 47, 17, 0); c.cartel(42, 23, 'general')
    c.local('bebidas', 20, 25, 43, 0, centro=22); c.cartel(20, 49, 'taberna')
    c.local('magia', 64, 70, 17, 0, (GENERAL, SOPORTE)); c.cartel(65, 23, 'magia')
    c.local('intendencia', 42, 48, 72, 0, 625); c.cartel(43, 78, 'intendencia')
    c.cartel(19, 65, 'subastas'); c.cartel(42, 37, 'armas'); c.herreria(yunque=(41, 32))
    # Establo en el corral que estaba vacío, a la entrada del pueblo.
    c.vaciar(63, 26, 70, 37); c.vaciar(63, 42, 63, 42); c.vaciar(69, 42, 69, 42)
    c.cerca(63, 70, 26)
    c.establo(63, 30, 66, 36, 63, 69, der=(70, 27, 37), caballos=((64, 32), (68, 33), (64, 35)),
              heno=((68, 31),), bebedero=(68, 35))
    c.cartel(63, 38, 'establo')
    for x, y in ((77, 21), (56, 28), (77, 35), (77, 47), (77, 60), (20, 72), (31, 72), (77, 72)):
        c.casa(x, y)


def lindos(c):
    c.local('pociones', 52, 58, 38, 0); c.local('sastre', 60, 66, 38, 0)
    # La herrería tenía cuatro comerciantes en una cabaña: el carpintero y el minero pasan a las dos del puente.
    c.quitar_npc(CARPINTERO); c.quitar_npc(MINERO)
    c.vaciar(41, 57, 47, 58)
    c.vaciar(41, 57, 47, 60); c.mueble('forja', 41, 57); c.mueble('yunque', 41, 58)
    c.npc(c.oficio('armas'), 44, 57); c.mueble('armadura', 45, 57); c.npc(c.oficio('armaduras'), 46, 57); c.mueble('armadura', 47, 57)
    c.mostrador(43, 47, 58)
    c.cartel(43, 63, 'armas'); c.cartel(47, 63, 'armaduras')
    c.local('bebidas', 68, 70, 50, 0); c.local('comidas', 72, 74, 50, 0)
    c.cartel(69, 56, 'taberna'); c.cartel(71, 56, 'comidas')
    c.local('general', 58, 64, 80, 0); c.cartel(59, 86, 'general')
    c.local('subastas', 66, 72, 80, 0); c.cartel(68, 86, 'subastas')
    c.local('magia', 43, 48, 73, 1, (GENERAL, SOPORTE)); c.cartel(47, 86, 'magia')
    c.fila(62, pescado=31, barril=34); c.npc(c.oficio('pescador'), 33, 62); c.mostrador(32, 34, 63); c.cartel(30, 64, 'pesca')
    c.vaciar(57, 48, 65, 57); c.vaciar(58, 59, 58, 59); c.mover(57, 55, 55, 61); c.mover(64, 55, 54, 65)
    c.establo(57, 53, 60, 55, 57, 64, izq=(56, 53, 56), der=(65, 53, 56), caballos=((58, 55), (63, 54)), heno=((57, 54),),
              bebedero=(62, 55))
    c.cartel(63, 57, 'establo')


def lindos_puerto(c):
    c.local('carpintero', 12, 18, 40, 0, CARPINTERO); c.cartel(14, 46, 'carpinteria'); c.vaciar(13, 51, 13, 51)
    c.local('minero', 22, 28, 48, 0, MINERO); c.cartel(23, 54, 'mineria')
    # El banquero estaba dos veces; queda el del castillo, que es el que está más cerca.
    c.vaciar(35, 18, 44, 20); c.vaciar(53, 18, 62, 20)
    c.estantes('banco', 35, 43, 18); c.npc(BANCO, 39, 19); c.mostrador(37, 41, 20)
    c.estantes('clanes', 55, 62, 18); c.npc(CLANES, 58, 19); c.mueble('mesa_guerra', 57, 20)
    c.cartel(45, 31, 'banco'); c.cartel(53, 31, 'clanes')
    c.vivienda(14, 75, 23, 80); c.sin_cartel(15, 85)
    for x, y in ((46, 62), (57, 81), (65, 81), (73, 81)):
        c.casa(x, y)


def orac(c):
    a, b = [r[2] for r in c.base_npcs if nombres_base()[r[2]].startswith('Intendente')]
    # Las siete tiendas del edificio del oeste se reparten; acá quedan la herrería, la alquimia y la sastrería.
    c.vaciar(15, 37, 27, 41); c.vaciar(15, 47, 23, 52); c.vaciar(24, 49, 27, 52)
    c.local('armas', 18, 22, 37, 1); c.local('armaduras', 23, 27, 37, 1)
    c.cartel(15, 32, 'armas'); c.cartel(29, 38, 'armaduras'); c.cartel(29, 43, 'armas')
    c.local('pociones', 15, 18, 47, 1); c.local('sastre', 24, 27, 49, 1)
    c.local('subastas', 26, 30, 21, 1); c.local('general', 32, 36, 21, 1)
    c.cartel(29, 31, 'subastas'); c.cartel(35, 31, 'general')
    c.local('intendencia', 41, 51, 21, 1, (a, b)); c.cartel(44, 31, 'intendencia')
    c.local('magia', 71, 76, 35, 0, (GENERAL, SOPORTE)); c.cartel(72, 44, 'magia')
    c.local('carpintero', 71, 73, 53, 0); c.local('minero', 74, 76, 53, 0)
    c.cartel(71, 62, 'carpinteria'); c.cartel(73, 62, 'mineria')
    c.vivienda(71, 71, 76, 77)
    # El mesón es un pasillo: los vendedores van entre los estantes.
    c.vaciar(57, 21, 77, 22)
    c.estantes('comidas', 58, 66, 21, (62,)); c.npc(c.oficio('comidas'), 62, 21)
    c.estantes('bebidas', 68, 76, 21, (72,)); c.npc(c.oficio('bebidas'), 72, 21)
    c.vaciar(15, 65, 20, 67)
    c.mueble('boveda', 15, 65); c.npc(BANCO, 16, 66); c.mostrador(15, 17, 67)
    c.estantes('clanes', 18, 20, 65); c.npc(CLANES, 19, 66); c.mueble('mesa_guerra', 18, 67)
    c.mover(20, 68, 15, 71)
    # La magia de cada clase, en el salón grande: antes estaban amontonados en una casa cerrada con llave.
    c.vaciar(34, 44, 45, 54); c.vaciar(47, 44, 57, 54); c.mover(43, 48, 45, 54)
    for num, x, y in ((47, 36, 46), (154, 41, 46), (61, 51, 46), (156, 56, 46), (104, 36, 51), (CAZA, 46, 51), (157, 56, 51)):
        c.puesto_magia(num, x, y)
    c.cartel(49, 68, 'magia')
    c.vaciar(54, 71, 63, 81)
    c.establo(55, 75, 58, 79, 55, 62, izq=(54, 75, 80), der=(63, 75, 80), caballos=((56, 77), (61, 77), (55, 79)),
              heno=((61, 76),), bebedero=(60, 79))
    c.cartel(61, 82, 'establo')


def rinkel(c):
    c.local('armas', 14, 20, 14, 1); c.local('minero', 22, 26, 14, 1); c.local('armaduras', 28, 34, 22, 1)
    c.cartel(24, 31, 'armaduras'); c.cartel(33, 31, 'armas'); c.cartel(31, 31, 'mineria')
    c.local('carpintero', 67, 71, 13, 0); c.local('sastre', 73, 78, 13, 0)
    c.vaciar(67, 33, 86, 38)
    c.estantes('banco', 67, 73, 33); c.npc(BANCO, 70, 34); c.mostrador(68, 72, 35)
    c.estantes('clanes', 79, 86, 33); c.npc(CLANES, 82, 34); c.mueble('mesa_guerra', 81, 35)
    c.mover(73, 33, 76, 34)
    c.local('pociones', 78, 82, 73, 1); c.local('general', 83, 87, 73, 1); c.cartel(81, 84, 'general')
    c.local('subastas', 18, 22, 78, 1); c.estantes('subastas', 23, 28, 80); c.cartel(20, 89, 'subastas')
    c.vaciar(46, 74, 54, 75); c.vaciar(42, 76, 60, 82)
    c.m.npcs = [r for r in c.m.npcs if r[2] not in TEMA]
    c.local('magia', 46, 54, 74, 1, (GENERAL, SOPORTE))
    for num, x, y in ((47, 43, 77), (154, 59, 77), (61, 43, 80), (156, 59, 80), (104, 47, 80), (157, 55, 80), (CAZA, 51, 80)):
        c.puesto_magia(num, x, y)
    c.vaciar(80, 15, 90, 25)
    c.establo(81, 19, 84, 23, 81, 88, izq=(80, 18, 24), der=(89, 18, 24), caballos=((82, 21), (86, 21), (81, 23)),
              heno=((87, 20),), bebedero=(86, 23))
    c.cartel(87, 25, 'establo')


def rinkel_puerto(c):
    c.local('bebidas', 75, 78, 16, 1); c.local('comidas', 80, 83, 16, 1)


def banderbill_puerto(c):
    c.local('pescador', 42, 53, 49, 2, centro=48); c.local('carpintero', 14, 23, 68, 2); c.cartel(15, 78, 'carpinteria')


def nueva_esperanza(c):
    c.vaciar(11, 66, 20, 72)
    c.mueble('boveda', 11, 66); c.npc(BANCO, 12, 67); c.mostrador(11, 13, 68)
    c.estantes('clanes', 18, 20, 66); c.npc(CLANES, 19, 67); c.mueble('mesa_guerra', 18, 68)
    c.fila(71, monedas=11, caja_fuerte=19); c.cartel(13, 76, 'clanes')
    # Feria en la explanada, entre los faroles: antes estos tres se apretaban en el banco y en la casa de magia.
    for tipo, x, k in (('general', 12, 'general'), ('pociones', 22, 'alquimia'), ('subastas', 27, 'subastas')):
        c.local(tipo, x, x + 3, 81, 1); c.cartel(x, 85, k)
    c.vaciar(22, 91, 22, 91)
    c.local('magia', 47, 52, 72, 0, (GENERAL, SOPORTE)); c.cartel(48, 80, 'magia')
    c.local('sastre', 26, 32, 71, 0)
    c.local('bebidas', 43, 48, 57, 0, ancho=4); c.local('comidas', 50, 55, 55, 1)
    c.vaciar(62, 65, 67, 77); c.vaciar(59, 75, 61, 77)
    c.local('armas', 62, 64, 65, 1, giro=1); c.local('armaduras', 65, 67, 65, 1); c.herreria(yunque=(62, 69))
    c.local('carpintero', 64, 67, 72, 1); c.local('minero', 59, 61, 75, 0)
    c.vaciar(44, 86, 54, 93)
    c.establo(46, 88, 49, 90, 45, 53, izq=(44, 87, 91), der=(54, 89, 91), caballos=((46, 90), (52, 89)), heno=((45, 89),),
              bebedero=(51, 90))
    c.cartel(46, 92, 'establo')


def tiama(c):
    for tipo, x, y in (('pociones', 25, 43), ('general', 35, 43), ('carpintero', 45, 43), ('armaduras', 12, 53), ('sastre', 28, 53),
                       ('subastas', 80, 70)):
        c.local(tipo, x, x + 6, y, 0)
    c.vaciar(12, 43, 18, 44); c.local('armas', 12, 14, 43, 0); c.local('minero', 16, 18, 43, 0); c.herreria(yunque=(12, 54))
    c.cartel(41, 48, 'general'); c.cartel(18, 48, 'armas'); c.cartel(16, 48, 'mineria'); c.cartel(86, 76, 'subastas')
    c.local('magia', 44, 50, 54, 0, (GENERAL, SOPORTE)); c.cartel(46, 61, 'magia')
    c.vaciar(77, 61, 83, 62); c.local('comidas', 77, 79, 61, 0); c.local('bebidas', 81, 83, 61, 0); c.cartel(79, 66, 'taberna')
    c.vaciar(58, 65, 71, 67)
    c.estantes('banco', 58, 64, 65); c.npc(BANCO, 61, 66); c.mostrador(59, 63, 67)
    c.estantes('clanes', 66, 71, 65); c.npc(CLANES, 69, 66); c.mueble('mesa_guerra', 68, 67)
    # El establo ya estaba armado: le faltaba el puesto del vendedor.
    c.fila(37, heno=(60, 63)); c.mueble('montura', 60, 39)
    c.npc(CABALLOS, 62, 39); c.mostrador(61, 63, 40); c.mueble('bebedero', 64, 40)
    c.cartel(70, 57, 'establo')
    for x, y in ((57, 22), (67, 22), (77, 22), (65, 81), (79, 81)):
        c.casa(x, y)
    c.vivienda(43, 18, 51, 23)


def avanzada_imperial(c):
    c.npc(c.oficio('comidas'), 22, 19); c.mostrador(20, 24, 20)
    c.npc(c.oficio('bebidas'), 31, 22); c.mostrador(30, 32, 23)
    c.local('general', 17, 21, 52, 1); c.local('sastre', 23, 27, 52, 1); c.mover(23, 54, 26, 59)
    c.cartel(23, 65, 'general'); c.cartel(28, 65, 'sastreria')
    c.vaciar(62, 20, 68, 22); c.vaciar(76, 20, 80, 22); c.vaciar(62, 28, 80, 28)
    c.mover(64, 21, 69, 23); c.mover(78, 21, 74, 23)
    c.local('armas', 62, 66, 20, 1); c.local('armaduras', 76, 80, 20, 1); c.local('carpintero', 69, 74, 28, 0)
    c.vaciar(67, 51, 85, 53); c.mover(73, 51, 73, 55); c.mover(79, 51, 79, 55)
    c.estantes('banco', 73, 79, 51); c.npc(BANCO, 76, 52); c.mostrador(74, 78, 53)
    c.estantes('clanes', 82, 85, 51); c.npc(CLANES, 84, 52); c.mueble('mesa_guerra', 83, 53)
    c.fila(51, monedas=67, caja_fuerte=69)
    c.local('pociones', 20, 25, 74, 1); c.local('magia', 27, 31, 74, 1, SOPORTE); c.cartel(22, 85, 'alquimia'); c.cartel(25, 85, 'magia')
    c.local('subastas', 77, 86, 76, 1); c.cartel(80, 84, 'subastas')


def avanzada_republicana(c):
    # Carpas: alquimia al norte, magia al oeste y sastrería al sur.
    c.fila(27, pociones=34, alquimia=36); c.npc(c.oficio('pociones'), 36, 28); c.mostrador(35, 37, 29); c.cartel(33, 34, 'alquimia')
    c.fila(55, biblioteca=25, orbe=28, cristal=29); c.npc(SOPORTE, 27, 56); c.mostrador(26, 28, 57); c.cartel(23, 61, 'magia')
    c.fila(76, telas=78, maniqui_rojo=80, telar=81); c.npc(c.oficio('sastre'), 80, 77); c.mostrador(79, 81, 78)
    c.cartel(77, 83, 'sastreria')
    c.vaciar(22, 43, 34, 44)
    c.estantes('subastas', 22, 26, 43, (24,)); c.npc(SUBASTAS, 24, 43); c.cartel(25, 48, 'subastas')
    c.estantes('general', 29, 34, 43, (32,)); c.npc(ALMACEN, 32, 43); c.cartel(31, 48, 'general')
    c.npc(c.oficio('bebidas'), 59, 70); c.mostrador(58, 60, 71); c.local('comidas', 63, 66, 69, 1)
    c.vaciar(72, 52, 88, 54); c.mover(74, 53, 73, 57); c.mover(85, 53, 86, 57)
    c.local('armas', 72, 76, 52, 1); c.local('armaduras', 83, 87, 52, 1);
    c.fila(50, banco_madera=78); c.npc(c.oficio('carpintero'), 79, 51); c.mostrador(78, 80, 52)
    c.vaciar(28, 69, 34, 71); c.vaciar(40, 69, 46, 71)
    c.estantes('banco', 28, 34, 69); c.npc(BANCO, 31, 70); c.mostrador(29, 33, 71)
    c.estantes('clanes', 41, 46, 69); c.npc(CLANES, 44, 70); c.mueble('mesa_guerra', 43, 71)


def abadia_lindos(c):
    c.quitar_npc(CABALLOS)  # estaba suelto en la playa; el establo está en la ciudad


CIUDADES = {1: ullathorpe, 34: nix, 59: banderbill, 60: distrito_real, 61: banderbill_puerto, 151: arghal, 156: arghal_oeste,
            184: suramei, 194: illiandor, 62: lindos, 63: abadia_lindos, 64: lindos_puerto, 180: orac, 20: rinkel, 99: rinkel_puerto,
            112: nueva_esperanza, 218: tiama, 770: avanzada_imperial, 815: avanzada_republicana}



def armar(n):
    c = Ciudad(n)
    CIUDADES[n](c)
    if n in PUESTO_TIENDA:
        c.puesto_tienda(*PUESTO_TIENDA[n])
    abrir_puertas(c)
    return c


# ------------------------------------------------------------------ NPCs.dat y obj.dat
# Los vendedores de magia, con el mejor equipo de su clase (Sacro IV): cuerpo, casco, escudo y arma.
ROPA = {47: (130, 60, 0, 62), 154: (540, 38, 11, 61), 104: (130, 60, 56, 62), 157: (538, 60, 56, 64),
        156: (332, 38, 11, 61), 61: (540, 61, 57, 62), CAZA: (332, 38, 56, 63)}


def poner(sec, clave, valor, despues='Name'):
    """Cambia `clave` en el texto de una sección, o la agrega debajo de `despues`."""
    r, k = re.subn(rf'(?mi)^{clave}=.*$', lambda _: f'{clave}={valor}', sec, count=1)
    if k:
        return r
    return re.sub(rf'(?mi)^({despues}=.*)$', lambda m: f'{m.group(1)}\n{clave}={valor}', sec, count=1)


NPC_TIENDA = f'''[NPC{TIENDA}]
Name=Tienda Legión
NpcType=19
Desc=Aspectos, cambios de nombre y de cara, y más lugar para guardar. Hacé doble clic en mí.
Head=17
Body=544
Heading=3
Movement=1
Attackable=0
Comercia=0
Hostile=0
NROITEMS=0
'''


def escribir_npcs():
    p = RAIZ / 'datos-editados/Dat/NPCs.dat'
    t = p.read_bytes().decode('cp1252')
    n = 0
    t, k = re.subn(rf'(?ms)^\[NPC{TIENDA}\]\n.*?(?=^\n|\Z)', lambda _: NPC_TIENDA, t)
    if not k:
        t = t.rstrip('\n') + "\n\n'**************************** TIENDA LEGIÓN (D-550) ****************************\n" + NPC_TIENDA
        t = re.sub(r'(?m)^NumNPCs=\d+', f'NumNPCs={TIENDA}', t, count=1)

    def uno(m):
        nonlocal n
        num, sec = int(m.group(1)), m.group(0)
        nombre = nombres_base().get(num)
        nuevo = sec
        if nombre and (corto := nombre_corto(num, nombre)):
            nuevo = poner(nuevo, 'Name', corto)
        if num in ROPA:
            cuerpo, casco, escudo, arma = ROPA[num]
            for k, v in (('Casco', casco), ('Escudo', escudo), ('Arma', arma)):
                if v:
                    nuevo = poner(nuevo, k, v, 'Body')
            nuevo = poner(nuevo, 'Body', cuerpo)
        n += nuevo != sec
        return nuevo
    t = re.sub(r'(?ms)^\[NPC(\d+)\].*?(?=^\[NPC|\Z)', uno, t)
    p.write_bytes(t.encode('cp1252'))
    print('NPCs.dat:', n, 'comerciantes cambiados')


def escribir_objetos():
    """Los carteles nuevos y las escaleras, que se veían como el cartel del mesón."""
    p = RAIZ / 'datos-editados/Dat/obj.dat'
    t = p.read_bytes().decode('utf-16').replace('\r\n', '\n')
    for num, clave, texto in CARTELES.values():
        sec = f'[OBJ{num}]\nName=Cartel\nInfo=Ciudades\nGrhIndex={MUEBLES[clave][0]}\nVGrande=501\nObjType=8\nTexto={texto}\nAgarrable=1\n'
        t, k = re.subn(rf'(?ms)^\[OBJ{num}\]\n.*?(?=^\n|^\[OBJ|\Z)', lambda _: sec, t)
        if not k:
            t = t.rstrip('\n') + '\n\n' + sec
    sec = f'[OBJ{FRAGUA_NUEVA}]\nName=Fragua\nInfo=Fragua\nGrhIndex={MUEBLES["forja"][0]}\nObjType=28\nAgarrable=1\n'
    t, k = re.subn(rf'(?ms)^\[OBJ{FRAGUA_NUEVA}\]\n.*?(?=^\n|^\[OBJ|\Z)', lambda _: sec, t)
    if not k:
        t = t.rstrip('\n') + '\n\n' + sec
    for num, clave in ((663, 'escalera_sube'), (664, 'escalera_baja')):
        t = re.sub(rf'(?ms)^(\[OBJ{num}\]\n(?:(?!^\[).)*?^GrhIndex=)\d+', lambda m: m.group(1) + str(MUEBLES[clave][0]), t, count=1)
    ult = max(int(x) for x in re.findall(r'(?m)^\s*\[OBJ(\d+)\]', t))
    t = re.sub(r'(?mi)^(NumOBJs=)\d+', lambda m: m.group(1) + str(ult), t, count=1)
    p.write_bytes(b'\xff\xfe' + t.replace('\n', '\r\n').encode('utf-16-le'))
    print('obj.dat:', len(CARTELES), 'carteles, NumOBJs', ult)


def main():
    a = sys.argv[1:]
    ns = [int(x) for x in a if x.isdigit()] or list(CIUDADES)
    if '--revisar' in a:
        mal = 0
        for n in ns:
            for e in revisar(n):
                mal += not e.startswith('AVISO')
                print(n, e)
        print('ciudades:', 'todo se alcanza' if not mal else f'{mal} errores')
        sys.exit(bool(mal))
    if '--aplicar' in a:
        escribir_objetos()
        escribir_npcs()
        for n in ns:
            c = armar(n)
            csmio.escribir(c.m, ruta(n) or RAIZ / 'datos-editados' / 'Maps' / f'mapa{n}.csm')
            print(n, len(c.puestos), 'comerciantes')


if __name__ == '__main__':
    main()
