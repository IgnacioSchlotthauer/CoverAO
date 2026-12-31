#!/usr/bin/env python3
"""Más criaturas de nivel 17 a 22 del lado de Ullathorpe y Nix (P-177, D-543).

    mas_caza.py            muestra dónde quedarían
    mas_caza.py --aplicar  escribe los mapas en datos-editados

Las catacumbas unen Ullathorpe con Nix. Parte de los mapas del commit BASE, así que se puede correr las veces
que haga falta; sólo agrega criaturas.
"""
import sys

import csmio
import pieles

BASE = '405dd61'
LORD_ZOMBIE, BANDIDO, ASESINO, JABALI = 507, 530, 531, 557
MAS = {41: {LORD_ZOMBIE: 5}, 44: {LORD_ZOMBIE: 5}, 257: {BANDIDO: 5, ASESINO: 3}, 46: {JABALI: 6}}


def main():
    pieles.BASE = BASE
    for n, que in MAS.items():
        m = None
        for npc, cuantos in que.items():
            m = pieles.con_mas(n, npc, cuantos, m, lejos=12)
            print(n, csmio.nombre(m), npc, [r[:2] for r in m.npcs if r[2] == npc])
        if '--aplicar' in sys.argv:
            pieles.guardar_mapa(n, m)


if __name__ == '__main__':
    main()
