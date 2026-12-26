#!/usr/bin/env python3
"""Inventario del mundo: todos los mapas que carga el servidor, con sus salidas, NPCs y peligro.

    python3 server-rs/tools/inventario_mundo.py [CARPETA_DEL_REPO] [--md]

Mira los datos como quedan en el servidor: Servidor/ con datos-editados/ encima (como
revisar_datos.py). Escribe:

- docs-migracion/MUNDO-INVENTARIO.json  (un objeto por mapa, para herramientas)
- docs-migracion/MUNDO-INVENTARIO.csv   (una fila por mapa)
- docs-migracion/MUNDO-SALIDAS.csv      (una fila por grupo de salidas: origen -> destino)
- con --md, las tablas de docs-migracion/MUNDO-INVENTARIO.md (entre las marcas
  <!-- inventario:inicio --> y <!-- inventario:fin -->; el resto del archivo no se toca).

Peligro de una criatura (`nivel`): estimación del nivel de personaje que la caza cómodo, por
interpolación logarítmica de VidaMáx × GolpeMáx entre criaturas de referencia (hormiga 1,
goblin 6, zombie 10, ent 20, beholder 28, dragón rojo 38, demonio 45, hechicero de tierra 50;
encima de 50 son jefes de grupo). Peligro de un mapa: mediana (`nivel_tipico`) y máximo
(`nivel_max`) de sus criaturas hostiles, contando cada aparición.

Alcance: dentro de cada mapa se separan las zonas caminables (sin bloqueo ni agua; las salidas
cortan el camino) y se arma el grafo zona -> salida -> zona de llegada. "Alcanzable" = se llega
caminando desde algún punto de Ciudades.Dat (sin barca); "con barca" = además por agua.
"""
import collections
import hashlib
import json
import math
import os
import re
import struct
import sys

ARGS = [a for a in sys.argv[1:] if not a.startswith('--')]
REPO = os.path.abspath(ARGS[0] if ARGS else os.path.join(os.path.dirname(__file__), '..', '..'))
SRV = os.path.join(REPO, 'Servidor')
ED = os.path.join(REPO, 'datos-editados')
DOCS = os.path.join(REPO, 'docs-migracion')


def ci_find(d, name):
    if not os.path.isdir(d):
        return None
    for f in os.listdir(d):
        if f.lower() == name.lower():
            return os.path.join(d, f)
    return None


def efectivo(rel):
    d, n = os.path.split(rel)
    return ci_find(os.path.join(ED, d), n) or ci_find(os.path.join(SRV, d), n)


def texto(p):
    b = open(p, 'rb').read()
    if b[:2] == b'\xff\xfe':
        return b[2:].decode('utf-16-le')
    return b.decode('cp1252', errors='replace')


def ini(p):
    secs = {}
    cur = None
    for ln in re.split(r'\r\n|\r|\n', texto(p)):
        s = ln.strip()
        if s.startswith('['):
            j = s.find(']')
            if j > 0:
                name = s[1:j].strip().upper()
                cur = secs.setdefault(name, {}) if name not in secs else {}
            continue
        if cur is None or '=' not in ln:
            continue
        k, v = ln.split('=', 1)
        k = k.strip().upper()
        if k and k[0] not in "';" and k not in cur:
            cur[k] = v
    return secs


def ival(s):
    m = re.match(r"\s*([+-]?\d+)", s or '')
    return int(m.group(1)) if m else 0


def cstr(b):
    return b.split(b'\0')[0].decode('cp1252', 'replace').strip()


def leer_csm(p):
    b = open(p, 'rb').read()
    pos = 0

    def rd(fmt, n):
        nonlocal pos
        sz = struct.calcsize('<' + fmt)
        if n < 0 or pos + sz * n > len(b):
            raise ValueError('archivo cortado')
        v = [struct.unpack_from('<' + fmt, b, pos + i * sz) for i in range(n)]
        pos += sz * n
        return v

    nb, l2, l3, l4, nt, nl, npart, nnpc, nobj, nte = rd('10i', 1)[0]
    xmax, xmin, ymax, ymin = rd('4h', 1)[0]
    d = b[pos:pos + 182]
    pos += 182
    w = xmax - xmin + 1
    l1 = [v[0] for v in rd('i', w * (ymax - ymin + 1))]
    firma = int(hashlib.sha1(struct.pack(f'<{len(l1)}i', *l1)).hexdigest()[:16], 16)
    m = {'name': cstr(d[0:64]), 'restrict': cstr(d[66:70]), 'zone': cstr(d[86:102]).upper(),
         'terrain': cstr(d[102:118]).upper(), 'seguro': struct.unpack_from('<i', d, 142)[0],
         'firma': '%016x' % (firma & 0xFFFFFFFFFFFFFFFF)}
    for k, fmt, n in (('bloq', '2h', nb), ('l2', '2hi', l2), ('l3', '2hi', l3), ('l4', '2hi', l4),
                      ('trig', '3h', nt), ('part', '2hi', npart), ('luces', '2hiB', nl),
                      ('objs', '4h', nobj), ('npcs', '3h', nnpc), ('te', '5h', nte)):
        m[k] = rd(fmt, n)
    g1 = {}
    for j in range(ymin, ymax + 1):
        for i in range(xmin, xmax + 1):
            g1[(i, j)] = l1[(j - ymin) * w + (i - xmin)]
    l2pos = {(x, y) for x, y, g in m['l2'] if g}
    m['agua'] = {p for p, g in g1.items() if (1505 <= g <= 1520 or 5665 <= g <= 5680 or 13547 <= g <= 13562)
                 and p not in l2pos}
    m['bloqset'] = set(m['bloq'])
    # Puertas (ObjType 6): cerradas bloquean su casilla y la de la izquierda; se pueden abrir.
    m['puertas'] = []
    for x, y, o, _ in m['objs']:
        if ival(OBJ.get(o, {}).get('OBJTYPE')) == 6:
            llave = ival(OBJ[o].get('LLAVE')) == 1
            m['puertas'].append((x, y, llave))
            m['bloqset'].discard((x, y))
            m['bloqset'].discard((x - 1, y))
    m['trigd'] = {(x, y): t for x, y, t in m['trig']}
    return m


# ------------------------------------------------------------------ datos
NUMMAPS = ival(ini(efectivo('Dat/Map.dat'))['INIT'].get('NUMMAPS'))
NPC = {int(mm.group(1)): kv for s, kv in ini(efectivo('Dat/NPCs.dat')).items()
       for mm in [re.fullmatch(r'NPC(\d+)', s)] if mm}
CIU = ini(efectivo('Dat/Ciudades.Dat'))
OBJ = {int(mm.group(1)): kv for s, kv in ini(efectivo('Dat/obj.dat')).items()
       for mm in [re.fullmatch(r'OBJ(\d+)', s)] if mm}
CFAC = {int(mm.group(1)): kv for s, kv in ini(efectivo('Dat/CiudadesFaccion.dat')).items()
        for mm in [re.fullmatch(r'MAPA(\d+)', s)] if mm}

ANCLAS = [(5, 1), (1320, 6), (3000, 10), (58500, 20), (319000, 28), (1350000, 38), (4000000, 45), (8400000, 50)]


def nivel_npc(kv):
    x = max(1, ival(kv.get('MAXHP'))) * max(1, ival(kv.get('MAXHIT')))
    lx = math.log(x)
    pts = [(math.log(a), b) for a, b in ANCLAS]
    if lx <= pts[0][0]:
        return 1
    for (x0, y0), (x1, y1) in zip(pts, pts[1:]):
        if lx <= x1:
            return round(y0 + (y1 - y0) * (lx - x0) / (x1 - x0))
    x0, y0 = pts[-2]
    x1, y1 = pts[-1]
    return round(y1 + (y1 - y0) * (lx - x1) / (x1 - x0))


def es_hostil(kv):
    return ival(kv.get('HOSTILE')) == 1 and ival(kv.get('ATTACKABLE')) == 1 and ival(kv.get('NPCTYPE')) not in (2, 8)


SERVICIO = {1: 'sacerdote', 2: 'guardia', 3: 'entrenador', 4: 'banquero', 8: 'guardia caos', 7: 'pirata/viajes'}


def rol_npc(kv):
    t = ival(kv.get('NPCTYPE'))
    if es_hostil(kv):
        return 'hostil'
    if t in SERVICIO:
        return SERVICIO[t]
    if ival(kv.get('COMERCIA')) == 1:
        return 'comerciante'
    return 'otro'


# Grilla del mapa del mundo (cliente).
def grilla():
    p = os.path.join(REPO, 'Cliente', 'Init', 'mapsworlddata.ini')
    if not os.path.exists(p):
        return {}, (0, 0)
    s = ini(p)
    sx, sy = ival(s['INIT'].get('WORLDXMAPS')), ival(s['INIT'].get('WORLDYMAPS'))
    ux, uy = ival(s['INIT'].get('UWORLDXMAPS')), ival(s['INIT'].get('UWORLDYMAPS'))
    out = {}
    for i in range(1, sx * sy + ux * uy + 1):
        m = ival(s['WORLDMAP'].get(str(i)))
        if m <= 0:
            continue
        if i <= sx * sy:
            out.setdefault(m, ('superficie', (i - 1) % sx, (i - 1) // sx))
        else:
            k = i - sx * sy - 1
            out.setdefault(m, ('inframundo', k % ux, k // ux))
    return out, (sx, sy)


GRILLA, (GX, GY) = grilla()

MAPAS = {}
for n in range(1, NUMMAPS + 1):
    p = efectivo(f'Maps/mapa{n}.csm')
    if not p:
        continue
    try:
        MAPAS[n] = leer_csm(p)
    except (ValueError, struct.error):
        continue
    MAPAS[n]['editado'] = p.startswith(ED)
    dat = efectivo(f'Maps/mapa{n}.dat')
    sec = ini(dat).get(f'MAPA{n}', {}) if dat else {}
    MAPAS[n]['pk'] = ival(sec.get('PK')) == 0

HOGARES = {}
for s, kv in CIU.items():
    HOGARES.setdefault(ival(kv.get('MAPA')), []).append((s, ival(kv.get('X')), ival(kv.get('Y'))))

# ------------------------------------------------------------------ zonas caminables
VEC = ((1, 0), (-1, 0), (0, 1), (0, -1))


def zonas(m, barca):
    """Zona de cada casilla transitable. Las salidas no propagan (al pisarlas te vas): una
    casilla de salida pertenece a todas las zonas vecinas (conjunto)."""
    exits = {(x, y) for x, y, *_ in m['te']}
    lab = {}
    k = 0
    for y in range(1, 101):
        for x in range(1, 101):
            p = (x, y)
            if p in lab or p in exits or not paso(m, p, barca):
                continue
            k += 1
            lab[p] = k
            pila = [p]
            while pila:
                c = pila.pop()
                for dx, dy in VEC:
                    q = (c[0] + dx, c[1] + dy)
                    if q not in lab and q not in exits and 1 <= q[0] <= 100 and 1 <= q[1] <= 100 \
                            and paso(m, q, barca):
                        lab[q] = k
                        pila.append(q)
    out = {p: {z} for p, z in lab.items()}
    for p in exits:
        if not paso(m, p, barca):
            continue
        vec = {lab[q] for dx, dy in VEC for q in [(p[0] + dx, p[1] + dy)] if q in lab}
        if not vec:
            k += 1
            vec = {k}
        out[p] = vec
    return out


def paso(m, p, barca):
    if p in m['bloqset']:
        return False
    if p in m['agua']:
        return barca
    return True


def llegada(m, x, y, barca):
    """Casilla donde queda el usuario al llegar a (x, y): ella si es legal, si no la más cercana
    (ClosestLegalPos, hasta 12 de radio, sin agua)."""
    if paso(m, (x, y), barca):
        return (x, y)
    for r in range(0, 13):
        for ty in range(y - r, y + r + 1):
            for tx in range(x - r, x + r + 1):
                if 1 <= tx <= 100 and 1 <= ty <= 100 and paso(m, (tx, ty), False):
                    return (tx, ty)
    return None


# Pasajes de barco (ObjType 36) que vende cada pirata: origen (mapa, casilla del NPC) -> destino.
PASAJES = []
for _n, _m in MAPAS.items():
    for _x, _y, _i in _m['npcs']:
        _kv = NPC.get(_i, {})
        for _k in range(1, ival(_kv.get('NROITEMS')) + 1):
            _o = ival(_kv.get(f'OBJ{_k}', '').split('-')[0])
            _ok = OBJ.get(_o, {})
            if ival(_ok.get('OBJTYPE')) == 36 and ival(_ok.get('MAP')) > 0:
                PASAJES.append((_n, (_x, _y), ival(_ok['MAP']), ival(_ok.get('X')), ival(_ok.get('Y')),
                                _ok.get('NAME', '').strip(), ival(_ok.get('VALOR'))))

ZON = {}
ZONB = {}
for n, m in MAPAS.items():
    ZON[n] = zonas(m, False)
    ZONB[n] = zonas(m, True)


def grafo(zon, barca):
    """Aristas (mapa, zona) -> (mapa, zona) por salidas y pasajes, y los nodos de las ciudades."""
    ady = collections.defaultdict(set)
    for mp, m in MAPAS.items():
        saltos = [(x, y, dm, dx, dy) for x, y, dm, dx, dy in m['te']]
        saltos += [(px, py, dm, dx, dy) for om, (px, py), dm, dx, dy, _, _ in PASAJES if om == mp]
        for x, y, dm, dx, dy in saltos:
            if dm not in MAPAS:
                continue
            if (x, y) in zon[mp]:
                origen = zon[mp][(x, y)]
            else:  # pasaje: el pirata está parado; vale cualquier zona vecina
                origen = set().union(*[zon[mp].get((x + a, y + b), set()) for a, b in VEC])
            c = llegada(MAPAS[dm], dx, dy, barca)
            if not c or c not in zon[dm]:
                continue
            for z in origen:
                for zz in zon[dm][c]:
                    ady[(mp, z)].add((dm, zz))
    inicio = set()
    for mp, lst in HOGARES.items():
        if mp in MAPAS:
            for _, x, y in lst:
                c = llegada(MAPAS[mp], x, y, barca)
                if c and c in zon[mp]:
                    inicio.update((mp, z) for z in zon[mp][c])
    return ady, inicio


def bfs(ady, inicio):
    vistos = set(inicio)
    cola = collections.deque(inicio)
    while cola:
        a = cola.popleft()
        for b in ady.get(a, ()):
            if b not in vistos:
                vistos.add(b)
                cola.append(b)
    return vistos


ADY, INI = grafo(ZON, False)
ADYB, INIB = grafo(ZONB, True)
ALC = bfs(ADY, INI)
ALCB = bfs(ADYB, INIB)
# Vuelta: desde qué zonas se puede volver caminando a una ciudad de hogar.
_rev = collections.defaultdict(set)
for _a, _bs in ADY.items():
    for _b in _bs:
        _rev[_b].add(_a)
VUELTA = bfs(_rev, INI)
MAPAS_ALC = {mp for mp, _ in ALC}
MAPAS_ALCB = {mp for mp, _ in ALCB}
# Zonas a las que se llega a pie desde una ciudad pero de las que no se puede volver a pie.
TRAMPAS = collections.defaultdict(list)
for _nd in ALC - VUELTA:
    TRAMPAS[_nd[0]].append(_nd[1])


# ------------------------------------------------------------------ por mapa


def tipo(n, m):
    nom = m['name'].lower()
    kv = CFAC.get(n)
    servicio = any(rol_npc(NPC[i]) not in ('hostil', 'otro') for _, _, i in m['npcs'] if i in NPC)
    if re.search(r'arena|duelo|torneo|death|\breto\b|coliseo|trivia|captura', nom):
        return 'arena'
    if kv is not None and kv.get('SEGURA', '1').strip() != '0' and 'dungeon' not in nom:
        return 'ciudad'
    if m['zone'] == 'DUNGEON' or re.search(r'dungeon|cueva|caverna|mina|catacumba|cripta|templo|castillo|piso|laberinto|guarida|madriguera|\btorre\b|mazmorra|subsuelo', nom):
        return 'dungeon'
    if len(m['agua']) > 7000 or re.search(r'oc[eé]ano|mar ', nom):
        return 'mar'
    if m['zone'] == 'CIUDAD' and servicio and len(m['agua']) < 7000:
        return 'ciudad'
    if m['terrain'] == 'INFRAMUNDO' or GRILLA.get(n, ('',))[0] == 'inframundo':
        return 'inframundo'
    return 'campo'


def faccion(n):
    kv = CFAC.get(n)
    return (kv.get('FACCION', '').strip(), kv.get('CIUDAD', '').strip(), kv.get('SEGURA', '1').strip() != '0') if kv else ('', '', False)


inv = {}
salidas = []
for n, m in MAPAS.items():
    hostiles = []
    servicios = collections.Counter()
    malos = []
    for x, y, i in m['npcs']:
        kv = NPC.get(i)
        if kv is None:
            malos.append(f'NPC {i} en ({x},{y}) no existe')
            continue
        nombre = kv.get('NAME', '').strip()
        agua_ok = ival(kv.get('AGUAVALIDA')) == 1
        if (x, y) in m['bloqset']:
            malos.append(f'NPC {i} {nombre} en ({x},{y}) sobre casilla bloqueada')
        elif (x, y) in m['agua'] and not agua_ok:
            malos.append(f'NPC {i} {nombre} en ({x},{y}) en el agua')
        elif m['trigd'].get((x, y)) == 3:
            malos.append(f'NPC {i} {nombre} en ({x},{y}) en casilla inválida (trigger 3)')
        r = rol_npc(kv)
        if r == 'hostil':
            hostiles.append((nivel_npc(kv), i, nombre, ival(kv.get('NPCTYPE'))))
        else:
            servicios[r if r != 'comerciante' else f'comerciante:{nombre}'] += 1
    niveles = sorted(h[0] for h in hostiles)
    tipicos = niveles[len(niveles) // 2] if niveles else 0
    grupos = collections.Counter((h[1], h[2], h[0]) for h in hostiles)
    dest = collections.OrderedDict()
    rotas = []
    corridas = collections.Counter()
    for x, y, dm, dx, dy in m['te']:
        dest.setdefault(dm, []).append((x, y, dx, dy))
        # Desde el agua se llega navegando (puede quedar en agua).
        barca = (x, y) in m['agua']
        if (x, y) in m['bloqset']:
            continue  # no se puede pisar: nunca se usa
        if dm not in MAPAS:
            rotas.append(f'({x},{y}) -> mapa {dm} que no se carga')
        elif not (1 <= dx <= 100 and 1 <= dy <= 100):
            rotas.append(f'({x},{y}) -> {dm} ({dx},{dy}) fuera del mapa')
        else:
            c = llegada(MAPAS[dm], dx, dy, barca)
            if c is None:
                rotas.append(f'({x},{y}) -> {dm} ({dx},{dy}) sin casilla legal a 12 de distancia: no te mueve')
            elif max(abs(c[0] - dx), abs(c[1] - dy)) > 2:
                rotas.append(f'({x},{y}) -> {dm} ({dx},{dy}) bloqueada: te deja en {c}')
            elif c != (dx, dy):
                corridas[dm] += 1
    for dm, lst in dest.items():
        xs = [a[0] for a in lst]
        ys = [a[1] for a in lst]
        vuelta = dm in MAPAS and any(t[2] == n for t in MAPAS[dm]['te'])
        salidas.append({'origen': n, 'destino': dm, 'casillas': len(lst),
                        'desde': f'({min(xs)}-{max(xs)},{min(ys)}-{max(ys)})',
                        'llega': f'({lst[0][2]},{lst[0][3]})', 'vuelta': vuelta})
    fac, ciu, seg = faccion(n)
    g = GRILLA.get(n)
    inv[n] = {
        'mapa': n, 'nombre': m['name'], 'tipo': tipo(n, m), 'zona': m['zone'], 'terreno': m['terrain'],
        'restringir': 'NEWBIE' if m['restrict'].upper() == 'NEWB' else m['restrict'],
        'pk': m['pk'], 'casillas_seguras': sum(1 for t in m['trigd'].values() if t == 4),
        'faccion': fac, 'ciudad': ciu, 'ciudad_segura': seg,
        'hogar': [h[0] for h in HOGARES.get(n, [])],
        'grilla': f'{g[0][0].upper()}{g[1]},{g[2]}' if g else '',
        'editado': m['editado'],
        'hostiles': len(hostiles), 'nivel_tipico': tipicos, 'nivel_max': niveles[-1] if niveles else 0,
        'criaturas': [f'{c}x {nm} ({i}, nv {lv})' for (i, nm, lv), c in grupos.most_common()],
        'servicios': dict(servicios),
        'salidas_a': list(dest.keys()),
        'entradas_desde': [],
        'salidas_rotas': rotas,
        'salidas_corridas': dict(corridas),
        'npcs_mal_puestos': malos,
        'alcanzable': n in MAPAS_ALC, 'alcanzable_barca': n in MAPAS_ALCB,
        'sin_vuelta_a_pie': n in TRAMPAS,
        'firma': m['firma'],
        'agua': len(m['agua']),
    }
for s in salidas:
    if s['destino'] in inv and s['origen'] not in inv[s['destino']]['entradas_desde']:
        inv[s['destino']]['entradas_desde'].append(s['origen'])

# Saltos desde la ciudad más cercana (BFS por salidas, en mapas).
CIUDADES = [n for n, v in inv.items() if v['tipo'] == 'ciudad']
dist = {}
origen = {}
cola = collections.deque()
for c in CIUDADES:
    dist[c] = 0
    origen[c] = c
    cola.append(c)
while cola:
    a = cola.popleft()
    for b in inv[a]['salidas_a']:
        if b in inv and b not in dist:
            dist[b] = dist[a] + 1
            origen[b] = origen[a]
            cola.append(b)
for n, v in inv.items():
    v['saltos_a_ciudad'] = dist.get(n, -1)
    c = origen.get(n)
    v['ciudad_cercana'] = f"{c} {inv[c]['ciudad'] or inv[c]['nombre']}" if c else ''

os.makedirs(DOCS, exist_ok=True)
with open(os.path.join(DOCS, 'MUNDO-INVENTARIO.json'), 'w', encoding='utf-8') as f:
    json.dump({'num_maps': NUMMAPS, 'grilla': {'cols': GX, 'filas': GY},
               'nota': __doc__.split('\n\n', 2)[2], 'mapas': inv}, f, ensure_ascii=False, separators=(',', ':'))
    f.write('\n')

COLS = ['mapa', 'nombre', 'tipo', 'zona', 'terreno', 'restringir', 'pk', 'casillas_seguras', 'faccion', 'ciudad',
        'grilla', 'hostiles', 'nivel_tipico', 'nivel_max', 'saltos_a_ciudad', 'ciudad_cercana', 'alcanzable',
        'alcanzable_barca', 'editado']


def csv_val(v):
    if isinstance(v, bool):
        return '1' if v else '0'
    s = str(v)
    return '"' + s.replace('"', '""') + '"' if (',' in s or '"' in s) else s


with open(os.path.join(DOCS, 'MUNDO-INVENTARIO.csv'), 'w', encoding='utf-8') as f:
    f.write(','.join(COLS + ['salidas_a', 'criaturas']) + '\n')
    for n in sorted(inv):
        v = inv[n]
        f.write(','.join([csv_val(v[c]) for c in COLS] + [csv_val(' '.join(map(str, v['salidas_a']))),
                                                         csv_val('; '.join(v['criaturas']))]) + '\n')
with open(os.path.join(DOCS, 'MUNDO-SALIDAS.csv'), 'w', encoding='utf-8') as f:
    f.write('origen,destino,casillas,desde,llega,vuelta\n')
    for s in salidas:
        f.write(','.join(csv_val(s[k]) for k in ('origen', 'destino', 'casillas', 'desde', 'llega', 'vuelta')) + '\n')

print(f'{len(inv)} mapas de {NUMMAPS}; alcanzables a pie {len(MAPAS_ALC)}, con barca {len(MAPAS_ALCB)}')


# ------------------------------------------------------------------ markdown
def md():
    ruta = os.path.join(DOCS, 'MUNDO-INVENTARIO.md')
    ini_m, fin_m = '<!-- inventario:inicio -->', '<!-- inventario:fin -->'
    previo = open(ruta, encoding='utf-8').read() if os.path.exists(ruta) else f'# Inventario del mundo\n\n{ini_m}\n{fin_m}\n'
    if ini_m not in previo:
        previo += f'\n{ini_m}\n{fin_m}\n'
    o = []
    w = o.append
    tipos = collections.Counter(v['tipo'] for v in inv.values())
    w(f'Generado por `server-rs/tools/inventario_mundo.py` sobre Servidor/ + datos-editados/ '
      f'(`NumMaps={NUMMAPS}`). Tipos: ' + ', '.join(f'{k} {c}' for k, c in tipos.most_common()) +
      f'. Alcanzables a pie desde alguna ciudad de hogar: {len(MAPAS_ALC)}; con barca y pasajes: {len(MAPAS_ALCB)}.\n')

    def lst(v, k=8):
        x = list(v)
        return ' '.join(map(str, x[:k])) + (' …' if len(x) > k else '')

    def fila_mapa(v, extra=''):
        nv = f"{v['nivel_tipico']}/{v['nivel_max']}" if v['hostiles'] else '—'
        acc = 'pie' if v['alcanzable'] else ('barca' if v['alcanzable_barca'] else '**no**')
        return (f"| {v['mapa']} | {v['nombre'] or '(sin nombre)'} | {v['grilla'] or '—'} | {v['faccion'] or '—'} | "
                f"{v['restringir'] if v['restringir'] == 'NEWBIE' else ''} | {v['hostiles']} | {nv} | "
                f"{v['ciudad_cercana']} ({v['saltos_a_ciudad']}) | {acc} | {lst(v['salidas_a'])} | {extra} |")

    cab = ('| mapa | nombre | grilla | facción | restr. | hostiles | nivel típ/máx | ciudad cercana (saltos) | '
           'acceso | salidas a | {} |\n|---|---|---|---|---|---|---|---|---|---|---|')
    w('\n### Ciudades\n')
    w(cab.format('hogar / servicios'))
    for n in sorted(inv):
        v = inv[n]
        if v['tipo'] == 'ciudad':
            serv = ', '.join(f'{k.replace("comerciante:", "")}' + (f' x{c}' if c > 1 else '')
                             for k, c in sorted(v['servicios'].items()) if k != 'otro')
            w(fila_mapa(v, ('**hogar** ' if v['hogar'] else '') + serv[:160]))
    for t, titulo in (('dungeon', 'Dungeons'), ('campo', 'Campos (superficie)'), ('inframundo', 'Inframundo'),
                      ('arena', 'Arenas y mapas de eventos')):
        w(f'\n### {titulo}\n')
        w(cab.format('criaturas (cantidad, número, nivel estimado)'))
        for n in sorted(inv):
            v = inv[n]
            if v['tipo'] == t:
                w(fila_mapa(v, '; '.join(v['criaturas'][:5]) + (' …' if len(v['criaturas']) > 5 else '')))
    mares = sorted(n for n, v in inv.items() if v['tipo'] == 'mar')
    w(f'\n### Mar ({len(mares)} mapas)\n')
    con = [n for n in mares if inv[n]['hostiles'] or inv[n]['servicios']]
    w('Sólo se navegan. Con criaturas o NPCs: ' + ', '.join(
        f"{n} {inv[n]['nombre']} ({inv[n]['hostiles']} hostiles, nivel {inv[n]['nivel_tipico']})" for n in con) + '.\n')

    w('\n### Diagnóstico automático\n')
    w('**Salidas rotas** (casilla de origen pisable; la llegada no existe, no tiene casilla legal a 12 '
      'o deja a más de 2 casillas):\n')
    for n in sorted(inv):
        g = collections.OrderedDict()
        for r in inv[n]['salidas_rotas']:
            mm = re.match(r'\((\d+),(\d+)\) -> (?:mapa )?(\d+)(.*)', r)
            clave = (mm.group(3), re.sub(r'\(\d+,\s*\d+\)', '', mm.group(4)).strip(' :'))
            g.setdefault(clave, []).append(f'({mm.group(1)},{mm.group(2)})')
        for (dm, que), cas in g.items():
            w(f"- {n} {inv[n]['nombre']} → {dm}: {que} — {len(cas)} casilla(s), p. ej. {cas[0]}")
    w('\n**NPCs mal puestos:**\n')
    for n in sorted(inv):
        for r in inv[n]['npcs_mal_puestos']:
            w(f"- {n} {inv[n]['nombre']}: {r}")
    w('\n**Sin acceso desde ninguna ciudad (ni con barca):**\n')
    for n in sorted(inv):
        v = inv[n]
        if not v['alcanzable_barca'] and v['tipo'] != 'mar':
            w(f"- {n} {v['nombre'] or '(sin nombre)'} ({v['tipo']}; entra desde {lst(v['entradas_desde']) or 'ningún mapa'})")
    w('\n**Sólo con barca o pasaje** (no se llega caminando):\n')
    w(', '.join(f"{n} {inv[n]['nombre']}" for n in sorted(inv)
                if inv[n]['alcanzable_barca'] and not inv[n]['alcanzable'] and inv[n]['tipo'] not in ('mar',)) + '\n')
    w('\n**Salidas de un solo sentido** (A → B sin ninguna salida B → A; sin mares):\n')
    for s_ in salidas:
        a, b = s_['origen'], s_['destino']
        if a != b and not s_['vuelta'] and b in inv and inv[a]['tipo'] != 'mar' and inv[b]['tipo'] != 'mar':
            w(f"- {a} {inv[a]['nombre']} → {b} {inv[b]['nombre']} ({s_['casillas']} casillas {s_['desde']}, llega {s_['llega']})")
    w('\n**Mapas repetidos** (mismo piso y mismo nombre; sin mares):\n')
    f_ = collections.defaultdict(list)
    for n, v in inv.items():
        if v['tipo'] != 'mar':
            f_[(v['firma'], v['nombre'])].append(n)
    for (_, nom), l in sorted(f_.items(), key=lambda x: x[1]):
        if len(l) > 1:
            w(f"- {nom}: {', '.join(map(str, l))}")
    nombres = collections.defaultdict(list)
    for n, v in inv.items():
        if v['tipo'] in ('ciudad', 'campo') and v['nombre']:
            nombres[v['nombre'].lower()].append(n)
    w('\n**Copias sin entrada de mapas de ciudad** (mismo nombre, sin ninguna salida que lleve):\n')
    for n, v in sorted(inv.items()):
        if v['tipo'] in ('ciudad', 'campo') and not v['entradas_desde'] and v['nombre']:
            otros = [x for x in nombres[v['nombre'].lower()] if x != n]
            w(f"- {n} {v['nombre']}" + (f" (copia de {', '.join(map(str, otros))})" if otros else ''))
    w('\n**Sin nombre:** ' + ', '.join(str(n) for n, v in sorted(inv.items()) if not v['nombre']) + '\n')
    a, b = previo.index(ini_m) + len(ini_m), previo.index(fin_m)
    open(ruta, 'w', encoding='utf-8').write(previo[:a] + '\n' + '\n'.join(o) + '\n' + previo[b:])


if '--md' in sys.argv:
    md()
