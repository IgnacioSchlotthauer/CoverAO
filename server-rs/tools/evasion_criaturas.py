#!/usr/bin/env python3
"""Cuánto esquivan las criaturas, según su nivel (P-233, D-580).

En el original algunas esquivan mucho más que otras de su nivel: contra el Saqueador de minas un guerrero de nivel 50 con
100 de armas y 35 de agilidad acierta 50 de cada 100, y un asesino 37. Acá ninguna criatura del mundo esquiva tanto como
para que un Asesino o un Clérigo de su nivel (0,85 en `[MODATAQUEARMAS]`) acierte menos de 60 de cada 100. A las que ya
estaban por debajo no se las toca.

  evasion_criaturas.py            muestra las que se pasan
  evasion_criaturas.py --aplicar  además las corrige en datos-editados/Dat/NPCs.dat
  evasion_criaturas.py --revisar  sale con 1 si alguna se pasa
"""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import guia_datos as D  # noqa: E402
import nivelar_criaturas as N  # noqa: E402

ACIERTA = 60
CLASE = 0.85


def poder_ataque(skill, agilidad, nivel, mod):
    """`PoderAtaqueArma` (SistemaCombate.bas:73)."""
    veces = 0 if skill < 31 else 1 if skill < 61 else 2 if skill < 91 else 3
    return round((skill + veces * agilidad) * mod) + 2.5 * max(nivel - 12, 0)


def tope(nivel):
    """Lo máximo que esquiva una criatura de ese nivel: `50 + (ataque - evasión) * 0,4 >= ACIERTA`."""
    n = min(50, max(1, nivel))
    return int(poder_ataque(D.skill_tope(n), 35 if n >= 20 else 30, n, CLASE) - (ACIERTA - 50) / 0.4)


def main():
    en_mundo = N.en_el_mundo()
    fuera = []
    for i, k in sorted(D.NPC.items()):
        if i not in N.JEFES and i not in en_mundo:
            continue
        nivel = N.JEFES[i][0] if i in N.JEFES else N.nivel_npc(k)
        ev = D.ival(k.get('PODEREVASION')) or 0
        if ev > tope(nivel):
            fuera.append((i, k['NAME'], nivel, ev, tope(nivel)))
    for i, nombre, nivel, ev, t in fuera:
        print(f'{i:4} {nombre:32} nivel {nivel:3}: esquiva {ev} -> {t}')
    print(f'{len(fuera)} criaturas esquivan de más')
    if '--aplicar' in sys.argv:
        p = os.path.join(D.REPO, 'datos-editados', 'Dat', 'NPCs.dat')
        s = open(p, encoding='cp1252', newline='').read()
        for i, _, _, _, t in fuera:
            m = re.search(r'(?ms)^\[NPC%d\].*?(?=^\[|\Z)' % i, s)
            b, n = re.subn(r'(?mi)^(PoderEvasion[ \t]*=[ \t]*)-?\d+', lambda x: x[1] + str(t), m[0], count=1)
            assert n == 1, i
            s = s[:m.start()] + b + s[m.end():]
        open(p, 'w', encoding='cp1252', newline='').write(s)
    return 1 if '--revisar' in sys.argv and fuera else 0


if __name__ == '__main__':
    sys.exit(main())
