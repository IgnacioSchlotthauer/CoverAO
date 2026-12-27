#!/usr/bin/env python3
"""Cuánto trabajo cuesta el equipo fabricado (P-157).

    python3 tools/profesiones.py caza.csv      # caza.csv: lo escribe `caza_seguida` (ver economia.py)

Horas de un trabajador del oficio con la skill en 100, con las reglas de `oficios.rs`: un intento cada
0,9 s (el macro de trabajo del cliente), un lingote por intento al fundir y las pieles cazando con un
personaje de nivel alto. Las pieles también las vende el Vendedor General: se toma lo que salga más corto,
cazarlas o juntar el oro a nivel 45 para comprarlas sin skill de Comercio. Para comparar, cuánto oro junta cazando en ese tiempo un personaje de nivel 45.
Caminar hasta la mina y vender se suma aparte.
"""
import statistics
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import economia as E  # noqa: E402
import guia_datos as D  # noqa: E402

INTENTO = 0.9
SUERTE = int(-0.00125 * 100 * 100 - 0.3 * 100 + 49)       # `suerte_trabajo(100)`
MINERAL = min(1, 5 / SUERTE) * 3.5 / INTENTO              # por segundo: el Minero saca de 1 a 6
LENA = min(1, 6 / SUERTE) * 2.5 / INTENTO                 # el Leñador, de 1 a 4
# Segundos entre una presa y la siguiente (encontrarla y matarla), según cuántas hay por mapa: 31 lobos en el
# mejor, 12 lobos invernales, 8 huargos y 4 osos pardos (son 23 en todo el mundo).
PRESAS = {501: 6, 616: 25, 538: 15, 580: 8, 605: 10}
S = {}                                                    # segundos por unidad
for clave, cruda in (('LINGH', 14), ('LINGP', 20), ('LINGO', 35)):
    S[clave] = cruda / MINERAL + INTENTO
S['MADERA'] = 1 / LENA
PIELES = {'PIELLOBO': 414, 'PIELOSOPARDO': 415, 'PIELOSOPOLAR': 1145}
CAZADAS = {k: min(PRESAS[n] * 100 / p for n, p in D.TIRAN[piel]) for k, piel in PIELES.items()}
S.update(CAZADAS)
TRAMOS = ['Sacro I', 'Sacro II', 'Sacro III', 'Sacro IV']


def horas(i):
    return sum((D.g(i, k) or 0) * s for k, s in S.items()) / 3600


def equipo(c, tramo):
    """{ranura: objeto}: lo último de ese tramo que lleva la clase."""
    r = {}
    for slot, ev in D.progresion_fabricada(c).items():
        if slot not in ('Cuerpo (bajos)', 'Flechas', 'Nudillos'):
            for _, i in ev:
                if D.tramo(i) == tramo:
                    r[slot] = i
    return r


def main():
    pts = E.leer(sys.argv[1])
    oro = {n: statistics.median(E.en_nivel(pts[c], n)[1] for c in E.CLASES) * E.MULT_ORO for n in (30, 37, 45, 50)}
    print('Segundos por piel cazada: ' + ', '.join(f'{k} {v:.0f}' for k, v in CAZADAS.items()))
    for k, piel in PIELES.items():
        if any(f['tipo'] == 'tienda' for f in D.fuentes(piel)):
            S[k] = min(S[k], D.g(piel, 'VALOR') / oro[45] * 3600)
    print('Segundos por unidad: ' + ', '.join(f'{k} {v:.1f}' for k, v in S.items()))
    print('Por hora: ' + ', '.join(f'{k} {3600 / v:.0f}' for k, v in S.items()))
    print('Oro por hora cazando: ' + ', '.join(f'nivel {n} {v:,.0f}' for n, v in oro.items()))
    print(f'\n{"Horas del equipo":16s}' + ''.join(t.rjust(22) for t in TRAMOS))
    tot = {t: [] for t in TRAMOS}
    for c in E.CLASES:
        fila = f'{D.CLASES[c]:16s}'
        for t in TRAMOS:
            e = equipo(c, t)
            h = {s: horas(i) for s, i in e.items()}
            tot[t].append(sum(h.values()))
            fila += (f'{sum(h.values()):.1f} (' + ' '.join(f'{s[:2]}{v:.1f}' for s, v in h.items()) + ')').rjust(30)
        print(fila)
    for t in TRAMOS:
        m = statistics.median(tot[t])
        print(f'{t}: la mitad de las clases {m:.1f} h; en oro de cazar a nivel 45, {m * oro[45] / 1e6:.2f} millones')


if __name__ == '__main__':
    main()
