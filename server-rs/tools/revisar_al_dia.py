#!/usr/bin/env python3
"""La cláusula de "todo al día": lo que cambia en el juego también cambia en la wiki, las guías y las novedades.

La mayor parte de la wiki sale sola de los datos (server-rs/web/generar.py). Esto cuida lo que se escribe a mano:

- `revisar_al_dia.py`                 las guías dicen lo mismo que el juego: precios, portales, quién da las
                                      misiones, comandos, teclas y lo que trae un personaje nuevo.
- `revisar_al_dia.py --rango A..B`    además, si esos commits tocan el juego, `web/novedades.md` tiene que
                                      cambiar también. Lo que no se nota jugando se marca `[sin novedades]`
                                      en el mensaje del commit.

Lo corre el pipeline antes de desplegar (.github/workflows/servidor.yml) y también el generador de la web.
Sale con 1 si algo quedó viejo.
"""
import argparse
import os
import re
import subprocess
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
SRV = os.path.dirname(AQUI)
REPO = os.path.dirname(SRV)
sys.path.insert(0, AQUI)

PASOS = os.path.join(SRV, 'crates', 'ao-client', 'assets', 'guia', 'primeros-pasos.md')
GUIAS = os.path.join(SRV, 'web', 'guias')
NOVEDADES = 'server-rs/web/novedades.md'
# Lo que, si cambia, se nota jugando.
JUEGO = ('datos-editados/', 'cliente-editado/', 'server-rs/crates/ao-game/src/', 'server-rs/crates/ao-client/src/', 'server-rs/crates/ao-client/assets/')
SIN = '[sin novedades]'


def leer(p):
    with open(p, encoding='utf-8') as f:
        return f.read()


def fuente(*ruta):
    return leer(os.path.join(SRV, 'crates', *ruta))


def num(t):
    return int(t.replace('.', ''))


def filas(md, *cabecera):
    """Filas de la tabla que empieza con esas columnas."""
    m = re.search(r'^\| *' + r' *\| *'.join(map(re.escape, cabecera)) + r' *\|\n\|[-| :]+\|\n((?:\|.*\n?)+)', md, re.M)
    if not m:
        return None
    return [[c.strip() for c in f.strip().strip('|').split('|')] for f in re.sub(r'\[\[[^\]]*\]\]', lambda x: x.group().replace('|', '¦'), m.group(1)).splitlines()]


def textos():
    """Lo que las guías escritas a mano dicen mal. Lista de frases."""
    import csmio
    import guia_datos as D
    mal = []
    md = leer(PASOS)

    # Precios: "[[Objeto]] … | quién | 3.000 o 1.500". Con más precios que objetos distintos, o al revés, es un rango.
    por_nombre = {}
    for i in D.OBJ:
        if D.en_tienda(i):
            por_nombre.setdefault(D.nombre(i).lower(), D.g(i, 'VALOR'))
    t = filas(md, 'Qué', 'A quién', 'Cuánto sale')
    if t is None:
        mal.append('primeros-pasos.md: falta la tabla de qué comprar primero')
    for que, _a, sale in t or []:
        objs = [o.split('¦')[0] for o in re.findall(r'\[\[([^\]]+)\]\]', que)]
        dice = [num(x) for x in re.findall(r'\d[\d.]*', sale)]
        if not objs:
            continue
        falta = [o for o in objs if o.lower() not in por_nombre]
        if falta:
            mal.append(f'primeros-pasos.md: ninguna tienda vende {", ".join(falta)}')
            continue
        hay = [por_nombre[o.lower()] for o in objs]
        bien = dice == [min(hay), max(hay)] if ' a ' in sale else dice == hay
        if not bien:
            mal.append(f'primeros-pasos.md: {", ".join(objs)} sale {hay} y la guía dice "{sale}"')

    # Portales al Newbie Dungeon: tiene que haber una salida ahí que lleve a él.
    newbie = {m for m, n in D.MAPA_NOMBRE.items() if 'newbie dungeon' in n.lower() or 'dungeon newbie' in n.lower()}
    for ciudad, donde in filas(md, 'Tu ciudad', 'Portal: mapa, X, Y') or [['', '']]:
        c = [int(x) for x in re.findall(r'\d+', donde)]
        if len(c) != 3:
            mal.append('primeros-pasos.md: falta la tabla de portales al Newbie Dungeon')
        elif not any(s[0] == c[1] and s[1] == c[2] and s[2] in newbie for s in csmio.leer(D.efectivo(f'Maps/mapa{c[0]}.csm')).salidas):
            mal.append(f'primeros-pasos.md: en el mapa {c[0]} no hay portal al Newbie Dungeon en {c[1]}, {c[2]} ({ciudad})')

    # Quién da las primeras misiones: "En Nix, **Aleroy** (17, 52)".
    donde = {}
    for n in D.NPC:
        donde.setdefault(D.NPC[n].get('NAME', '').strip().lower(), set()).update(D.NPC_MAPAS.get(n, ()))
    for ciudad, nombre, x, y in re.findall(r'En ([^,\n]+), \*\*([^*]+)\*\* \((\d+), (\d+)\)', md):
        ms = [m for m in donde.get(nombre.lower(), ()) if D.ciudad_de_mapa(m).lower() == ciudad.lower()]
        if not any((int(x), int(y)) == (px, py) and D.NPC.get(n, {}).get('NAME', '').strip().lower() == nombre.lower()
                   for m in ms for px, py, n in csmio.leer(D.efectivo(f'Maps/mapa{m}.csm')).npcs):
            mal.append(f'primeros-pasos.md: {nombre} no está en {ciudad} en {x}, {y}')

    # El oro con que nace un personaje.
    oro = re.search(r'u\.stats\.gld = if completo \{ (\d+) \}', fuente('ao-game', 'src', 'tcp.rs'))
    dice = re.search(r'([\d.]+\d) de oro', md)
    if not oro or not dice or num(dice.group(1)) != int(oro.group(1)):
        mal.append(f'primeros-pasos.md: un personaje nuevo empieza con {oro and oro.group(1)} de oro y la guía dice {dice and dice.group(1)}')

    # Comandos y teclas.
    # Los que entiende el chat: `comando()` y `COMANDOS_EXTRA`, sin las ventanas de prueba del final, y los de misiones.
    existen = set(re.findall(r'"([A-ZÑ]{2,})"', fuente('ao-client', 'src', 'comandos.rs').split('fn probar_ventana')[0]
                             + re.search(r'COMANDOS\b.*?;\n', fuente('ao-client', 'src', 'quests.rs').split('pub const ', 1)[1], re.S).group()))
    config = fuente('ao-client', 'src', 'config.rs')
    fabrica = config[config.index('impl Default for Teclas'):]
    fabrica = dict(re.findall(r'(\w+): s\("([^"]+)"\)', fabrica[:fabrica.index('\n}\n')]))
    todas = [(PASOS, md)] + [(os.path.join(GUIAS, f), leer(os.path.join(GUIAS, f))) for f in sorted(os.listdir(GUIAS)) if f.endswith('.md')]
    for p, texto in todas:
        for c in sorted(set(re.findall(r'`/([A-ZÑ]+)', texto)) - existen):
            mal.append(f'{os.path.basename(p)}: el comando /{c} no existe')
    for tecla, hace in filas(leer(os.path.join(GUIAS, 'controles.md')), 'Tecla', 'Qué hace') or [['', '']]:
        campo = next((k for frase, k in TECLAS.items() if hace.startswith(frase)), None)
        if campo and fabrica.get(campo, '').lower() != tecla.strip('`').lower():
            mal.append(f'controles.md: "{hace}" es con {fabrica.get(campo)} y la guía dice {tecla}')
    return mal


# Cómo se llama en `config.rs` (Teclas) lo que explica cada fila de controles.md.
TECLAS = {'Entrar o salir del modo combate': 'modo_combate', 'Atacar': 'atacar', 'Agarrar': 'agarrar', 'Usar el objeto': 'usar', 'Equipar': 'equipar', 'Tirar': 'tirar',
          'Ocultarte': 'ocultarse', 'Robar': 'robar', 'Domar': 'domar', 'Meditar': 'meditar', 'Trabajar': 'macro_trabajo', 'Hablar por voz': 'voz', 'Opciones': 'opciones',
          'Sacar una captura': 'captura'}


def novedades(rango):
    """Archivos del juego que cambiaron en `rango` sin que cambien las novedades."""
    def git(*a):
        return subprocess.run(['git', '-C', REPO, *a], capture_output=True, text=True, check=True).stdout
    if NOVEDADES in git('diff', '--no-renames', '--name-only', rango).split('\n'):
        return []
    out = []
    for c in git('log', '--no-merges', '--format=%H', rango).split():
        if SIN not in git('log', '-1', '--format=%B', c):
            tocados = [f for f in git('show', '--no-renames', '--format=', '--name-only', c).split('\n') if f.startswith(JUEGO)]
            if tocados:
                out.append(f'{git("log", "-1", "--format=%h %s", c).strip()} toca {tocados[0]}' + (f' y {len(tocados) - 1} más' if len(tocados) > 1 else ''))
    return out


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument('--rango', help='commits que se van a desplegar, A..B')
    a = ap.parse_args()
    mal = textos()
    for m in mal:
        print('viejo:', m)
    if a.rango:
        faltan = novedades(a.rango)
        for f in faltan:
            print('sin novedades:', f)
        if faltan:
            print(f'Contá el cambio en {NOVEDADES}, o poné {SIN} en el mensaje del commit si no se nota jugando.')
        mal += faltan
    print('Todo al día.' if not mal else f'{len(mal)} cosas para poner al día.')
    return 1 if mal else 0


if __name__ == '__main__':
    sys.exit(main())
