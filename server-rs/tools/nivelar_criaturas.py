#!/usr/bin/env python3
"""Experiencia y oro de las criaturas según su nivel (P-147, D-533).

Muchas criaturas del original daban la mitad de lo que correspondía a su nivel (los golems) y
otras de más (los elementales, el Lord Orco). Acá cada criatura hostil de nivel 10 o más que esté
en el mundo queda dentro de una franja: experiencia por punto de vida y oro por punto de
experiencia.

Los jefes van aparte: lo que le toca a cada uno del grupo mínimo (docs-migracion/JEFES.md) es la
experiencia de 1,2 veces lo que cazaría en ese rato, y el oro de 1,5 veces. Antes rendían cerca del
doble de cazar.

  nivelar_criaturas.py            muestra lo que está fuera de la franja
  nivelar_criaturas.py --aplicar  además lo corrige en datos-editados/Dat/NPCs.dat
"""
import json
import math
import re
import sys
from collections import Counter
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import guia_datos as D  # noqa: E402

# (nivel, experiencia por punto de vida) y cuánto se puede apartar.
EXP_VIDA = [(1, 1.2), (8, 1.45), (14, 1.75), (20, 2.0), (26, 2.25), (32, 2.35), (40, 2.6), (45, 2.8), (50, 3.3), (90, 3.3)]
MARGEN = 0.15
# Oro por punto de experiencia y cuánto se puede apartar. Baja con el nivel: al principio hace falta
# para equiparse y desde el 25 sobraba.
ORO_EXP = [(1, 0.25), (15, 0.25), (25, 0.18), (40, 0.12), (90, 0.12)]
MARGEN_ORO = 0.28
NIVEL_MINIMO = 10
# jefe: (nivel del grupo, cuántos, minutos de pelea), de docs-migracion/JEFES.md.
JEFES = {
    570: (40, 5, 4.5), 633: (45, 3, 6), 641: (48, 3, 6), 614: (50, 3, 6), 547: (50, 3, 6), 626: (50, 3, 6.5),
    644: (9, 1, 2), 646: (20, 3, 1.5), 648: (27, 3, 2), 650: (36, 4, 3), 652: (49, 5, 3.2),  # D-535
    582: (50, 5, 5.7), 597: (50, 5, 9), 542: (50, 8, 9), 511: (50, 8, 8.4), 590: (50, 8, 12),
}
# Experiencia y oro por hora de caza (sin multiplicadores) de la clase del medio: `economia.py`.
CAZA = [(9, 125e3, 37e3), (20, 490e3, 108e3), (27, 740e3, 160e3), (36, 1.2e6, 185e3), (40, 1.316e6, 210e3), (45, 1.48e6, 240e3), (50, 1.667e6, 277e3)]


# Las de `inventario_mundo.py` (importarlo rehace todo el inventario).
ANCLAS = [(5, 1), (1320, 6), (3000, 10), (58500, 20), (319000, 28), (1350000, 38), (4000000, 45), (8400000, 50)]


def nivel_npc(k):
    x = math.log(max(1, D.ival(k.get('MAXHP')) or 1) * max(1, D.ival(k.get('MAXHIT')) or 1))
    pts = [(math.log(a), n) for a, n in ANCLAS]
    i = next((i for i in range(1, len(pts)) if x <= pts[i][0]), len(pts) - 1)
    (x0, y0), (x1, y1) = pts[i - 1], pts[i]
    return max(1, round(y0 + (y1 - y0) * (x - x0) / (x1 - x0)))


def interpolar(tabla, x):
    for (a, p), (b, q) in zip(tabla, tabla[1:]):
        if x <= b:
            return p + (q - p) * max(0, x - a) / (b - a)
    return tabla[-1][1]


def redondo(x):
    q = 10 ** max(0, len(str(int(x))) - 3)
    return int(round(x / q)) * q


def en_el_mundo():
    d = json.loads((Path(D.REPO) / 'docs-migracion/MUNDO-INVENTARIO.json').read_text(encoding='utf-8'))
    m = d['mapas']
    n = Counter()
    for x in m if isinstance(m, list) else m.values():
        for c in x['criaturas']:
            q = re.match(r'(\d+)x .* \((\d+), nv', c)
            if q:
                n[int(q[2])] += int(q[1])
    return n


def corregidas():
    """{npc: (nivel, nombre, exp vieja, exp nueva, oro viejo, oro nuevo)} de lo que hay que cambiar."""
    out = {}
    for n in sorted(en_el_mundo()):
        k = D.NPC[n]
        f = lambda c: D.ival(k.get(c)) or 0  # noqa: B023,E731
        if f('HOSTILE') != 1 or f('REAPARECEMIN') or not f('GIVEEXP') or not f('MAXHP'):
            continue
        nv = nivel_npc(k)
        if nv < NIVEL_MINIMO:
            continue
        base = interpolar(EXP_VIDA, nv) * f('MAXHP')
        exp = f('GIVEEXP')
        nueva = exp if base * (1 - MARGEN) <= exp <= base * (1 + MARGEN) else redondo(base * (1 - MARGEN if exp < base else 1 + MARGEN))
        oro = f('GIVEGLD')
        # Lo que sube la experiencia no sube el oro por debajo de la franja: se mira con la nueva.
        abajo, arriba = (nueva * interpolar(ORO_EXP, nv) * (1 + q) for q in (-MARGEN_ORO, MARGEN_ORO))
        oro_n = oro if abajo <= oro <= arriba else redondo(abajo if oro < abajo else arriba)
        if (exp, oro) != (nueva, oro_n):
            out[n] = (nv, k['NAME'], exp, nueva, oro, oro_n)
    return out


def jefes():
    """{npc: (exp, oro)} que corresponde a cada jefe."""
    out = {}
    for n, (nv, cuantos, minutos) in JEFES.items():
        exp, oro = (interpolar([(x[0], x[i]) for x in CAZA], nv) / 60 * minutos * cuantos for i in (1, 2))
        out[n] = (redondo_2(exp * 1.2), redondo_2(oro * 1.5))
    return out


def redondo_2(x):
    q = 10 ** max(0, len(str(int(x))) - 2)
    return int(round(x / q)) * q


def main():
    c = corregidas()
    for n, (e1, o1) in jefes().items():
        e0, o0 = (D.ival(D.NPC[n][k]) for k in ('GIVEEXP', 'GIVEGLD'))
        if (e0, o0) != (e1, o1):
            c[n] = (nivel_npc(D.NPC[n]), D.NPC[n]['NAME'], e0, e1, o0, o1)
    for n, (nv, nombre, e0, e1, o0, o1) in sorted(c.items(), key=lambda x: x[1][0]):
        print(f'{n:4d} {nombre[:26]:26s} nivel {nv:2d}  exp {e0:7d} -> {e1:7d} (x{e1 / e0:.2f})  oro {o0:6d} -> {o1:6d}')
    print(len(c), 'criaturas fuera de la franja')
    if '--aplicar' in sys.argv and c:
        p = Path(D.REPO) / 'datos-editados/Dat/NPCs.dat'
        t = p.read_bytes().decode('cp1252')
        for n, v in c.items():
            i = re.search(rf'(?mi)^\[NPC{n}\]', t).start()
            j = t.find('\n[', i + 1)
            j = len(t) if j < 0 else j
            s = t[i:j]
            for clave, nuevo in (('GiveEXP', v[3]), ('GiveGLD', v[5])):
                s, q = re.subn(rf'(?mi)^({clave}\s*=)[^\r\n]*', lambda m, x=nuevo: m[1] + str(x), s, count=1)
                if not q:
                    s = s.rstrip('\n') + f'\n{clave}={nuevo}\n'
            t = t[:i] + s + t[j:]
        p.write_bytes(t.encode('cp1252'))
        print('escrito', p)


if __name__ == '__main__':
    main()
