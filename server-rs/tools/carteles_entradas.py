"""Pone un cartel al costado de cada entrada a un dungeon que no lo tenía (PLAN-MUNDO M-50, D-462).

    python3 server-rs/tools/carteles_entradas.py            # muestra dónde irían
    python3 server-rs/tools/carteles_entradas.py --aplicar  # agrega los objetos y edita los mapas

Los objetos (`ObjType=8`, el gráfico 960 de los carteles de camino) dicen el nombre del lugar, qué
hay y el nivel recomendado (de MUNDO-INVENTARIO). Como los otros carteles de camino, no bloquean la
casilla. Se puede correr de nuevo: no repite objetos ni carteles.
"""
import os
import re
import shutil
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import csmio  # noqa: E402

RAIZ = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
OBJ = os.path.join(RAIZ, 'datos-editados/Dat/obj.dat')
PRIMERO = 1938

# (nombre, texto). El número es PRIMERO + posición.
CARTELES = [
    ('Catacumbas', 'Catacumbas. Estos túneles unen Ullathorpe con Nix. En las puntas acechan orcos y zombies; '
                   'en lo más hondo anidan arañas gigantes. Nivel recomendado: 14 a 25.'),
    ('Minas Thyr', 'Minas Thyr. Hierro y goblins, en partes iguales. Nivel recomendado: 6 a 10.'),
    ('Mazmorras de Fóltherg', 'Mazmorras de Fóltherg. Bajo este cementerio no todos los muertos descansan. '
                              'Nivel recomendado: 12 a 20.'),
    ('Cueva orca', 'Cueva orca. Los orcos guardan la entrada; su jefe espera al fondo. '
                   'Nivel recomendado: 15 a 28.'),
    ('Minas Dorck', 'Minas Dorck. Tres niveles de túneles tomados por lobos y goblins. '
                    'Nivel recomendado: 5 a 10.'),
    ('Sótano de la Abadía', 'Sótano de la Abadía. Los monjes se fueron hace mucho. Lo que quedó abajo, no. '
                            'Nivel recomendado: 14 a 20.'),
    ('Cueva de ladrones', 'Cueva de ladrones. Cuide su bolsa: bandidos y duendes se reparten aquí el botín. '
                          'Nivel recomendado: 15 a 20.'),
    ('Caverna del Pirata', 'Caverna del Pirata. Muchos entraron por el tesoro; pocos volvieron a su barco. '
                           'Nivel recomendado: 30 a 45.'),
    ('Mazmorra de Orac', 'Mazmorra de Orac. Ogros, gladiadores y medusas: los prisioneros del Demonio. '
                         'Nivel recomendado: 30 a 40.'),
    ('Mina Kirle', 'Mina Kirle. El hielo cubrió la veta y algo se quedó a vivir adentro. '
                   'Nivel recomendado: 20 a 28.'),
    ('Instalaciones Secretas', 'Prohibido el paso. Instalaciones Secretas de Illiandor. '
                               'Nivel recomendado: 10 a 20.'),
    ('Bosque Nÿmphaer', 'Bosque Nÿmphaer. Bandidos en la entrada; cíclopes y apariciones donde ya no llega la '
                        'luz. Nivel recomendado: 20 a 30.'),
    ('Fuerte Central', 'Fuerte Central. Tomado por ogros, dracos y lores orcos. Nivel recomendado: 28 a 35.'),
    ('Dungeon Krôwh', 'Dungeon Krôwh. Dos pisos bajo el archipiélago. Nivel recomendado: 27 a 35.'),
    ('Dungeon Fârzhé', 'Dungeon Fârzhé. Dicen que un dragón legendario duerme en la torre. Nivel recomendado: '
                       '30 a 36 en el subsuelo y el primer piso; 40 a 45 en los de arriba.'),
    ('Templo Kalath', 'Templo Kalath. Por aquí se baja al inframundo. Nivel recomendado: 55 o más.'),
    ('Panteón', 'Panteón. Los que construyeron este mausoleo no querían que nadie saliera. '
                'Nivel recomendado: 58 o más.'),
    ('Umbral Negro', 'Umbral Negro. Une las avanzadas del Imperio y de la República con las Ruinas Caóticas: del '
                     'otro lado espera el enemigo. Nivel recomendado: 54 o más.'),
    ('Mazmorras del Castillo Maldito', 'Mazmorras del Castillo Maldito. Nivel recomendado: 59 o más.'),
    ('Isla Shilian', 'Portal a la Isla Shilian, camino a las Ruinas del Destino y al inframundo. '
                     'Nivel recomendado: 50 o más.'),
    ('Ruinas del Destino', 'Portal a las Ruinas del Destino, la puerta del inframundo. '
                           'Nivel recomendado: 50 o más.'),
    ('Infierno', 'Infierno. De aquí sale el camino a la Fortaleza Kerthon y a las Ruinas Caóticas. '
                 'Nivel recomendado: 50 o más.'),
    ('Isla Olvidada', 'Isla Olvidada. Cuando sale la luna, los hombres lobo cazan. '
                      'Nivel recomendado: 40 a 50.'),
    ('Newbie Dungeon', 'Portal al Newbie Dungeon. Entren sin temor, jóvenes: criaturas débiles para dar los '
                       'primeros pasos. Nivel recomendado: 1 a 8.'),
]
# Los de los dungeons nuevos (D-526) van con su número: los que siguen a la lista de arriba están ocupados.
NUEVOS = {
    2027: ('Cripta de los Olvidados', 'Cripta de los Olvidados. Tres pisos bajo las tumbas: arriba caminan los huesos; abajo '
                                      'espera sentado el Conde Varkhul. Nivel recomendado: 36 a 45; el Conde, en grupo.'),
    2028: ('Cavernas del Coloso', 'Cavernas del Coloso. Cuando tiembla el suelo no es la tierra: es él, que camina. '
                                  'Nivel recomendado: 37 a 50; el Coloso, en grupo.'),
    2029: ('Fuerte Krip-Bhûrz', 'Fuerte Krip-Bhûrz. Lo levantaron las Hordas y lo perdieron los suyos: ahora lo habitan '
                                'demonios. Nivel recomendado: 45 a 50.'),
}
NUM = {n: PRIMERO + i for i, (n, _) in enumerate(CARTELES)}
NEWBIE = NUM['Newbie Dungeon']  # el original (225) es enorme y habla del imperio en todas las ciudades

# A los carteles originales de los dungeons se les agrega sólo el nivel, al final del texto.
NIVELES = {
    1137: 'Nivel recomendado: 25 a 35.',  # Marabel
    1135: 'Nivel recomendado: 25 a 30.',  # Gaugin
    1133: 'Nivel recomendado: 22 a 28.',  # Mina de Oro (Minas Thôrdore)
    1134: 'Nivel recomendado: 23 a 40; en lo más hondo, 60 o más.',  # Cristal
    547: 'Nivel recomendado: 28 a 35; en lo más hondo, 40 o más.',  # Veriil
    860: 'Nivel recomendado: 45 o más, en grupo.',  # Zero
}

# (mapa, destino, cartel): la entrada son las casillas de `mapa` que llevan a `destino`.
ENTRADAS = [
    (1, 40, NUM['Catacumbas']), (34, 45, NUM['Catacumbas']), (22, 33, NUM['Minas Thyr']),
    (28, 849, NUM['Mazmorras de Fóltherg']), (36, 753, NUM['Cueva orca']), (38, 50, NUM['Minas Dorck']),
    (63, 256, NUM['Sótano de la Abadía']), (68, 257, NUM['Cueva de ladrones']),
    (127, 117, NUM['Caverna del Pirata']), (181, 752, NUM['Mazmorra de Orac']), (225, 233, NUM['Mina Kirle']),
    (268, 249, NUM['Instalaciones Secretas']), (281, 850, NUM['Bosque Nÿmphaer']),
    (494, 747, NUM['Fuerte Central']), (612, 758, NUM['Dungeon Krôwh']), (650, 755, NUM['Dungeon Fârzhé']),
    (650, 789, NUM['Templo Kalath']), (768, 825, NUM['Panteón']), (770, 746, NUM['Umbral Negro']),
    (815, 746, NUM['Umbral Negro']), (793, 746, NUM['Umbral Negro']), (810, 829, NUM['Mazmorras del Castillo Maldito']),
    (20, 457, NUM['Isla Shilian']), (59, 457, NUM['Isla Shilian']), (185, 457, NUM['Isla Shilian']),
    (457, 839, NUM['Ruinas del Destino']), (258, 239, NUM['Infierno']), (126, 355, NUM['Isla Olvidada']),
    (201, 209, 860),  # el cartel original de Dungeon Zero, que no estaba puesto en ningún mapa
    (1, 37, NEWBIE), (20, 37, NEWBIE), (34, 37, NEWBIE), (59, 37, NEWBIE), (62, 37, NEWBIE),
    (185, 37, NEWBIE), (194, 37, NEWBIE), (72, 853, 2027), (280, 856, 2028), (213, 748, 2029),
]
# Casillas elegidas mirando el mapa dibujado (que no las tape un árbol): (mapa, destino, boca).
ELEGIDAS = {
    (201, 209, 0): (50, 54),
    (1, 40, 0): (78, 28),
    (34, 45, 0): (12, 90),
    (22, 33, 0): (54, 65),
    (28, 849, 0): (20, 62),
    (36, 753, 0): (18, 87),
    (36, 753, 1): (22, 15),
    (36, 753, 2): (39, 31),
    (36, 753, 3): (77, 18),
    (36, 753, 4): (77, 87),
    (38, 50, 0): (74, 77),
    (63, 256, 0): (47, 37),
    (63, 256, 1): (64, 39),
    (68, 257, 0): (62, 19),
    (127, 117, 0): (62, 62),
    (127, 117, 1): (58, 89),
    (127, 117, 2): (87, 38),
    (181, 752, 0): (18, 65),
    (225, 233, 0): (53, 54),
    (268, 249, 0): (51, 52),
    (281, 850, 0): (25, 41),
    (494, 747, 0): (17, 42),
    (494, 747, 1): (44, 17),
    (494, 747, 2): (44, 69),
    (494, 747, 3): (64, 42),
    (612, 758, 0): (24, 69),
    (612, 758, 1): (76, 69),
    (650, 755, 0): (53, 62),
    (650, 789, 0): (53, 36),
    (768, 825, 0): (51, 54),
    (770, 746, 0): (56, 54),
    (815, 746, 0): (54, 51),
    (793, 746, 0): (52, 29),
    (810, 829, 0): (37, 85),
    (20, 457, 0): (66, 52),
    (59, 457, 0): (47, 43),
    (185, 457, 0): (47, 74),
    (457, 839, 0): (53, 54),
    (258, 239, 0): (51, 22),
    (126, 355, 0): (88, 58),
    (1, 37, 0): (38, 65),
    (20, 37, 0): (70, 52),
    (34, 37, 0): (56, 81),
    (59, 37, 0): (51, 43),
    (62, 37, 0): (49, 73),
    (185, 37, 0): (56, 74),
    (194, 37, 0): (51, 55),
    (72, 853, 0): (77, 30),
    (280, 856, 0): (25, 62),
    (213, 748, 0): (51, 57),
}


def ruta(n, base='datos-editados'):
    d = os.path.join(RAIZ, base, 'Maps')
    for f in os.listdir(d) if os.path.isdir(d) else []:
        if f.lower() == f'mapa{n}.csm':
            return os.path.join(d, f)
    return None


def agua(m, x, y):
    """`HayAgua`: la capa 1 es agua y no hay nada en la capa 2."""
    ancho = m.tam[0] - m.tam[1] + 1
    g = m.l1[(y - m.tam[3]) * ancho + x - m.tam[1]]
    es = 1505 <= g <= 1520 or 5665 <= g <= 5680 or 13547 <= g <= 13562
    return es and not any(c[0] == x and c[1] == y for c in m.capa2)


def bocas(puerta):
    """Agrupa las casillas de una entrada que están pegadas: un mapa puede tener varias bocas."""
    r = []
    for p in sorted(puerta):
        juntas = [g for g in r if any(max(abs(p[0] - a), abs(p[1] - b)) <= 2 for a, b in g)]
        r = [g for g in r if g not in juntas] + [sum(juntas, []) + [p]]
    return sorted(r)


def candidatas(m, puerta):
    """Casillas libres al costado de la entrada, de mejor a peor: a unas 2 de distancia, del lado
    por donde se llega y fuera del paso recto."""
    bloq = {tuple(b) for b in m.bloqueos}
    ocupado = {(o[0], o[1]) for o in m.objetos} | {(n[0], n[1]) for n in m.npcs}
    salidas = {(s[0], s[1]) for s in m.salidas}
    trig = {(t[0], t[1]) for t in m.triggers}
    techo = {(c[0], c[1]) for c in m.capa4}
    capa3 = {(c[0], c[1]) for c in m.capa3}

    def libre(x, y):
        return 9 < x < 92 and 7 < y < 94 and (x, y) not in bloq and (x, y) not in salidas

    # Casillas por las que se llega: las libres unidas a la entrada.
    vistas, cola = set(), []
    for x, y in puerta:
        for dx, dy in ((0, 1), (1, 0), (-1, 0), (0, -1)):
            if libre(x + dx, y + dy):
                cola.append((x + dx, y + dy, 1))
    while cola:
        x, y, d = cola.pop(0)
        if (x, y) in vistas or d > 6:
            continue
        vistas.add((x, y))
        for dx, dy in ((0, 1), (1, 0), (-1, 0), (0, -1)):
            if libre(x + dx, y + dy):
                cola.append((x + dx, y + dy, d + 1))
    xs = [p[0] for p in puerta]
    x0, x1, ys = min(xs), max(xs), [p[1] for p in puerta]
    adentro = any(p in trig or p in techo for p in puerta)
    r = []
    for x, y in vistas:
        if (x, y) in ocupado or (x, y) in capa3 or agua(m, x, y):
            continue
        if not adentro and ((x, y) in trig or (x, y) in techo):
            continue
        dist = min(max(abs(x - a), abs(y - b)) for a, b in puerta)
        if dist < 1 or dist > 5:
            continue
        # Preferir al costado (no en la columna de la puerta), a 2 casillas, y del lado de abajo.
        pena = abs(dist - 2) * 2 + (6 if x0 <= x <= x1 else 0) + (2 if y < min(ys) else 0)
        pena += 0 if x > x1 else 0.5
        r.append((pena, x, y))
    return sorted(r)


def carteles_en(m, puerta, num, lejos=8):
    return [o for o in m.objetos if o[2] == num
            and min(max(abs(o[0] - a), abs(o[1] - b)) for a, b in puerta) <= lejos]


def plan():
    r = []
    for n, destino, num in ENTRADAS:
        m = csmio.leer(ruta(n) or ruta(n, 'Servidor'))
        for k, puerta in enumerate(bocas([(s[0], s[1]) for s in m.salidas if s[2] == destino])):
            ya = carteles_en(m, puerta, num)
            c = candidatas(m, puerta)
            pos = (ya[0][0], ya[0][1]) if ya else ELEGIDAS.get((n, destino, k)) or (c and c[0][1:]) or None
            r.append((n, destino, num, puerta, pos, bool(ya), k))
    return r


def agregar_objetos():
    b = open(OBJ, 'rb').read()
    t = b.decode('utf-16')
    nl = '\r\n'
    for num, (nombre, texto) in [(PRIMERO + i, c) for i, c in enumerate(CARTELES)] + sorted(NUEVOS.items()):
        if f'[OBJ{num}]' in t:
            t = re.sub(rf'(\[OBJ{num}\](?:(?!\[OBJ).)*?\nTexto=)[^\r\n]*', lambda m: m.group(1) + texto, t,
                       count=1, flags=re.S)
            continue
        t = t.rstrip('\r\n') + nl + nl + nl.join([
            f'[OBJ{num}]', 'Name=Cartel', f'Info={nombre}', 'GrhIndex=960', 'VGrande=501', 'ObjType=8',
            f'Texto={texto}', 'Agarrable=1']) + nl
    for num, nivel in NIVELES.items():
        t = re.sub(rf'(\[OBJ{num}\](?:(?!\[OBJ).)*?\nTexto=)([^\r\n]*)',
                   lambda m: m.group(1) + m.group(2).split('Nivel recomendado')[0].rstrip() + ' ' + nivel,
                   t, count=1, flags=re.S)
    ult = max(NUEVOS)
    t = re.sub(r'(?im)^(NumOBJs=)(\d+)', lambda m: m.group(1) + str(max(int(m.group(2)), ult)), t, count=1)
    open(OBJ, 'wb').write(b'\xff\xfe' + t.encode('utf-16-le'))


if __name__ == '__main__':
    p = plan()
    for n, destino, num, puerta, pos, ya, k in p:
        print(n, '->', destino, k, 'OBJ', num, 'puerta', puerta[:3], 'cartel', pos, '(ya estaba)' if ya else '')
    if '--aplicar' in sys.argv:
        agregar_objetos()
        for n, destino, num, puerta, pos, ya, k in p:
            if ya or not pos:
                continue
            if not ruta(n):
                o = ruta(n, 'Servidor')
                shutil.copy(o, os.path.join(RAIZ, 'datos-editados/Maps', f'mapa{n}.csm'))
            m = csmio.leer(ruta(n))
            m.objetos.append((pos[0], pos[1], num, 1))
            csmio.escribir(m, ruta(n))
