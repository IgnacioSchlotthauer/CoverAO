#!/usr/bin/env python3
"""Revisa datos-editados/ antes de desplegar (lo corre el pipeline; también se puede correr a mano).

    python3 server-rs/tools/revisar_datos.py [CARPETA_DEL_REPO]

Mira los datos como quedan en el servidor: Servidor/ con datos-editados/ encima. Sale con código
1 si encuentra un ERROR. Para no frenar por problemas que ya traían los datos originales, en los
mapas y en NPCs.dat sólo es ERROR lo que la edición agrega respecto del original; lo que ya venía
mal se muestra como AVISO. Un objeto de un mapa que no está en obj.dat es ERROR siempre (D-661).

Errores:
- archivos de texto de datos-editados/ con saltos CRLF o guardados en UTF-8 (van en
  Windows-1252 con LF; obj.dat es la excepción: UTF-16);
- .dat de datos-editados/Dat con una sección repetida o una clave repetida dentro de una sección
  (el servidor ordena las claves con un quicksort y se queda con cualquiera de las dos, D-390);
- NPCs.dat: NROITEMS que no coincide con los ObjN, objetos / hechizos / criaturas que no
  existen, daño o vida mínima mayor que la máxima;
- mapas editados que no se pueden leer, con casillas fuera de 1..100, número mayor que NumMaps,
  o que agregan NPCs u objetos inexistentes, objetos con cantidad 0 o salidas a mapas o casillas
  que no existen;
- Ciudades.Dat y CiudadesFaccion.dat que apuntan a mapas que no existen, posiciones de llegada
  bloqueadas o facciones inválidas;
- habilidades (hechizos con `EsperaMs`, D-627) que gastan maná, no cuestan nada o duran más que la espera entre una y otra;
- Cofres.dat (D-663) con porcentajes que no suman 100, premios o jefes que no existen, o una clase sin su arma.
"""
import os
import re
import struct
import sys
import unicodedata

REPO = os.path.abspath(sys.argv[1] if len(sys.argv) > 1 else os.path.join(os.path.dirname(__file__), '..', '..'))
SRV = os.path.join(REPO, 'Servidor')
ED = os.path.join(REPO, 'datos-editados')

errores = []
avisos = []


def error(msg):
    errores.append(msg)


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
    """Secciones (MAYÚSCULAS) -> {CLAVE: valor}. Gana la primera, como GetPrivateProfileString."""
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


# ------------------------------------------------------------------ codificación
for raiz, _, archivos in os.walk(ED):
    for f in archivos:
        p = os.path.join(raiz, f)
        rel = os.path.relpath(p, REPO)
        if not re.search(r'\.(dat|ini|txt)$', f, re.I):
            continue
        b = open(p, 'rb').read()
        if b[:2] in (b'\xff\xfe', b'\xfe\xff'):
            if f.lower() != 'obj.dat':
                error(f'{rel}: está en UTF-16; va en Windows-1252')
            continue
        if b'\r' in b:
            error(f'{rel}: tiene saltos de línea CRLF; van LF')
        if b[:3] == b'\xef\xbb\xbf':
            error(f'{rel}: tiene BOM de UTF-8; va en Windows-1252 sin BOM')
        elif any(c >= 0x80 for c in b):
            try:
                b.decode('utf-8')
                error(f'{rel}: parece guardado en UTF-8 (las tildes se rompen en el juego); va en Windows-1252')
            except UnicodeDecodeError:
                pass

# ------------------------------------------------------------------ claves repetidas (D-390)
def repetidas(p):
    """Secciones repetidas y claves repetidas dentro de una sección, leídas como clsIniReader
    (clave = todo lo que está antes del primer '=', en mayúsculas; las líneas que empiezan con
    ' o ; son comentarios para nosotros aunque el lector las cargue como claves raras)."""
    out = []
    vistas = {}
    cur = None
    claves = {}
    for n, ln in enumerate(re.split(r'\r\n|\r|\n', texto(p)), 1):
        if ln.startswith('['):
            j = ln.find(']', 1)
            if j > 0:
                cur = ln[1:j].strip(' ').upper()
                if cur in vistas:
                    out.append(f'sección [{cur}] repetida (líneas {vistas[cur]} y {n})')
                vistas.setdefault(cur, n)
                claves = {}
            continue
        if cur is None or not ln or ln.lstrip()[:1] in ("'", ';'):
            continue
        j = ln.find('=', 1)
        if j < 1:
            continue
        k = ln[:j].upper()
        if k in claves:
            out.append(f'[{cur}] clave {k} repetida (líneas {claves[k]} y {n})')
        else:
            claves[k] = n
    return out


_dat_ed = os.path.join(ED, 'Dat')
if os.path.isdir(_dat_ed):
    for f in sorted(os.listdir(_dat_ed)):
        if f.lower().endswith('.dat'):
            for m in repetidas(os.path.join(_dat_ed, f)):
                error(f'datos-editados/Dat/{f}: {m}')

# ------------------------------------------------------------------ dats
NUMMAPS = ival(ini(efectivo('Dat/Map.dat'))['INIT'].get('NUMMAPS'))
NPC = {int(m.group(1)): kv for s, kv in ini(efectivo('Dat/NPCs.dat')).items() for m in [re.fullmatch(r'NPC(\d+)', s)] if m}
OBJ = ini(efectivo('Dat/obj.dat'))
NUMOBJS = ival(OBJ.get('INIT', {}).get('NUMOBJS'))
OBJS = {int(m.group(1)) for s, kv in OBJ.items() for m in [re.fullmatch(r'OBJ(\d+)', s)] if m and kv.get('NAME', '').strip()}
HEC = ini(efectivo('Dat/Hechizos.dat'))
NUMHEC = ival(HEC.get('INIT', {}).get('NUMEROHECHIZOS'))
HECS = {int(m.group(1)) for s in HEC for m in [re.fullmatch(r'HECHIZO(\d+)', s)] if m}


# NPC que atienden en la calle: nunca adentro de un edificio (D-148 los había puesto en templos).
NPC_AFUERA = {i for i, kv in NPC.items() if kv.get('NAME', '').strip().lower() == 'vendedor de caballos'}


def obj_ok(n):
    return 1 <= n <= NUMOBJS and n in OBJS


def problemas_npcs(npcs):
    out = []
    for n, kv in sorted(npcs.items()):
        nom = f"NPC{n} {kv.get('NAME', '').strip()}"
        nro = ival(kv.get('NROITEMS'))
        for i in range(1, nro + 1):
            v = kv.get(f'OBJ{i}')
            if v is None:
                out.append(f'NPCs.dat {nom}: NROITEMS={nro} pero falta Obj{i}')
                continue
            partes = v.split("'")[0].strip().split('-')
            o = ival(partes[0])
            if o != 0 and not obj_ok(o):  # 0-0: lugar vacío (casas "Propiedades")
                out.append(f'NPCs.dat {nom}: Obj{i}={v.strip()} es un objeto que no existe')
        extra = sorted(int(m.group(1)) for k in kv for m in [re.fullmatch(r'OBJ(\d+)', k)] if m and int(m.group(1)) > nro)
        if extra:
            out.append(f'NPCs.dat {nom}: NROITEMS={nro} pero hay Obj{extra} (el juego no los lee)')
        for i in range(1, ival(kv.get('LANZASPELLS')) + 1):
            h = ival(kv.get(f'SP{i}'))
            if not (1 <= h <= NUMHEC and h in HECS):
                out.append(f'NPCs.dat {nom}: Sp{i}={h} es un hechizo que no existe')
        for i in range(1, ival(kv.get('NROCRIATURAS')) + 1):
            c = ival(kv.get(f'CI{i}'))
            if c not in npcs:
                out.append(f'NPCs.dat {nom}: CI{i}={c} es un NPC que no existe')
        for a, b in (('MINHIT', 'MAXHIT'), ('MINHP', 'MAXHP')):
            if ival(kv.get(a)) > ival(kv.get(b)):
                out.append(f'NPCs.dat {nom}: {a}={ival(kv.get(a))} mayor que {b}={ival(kv.get(b))}')


    return out


# D-506: el oro por punto de experiencia es parejo (0,1 a 0,5; el inframundo hasta 2,6). Una
# criatura muy por encima es un número mal puesto y rompe la economía (el Hombre lobo daba 10 veces de más).
for _n, _kv in NPC.items():
    _e, _o = ival(_kv.get('GIVEEXP')), ival(_kv.get('GIVEGLD'))
    if _n >= 500 and _e >= 1000 and _o > 2.7 * _e:  # menos de 500: NPCs de ciudad y restos sin usar
        avisos.append(f'NPCs.dat [NPC{_n}] {_kv.get("NAME")}: da {_o} de oro por {_e} de experiencia, mucho más que las demás')

_orig_npcs = ci_find(os.path.join(SRV, 'Dat'), 'NPCs.dat')
_antes = set(problemas_npcs({int(m.group(1)): kv for s, kv in ini(_orig_npcs).items()
                             for m in [re.fullmatch(r'NPC(\d+)', s)] if m})) if _orig_npcs else set()
for _p in problemas_npcs(NPC):
    if _p in _antes:
        avisos.append(_p + ' (ya venía así en Servidor/)')
    else:
        error(_p)


# ------------------------------------------------------------------ mapas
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
    pos += 182 + (xmax - xmin + 1) * (ymax - ymin + 1) * 4
    m = {}
    for k, fmt, n in (('bloq', '2h', nb), ('l2', '2hi', l2), ('l3', '2hi', l3), ('l4', '2hi', l4),
                      ('trig', '3h', nt), ('part', '2hi', npart), ('luces', '2hiB', nl),
                      ('objs', '4h', nobj), ('npcs', '3h', nnpc), ('te', '5h', nte)):
        m[k] = rd(fmt, n)
    return m


MAPAS = {}


def mapa(n):
    if n not in MAPAS:
        p = efectivo(f'Maps/mapa{n}.csm')
        try:
            MAPAS[n] = leer_csm(p) if p else None
        except (ValueError, struct.error):
            MAPAS[n] = None
    return MAPAS[n]


def problemas(n, m):
    """Problemas de un mapa como conjunto (para comparar editado contra original)."""
    out = set()
    for k, v in m.items():
        for e in v:
            if not (1 <= e[0] <= 100 and 1 <= e[1] <= 100):
                out.add(f'{k} en ({e[0]},{e[1]}): casilla fuera del mapa')
    bloq = set(m['bloq'])
    techo = {(x, y): t for x, y, t in m['trig'] if t >= 20}
    for x, y, i in m['npcs']:
        if i not in NPC:
            out.add(f'NPC {i} en ({x},{y}) no existe en NPCs.dat')
        elif (x, y) in bloq:
            out.add(f'NPC {i} en ({x},{y}) está sobre una casilla bloqueada')
        elif i in NPC_AFUERA and (x, y) in techo:
            out.add(f'NPC {i} ({NPC[i].get("NAME", "").strip()}) en ({x},{y}) está adentro de un edificio '
                    f'(techo {techo[(x, y)]}); va en la calle')
    for x, y, o, c in m['objs']:
        if not obj_ok(o):
            out.add(f'objeto {o} en ({x},{y}) no existe en obj.dat')
        elif c <= 0:
            out.add(f'objeto {o} en ({x},{y}) con cantidad {c}')
    for x, y, dm, dx, dy in m['te']:
        if not (1 <= dm <= NUMMAPS) or mapa(dm) is None:
            out.add(f'salida en ({x},{y}) a un mapa que no existe o no se carga ({dm})')
        elif not (1 <= dx <= 100 and 1 <= dy <= 100):
            out.add(f'salida en ({x},{y}) a una casilla fuera del mapa ({dm},{dx},{dy})')
    return out


# D-646: `ReSpawn=1` quiere decir que NO vuelve (hasta reiniciar el servidor). Sirve sólo para la que trae una llave (526): en una
# criatura común, la zona se va vaciando, y un jefe con `ReapareceMin` no volvería al traerlo un GM con /RACC.
for n, kv in sorted(NPC.items()):
    if ival(kv.get('RESPAWN')) == 1 and ival(kv.get('REAPARECEMIN')) > 0:
        error(f'NPCs.dat [NPC{n}] {kv.get("NAME")}: con ReapareceMin no lleva ReSpawn=1')
no_vuelven = {n for n, kv in NPC.items() if ival(kv.get('RESPAWN')) == 1 and ival(kv.get('REAPARECEMIN')) <= 0
              and ival(kv.get('HOSTILE')) == 1 and ival(kv.get('ATTACKABLE')) == 1} - {526}
puestas = {}
for n in range(1, NUMMAPS + 1):
    for _x, _y, i in (mapa(n) or {'npcs': []})['npcs']:
        if i in no_vuelven:
            puestas.setdefault(i, n)
for i, n in sorted(puestas.items()):
    error(f'NPCs.dat [NPC{i}] {NPC[i].get("NAME")} (mapa {n}): con ReSpawn=1 y sin ReapareceMin no vuelve nunca')

# D-661: un objeto que está en un mapa y no en obj.dat se llama "0" y no hace nada, venga de donde venga.
sin_objeto = {}
for n in range(1, NUMMAPS + 1):
    for x, y, o, _c in (mapa(n) or {'objs': []})['objs']:
        if not obj_ok(o):
            sin_objeto.setdefault(o, []).append(f'{n} ({x},{y})')
for o, d in sorted(sin_objeto.items()):
    error(f'objeto {o}: está en {len(d)} lugares de los mapas y no existe en obj.dat: {", ".join(d[:3])}')

carpeta_mapas = os.path.join(ED, 'Maps')
for f in sorted(os.listdir(carpeta_mapas)) if os.path.isdir(carpeta_mapas) else []:
    mm = re.fullmatch(r'mapa(\d+)\.(csm|dat)', f, re.I)
    if not mm:
        avisos.append(f'datos-editados/Maps/{f}: nombre inesperado (el juego no lo usa)')
        continue
    n = int(mm.group(1))
    if n > NUMMAPS:
        error(f'datos-editados/Maps/{f}: el servidor sólo carga hasta el mapa {NUMMAPS} (NumMaps en Dat/Map.dat)')
    if mm.group(2).lower() != 'csm':
        continue
    try:
        m = leer_csm(os.path.join(carpeta_mapas, f))
    except (ValueError, struct.error) as e:
        error(f'datos-editados/Maps/{f}: no se puede leer ({e})')
        continue
    orig = ci_find(os.path.join(SRV, 'Maps'), f)
    try:
        antes = problemas(n, leer_csm(orig)) if orig else set()
    except (ValueError, struct.error):
        antes = set()
    for p in sorted(problemas(n, m) - antes):
        error(f'mapa {n}: {p}')

# ------------------------------------------------------------------ ciudades


def sin_tildes(s):
    return ''.join(c for c in unicodedata.normalize('NFD', s) if unicodedata.category(c) != 'Mn').upper().strip()


p = efectivo('Dat/Ciudades.Dat')
CIU = ini(p) if p else {}
for s, kv in CIU.items():
    mp, x, y = ival(kv.get('MAPA')), ival(kv.get('X')), ival(kv.get('Y'))
    m = mapa(mp) if 1 <= mp <= NUMMAPS else None
    if m is None:
        error(f'Ciudades.Dat [{s}]: el mapa {mp} no existe o no se carga')
    elif not (1 <= x <= 100 and 1 <= y <= 100):
        error(f'Ciudades.Dat [{s}]: posición {x},{y} fuera del mapa')
    elif (x, y) in set(m['bloq']):
        error(f'Ciudades.Dat [{s}]: la llegada {mp}-{x}-{y} está bloqueada')

p = efectivo('Dat/CiudadesFaccion.dat')
for s, kv in (ini(p) if p else {}).items():
    mm = re.fullmatch(r'MAPA(\d+)', s)
    if not mm:
        continue
    n = int(mm.group(1))
    fa = kv.get('FACCION', '').strip()
    if fa.upper() not in ('REAL', 'MILICIA', 'CAOS', 'NEUTRAL'):
        error(f'CiudadesFaccion.dat [{s}]: Faccion="{fa}" (va Real, Milicia, Caos o Neutral)')
    if not (1 <= n <= NUMMAPS) or mapa(n) is None:
        error(f'CiudadesFaccion.dat [{s}]: el mapa {n} no existe o no se carga')
    ci = kv.get('CIUDAD', '').strip()
    if ci and sin_tildes(ci) not in {sin_tildes(c) for c in CIU}:
        avisos.append(f'CiudadesFaccion.dat [{s}]: la ciudad "{ci}" no está en Ciudades.Dat (sus sacerdotes no dan hogar)')

p = efectivo('Dat/Clanes.dat')
for k, v in (ini(p).get('FUNDAR', {}) if p else {}).items():
    if re.fullmatch(r'OBJ\d+', k) and v.strip() and not obj_ok(ival(v.split('-')[0])):
        error(f'Clanes.dat [FUNDAR] {k}={v}: el objeto no existe')
clanes = ini(p) if p else {}
for s, tope in (('BOVEDA', 100), ('CUPO', 255)):
    antes = ival(clanes.get(s, {}).get('INICIAL', '0'))
    for i in range(1, 10):
        v = clanes.get(s, {}).get(f'MEJORA{i}', '').strip()
        if not v:
            break
        a, oro = (ival(x) for x in (v.split('-') + ['0'])[:2])
        if not (antes < a <= tope) or oro <= 0:
            error(f'Clanes.dat [{s}] Mejora{i}={v}: tiene que ser más que {antes}, hasta {tope}, y costar oro')
        antes = a
sede = ival(clanes.get('SEDE', {}).get('MAPA', '0'))
if sede:
    ex, ey = (ival(x) for x in (clanes['SEDE'].get('ENTRADA', '').split('-') + ['0', '0'])[:2])
    if not (1 <= sede <= NUMMAPS) or mapa(sede) is None:
        error(f'Clanes.dat [SEDE]: el mapa {sede} no existe o no se carga')
    elif not (1 <= ex <= 100 and 1 <= ey <= 100) or (ex, ey) in set(mapa(sede)['bloq']):
        error(f'Clanes.dat [SEDE]: no se puede aparecer en {ex}-{ey}')
p = efectivo('Dat/DropGlobal.dat')
for s, kv in (ini(p) if p else {}).items():
    if re.fullmatch(r'DROP\d+', s):
        for o in kv.get('OBJETOS', '').split(','):
            if not obj_ok(ival(o)):
                error(f'DropGlobal.dat [{s}]: el objeto "{o.strip()}" no existe')

# D-552: lo que pide de skill cada cosa se tiene que poder tener en el nivel que pide (`LevelSkill`).
def nivel_para(puntos):
    return next((i + 1 for i in range(40) if [3, 5, 7, 10, 13, 15, 17, 20, 23, 25, 27, 30, 33, 35, 37, 40, 43, 45, 47, 50, 53, 55, 57, 60, 63,
                 65, 67, 70, 73, 75, 77, 80, 83, 85, 87, 90, 93, 95, 97, 100][i] >= puntos), 0)


hechizos_ini = ini(efectivo('Dat/Hechizos.dat'))
# Los números de obj.dat son `Integer` del VB6: con uno más grande el servidor corta la carga ahí y se pierden todos los objetos que siguen.
for s, kv in ini(efectivo('Dat/obj.dat')).items():
    for k in ('GRHINDEX', 'NUMROPAJE', 'ANIM', 'GRHSECUNDARIO', 'MADERA', 'LINGH', 'LINGP', 'LINGO', 'PIELLOBO', 'PIELOSOPARDO', 'PIELOSOPOLAR'):
        if ival(kv.get(k)) > 32767:
            error(f'obj.dat [{s}] {kv.get("NAME")}: {k}={kv[k]} pasa de 32767 (Integer del VB6)')

for s, kv in ini(efectivo('Dat/obj.dat')).items():
    if not re.fullmatch(r'OBJ\d+', s):
        continue
    tipo, pide, nivel = ival(kv.get('OBJTYPE', '0')), ival(kv.get('MINSKILL', '0')), ival(kv.get('MINELV', '0'))
    if tipo == 24:
        pide = ival(hechizos_ini.get(f"HECHIZO{ival(kv.get('HECHIZOINDEX', '0'))}", {}).get('MINSKILL', '0'))
    if pide > 100:
        error(f'obj.dat [{s}] {kv.get("NAME")}: pide {pide} de skill y el máximo es 100')
    elif pide and nivel and nivel_para(pide) > nivel:
        error(f'obj.dat [{s}] {kv.get("NAME")}: es de nivel {nivel} pero su skill ({pide}) recién se puede tener en el {nivel_para(pide)}')
    elif tipo == 44 and nivel_para(pide) != min(max(nivel, 1), 40):  # desde el 40 la skill ya no sube
        error(f'obj.dat [{s}] {kv.get("NAME")}: MinELV={nivel} y su Equitación ({pide}) se alcanza en el {nivel_para(pide)}')

# D-657: las monturas. El nivel (y con él lo que corren) sale del cuerpo: `MONTURAS` en ao-protocol/src/cuerpos.rs.
_t = re.search(r'MONTURAS: \[\(i16, u8\); \d+\] = \[(.*?)\];', open(os.path.join(REPO, 'server-rs/crates/ao-protocol/src/cuerpos.rs'), encoding='utf-8').read(), re.S)
TIER = {int(c): int(n) for c, n in re.findall(r'\((\d+), (\d)\)', _t.group(1))}
_viejos = {l.split('=')[0].strip() for l in open(os.path.join(REPO, 'cliente-editado/cuerpos-nuevos.txt'), encoding='cp1252') if '=' in l}
_mont = []
for n, kv in OBJ.items():
    if ival(kv.get('OBJTYPE', '0')) != 44:
        continue
    quien, cuerpo = f'obj.dat [{n}] {kv.get("NAME")}', ival(kv.get('NUMROPAJE', '0'))
    if cuerpo not in TIER:
        error(f'{quien}: su cuerpo {cuerpo} no está en MONTURAS (ao-protocol/src/cuerpos.rs) y correría como una común')
        continue
    if cuerpo >= 600 and str(cuerpo) not in _viejos:
        error(f'{quien}: el cuerpo {cuerpo} es nuestro y falta en cuerpos-nuevos.txt, así que el .exe viejo no la vería')
    for o in filter(None, kv.get('OTRARAZA', '').split(',')):
        otra = OBJ.get(f'OBJ{o.strip()}', {})
        if ival(otra.get('OBJTYPE', '0')) != 44 or ival(otra.get('VALOR', '0')) != ival(kv.get('VALOR', '0')):
            error(f'{quien}: OtraRaza={o} tiene que ser otra montura del mismo precio')
    if not ival(kv.get('RESISTENCIAMAGICA', '0')):  # la que protege de los hechizos cubre menos de los golpes
        _mont.append((ival(kv.get('MINELV', '0')), TIER[cuerpo], ival(kv.get('MAXDEF', '0')), quien))
_mont.sort()
for a, b in ((a, b) for i, a in enumerate(_mont) for b in _mont[i + 1:] if b[0] > a[0]):
    if b[1] < a[1] or b[2] < a[2]:
        error(f'{b[3]}: pide más nivel que {a[3]} y corre o defiende menos')

# ------------------------------------------------------------------ habilidades (D-627)
for s, kv in hechizos_ini.items():
    v = lambda k: ival(kv.get(k, '0'))  # noqa: B023,E731
    if v('ESPERAMS') <= 0:
        continue
    que = f'Hechizos.dat [{s}] {kv.get("NOMBRE")}'
    if v('MANAREQUERIDO') or v('STAREQUERIDO') or v('MINSKILL') or kv.get('MANACLASE'):
        error(f'{que}: es una habilidad y pide maná, energía en puntos o Magia')
    if v('AUTOLANZAR') != 1 or v('TARGET') != 1:
        error(f'{que}: una habilidad se usa sobre uno mismo (AutoLanzar=1 y Target=1)')
    if v('VIDAPCT') + v('ENERGIAPCT') <= 0:
        error(f'{que}: no cuesta vida ni energía')
    if v('ESPERAMS') < 40_000 or v('EFECTOMS') > 6_000:
        error(f'{que}: la espera es de 40 s o más y el efecto dura 6 s o menos')

# ------------------------------------------------------------------ el Cofre de la Legión (D-663)
# El lector (ao-data/src/cofre_legion.rs) no da cofre si no entiende el archivo: acá se ve antes de subirlo, y también lo que él no mira, que es
# si lo que promete existe. Se paga con créditos.
PELEAN = {'CLERIGO', 'MAGO', 'GUERRERO', 'ASESINO', 'LADRON', 'BARDO', 'DRUIDA', 'GLADIADOR', 'PALADIN', 'CAZADOR', 'MERCENARIO', 'NIGROMANTE'}


def revisar_cofre(cof, tienda):
    val = lambda s, k: cof.get(s, {}).get(k.upper(), '').split(';')[0].strip()  # noqa: E731
    num = lambda s, k: ival(val(s, k))  # noqa: E731
    lista = lambda k: [ival(x) for x in val('INIT', k).split(',') if x.strip()]  # noqa: E731
    mal = lambda t: error('Cofres.dat' + ('' if t[0] == ':' else ' ') + t)  # noqa: E731
    obj = lambda o: OBJ.get(f'OBJ{o}', {})  # noqa: E731
    for s, ks in (('INIT', ('Version', 'Precio', 'PorDia', 'PorMes', 'GarantiaColgante', 'GarantiaArma')),
                  ('FRAGMENTOS', ('Arma', 'Legendaria', 'SinColor', 'SinColgante', 'SinSkin', 'CofreDeReliquias', 'PorDia'))):
        for k in ks:
            if num(s, k) <= 0:
                mal(f'[{s}]: falta {k}')
    if num('INIT', 'PorDia') > num('INIT', 'PorMes'):
        mal('[INIT]: PorDia es más que PorMes')
    suma, tipos, k = 0, [], 1
    while val(f'PREMIO{k}', 'Tipo'):
        s = f'PREMIO{k}'; tipo = val(s, 'Tipo').lower(); tipos.append(tipo); por = val(s, 'Por').replace(',', '.')
        if not re.fullmatch(r'\d+(\.\d{1,2})?', por) or float(por) <= 0:
            mal(f'[{s}]: Por={por} no es un porcentaje (hasta dos decimales)')
        else:
            suma += round(float(por) * 100)
        if tipo not in ('colgante', 'arma', 'legendaria', 'fragmentos', 'objeto', 'color', 'oro', 'skin'):
            mal(f'[{s}]: no existe Tipo={val(s, "Tipo")}')
        if tipo in ('fragmentos', 'objeto', 'oro', 'skin') and num(s, 'Cuanto') <= 0:
            mal(f'[{s}]: falta Cuanto')
        if tipo == 'objeto' and not obj_ok(num(s, 'Objeto')):
            mal(f'[{s}]: el objeto {val(s, "Objeto")} no existe')
        k += 1
    if suma != 10_000:
        mal(f': los premios suman {suma / 100:g} y no 100')
    sueltos = [s for s in cof if re.fullmatch(r'PREMIO\d+', s) and int(s[6:]) >= k]
    if sueltos:
        mal(f'[{sueltos[0]}]: el lector corta en el primer número que falta (el {k}) y no lo ve')
    for t in ('colgante', 'arma', 'legendaria'):
        if tipos.count(t) != 1:
            mal(f': hay {tipos.count(t)} premios {t.capitalize()} y va uno')
    colgantes, armas, legendarias = lista('Colgantes'), lista('Armas'), lista('Legendarias')
    if not 1 <= len(colgantes) <= 4:
        mal(': Colgantes lleva de uno a cuatro productos')
    for p in colgantes:
        if tienda.get(f'PRODUCTO{p}', {}).get('TIPO', '').lower() != 'colgante':
            mal(f': el producto {p} de Tienda.dat no es un colgante')
    for o in armas + legendarias:
        if not obj_ok(o) or ival(obj(o).get('OBJTYPE')) not in (2, 46):
            mal(f': {o} no es un arma de obj.dat')
        elif ival(obj(o).get('QUEDAALMORIR')) != 1 or ival(obj(o).get('SINMERCADO')) != 1:
            mal(f': a {obj(o)["NAME"]} ({o}) le falta QuedaAlMorir=1 o SinMercado=1')
    if len(set(armas + legendarias)) != len(armas + legendarias):
        mal(': un arma está dos veces')
    puede = lambda o: PELEAN - {sin_tildes(v).upper() for c, v in obj(o).items() if re.fullmatch(r'CP\d+', c)}  # noqa: E731
    for c in sorted(PELEAN):
        suyas = [o for o in armas if c in puede(o)]
        if len(suyas) != 1:
            mal(f': {c} puede usar {len(suyas)} de Armas y tiene que ser una {suyas}')
        if not any(c in puede(o) for o in legendarias):
            mal(f': {c} no puede usar ninguna de Legendarias')
    for x in filter(None, (x.strip() for x in val('FRAGMENTOS', 'Jefes').split(','))):
        m = re.fullmatch(r'(\d+)-(\d+)', x); n = m and NPC.get(int(m.group(1)))
        if not m or int(m.group(2)) <= 0:
            mal(f'[FRAGMENTOS]: Jefes va como criatura-cuántos y dice "{x}"')
        elif not n or ival(n.get('REAPARECEMIN')) <= 0:
            mal(f'[FRAGMENTOS]: la criatura {m.group(1)} no existe o no es un jefe (ReapareceMin)')
        elif int(m.group(2)) > num('FRAGMENTOS', 'PorDia'):
            mal(f'[FRAGMENTOS]: {n.get("NAME", "").strip()} da más de lo que se puede juntar por día')


if efectivo('Dat/Cofres.dat'):
    revisar_cofre(ini(efectivo('Dat/Cofres.dat')), ini(efectivo('Dat/Tienda.dat')) if efectivo('Dat/Tienda.dat') else {})

# ------------------------------------------------------------------ tutorial (D-562)
tut = ini(efectivo('Dat/Tutorial.dat')) if efectivo('Dat/Tutorial.dat') else {}
for i in range(1, ival(tut.get('INIT', {}).get('NUMPASOS')) + 1):
    kv = tut.get(f'PASO{i}')
    if not kv:
        error(f'Tutorial.dat: falta [PASO{i}]')
        continue
    for k in ('TIPO', 'TITULO', 'TEXTO'):
        if not kv.get(k):
            error(f'Tutorial.dat [PASO{i}]: falta {k.capitalize()}')
    for o in [kv[k] for k in ('OBJ1', 'OBJ2', 'OBJ3') if kv.get(k)]:
        if not obj_ok(ival(o.split('-')[0])):
            error(f'Tutorial.dat [PASO{i}]: no existe el objeto {o}')
    for m in filter(None, kv.get('MAPAS', '').split('-')):
        if not 1 <= ival(m) <= NUMMAPS:
            error(f'Tutorial.dat [PASO{i}]: no existe el mapa {m}')

# ------------------------------------------------------------------ salida
vistos = set()
for a in avisos:
    if a not in vistos:
        vistos.add(a)
        print(f'AVISO: {a}')
for e in errores:
    print(f'ERROR: {e}')
print(f'{len(errores)} errores, {len(vistos)} avisos.')
sys.exit(1 if errores else 0)
