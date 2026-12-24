#!/usr/bin/env python3
"""Generador de las tablas del modo Battlemap (`datos-editados/Dat/Battle.dat`).

    python3 server-rs/tools/battle_datos.py            # reescribe los bloques generados
    python3 server-rs/tools/battle_datos.py --revisar  # no escribe: avisa si quedaron viejos (sale con 1)
    python3 server-rs/tools/battle_datos.py --md       # además imprime las tablas en Markdown

`Battle.dat` se edita a mano salvo lo que está entre `' <generado: X>` y `' </generado: X>`, que
sale de `obj.dat`, `NPCs.dat`, `Hechizos.dat` y las recetas de los oficios con las mismas reglas
del juego (`guia_datos.py`: clase con `clases_prohibidas_v09`, raza, bajos). Volver a correrlo
después de agregar o cambiar equipo. Bloques:

- KIT: equipo inicial de cada clase, altos y bajos: lo mejor de la tienda del mundo hasta el
  nivel 40 en cada lugar (PLAN-BATTLEMAP 2.2).
- HECHIZOS: los que aprende cada clase al crearse, en el orden del libro. El libro tiene 35
  lugares y algunas clases pueden aprender más de 60: quedan afuera las invocaciones, los
  viajes, materializar, los escalones viejos de la escalera de caza y, si hace falta, las
  metamorfosis, resucitar y los de daño más flojos.
- PRECIOS: monedas de batalla de cada pieza fabricada de nivel 30 o más (4.5):
  Base x 2^((nivel - 30) / 6,2) redondeado a 50; cabeza y escudo, la mitad.
- TIENDA n: lo que vende cada intendente (hasta 50 objetos, D-441).
"""
import os
import re
import sys

import guia_datos as G

RUTA = os.path.join(G.ED, 'Dat', 'Battle.dat')
COMBATE = [2, 1, 6, 7, 18, 4, 5, 3, 9, 8, 10, 17]
MAX_HECHIZOS = 35      # MAXUSERHECHIZOS
MAX_TIENDA = 50        # MAX_NPC_INVENTORY_SLOTS (D-441)
PRECIO_BASE, NIVEL_BASE, DUPLICA, REDONDEO = 300, 30, 6.2, 50


def clave(c):
    return G._sin_tildes(G.CLAVE_BAL[c])


# ------------------------------------------------------------------ kit
def kit(c, bajo):
    """[cuerpo, cabeza, escudo, arma] de tienda; `None` en lo que esa clase no usa."""
    arma = de_tienda(c, 'Arma', bajo)
    # Con un arma de dos manos (arcos) van los escudos livianos para dos manos (`DosManos=1`).
    escudo = de_tienda(c, 'Escudo', bajo, dos_manos=bool(arma and G.g(arma, 'DOSMANOS')))
    return [de_tienda(c, 'Cuerpo', bajo), de_tienda(c, 'Cabeza', bajo), escudo, arma]


def de_tienda(c, slot, bajo, dos_manos=False):
    cand = [i for i in G.OBJ
            if G.candidato(i, c, slot, bajo) and G.en_tienda(i) and i not in G.CRAFT
            and G.nivel_min(i) <= 40]
    if slot == 'Arma' and G.ROL_ARMA.get(c) == 'baculo':
        cand = [i for i in cand if G.tipo_arma(i) == 'baculo']
    if dos_manos:
        cand = [i for i in cand if G.g(i, 'DOSMANOS')]
    if not cand:
        return None
    return max(cand, key=lambda i: (G.puntaje(i, slot, c), -i))


# ------------------------------------------------------------------ hechizos
def _quita_en_cadena(h, vistos=()):
    out = set()
    for r in re.findall(r'\d+', G.HZ.get(h, {}).get('REEMPLAZA', '')):
        r = int(r)
        if r not in vistos and r != h:
            out |= {r} | _quita_en_cadena(r, vistos + (h,))
    return out


def _tipo(h):
    """Orden en el libro: control, movilidad, curas, daño, mejoras, el resto."""
    hz = G.hz
    if hz(h, 'PARALIZA') or hz(h, 'INMOVILIZA') or hz(h, 'REMOVERPARALISIS'):
        return 0
    if hz(h, 'INVISIBILIDAD') or 'invisib' in G.HZ[h].get('NOMBRE', '').lower():
        return 1
    if hz(h, 'SUBEHP') == 1 or hz(h, 'CURAVENENO'):
        return 2
    if hz(h, 'SUBEHP') == 2:
        return 3
    if hz(h, 'SUBEAGILIDAD') == 1 or hz(h, 'SUBEFUERZA') == 1:
        return 4
    if hz(h, 'REVIVIR'):
        return 6
    return 5


def _afuera(h):
    n = G._sin_tildes(G.HZ[h].get('NOMBRE', ''))
    return bool(G.hz(h, 'INVOCA') or 'INVOCAR' in n or 'MATERIALIZAR' in n or 'PORTAL' in n
                or 'LLAMADO' in n or 'IMPLORAR' in n or 'MOSQUITOS' in n or 'MASCOTA' in n)


def hechizos(c):
    if G.mana(c, 60) <= 0:
        return []
    todos = {h for i, h in G.PERGAMINOS.items()
             if G.clase_puede(i, c) and G.en_tienda(i) and h in G.HZ and not _afuera(h)}
    viejos = set()
    for h in todos:
        viejos |= _quita_en_cadena(h)
    todos -= viejos
    fuerza = lambda h: G.hz(h, 'MAXHP') if G.hz(h, 'SUBEHP') else 0
    orden = sorted(todos, key=lambda h: (_tipo(h), -fuerza(h), h))
    while len(orden) > MAX_HECHIZOS:
        sobra = ([h for h in orden if 'METAMORFOSIS' in G._sin_tildes(G.HZ[h]['NOMBRE'])]
                 or [h for h in orden if _tipo(h) == 6] or [h for h in orden if _tipo(h) == 3])
        orden.remove(sobra[-1])
    return orden


# ------------------------------------------------------------------ precios y tiendas
def vendibles():
    return sorted(i for i in G.CRAFT
                  if G.nivel_min(i) >= NIVEL_BASE and not G.en_tienda(i)
                  and G.ranura(i) in ('Cuerpo', 'Cabeza', 'Escudo', 'Arma', 'Nudillos')
                  and not G.ejercito(i) and not G.g(i, 'NEWBIE')
                  and not G.OBJ[i].get('MATAFAMILIA', '').strip())


def _red(x):
    return int(x / REDONDEO + 0.5) * REDONDEO


def precio(i):
    entero = _red(PRECIO_BASE * 2 ** ((G.nivel_min(i) - NIVEL_BASE) / DUPLICA))
    return entero if G.ranura(i) in ('Cuerpo', 'Arma', 'Nudillos') else _red(entero / 2)


def tienda_de(i):
    """1 armas, 2 armaduras de placas, 3 túnicas y cueros, 4 cascos, gorros y escudos."""
    r = G.ranura(i)
    if r in ('Arma', 'Nudillos'):
        return 1
    if r != 'Cuerpo':
        return 4
    liviana = G.clase_puede(i, 2) or G.clase_puede(i, 4) or not G.clase_puede(i, 3)
    return 3 if liviana else 2


def tiendas():
    t = {1: [], 2: [], 3: [], 4: []}
    for i in vendibles():
        t[tienda_de(i)].append(i)
    orden = {'Cuerpo': 0, 'Cabeza': 1, 'Escudo': 2, 'Arma': 0, 'Nudillos': 1}
    for v in t.values():
        v.sort(key=lambda i: (orden[G.ranura(i)], G.nivel_min(i), i))
        assert len(v) <= MAX_TIENDA, f'tienda con {len(v)} objetos'
    return t


# ------------------------------------------------------------------ bloques
def bloques():
    b = {}
    b['KIT'] = [f'{clave(c)}{suf}=' + ','.join(str(i) for i in kit(c, bajo) if i)
                for c in COMBATE for bajo, suf in ((False, ''), (True, '_BAJOS'))]
    b['HECHIZOS'] = [f'{clave(c)}=' + ','.join(map(str, hechizos(c))) for c in COMBATE if hechizos(c)]
    b['PRECIOS'] = [f'{i}={precio(i)}' for i in vendibles()]
    for n, objs in tiendas().items():
        b[f'TIENDA {n}'] = [f'NROITEMS={len(objs)}'] + [f'Obj{k}={i}-1' for k, i in enumerate(objs, 1)]
    return b


def aplicar(t):
    nl = '\r\n' if '\r\n' in t else '\n'
    for nombre, lineas in bloques().items():
        ini, fin = f"' <generado: {nombre}>", f"' </generado: {nombre}>"
        a, z = t.find(ini), t.find(fin)
        assert 0 <= a < z, f'falta el bloque {nombre} en Battle.dat'
        t = t[:a + len(ini)] + nl + ''.join(x + nl for x in lineas) + t[z:]
    return t


def md():
    print('| clase | cuerpo | cabeza | escudo | arma |\n|---|---|---|---|---|')
    for c in COMBATE:
        for bajo in (False, True):
            p = kit(c, bajo)
            print(f"| {G.CLASES[c]}{' (bajos)' if bajo else ''} | "
                  + ' | '.join(f'{G.nombre(i)} ({i})' if i else '—' for i in p) + ' |')
    print()
    for c in COMBATE:
        h = hechizos(c)
        print(f"- {G.CLASES[c]} ({len(h)}): " + ', '.join(G.HZ[x]['NOMBRE'].strip() for x in h))
    print()
    print('| nivel | cuerpo / arma | cabeza / escudo | piezas |\n|---|---|---|---|')
    v = vendibles()
    for n in sorted({G.nivel_min(i) for i in v}):
        e = _red(PRECIO_BASE * 2 ** ((n - NIVEL_BASE) / DUPLICA))
        print(f'| {n} | {e} | {_red(e / 2)} | ' + ', '.join(G.nombre(i) for i in v if G.nivel_min(i) == n) + ' |')


def main():
    t = open(RUTA, encoding='cp1252', newline='').read()
    nuevo = aplicar(t)
    if '--md' in sys.argv:
        md()
    if '--revisar' in sys.argv:
        if nuevo != t:
            print('Battle.dat quedó viejo: corré server-rs/tools/battle_datos.py', file=sys.stderr)
            sys.exit(1)
        print('Battle.dat al día')
        return
    if nuevo != t:
        open(RUTA, 'w', encoding='cp1252', newline='').write(nuevo)
    b = bloques()
    print(f"Battle.dat: {len(b['KIT'])} kits, {len(b['PRECIOS'])} precios, tiendas de "
          + ', '.join(str(len(v)) for v in tiendas().values()) + ' objetos')


if __name__ == '__main__':
    main()
