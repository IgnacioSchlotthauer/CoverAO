"""P-319 (D-644): el Cofre de Reliquias y sus armas. Los dibujos (`reliquias_pl.py`) ya están; esto escribe los íconos, los objetos y el cofre.

    python3 reliquias.py             # cliente-editado/ (íconos), obj.dat y DropGlobal.dat
    python3 reliquias.py --revisar   # sólo mira que todo esté como lo deja este programa

La lista está en `reliquias.json`: nivel, golpe y potenciador (1 velocidad, 2 robo de vida, 3 perfora, 4 cazadora, 5 ahorra maná) de cada una. El golpe es
el de las mejores de su escalón o apenas menos, porque el potenciador va aparte: está medido en `docs-migracion/RELIQUIAS.md`. Después hay que correr
`armas_propias.py` (el dibujo en la mano), `../brillo_armas.py` y `../sonidos/golpes.py`.
"""
import json
import os
import re
import sys

AQUI = os.path.dirname(os.path.abspath(__file__)); sys.path[:0] = [AQUI, os.path.dirname(AQUI)]
ARGS, sys.argv = sys.argv[1:], sys.argv[:1]
from PIL import Image  # noqa: E402
import aoidx as a  # noqa: E402
from prueba_pixellab import a_rgb, color_mm  # noqa: E402

LISTA = json.load(open(os.path.join(AQUI, 'reliquias.json'), encoding='utf-8'))
ED = os.path.join(AQUI, '..', '..', '..', 'cliente-editado'); DAT = os.path.join(ED, '..', 'datos-editados', 'Dat')
MARCA, GRH0, ARCHIVO, COFRE = '(D-644)', 17444, 20012, 2090
# Hoja, fila y columna del dibujo elegido, en el orden de la lista.
DIBUJO = [(0, 0, 2), (0, 1, 3), (0, 2, 1), (0, 3, 0), (0, 4, 1), (0, 5, 6), (0, 6, 6), (0, 7, 1), (1, 0, 0), (1, 1, 0), (1, 2, 0), (1, 3, 0), (1, 4, 2),
          (1, 5, 0), (1, 6, 0), (1, 7, 0), (2, 0, 6), (2, 1, 2), (2, 2, 0), (2, 7, 4), (2, 4, 3),
          (3, 0, 0), (3, 1, 3), (3, 2, 6), (3, 3, 3), (3, 4, 7), (3, 5, 0), (3, 6, 0), (3, 7, 4)]
POTENCIADOR = {1: 'Velocidad', 2: 'RoboVida', 3: 'Perfora', 4: 'Cazadora', 5: 'AhorraMana'}
CLASES = ['CLERIGO', 'MAGO', 'GUERRERO', 'ASESINO', 'LADRON', 'BARDO', 'DRUIDA', 'GLADIADOR', 'PALADIN', 'CAZADOR', 'PESCADOR', 'HERRERO', 'LEÑADOR', 'MINERO',
          'CARPINTERO', 'SASTRE', 'MERCENARIO', 'NIGROMANTE']
# De quién es cada tipo (`clases` en la lista: sólo de ésas). El Gladiador y el Bardo rinden mucho más con nudillos, y el Ladrón de nivel 50, con un sable:
# un cofre que les diera otra cosa sería un cofre perdido.
DE = {'espada': ('GUERRERO', 'PALADIN', 'MERCENARIO', 'CLERIGO'), 'hacha': ('GUERRERO', 'MERCENARIO'), 'daga': ('ASESINO', 'LADRON'), 'sable': ('LADRON',),
      'arco': ('CAZADOR',), 'baculo': ('MAGO', 'DRUIDA', 'NIGROMANTE'), 'nudillos': ('GLADIADOR', 'BARDO')}
VALOR = {30: 2200, 40: 3200, 50: 4300}
PESO = {'espada': 35, 'sable': 30, 'hacha': 110, 'daga': 15, 'arco': 30, 'baculo': 20, 'nudillos': 10}
ANIM = {'espada': 4, 'sable': 4, 'hacha': 10, 'daga': 8, 'arco': 7, 'baculo': 6}       # la de verdad la pone `armas_propias.py`


def icono(k):
    h, f, c = DIBUJO[k]
    return Image.open(os.path.join(AQUI, 'pixellab', 'reliquias', f'{h}.png')).convert('RGBA').crop((c * 32, f * 32, c * 32 + 32, f * 32 + 32))


def tira():
    t = Image.new('RGBA', (32 * 7, 32 * -(-len(LISTA) // 7)))
    for k in range(len(LISTA)):
        t.alpha_composite(icono(k), (k % 7 * 32, k // 7 * 32))
    return t


def bloque(k):
    """Las claves del objeto, en orden."""
    r = LISTA[k]; t = r['tipo']; v = [('Name', r['nombre']), ('GrhIndex', GRH0 + k)]
    if t == 'cofre':
        return v + [('ObjType', 53), ('Reliquias', ','.join(str(x['obj']) for x in LISTA if x is not r)), ('Valor', 0), ('subastable', 1), ('Crucial', 1), ('Texto', r['texto'])]
    v += [('ObjType', 46 if t == 'nudillos' else 2)]
    if t == 'arco':
        v += [('SubTipo', 4), ('Proyectil', 1), ('Municiones', 1), ('DosManos', 1)]
    v += [('MinHIT', r['hit'][0]), ('MaxHIT', r['hit'][1]), ('Valor', VALOR[r['nivel']]), ('MinELV', r['nivel']), ('peso', PESO[t])]
    if t in ANIM:
        v += [('Anim', ANIM[t])]
    if t == 'daga':
        v += [('Apuñala', 1)]
    if t == 'hacha':
        v += [('GolpeEnArea', 35)]
    if t == 'baculo':
        v += [('EfectoMagico', 14), ('CuantoAumento', r['dm'])]
    p, n = r['potenciador']
    v += [('Potenciador', f'{POTENCIADOR[p]},{n}'), ('subastable', 1), ('Crucial', 1)]
    return v + [(f'CP{n + 1}', c) for n, c in enumerate(c for c in CLASES if c not in r.get('clases', DE[t]))] + [('Texto', r['texto'])]


def con_objetos(s):
    """`obj.dat` con las reliquias. Lo que otros programas le agregan a cada una (`Anim`, `AnimViejo`, `Brillo`, sonidos) queda."""
    for k in sorted(range(len(LISTA)), key=lambda k: LISTA[k]['obj']):
        o = LISTA[k]['obj']; m = re.search(rf'(?ms)^\[OBJ{o}\]\r\n(.*?)(?=^\[|\Z)', s); v = bloque(k)
        if m:
            viejo = dict(re.findall(r'(?m)^(\w+)=([^\r\n]*)', m.group(1))); mias = {c for c, _ in v} | {f'CP{n}' for n in range(1, 19)} | {'Potenciador'}
            i = [c for c, _ in v].index('Anim') + 1 if 'AnimViejo' in viejo else 0
            v[i:i] = [('AnimViejo', viejo['AnimViejo'])] if i else []
            v = [(c, viejo.get(c, x) if c == 'Anim' else x) for c, x in v] + [(c, x) for c, x in viejo.items() if c not in mias | {'AnimViejo'}]
            s = s[:m.start()].rstrip('\r\n') + s[m.end():] if m.end() == len(s) else s[:m.start()] + s[m.end():]
        s = s.rstrip('\r\n') + f'\r\n\r\n[OBJ{o}]\r\n' + ''.join(f'{c}={x}\r\n' for c, x in v)
    return re.sub(r'(?m)^NumOBJs=\d+', lambda m: f'NumOBJs={max(int(m.group(0)[8:]), max(r["obj"] for r in LISTA))}', s, count=1)


def armar():
    p = f'{ED}/graficos-nuevos.txt'; t = open(p, encoding='cp1252', newline='').read(); ls = [x for x in t.split('\n') if x and MARCA not in x]
    ocupados = {int(x.split('=')[0]) for x in ls if x[:1].isdigit()} | set(a.G); mios = range(GRH0, GRH0 + len(LISTA))
    assert not ocupados & set(mios), 'algún número ya es de otro gráfico'
    for k in range(len(LISTA)):
        ls.append(f'{GRH0 + k}={ARCHIVO},{k % 7 * 32},{k // 7 * 32},32,32,{color_mm(*a_rgb(icono(k)))} ; {LISTA[k]["nombre"]} {MARCA}')
    q = f'{DAT}/obj.dat'; o = con_objetos(open(q, encoding='utf-16', newline='').read())
    d = f'{DAT}/DropGlobal.dat'; g = open(d, encoding='cp1252', newline='').read(); nl = '\r\n' if '\r\n' in g else '\n'
    g = re.split(r'(?m)^\'D-644', g)[0].rstrip('\r\n') + nl + nl + nl.join([
        "'D-644: el Cofre de Reliquias, con un arma que no se consigue de otra forma. Cae igual que el de pociones, uno cada", "'tantas horas de caza seguida (0.04 = uno cada 25 horas).",
        '[RELIQUIAS]', f'Objeto={COFRE}', 'PorHora=0.04']) + nl
    return {p: ('cp1252', '\n'.join(ls) + '\n'), q: ('utf-16', o), d: ('cp1252', g)}


def sin_orden(t):
    """Las secciones (o las líneas, si no hay) sin importar en qué orden están: otros programas también agregan al final."""
    t = t.replace('\r', ''); return sorted(x.strip() for x in (re.split(r'(?m)^(?=\[)', t) if re.search(r'(?m)^\[', t) else t.split('\n')) if x.strip())


def main():
    imagen = a_rgb(tira())[0]; b = f'{ED}/Graficos/{ARCHIVO}.bmp'; textos = armar()
    if ARGS[:1] == ['--revisar']:
        mal = [os.path.basename(p) for p, (cod, t) in textos.items() if sin_orden(open(p, encoding=cod, newline='').read()) != sin_orden(t)]
        if Image.open(b).convert('RGB').tobytes() != imagen.tobytes():
            mal.append(os.path.basename(b))
        print(f'{len(LISTA) - 1} reliquias; desactualizados: {mal or 0}'); sys.exit(1 if mal else 0)
    imagen.save(b)
    for p, (cod, t) in textos.items():
        with open(p, 'wb') as f:
            f.write(b'\xff\xfe' + t.encode('utf-16-le') if cod == 'utf-16' else t.encode(cod))
    print(len(LISTA) - 1, 'reliquias')


if __name__ == '__main__':
    main()
