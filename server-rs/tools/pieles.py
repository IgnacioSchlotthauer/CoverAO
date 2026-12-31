#!/usr/bin/env python3
"""Pieles que se cazan y equipo contra jefes más caro (P-171 y P-172, D-541).

    pieles.py            muestra los números
    pieles.py --aplicar  escribe NPCs.dat, obj.dat, Quests.dat y los mapas con osos en datos-editados

Todo se calcula desde los archivos del commit BASE, así que se puede correr las veces que haga falta. De los
mapas sólo toca las criaturas: les agrega osos.
"""
import os
import random
import re
import subprocess
import sys

import csmio

RAIZ = os.path.abspath(os.path.join(os.path.dirname(__file__), '../..'))
ED = os.path.join(RAIZ, 'datos-editados')
BASE = '4391e41'
LOBO, OSO, INVERNAL = 414, 415, 1145
VENDEDOR = 80
# Cuántas veces menos pieles pide cada prenda. Cazar no se puede dejar solo como minar: una túnica lleva
# menos horas que la armadura de su nivel.
DIVISOR = 12
# Criatura -> probabilidad de soltar la piel. El precio baja lo mismo que sube la probabilidad, para que
# cazar no dé más oro que antes.
SUELTA = {501: (LOBO, 30), 538: (OSO, 40), 580: (INVERNAL, 30), 605: (INVERNAL, 45)}
VALOR = {LOBO: 260, OSO: 300, INVERNAL: 550}
OSOS = {71: 4, 72: 5, 75: 5, 268: 5, 278: 4, 279: 5, 280: 4, 281: 4}
NPC_OSO = 538
# Armas contra jefes: una vez y media los materiales de antes.
JEFES = {402: {'LingH': 525, 'LingP': 375, 'LingO': 120}, 666: {'Madera': 7500}}
AGUA = [(1505, 1520), (5665, 5680), (13547, 13562)]


def base(rel):
    r = subprocess.run(['git', 'show', f'{BASE}:{rel}'], cwd=RAIZ, capture_output=True)
    if r.returncode:
        return open(os.path.join(RAIZ, rel.replace('datos-editados', 'Servidor')), 'rb').read()
    return r.stdout


def seccion(t, nombre, cambio):
    """Aplica `cambio(texto)` a la sección [nombre] de un archivo ya en texto."""
    m = re.search(rf'(?mis)^\[{nombre}\].*?(?=^\[|\Z)', t)
    assert m, nombre
    return t[:m.start()] + cambio(m.group(0)) + t[m.end():]


def pieles_de(n):
    return n if n <= 2 else max(1, round(n / DIVISOR)) if n < 100 else max(5, round(n / DIVISOR / 5) * 5)


def npcs():
    t = base('datos-editados/Dat/NPCs.dat').decode('cp1252')
    for n, (piel, prob) in SUELTA.items():
        def suelta(s, piel=piel, prob=prob):
            s, k = re.subn(rf'(?mi)^(Obj\d+={piel}-\d+-)\d+', rf'\g<1>{prob}', s)
            assert k == 1
            return s
        t = seccion(t, f'NPC{n}', suelta)

    def vende(s):
        lineas, cosas = s.split('\n'), []
        for i, l in enumerate(lineas):
            m = re.match(r'(?i)Obj\d+=(.*)$', l)
            if m:
                nota = lineas[i - 1] if lineas[i - 1].startswith("'") else None
                cosas.append((nota, m.group(1)))
        quedan = [c for c in cosas if int(c[1].split('-')[0]) not in (LOBO, OSO, INVERNAL)]
        assert len(cosas) - len(quedan) == 3
        fuera = {c[0] for c in cosas if c[0]}
        otras = [l for l in lineas if not re.match(r'(?i)Obj\d+=', l) and l not in fuera]
        i = next(j for j, l in enumerate(otras) if l.upper().startswith('NROITEMS'))
        otras[i] = f'NROITEMS={len(quedan)}'
        nuevas = []
        for k, (nota, v) in enumerate(quedan, 1):
            nuevas += ([nota] if nota else []) + [f'Obj{k}={v}']
        return '\n'.join(otras[:i + 1] + nuevas + otras[i + 1:])
    return seccion(t, f'NPC{VENDEDOR}', vende)


def objetos():
    t = base('datos-editados/Dat/obj.dat').decode('utf-16')
    cambios = []

    def baja(m):
        n = int(m.group(2))
        cambios.append((m.group(1), n, pieles_de(n)))
        return f'{m.group(1)}{pieles_de(n)}'
    t = re.sub(r'(?mi)^(Piel(?:Lobo|OsoPardo|OsoPolar)=)(\d+)', baja, t)
    for o, v in VALOR.items():
        t = seccion(t, f'OBJ{o}', lambda s, v=v: re.sub(r'(?mi)^Valor=\d+', f'Valor={v}', s, count=1))
    for o, mats in JEFES.items():
        for k, v in mats.items():
            t = seccion(t, f'OBJ{o}', lambda s, k=k, v=v: re.sub(rf'(?mi)^{k}=\d+', f'{k}={v}', s, count=1))
    return t, cambios


def misiones():
    t = base('datos-editados/Dat/Quests.dat').decode('cp1252')
    a = 'Traeme 30 leños: con un hacha cualquier árbol sirve.'
    assert t.count(a) == 1
    return t.replace(a, 'Traeme 30 leños: con un hacha sirve cualquier árbol de afuera de la ciudad.')


def con_mas(n, npc, cuantos, m=None, lejos=0):
    """El mapa `n` (o `m`, si ya se tocó) con `cuantos` más de `npc`, repartidos, a más de `lejos` pasos de
    las salidas."""
    if m is None:
        rel = f'datos-editados/Maps/mapa{n}.csm'
        tmp = os.path.join(os.environ.get('TMPDIR', '/tmp'), f'pieles-{os.getpid()}.csm')
        open(tmp, 'wb').write(base(rel))
        m = csmio.leer(tmp)
        os.remove(tmp)
    xmax, xmin, ymax, ymin = m.tam
    ancho = xmax - xmin + 1
    c2 = {(x, y) for x, y, _ in m.capa2}
    grh = {(xmin + i % ancho, ymin + i // ancho): g for i, g in enumerate(m.l1)}
    agua = {p for p, g in grh.items() if p not in c2 and any(a <= g <= b for a, b in AGUA)}
    no = {(b[0], b[1]) for b in m.bloqueos} | agua | {(o[0], o[1]) for o in m.objetos}
    libre, cola = set(), [s[:2] for s in m.salidas]
    while cola:
        x, y = cola.pop()
        if (x, y) in libre or (x, y) in no or not (xmin <= x <= xmax and ymin <= y <= ymax):
            continue
        libre.add((x, y))
        cola += [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
    lugares = sorted(p for p in libre if 14 <= p[0] <= 87 and 12 <= p[1] <= 89
                     and all((p[0] + i, p[1] + j) in libre for i in (-1, 0, 1) for j in (-1, 0, 1))
                     and all(abs(p[0] - s[0]) + abs(p[1] - s[1]) > lejos for s in m.salidas if lejos))
    rng = random.Random(n)
    puestas = [r[:2] for r in m.npcs]
    for _ in range(cuantos):
        cand = [rng.choice(lugares) for _ in range(15)]
        p = max(cand, key=lambda c: min([abs(c[0] - q[0]) + abs(c[1] - q[1]) for q in puestas] or [99]))
        puestas.append(p)
        m.npcs.append((p[0], p[1], npc))
    return m


def guardar_mapa(n, m):
    csmio.escribir(m, os.path.join(ED, 'Maps', f'mapa{n}.csm'))


def main():
    t_npc, (t_obj, cambios), t_q = npcs(), objetos(), misiones()
    print(len(cambios), 'cantidades de pieles; por ejemplo', cambios[-9:])
    mapas = {n: con_mas(n, NPC_OSO, k) for n, k in OSOS.items()}
    for n, m in mapas.items():
        print(n, csmio.nombre(m), sum(1 for r in m.npcs if r[2] == NPC_OSO), 'osos', [r[:2] for r in m.npcs if r[2] == NPC_OSO])
    if '--aplicar' not in sys.argv:
        return
    open(os.path.join(ED, 'Dat/NPCs.dat'), 'wb').write(t_npc.encode('cp1252'))
    open(os.path.join(ED, 'Dat/obj.dat'), 'wb').write(b'\xff\xfe' + t_obj.lstrip('\ufeff').encode('utf-16-le'))
    open(os.path.join(ED, 'Dat/Quests.dat'), 'wb').write(t_q.encode('cp1252'))
    for n, m in mapas.items():
        guardar_mapa(n, m)


if __name__ == '__main__':
    main()
