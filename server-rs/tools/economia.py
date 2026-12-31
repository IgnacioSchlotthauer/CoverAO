#!/usr/bin/env python3
"""Progreso lento y oro (D-506, D-532): cuánto se tarda en cada nivel, cuánto oro deja y cuánto cuesta.

Entrada: los CSV que escriben las pruebas de caza de un rato seguido (`matriz_combate.rs`):

  CAZA_CSV=caza.csv   ... --ignored --exact caza_seguida             cada clase sola
  GRUPO_CSV=grupo.csv ... --ignored --exact grupos_contra_criaturas  grupos de 2 a 5

  economia.py caza.csv [grupo.csv]    tablas de horas, oro y gasto
  economia.py caza.csv --curva        además escribe los niveles en datos-editados/Dat/Niveles.dat

La curva sale de las horas que se quiere que dure cada nivel (`horas`) por la experiencia por
hora de la clase del medio. Son horas de caza seguida: descansar, comprar, viajar y cruzarse con
otros jugadores se suma aparte.
"""
import csv
import re
import statistics
import sys
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import guia_datos as D  # noqa: E402

INIT = D.ini(D.efectivo('Server.ini'))['INIT']
MULT_EXP = float(INIT['MULTIPLICADOREXPERIENCIA'])
MULT_ORO = float(INIT['MULTIPLICADORORO'])
# Horas de caza que dura cada nivel (P-148), interpoladas: 9 min el 1, 2 h 24 el 10, 5 h el 20,
# 7 h 30 el 40. La misma tabla está en `pelea_bajos.rs` (`HORAS`).
HORAS = [(1, 0.15), (3, 0.4), (5, 0.8), (10, 2.4), (15, 3.8), (20, 5.0), (30, 6.5), (40, 7.5), (50, 8.4), (59, 10.0)]
ROJA, AZUL = 20, 25
CLASES = [c for c in D.CLASES if c not in D.TRABAJADORAS]


def horas(nivel):
    for (a, x), (b, y) in zip(HORAS, HORAS[1:]):
        if nivel <= b:
            return x + (y - x) * (nivel - a) / (b - a)
    return HORAS[-1][1]


def redondo(x, cifras=3):
    """Redondea a `cifras` cifras significativas."""
    x = int(round(x))
    q = 10 ** max(0, len(str(x)) - cifras)
    return int(round(x / q)) * q


def flecha(nivel):
    """Lo que cuesta la mejor flecha de tienda que puede usar un Cazador de ese nivel."""
    return [int(D.g(i, 'VALOR')) for n, i in D.progresion(10)['Flechas'] if n <= nivel][-1]


def leer(archivo, quien='clase'):
    """{clase o miembros: {nivel: (exp/h, oro/h, pociones/h) por persona}} con multiplicadores 1."""
    out = defaultdict(dict)
    for r in csv.DictReader(open(archivo), delimiter=';'):
        k, h = int(r[quien]), float(r['ms']) / 3.6e6
        gasto = int(r['rojas']) * ROJA + int(r['azules']) * AZUL
        if quien == 'clase' and k == 10:
            gasto += float(r['ms']) / 1300 * flecha(int(r['nivel']))
        personas = k if quien == 'miembros' else 1
        out[k][int(r['nivel'])] = tuple(v / h / personas for v in (float(r['exp']), float(r['oro']), gasto))
    return out


def en_nivel(puntos, nivel):
    """Interpola los niveles medidos."""
    ns = sorted(puntos)
    if nivel <= ns[0]:
        return puntos[ns[0]]
    for a, b in zip(ns, ns[1:]):
        if nivel <= b:
            t = (nivel - a) / (b - a)
            return tuple(x + (y - x) * t for x, y in zip(puntos[a], puntos[b]))
    return puntos[ns[-1]]


def curva(por_clase):
    out = {}
    for n in range(1, 60):
        e = statistics.median(en_nivel(por_clase[c], n)[0] for c in CLASES)
        v = redondo(horas(n) * e * MULT_EXP)
        out[n] = max(v, out.get(n - 1, 0) + 10)
    return out


def costos(c):
    """{nivel: (equipo, hechizos, habilidades o manuales de caza)} de lo que esa clase compra en la tienda."""
    r = defaultdict(lambda: [0, 0])
    for slot, ev in D.progresion(c).items():
        if slot != 'Cuerpo (bajos)' and slot != 'Flechas':
            for n, i in ev:
                r[n][0] += D.g(i, 'VALOR') or 0
    for n, i, _ in D.hechizos_de_clase(c):
        if n and i:
            r[n][1] += D.g(i, 'VALOR') or 0
    for i in D.manuales(c):
        r[D.nivel_min(i)][1] += D.g(i, 'VALOR') or 0
    return r


def curva_actual():
    """La de `Dat/Niveles.dat`."""
    s = D.ini(D.efectivo('Dat/Niveles.dat'))['EXPERIENCIA']
    return {n: int(s[f'NIVEL{n}']) for n in range(1, 60)}


def tiempo(cur, puntos, a, b, i=None):
    """Horas del nivel `a` al `b`; con `i`, lo que se junta (1 = oro, 2 = pociones) sin multiplicar."""
    t = 0.0
    for n in range(a, b):
        f = en_nivel(puntos, n)
        t += cur[n] / (f[0] * MULT_EXP) * (1 if i is None else f[i])
    return t


def escribir(cur):
    """Cambia sólo los `NivelN=` del archivo."""
    p = Path(D.REPO) / 'datos-editados/Dat/Niveles.dat'
    t = p.read_bytes().decode('cp1252')
    t, k = re.subn(r'(?m)^Nivel(\d+)=\d+', lambda m: f'Nivel{m[1]}={cur[int(m[1])]}', t)
    assert k == 59, k
    p.write_bytes(t.encode('cp1252'))
    print('escrito', p)


def main():
    archivos = [a for a in sys.argv[1:] if not a.startswith('--')]
    por_clase = leer(archivos[0])
    cur = curva(por_clase) if '--curva' in sys.argv else curva_actual()
    medio = {n: tuple(statistics.median(por_clase[c][n][i] for c in CLASES) for i in range(3)) for n in por_clase[CLASES[0]]}
    print('Nivel: experiencia que pide / horas de la clase del medio')
    print(' '.join(f'{n}:{v}/{tiempo(cur, medio, n, n + 1):.2f}' for n, v in cur.items()))
    tramos = [(1, 10), (10, 20), (20, 30), (30, 40), (40, 50), (1, 50), (50, 60)]
    print(f'\n{"Horas":14s}' + ''.join(f'{a}-{b}'.rjust(8) for a, b in tramos) + '   oro / equipo / hechizos / pociones (millones, a 50)')
    for c in [None] + CLASES:
        pts = por_clase[c] if c else medio
        fila = f'{D.CLASES[c] if c else "la del medio":14s}' + ''.join(f'{tiempo(cur, pts, a, b):8.1f}' for a, b in tramos)
        if c:
            cos = costos(c)
            eq, hz = (sum(v[k] for v in cos.values()) / 1e6 for k in (0, 1))
            oro, poc = tiempo(cur, pts, 1, 50, 1) * MULT_ORO / 1e6, tiempo(cur, pts, 1, 50, 2) / 1e6
            fila += f'   {oro:6.1f} / {eq:4.1f} / {hz:4.1f} / {poc:4.1f}   queda {oro - eq - hz - poc:6.1f}'
        print(fila)
    if len(archivos) > 1:
        grupo = leer(archivos[1], 'miembros')
        for k, pts in sorted(grupo.items()):
            # Lo que no se midió (niveles bajos), como la clase del medio.
            pts = {**{n: v for n, v in medio.items() if n < min(pts)}, **pts}
            print(f'{f"grupo de {k}":14s}' + ''.join(f'{tiempo(cur, pts, a, b):8.1f}' for a, b in tramos)
                  + '   por nivel, contra solo: ' + ' '.join(f'{n}:{v[0] / en_nivel(medio, n)[0]:.2f}' for n, v in pts.items() if n in grupo[k]))
    if '--curva' in sys.argv:
        escribir(cur)


if __name__ == '__main__':
    main()
