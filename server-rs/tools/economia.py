#!/usr/bin/env python3
"""Progreso lento y oro (D-506): cuánto se tarda en cada nivel, cuánto oro deja y cuánto cuesta.

Entrada: el CSV de peleas que escribe la prueba `clases_contra_criaturas`
(`MATRIZ_CSV=caza.csv cargo test --release -p ao-server --test matriz_combate --
--ignored clases_contra_criaturas`).

  economia.py caza.csv             tabla de horas, oro y gasto por clase
  economia.py caza.csv --curva     además escribe datos-editados/Dat/Niveles.dat

La curva sale de las horas que se quiere que dure cada nivel (`horas`) por la experiencia por
hora de la clase del medio en ese nivel. Todo es caza sin parar (3 s entre criaturas, sin
caminar, comprar ni morir): jugando de verdad se tarda bastante más.
"""
import csv
import statistics
import sys
from collections import defaultdict
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import guia_datos as D  # noqa: E402

MULT_EXP = 10  # [INIT] MultiplicadorExperiencia
MULT_ORO = 3  # [INIT] MultiplicadorOro
# horas(nivel) = A * nivel ** P, con los primeros 8 niveles más cortos para arrancar con ganas
# (P-118): 4 minutos el 1, 1 h 24 el 10, 2 h 34 el 20, 5 h 40 el 49 (unas 150 h de 1 a 50).
A, P = 0.19, 0.87
ROJA, AZUL, FLECHA = 20, 25, 70
CLASES = [c for c in D.CLASES if c not in D.TRABAJADORAS]
TRAMOS = [(1, 10), (10, 15), (15, 20), (20, 25), (25, 30), (30, 35), (35, 40), (40, 45), (45, 50)]


def horas(nivel):
    return A * nivel ** P * min(1.0, 0.35 + 0.65 * (nivel - 1) / 7)


def redondo(x, cifras=3):
    """Redondea a `cifras` cifras significativas."""
    x = int(round(x))
    q = 10 ** max(0, len(str(x)) - cifras)
    return int(round(x / q)) * q


def leer(archivo):
    """{(nivel, clase): (exp/h, oro/h, pociones/h)} de su mejor presa, con multiplicadores 1."""
    mejor = {}
    for r in csv.DictReader(open(archivo), delimiter=';'):
        if r['gano'] != '1':
            continue
        n, c, npc = int(r['nivel']), int(r['clase']), int(r['npc'])
        h = (float(r['ms']) + 3000) / 3.6e6
        exp, oro = D.ival(D.NPC[npc].get('GIVEEXP')), D.ival(D.NPC[npc].get('GIVEGLD'))
        gasto = int(r['rojas']) * ROJA + int(r['azules']) * AZUL
        if c == 10:
            gasto += float(r['ms']) / 1300 * FLECHA
        f = (exp / h, oro / h, gasto / h)
        if f > mejor.get((n, c), (0, 0, 0)):
            mejor[n, c] = f
    return mejor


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
    """{nivel: (equipo, hechizos o manuales de caza)} de lo que esa clase compra en la tienda."""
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


def escribir(cur):
    lineas = [
        "'D-506: cuánta experiencia pide cada nivel para pasar al siguiente (del 1 al 59).",
        "'Más alto = más lento. Sin este archivo se usa la curva del juego original.",
        "'Al cambiarla no se pierde nada: cada personaje conserva el porcentaje que llevaba de su nivel.",
        "'La calcula server-rs/tools/economia.py con las horas de caza que se quiere que dure cada nivel.",
        '[INIT]',
        "'Qué porcentaje de la experiencia del juego original dan los muñecos de entrenamiento.",
        'ExperienciaMuneco=25',
        '',
        '[EXPERIENCIA]',
    ] + [f'Nivel{n}={v}' for n, v in cur.items()]
    p = Path(D.REPO) / 'datos-editados/Dat/Niveles.dat'
    p.write_bytes(('\n'.join(lineas) + '\n').encode('cp1252'))
    print('escrito', p)


def main():
    datos = leer(sys.argv[1])
    por_clase = defaultdict(dict)
    for (n, c), f in datos.items():
        por_clase[c][n] = f
    cur = curva(por_clase) if '--curva' in sys.argv else curva_actual()
    print('Nivel: experiencia que pide / horas de la clase del medio')
    print(' '.join(f'{n}:{v}/{horas(n):.2f}' for n, v in cur.items()))
    print(f'\n{"Clase":11s} ' + ' '.join(f'{a}-{b:<4d}'.rjust(17) for a, b in TRAMOS) + '   total a 50 | 50-60')
    for c in CLASES:
        cos, celdas = costos(c), []
        tot = [0.0, 0.0, 0.0, 0.0]
        for a, b in TRAMOS + [(50, 60)]:
            h = oro = poc = 0.0
            for n in range(a, b):
                e, o, p = en_nivel(por_clase[c], n)
                t = cur[n] / (e * MULT_EXP)
                h, oro, poc = h + t, oro + t * o * MULT_ORO, poc + t * p
            # Lo que se compra al llegar a cada nivel del tramo.
            desde = 1 if a == 1 else a + 1
            gasto = sum(sum(v) for n, v in cos.items() if desde <= n <= b)
            if a == 50:
                fin = f'{h:5.0f} h {oro / 1e6:5.0f}M'
                continue
            for k, v in enumerate((h, oro, gasto, poc)):
                tot[k] += v
            celdas.append(f'{h:4.1f}h {oro / 1e3:6.0f}/{(gasto + poc) / 1e3:<6.0f}'.rjust(17))
        eq, hz = (sum(v[k] for v in cos.values()) for k in (0, 1))
        print(f'{D.CLASES[c][:11]:11s} ' + ' '.join(celdas)
              + f'  {tot[0]:4.0f} h, gana {tot[1] / 1e6:5.1f}M, equipo {eq / 1e6:4.1f}M,'
              f' hechizos {hz / 1e6:4.1f}M, pociones {tot[3] / 1e6:4.1f}M | {fin}')
    if '--curva' in sys.argv:
        escribir(cur)


if __name__ == '__main__':
    main()
