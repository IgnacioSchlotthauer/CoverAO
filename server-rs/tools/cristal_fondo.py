#!/usr/bin/env python3
"""El fondo del Dungeon Cristal, mapa 232 (P-154, D-538).

Del segundo piso (nivel 31 a 39) se pasaba a yetis de 60 y golems de 66. Ahora el tercero tiene dos
criaturas propias de 47 y 50, y los grandes quedan un piso más abajo, en la Caverna del Dragón (250).

    cristal_fondo.py                 arma las criaturas y el mapa en datos-editados
    nivelar_criaturas.py --aplicar   después: les pone la experiencia y el oro de su nivel

Si se vuelve a correr `dungeons_nuevos.py`, correr después `jefes_nuevos.py` y éste.
"""
import os
import random
import re

import csmio
import dungeons_nuevos as N

MAPA = 232
YETI, GOLEM = 656, 657
ROJA = 38
CRIATURAS = {
    YETI: dict(nombre='Yeti Joven', familia='Gigante', body=370, hp=21000, golpe=(175, 275), pa=265, pe=130, defensa=25,
               items=[(416, 2, 30), (1906, 1, 30), (27, 5, 40), (388, 2, 15), (ROJA, 10, 25), (1266, 1, 1)]),
    GOLEM: dict(nombre='Golem de Escarcha', familia='Gigante', body=377, hp=36000, golpe=(170, 235), pa=260, pe=110, defensa=45,
                items=[(388, 3, 25), (1906, 1, 40), (416, 1, 20), (670, 1, 1), (905, 1, 1)]),
}
CUANTAS = [(YETI, 9), (GOLEM, 6)]
TITULO = "'**************************** FONDO DEL DUNGEON CRISTAL (D-538) ****************************\n"


def npcs_dat():
    ruta = os.path.join(N.EDITADOS, 'Dat/NPCs.dat')
    s = open(ruta, encoding='cp1252', newline='').read()
    s = s.split(TITULO)[0].rstrip('\n') + '\n\n' + TITULO + "' Las arma tools/cristal_fondo.py: cambiarlas ahí.\n"
    s += '\n'.join(N.texto_npc(n, d) for n, d in sorted(CRIATURAS.items()))
    s, k = re.subn(r'(?mi)^NumNPCs=\d+', f'NumNPCs={max(CRIATURAS)}', s)
    assert k == 1
    open(ruta, 'w', encoding='cp1252', newline='').write(s)


def mapa():
    m = csmio.leer(N.ruta_mapa(MAPA))
    p = N.Piso.__new__(N.Piso)
    p.m, p.rng, p.ocupado = m, random.Random(MAPA), set()
    tapadas = {(b[0], b[1]) for b in m.bloqueos}
    # A dónde se llega caminando desde la puerta de arriba.
    libre, cola = set(), [m.salidas[0][:2]]
    while cola:
        x, y = cola.pop()
        if (x, y) in libre or (x, y) in tapadas or not (1 <= x <= 100 and 1 <= y <= 100):
            continue
        libre.add((x, y))
        cola += [(x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)]
    p.libre = libre - {s[:2] for s in m.salidas}
    m.npcs = []
    p.criaturas(CUANTAS, [s[:2] for s in m.salidas], 12)
    csmio.escribir(m, os.path.join(N.EDITADOS, 'Maps', f'mapa{MAPA}.csm'))
    print(csmio.nombre(m), len(libre), 'baldosas', m.npcs)


if __name__ == '__main__':
    npcs_dat()
    mapa()
