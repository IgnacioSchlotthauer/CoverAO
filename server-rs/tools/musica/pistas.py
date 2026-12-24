"""Escribe `cliente-editado/Musica/pistas.txt`: qué pista suena en cada mapa (P-100, C-214).

Los mapas no se tocan: siguen con su número de MIDI original y el archivo dice qué pista le toca
a cada número. Aparte van los mapas con pista propia (ciudades, desierto, nieve, catacumbas).
"""
import glob
import os
import re
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.join(AQUI, '../../..')
sys.path.insert(0, os.path.join(AQUI, '..'))
import csmio  # noqa: E402

# Número de MIDI original -> pista.
NUMEROS = {0: 'dungeon', 2: 'campo', 3: 'dungeon', 4: 'llanura', 5: 'ullathorpe', 6: 'nueva_esperanza',
           7: 'llanura', 8: 'banderbill', 9: 'mar', 12: 'inframundo', 13: 'profundo', 14: 'profundo',
           15: 'profundo', 16: 'rinkel', 62: 'fuerte'}
CIUDADES = {'Ullathorpe': 'ullathorpe', 'Nix': 'nix', 'Banderbill': 'banderbill', 'Arghâl': 'arghal',
            'Suramei': 'suramei', 'Illiandor': 'illiandor', 'Lindos': 'lindos', 'Orac': 'orac',
            'Rinkel': 'rinkel', 'Nueva Esperanza': 'nueva_esperanza', 'Tiama': 'tiama',
            'Avanzada Imperial': 'fuerte', 'Avanzada Republicana': 'fuerte', 'Ruinas Caóticas': 'fuerte',
            'Fortaleza Kerthon': 'profundo', 'Infierno': 'inframundo'}


def mapas():
    m = {}
    for d in ('Servidor/Maps', 'datos-editados/Maps'):
        for p in glob.glob(os.path.join(RAIZ, d, '*.csm')):
            m[int(re.search(r'(\d+)\.csm', p).group(1))] = p
    return sorted(m.items())


def ciudades():
    out, n = {}, 0
    for l in open(os.path.join(RAIZ, 'datos-editados/Dat/CiudadesFaccion.dat'), encoding='cp1252'):
        if m := re.match(r'\[MAPA(\d+)\]', l):
            n = int(m.group(1))
        elif l.startswith('Ciudad='):
            out[n] = l.strip()[7:]
    return out


def battle():
    """La base y los dos Coliseos del Battlemap (en el mundo no se llega a esos mapas)."""
    t = open(os.path.join(RAIZ, 'datos-editados/Dat/Battle.dat'), encoding='cp1252').read()
    return {int(re.search(rf'^{k}=(\d+)', t, re.M).group(1)): p for k, p in (('Base', 'fuerte'), ('Coliseo', 'arena'), ('Novatos', 'arena'))}


def pista(num, nombre, zona, terreno, ciudad):
    """La pista propia del mapa, o None si le alcanza con la de su número."""
    bajo = nombre.lower()
    if ciudad in CIUDADES and (ciudad != 'Avanzada Republicana' or 'avanzada' in bajo):
        return CIUDADES[ciudad]
    for c, p in CIUDADES.items():
        if zona == 'CIUDAD' and c.lower() in bajo:
            return p
    if 'arena' in bajo.split() and zona != 'CAMPO':
        return 'arena'
    if 'catacumba' in bajo or 'cementerio' in bajo or 'cripta' in bajo:
        return 'catacumbas'
    if 'fuerte' in bajo.split() or 'campamento' in bajo.split():
        return 'fuerte'
    if zona == 'DUNGEON':
        return 'inframundo' if terreno == 'INFRAMUNDO' and num == 3 else None
    mar = any(p in bajo for p in ('océano', 'costa', 'estrecho', 'archipiélago', 'mar ', 'golfo', 'bahía'))
    if not mar and terreno == 'DESIERTO':
        return 'desierto'
    if not mar and terreno == 'NIEVE':
        return 'nieve'
    return None


def main():
    ciu, bat, propias, nombres = ciudades(), battle(), {}, {}
    for n, p in mapas():
        d = bytes(csmio.leer(p).dat)
        campo = lambda a, b: d[a:b].split(b'\0')[0].decode('cp1252').strip()
        nombre, num = campo(0, 64), campo(70, 86).split('-')[0]
        zona, terreno = campo(86, 102).upper(), campo(102, 118).upper()
        num = int(num) if num.isdigit() else 0
        t = bat.get(n) or pista(num, nombre, zona, terreno, ciu.get(n))
        if t is None and num not in NUMEROS:
            print('sin pista:', n, nombre, num)
        if t is not None and t != NUMEROS.get(num):
            propias.setdefault(t, []).append(n)
            nombres[n] = nombre
    L = ['# Qué música suena en cada mapa (cliente nuevo). Lo escribe server-rs/tools/musica/pistas.py;',
         '# se puede editar a mano. Las pistas son los .ogg de esta carpeta, sin la extensión.',
         '#   inicio = pista de la pantalla de inicio',
         '#   numero N = pista de los mapas con ese número de música (el del editor de mapas)',
         '#   mapa N = pista propia de un mapa (le gana al número)', '', 'inicio = inicio', '']
    L += [f'numero {k} = {v}' for k, v in sorted(NUMEROS.items())]
    for t, ns in sorted(propias.items()):
        L += ['', f'# {t}']
        L += [f'mapa {n} = {t}  # {nombres[n]}'.rstrip(' #') for n in ns]
    with open(os.path.join(RAIZ, 'cliente-editado/Musica/pistas.txt'), 'w', encoding='utf-8') as f:
        f.write('\n'.join(L) + '\n')
    for t, ns in sorted(propias.items()):
        print(t, len(ns), sorted({nombres[n] for n in ns})[:9])


if __name__ == '__main__':
    main()
