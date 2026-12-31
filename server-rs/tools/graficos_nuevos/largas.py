"""P-260 (D-595): las armas largas, para que el Guerrero y el Mercenario peguen a dos casillas en todos los niveles.

    python3 largas.py             # dibujos, números y datos
    python3 largas.py ver x.png   # una hoja para mirarlas puestas

No llama a PixelLab: usa `pixellab/largas/hoja.png` (el pedido, en `largas_pl.py`). Escribe en cliente-editado/ y en `obj.dat`, `NPCs.dat` y
`ArmasHerrero.dat`. Volver a correrlo reemplaza lo suyo.

Pegan alrededor de un 10 % menos que las armas de mano de su nivel y son de dos manos: el alcance se paga.
"""
import os
import re
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
from PIL import Image

import aoidx as a
import cuervo as C
import faccion as F
import set_glacial as S
from prueba_pixellab import a_rgb, color_mm

ED, MARCA, PRIMERO = F.ED, '(D-595)', 2050
DAT = os.path.join(ED, '..', 'datos-editados', 'Dat')
ARCH0, ARMA0 = 19951, 89
ALCANCE = (126, 656, 742)  # la Alabarda, la Lanza y la Lanza +1 del juego
# Sólo para el Guerrero y el Mercenario.
PROHIBIDAS = 'MAGO CLERIGO ASESINO LADRON BARDO DRUIDA GLADIADOR PALADIN CAZADOR PESCADOR HERRERO LEÑADOR MINERO CARPINTERO NIGROMANTE SASTRE'
# (nombre, fila y columna de la hoja, nivel, golpe, valor, peso, materiales y Herrería, dónde se vende, texto)
ARMAS = [
    ('Partesana', 0, 6, 16, (10, 19), 7600, 60, None, 'Armas', 'Asta de madera y una punta ancha con dos aletas.'),
    ('Tridente', 7, 0, 20, (13, 18), 8800, 55, None, 'Pescador', 'Tres puntas de bronce. Lo usan los pescadores del sur, y no sólo para pescar.'),
    ('Alabarda de Acero', 1, 2, 23, (14, 18), 9800, 90, None, 'Armas', 'Hacha, gancho y punta en la misma asta.'),
    ('Lanza de Caballería', 2, 3, 30, (16, 21), 2300, 70, (150, 220, 0, 72), None, 'Punta larga y angosta, con el banderín rojo de la vieja caballería.'),
    ('Alabarda de Guerra', 3, 0, 35, (17, 22), 2900, 110, (360, 130, 200, 90), None, 'Asta de hierro negro y una hoja enorme.'),
    ('Lanza del Vigía', 4, 6, 40, (18, 23), 3200, 65, (420, 380, 100, 97), None, 'La llevaban los que cuidaban las murallas. Anillos de oro y punta de acero claro.'),
    ('Alabarda Infernal', 5, 2, 45, (20, 25), 3800, 120, (500, 450, 300, 99), None, 'Hierro del inframundo que nunca terminó de enfriarse.'),
    ('Lanza Astral', 6, 6, 50, (22, 29), 4300, 45, (560, 520, 320, 100), None, 'Una medialuna de plata y una punta de cristal de estrella.'),
]


def icono(n):
    _, f, c, *_ = ARMAS[n]
    im = Image.open(os.path.join(AQUI, 'pixellab', 'largas', 'hoja.png')).convert('RGBA')
    return F.limpiar(im.crop((c * 32, f * 32, c * 32 + 32, f * 32 + 32)))


def arma(n):
    ico = icono(n); hoja = 'Alabarda' in ARMAS[n][0] or ARMAS[n][0] == 'Tridente'
    return C.en_la_mano(lambda k, t: ico, 23, (1, 30), (29, 2), 0.72, 12 if hoja else 9)


def ver(salida, z=3):
    fr, c = a.body_frames(1); W, H = 46, 60
    w = Image.new('RGB', (W * 7 * z, H * len(ARMAS) * z), (90, 110, 80))
    for r in range(len(ARMAS)):
        q = arma(r); i = icono(r).resize((32 * z, 32 * z), 0); w.paste(i, (6 * W * z, r * H * z + 30), i)
        for k, (d, j) in enumerate(((2, 0), (2, 2), (1, 0), (1, 2), (3, 0), (0, 0))):
            im = Image.new('RGBA', (W, H)); b = fr[d][j]; p = q[d][min(j, len(q[d]) - 1)]
            capas = [(b, (W - b.width) // 2, H - 4 - b.height), (p, (W - p.width) // 2, H - 4 - p.height)]
            for g, x, y in capas if d != 0 else capas[::-1]:
                im.alpha_composite(g, (max(0, x), max(0, y)))
            im = im.resize((W * z, H * z), 0); w.paste(im, (k * W * z, r * H * z), im)
    w.save(salida)


def graficos():
    """Los dibujos; devuelve `[(ícono, animación)]`."""
    lineas, armas, res = [], [], []
    ajenos = {int(l.split('=')[0]) for l in open(f'{ED}/graficos-nuevos.txt', encoding='cp1252') if l[:1].isdigit() and MARCA not in l}
    mios = {int(l.split('=')[0]) for l in open(f'{ED}/graficos-nuevos.txt', encoding='cp1252') if l[:1].isdigit() and MARCA in l}
    fuera = {n for x, y in C.HUECOS for n in range(x, y + 1)} | (a.nombrados() - mios)
    libres = iter([n for n in range(101, 32700) if n not in a.G and n not in ajenos and n not in fuera])
    ar = [ARCH0]

    def archivo(img):
        a_rgb(img)[0].save(f'{ED}/Graficos/{ar[0]}.bmp'); ar[0] += 1
        return ar[0] - 1

    tira = Image.new('RGBA', (32 * len(ARMAS), 32))
    for k in range(len(ARMAS)):
        tira.alpha_composite(icono(k), (k * 32, 0))
    n_tira = archivo(tira); vel = [a.G[g].get('speed', 1) for g in S.ARMAS[23][:4]]
    for k, (nombre, *_) in enumerate(ARMAS):
        ico = next(libres); lineas.append(f'{ico}={n_tira},{k * 32},0,32,32,{color_mm(*a_rgb(icono(k)))} ; {nombre} (ícono) {MARCA}')
        fr = arma(k); w, h = fr[0][0].size; img = Image.new('RGBA', (w * max(map(len, fr)), h * 4)); vistos, anim = {}, []
        for r, d in enumerate(fr):
            for j, f in enumerate(d):
                img.alpha_composite(f, (j * w, r * h))
        n_ar = archivo(img)
        for r, d in enumerate(fr):
            ids = []
            for j, f in enumerate(d):
                b = f.tobytes()
                if b not in vistos:
                    vistos[b] = next(libres)
                    lineas.append(f'{vistos[b]}={n_ar},{j * w},{r * h},{w},{h},{color_mm(*a_rgb(f))} ; {nombre} (en la mano) {"NESO"[r]}{j + 1} {MARCA}')
                ids.append(vistos[b])
            anim.append(next(libres))
            lineas.append(f'{anim[-1]}=anim,{vel[r]},' + ','.join(map(str, ids)) + f' ; {nombre} caminar {"NESO"[r]} {MARCA}')
        armas.append(f'{ARMA0 + k}=' + ','.join(map(str, anim)) + f' ; {nombre} {MARCA}'); res.append((ico, ARMA0 + k))
    C.reescribir('graficos-nuevos.txt', lineas, MARCA); C.reescribir('armas-nuevas.txt', armas, MARCA)
    print(len(lineas), 'gráficos, archivos', ARCH0, 'a', ar[0] - 1)
    return res


def editar(nombre, enc, f):
    p = os.path.join(DAT, nombre)
    with open(p, encoding=enc, newline='') as x:
        s = x.read()
    s = f(s)
    if enc == 'utf-16':
        with open(p, 'wb') as x:
            x.write(b'\xff\xfe' + s.encode('utf-16-le'))
    else:
        with open(p, 'w', encoding=enc, newline='') as x:
            x.write(s)


def objetos(res):
    def f(s):
        s = re.split(rf'(?m)^\[OBJ{PRIMERO}\]', s)[0].rstrip('\r\n') + '\r\n'
        for i in ALCANCE:
            b = re.search(rf'(?ms)^\[OBJ{i}\].*?(?=^\[)', s); t = re.sub(r'(?m)^Alcance=.*\r\n', '', b.group(0))
            # En el original las lanzas eran del Guerrero y del Gladiador: ahora también del Mercenario (`DRAKKAR` en V0.9).
            cp = [c for c in re.findall(r'(?m)^CP\d+=([^\r]+)', t) if c != 'DRAKKAR']; k = t.index('CP1=')
            t = re.sub(r'(?m)^CP\d+=.*\r\n', '', t); t = t[:k] + ''.join(f'CP{n + 1}={c}\r\n' for n, c in enumerate(cp)) + t[k:]
            j = max(m.end() for m in re.finditer(r'(?m)^\w+=.*\r\n', t)); s = s[:b.start()] + t[:j] + 'Alcance=2\r\n' + t[j:] + s[b.end():]
        cp = PROHIBIDAS.split()
        for k, (nombre, _, _, nivel, (lo, hi), valor, peso, forja, _, texto) in enumerate(ARMAS):
            v = [f'[OBJ{PRIMERO + k}]', f'Name={nombre}', f'GrhIndex={res[k][0]}', 'ObjType=2', f'MinHIT={lo}', f'MaxHIT={hi}', f'Valor={valor}',
                 f'Anim={res[k][1]}', 'Alcance=2', 'DosManos=1', f'MinELV={nivel}', f'peso={peso}', 'Crucial=1']
            if forja:
                v += [f'{n}={x}' for n, x in zip(('LingH', 'LingP', 'LingO', 'SkHerreria'), forja) if x] + ['subastable=1']
            v += [f'CP{n + 1}={c}' for n, c in enumerate(cp)] + [f'Texto={texto}']
            s += '\r\n' + '\r\n'.join(v) + '\r\n'
        return re.sub(r'(?m)^NumOBJs=\d+', f'NumOBJs={PRIMERO + len(ARMAS) - 1}', s, count=1)
    editar('obj.dat', 'utf-16', f)


def tiendas():
    """La Partesana y la Alabarda de Acero ocupan el lugar de dos escudos en las tiendas de Armas, que van a las de Armaduras."""
    mudados = (1657, 1658); nuevas = {t: [PRIMERO + k for k, x in enumerate(ARMAS) if x[8] == t] for t in ('Armas', 'Pescador')}

    def lista(bloque, f):
        n = int(re.search(r'(?mi)^NROITEMS=(\d+)', bloque).group(1)); pat = re.compile(r'(?mi)^Obj(\d+)=(\d+)-(.*)$')
        items = [(int(m[2]), m[3]) for m in sorted(pat.finditer(bloque), key=lambda m: int(m[1])) if int(m[1]) <= n]
        nuevo = f(items)
        assert len(nuevo) <= 50
        if nuevo == items:
            return bloque
        i = pat.search(bloque).start(); resto = pat.sub('\0', bloque); resto = re.sub(r'\0\n', '', resto)
        i = min(i, len(resto)); t = ''.join(f'Obj{k + 1}={o}-{c}\n' for k, (o, c) in enumerate(nuevo))
        return re.sub(r'(?mi)^NROITEMS=\d+', f'NROITEMS={len(nuevo)}', resto[:i] + t + resto[i:], count=1)

    def con_lanzas(v):
        v = [x for x in v if x[0] not in (*mudados, *nuevas['Armas'])]; k = [x[0] for x in v].index(656) + 1  # junto a la Lanza
        return v[:k] + [(o, '100') for o in nuevas['Armas']] + v[k:]

    def f(s):
        out = []
        for p in re.split(r'(?m)^(?=\[NPC\d+\])', s):
            nom = re.search(r'(?m)^Name=(.*?)\s*$', p); com = re.search(r'(?mi)^Comercia=1', p)
            hay = lambda o: re.search(rf'(?mi)^Obj\d+={o}-', p)
            if com and nom and nom[1] == 'Armas' and (hay(1668) or hay(PRIMERO)):
                p = lista(p, con_lanzas)
            elif com and nom and nom[1] == 'Pescador':
                p = lista(p, lambda v: [x for x in v if x[0] not in nuevas['Pescador']] + [(o, '100') for o in nuevas['Pescador']])
            elif com and nom and nom[1] == 'Armaduras' and hay(1649):
                p = lista(p, lambda v: [x for x in v if x[0] not in mudados] + [(o, '100') for o in mudados])
            out.append(p)
        return ''.join(out)
    editar('NPCs.dat', 'cp1252', f)


def herrero():
    def f(s):
        s = re.sub(r'(?m)^\[Arma\d+\][^\n]*\nIndex=(\d+)\n\n?', lambda m: '' if int(m[1]) >= PRIMERO else m[0], s).rstrip('\n') + '\n'
        n = len(re.findall(r'(?m)^\[Arma\d+\]', s))
        for k, x in enumerate(ARMAS):
            if x[7]:
                n += 1; s += f"\n[Arma{n}] ' {x[0]}\nIndex={PRIMERO + k}\n"
        return re.sub(r'(?m)^NumArmas=\d+', f'NumArmas={n}', s)
    editar('ArmasHerrero.dat', 'cp1252', f)


if __name__ == '__main__':
    if sys.argv[1:2] == ['ver']:
        ver(sys.argv[2])
    else:
        objetos(graficos()); tiendas(); herrero()
