#!/usr/bin/env python3
"""El golpe de cada criatura que pega cuerpo a cuerpo (P-269, D-603): `Snd1=` de NPCs.dat.

    python3 tools/sonidos/golpes.py             # lo escribe en datos-editados/Dat/NPCs.dat
    python3 tools/sonidos/golpes.py --revisar   # sólo mira que esté y que no falte ninguna

En los datos originales 111 criaturas no tenían sonido propio y todas sonaban con el golpe seco de siempre (`10.wav`), que en
un golem o una momia parecía un flechazo. Los golems y la momia tienen el suyo; las demás, el de su tipo.
"""
import re
import sys
from pathlib import Path

NPCS = Path(__file__).resolve().parents[3] / 'datos-editados' / 'Dat' / 'NPCs.dat'
GOLPES = {
    536: [576], 537: [577], 538: [552], 539: [579], 540: [575], 541: [581], 542: [587], 543: [600], 544: [601], 545: [657],
    546: [502, 507, 513, 518, 546, 628],  # zombis
    547: [503, 508, 514, 519, 583, 627, 647, 650, 651],  # esqueletos
    548: [586, 630, 631],  # fantasmas
    549: [554, 620, 632, 646, 654],  # vampiros y liches
    550: [505, 516, 540, 563],  # goblins y duendes
    551: [522, 523, 524, 549, 555],  # orcos
    552: [541, 556, 574, 585, 637, 640, 656],  # ogros y gigantes
    553: [592],  # el Ent
    554: [525, 532, 533, 588],  # aves
    555: [529, 535, 564, 638, 648, 649],  # insectos, arañas y gusanos
    556: [536, 538, 539, 545, 605, 634, 644, 645],  # mordidas
    557: [629, 642, 652, 653, 655],  # fuego
    558: [537, 548, 571, 595],  # agua, barro y tentáculos
    559: [553, 573, 578, 604, 606, 636],  # reptiles
    560: [534, 543, 572, 596, 618, 619],  # demonios
    561: [509, 520, 527],  # dragones
    562: [558, 559, 561, 568, 589, 591, 593, 615, 617],  # gente con espada
    563: [512, 550, 551, 603, 610, 611, 612, 613, 614],  # hechiceros
}
# Tira con arco: el flechazo le queda bien.
CON_EL_DE_SIEMPRE = {567}


def aplicar(t):
    de = {n: w for w, ns in GOLPES.items() for n in ns}
    partes, faltan, sin = re.split(r'(?m)^(?=\[NPC\d+\])', t), dict(de), []
    for k, p in enumerate(partes):
        m = re.match(r'\[NPC(\d+)\]', p)
        if not m:
            continue
        n, v = int(m[1]), lambda c: int((re.search(rf'(?mi)^{c}=\s*(\d+)', p) or [0, 0])[1])
        if n not in de:
            if v('Hostile') == 1 and v('MaxHIT') > 0 and v('Snd1') == 0 and n not in CON_EL_DE_SIEMPRE:
                sin.append(n)
            continue
        assert v('Snd1') in (0, faltan[n]), f'NPC{n} ya tiene otro golpe'
        p = re.sub(r'(?mi)^Snd1=.*\n', '', p)
        lineas = p.split('\n')
        j = max(i for i, l in enumerate(lineas) if re.match(r'\w[^=]*=', l))
        lineas.insert(j + 1, f'Snd1={faltan.pop(n)}')
        partes[k] = '\n'.join(lineas)
    assert not faltan, faltan
    return ''.join(partes), sin


if __name__ == '__main__':
    antes = NPCS.read_bytes().decode('cp1252')
    t, sin = aplicar(antes)
    if '--revisar' in sys.argv:
        if t != antes:
            sys.exit('NPCs.dat: a alguna criatura le falta su golpe; corré tools/sonidos/golpes.py')
        if sin:
            sys.exit(f'criaturas que pegan sin sonido propio: {sin}')
        print(f'{sum(map(len, GOLPES.values()))} criaturas con su golpe')
    else:
        NPCS.write_bytes(t.encode('cp1252'))
        print(f'escritas {sum(map(len, GOLPES.values()))}; sin sonido propio: {sin}')
