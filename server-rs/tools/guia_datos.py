#!/usr/bin/env python3
"""Datos para la guía de progresión por clase (`guia_pdf.py`).

Lee los datos tal como los ve el servidor: `Servidor/` con `datos-editados/` encima (como
`revisar_datos.py` e `inventario_mundo.py`) y arma, sin nada fijo a mano salvo las reglas del
juego que viven en el código Rust (citadas en cada constante):

- objetos (`obj.dat`), comerciantes (`NPCs.dat` + dónde están parados en los mapas `.csm`),
  ciudades (`CiudadesFaccion.dat`), hechizos (`Hechizos.dat`), recetas (`ArmadurasHerrero.dat`,
  `ArmasHerrero.dat`, `ObjCarpintero.dat`, `ObjSastre.dat`), misiones (`Quests.dat`), vida
  (`Balance.dat`) y familiares (`server-rs/crates/ao-game/src/familiares.rs`);
- de dónde sale cada objeto (tienda, oficio, intendente de facción o misión);
- la progresión de cada clase nivel a nivel (lo mejor que puede usar en cada lugar);
- los problemas: objetos de la progresión que no se consiguen, huecos de más de 6 niveles, etc.
"""
import functools
import math
import os
import re
import struct
import sys
import unicodedata

REPO = os.path.abspath(os.path.join(os.path.dirname(__file__), '..', '..'))
SRV = os.path.join(REPO, 'Servidor')
ED = os.path.join(REPO, 'datos-editados')


# ------------------------------------------------------------------ lectura de archivos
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
    """Secciones -> {CLAVE: valor}; la primera aparición de una clave gana (como el servidor)."""
    secs = {}
    cur = None
    for ln in re.split(r'\r\n|\r|\n', texto(p)):
        s = ln.strip()
        if s.startswith('['):
            j = s.find(']')
            if j > 0:
                name = s[1:j].strip().upper()
                cur = secs.setdefault(name, {})
            continue
        if cur is None or '=' not in ln:
            continue
        k, v = ln.split('=', 1)
        k = k.strip().upper()
        if k and k[0] not in "';" and k not in cur:
            cur[k] = v.strip()
    return secs


def ival(s):
    m = re.match(r"\s*([+-]?\d+)", s or '')
    return int(m.group(1)) if m else 0


def fval(s):
    m = re.match(r"\s*([+-]?\d+(?:[.,]\d+)?)", s or '')
    return float(m.group(1).replace(',', '.')) if m else 0.0


def numerados(secs, pref):
    out = {}
    for s, kv in secs.items():
        m = re.fullmatch(pref + r'(\d+)', s)
        if m:
            out[int(m.group(1))] = kv
    return out


OBJ = numerados(ini(efectivo('Dat/obj.dat')), 'OBJ')
NPC = numerados(ini(efectivo('Dat/NPCs.dat')), 'NPC')
HZ = numerados(ini(efectivo('Dat/Hechizos.dat')), 'HECHIZO')
CFAC = numerados(ini(efectivo('Dat/CiudadesFaccion.dat')), 'MAPA')
BAL = ini(efectivo('Dat/Balance.dat'))
QUESTS = numerados(ini(efectivo('Dat/Quests.dat')), 'QUEST') if efectivo('Dat/Quests.dat') else {}


def g(i, k):
    return ival(OBJ.get(i, {}).get(k))


def nombre(i):
    return OBJ[i].get('NAME', f'Objeto {i}').strip()


# ------------------------------------------------------------------ clases (ao-data consts.rs)
CLASES = {1: 'Clérigo', 2: 'Mago', 3: 'Guerrero', 4: 'Asesino', 5: 'Ladrón', 6: 'Bardo', 7: 'Druida',
          8: 'Gladiador', 9: 'Paladín', 10: 'Cazador', 11: 'Pescador', 12: 'Herrero', 13: 'Leñador',
          14: 'Minero', 15: 'Carpintero', 16: 'Sastre', 17: 'Mercenario', 18: 'Nigromante'}
# Claves de Balance.dat de cada clase.
CLAVE_BAL = {1: 'CLERIGO', 2: 'MAGO', 3: 'GUERRERO', 4: 'ASESINO', 5: 'LADRON', 6: 'BARDO', 7: 'DRUIDA',
             8: 'GLADIADOR', 9: 'PALADIN', 10: 'CAZADOR', 11: 'PESCADOR', 12: 'HERRERO', 13: 'LEÑADOR',
             14: 'MINERO', 15: 'CARPINTERO', 16: 'SASTRE', 17: 'MERCENARIO', 18: 'NIGROMANTE'}
# Orden de los capítulos: primero las de pelea, después las trabajadoras.
ORDEN = [2, 1, 6, 7, 18, 9, 4, 5, 3, 8, 10, 17, 11, 12, 13, 14, 15, 16]
TRABAJADORAS = {11, 12, 13, 14, 15, 16}


def _sin_tildes(s):
    s = unicodedata.normalize('NFKD', s.replace('\ufffd', 'N'))
    return ''.join(ch for ch in s if not unicodedata.combining(ch)).upper()


def clase_v09(s):
    """`clase_v09` de ao-data/src/objs.rs."""
    u = _sin_tildes((s or '').strip())
    if not u:
        return 0
    for n, c in CLAVE_BAL.items():
        if _sin_tildes(c) == u:
            return n
    if u == 'CAZARECOMPENSAS':
        return 8
    if u == 'DRAKKAR':
        return 17
    if u.isdigit() and 1 <= int(u) <= 18:
        return int(u)
    return 0


@functools.lru_cache(maxsize=None)
def prohibidas(i):
    """`clases_prohibidas_v09` (ao-data/src/objs.rs), [compat] clases_prohibidas_v09 = true."""
    o = OBJ[i]
    v = []
    u = clase_v09(o.get('CP', ''))
    if u:
        v = [c for c in range(1, 19) if c != u]
    for n in range(1, 31):
        c = clase_v09(o.get(f'CP{n}', ''))
        if c and c not in v:
            v.append(c)
    return v[:18]


def clase_puede(i, c):
    """`clase_puede_usar_item` (ao-game/src/inv.rs)."""
    if g(i, 'CLASETIPO') != 0:
        return True
    return c not in prohibidas(i)


def clases_permitidas(i):
    return [c for c in range(1, 19) if clase_puede(i, c)]


def es_bajos(i):
    """`check_raza_usa_ropa`: enanos y gnomos (bajos) sólo visten `RazaEnana=1`."""
    rt = g(i, 'RAZATIPO')
    if rt > 0:
        return rt == 2
    return g(i, 'RAZAENANA') == 1


def es_ropa(i):
    return OBJ[i].get('OBJTYPE', '').strip() == '3' and g(i, 'SUBTIPO') == 0


# ------------------------------------------------------------------ vida y maná
def _bal(sec, c):
    kv = BAL.get(sec, {})
    for k, v in kv.items():
        if _sin_tildes(k) == _sin_tildes(CLAVE_BAL[c]):
            return fval(v)
    return 0.0


CON_TIPO = 20   # humano con 18 al crear + 2 de raza (Balance.dat [MODRAZA])
INT_TIPO = 18
CON_MINIMA = 16  # [compat] constitucion_minima_vida (ao-server/src/config.rs)


def vida_por_nivel(c):
    """`promedio_vida` (ao-game/src/niveles.rs): MODVIDA − (21 − Constitución) × 0,5."""
    return _bal('MODVIDA', c) - (21 - max(CON_TIPO, CON_MINIMA)) * 0.5


def vida(c, L):
    # Al crear: 15 + al azar 1..Constitución/3 (promedio ≈ 18,5).
    return min(999, int(math.floor(18.5 + (L - 1) * vida_por_nivel(c) + 0.5)))


def _cint(x):
    f = math.floor(x)
    d = x - f
    if abs(d - 0.5) < 1e-9:
        return f if f % 2 == 0 else f + 1
    return f + 1 if d > 0.5 else f


# `aumentos_clase` (ao-game/src/niveles.rs) y el maná inicial de la creación del personaje.
MANA_FACTOR = {2: 2.7, 1: 2.0, 6: 2.0, 7: 2.2, 18: 2.4, 4: 0.95, 9: 1.0}
MANA_INICIAL = {2: 3 * INT_TIPO, 1: 50, 6: 50, 7: 50, 18: 50, 4: 50, 9: 50}


def mana_por_nivel(c):
    f = MANA_FACTOR.get(c)
    if f is None:
        return 0
    return INT_TIPO if c == 9 else _cint(f * INT_TIPO)


def mana(c, L):
    return MANA_INICIAL.get(c, 0) + mana_por_nivel(c) * (L - 1)


def skill_tope(L):
    """`level_skill` (ao-data/src/consts.rs)."""
    T = [3, 5, 7, 10, 13, 15, 17, 20, 23, 25, 27, 30, 33, 35, 37, 40, 43, 45, 47, 50, 53, 55, 57,
         60, 63, 65, 67, 70, 73, 75, 77, 80, 83, 85, 87, 90, 93, 95, 97, 100]
    return T[L - 1] if L <= 40 else 100


# ------------------------------------------------------------------ mapas y comerciantes
def leer_npcs_csm(p):
    """Nombre del mapa y NPCs (x, y, número) de un `.csm` (mismo formato que inventario_mundo)."""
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
    pos += 4 * (xmax - xmin + 1) * (ymax - ymin + 1)
    for fmt, n in (('2h', nb), ('2hi', l2), ('2hi', l3), ('2hi', l4), ('3h', nt), ('2hi', npart),
                   ('2hiB', nl), ('4h', nobj)):
        rd(fmt, n)
    npcs = rd('3h', nnpc)
    return d[0:64].split(b'\0')[0].decode('cp1252', 'replace').strip(), npcs


NUMMAPS = ival(ini(efectivo('Dat/Map.dat')).get('INIT', {}).get('NUMMAPS'))
MAPA_NOMBRE = {}
NPC_MAPAS = {}  # npc -> {mapa}
for _n in range(1, NUMMAPS + 1):
    _p = efectivo(f'Maps/mapa{_n}.csm')
    if not _p:
        continue
    try:
        _nom, _npcs = leer_npcs_csm(_p)
    except (ValueError, struct.error):
        continue
    MAPA_NOMBRE[_n] = _nom
    for _x, _y, _i in _npcs:
        NPC_MAPAS.setdefault(_i, set()).add(_n)


def ciudad_de_mapa(m):
    kv = CFAC.get(m)
    if kv and kv.get('CIUDAD', '').strip():
        return kv['CIUDAD'].strip()
    return MAPA_NOMBRE.get(m, f'Mapa {m}')


# Ciudades "principales": las de CiudadesFaccion.dat con hogar en Ciudades.Dat.
_CIU = ini(efectivo('Dat/Ciudades.Dat'))
_HOGARES = {_sin_tildes(s) for s in _CIU if s not in ('INIT',)}
CIUDADES_PRINCIPALES = sorted({kv.get('CIUDAD', '').strip() for kv in CFAC.values()
                               if kv.get('CIUDAD', '').strip()
                               and _sin_tildes(kv['CIUDAD'].strip()) in _HOGARES})


def inventario(n):
    d = NPC[n]
    out = []
    for k in range(1, ival(d.get('NROITEMS')) + 1):
        v = d.get(f'OBJ{k}')
        if v:
            i = ival(v.split('-')[0])
            if i in OBJ and i not in out:
                out.append(i)
    return out


# Comerciantes que están parados en algún mapa.
VENDEDORES = {n: kv for n, kv in NPC.items() if ival(kv.get('COMERCIA')) == 1 and n in NPC_MAPAS}
VENDE = {}  # objeto -> [npc]
for _n in VENDEDORES:
    for _i in inventario(_n):
        VENDE.setdefault(_i, []).append(_n)


# Lo que tiran las criaturas hostiles que están en algún mapa: objeto -> [(npc, %)], la más fácil
# (menos vida) primero. Sin tercer campo la probabilidad es 9 (como el servidor).
TIRAN = {}
for _n, _kv in NPC.items():
    if ival(_kv.get('HOSTILE')) != 1 or ival(_kv.get('ATTACKABLE')) != 1 or _n not in NPC_MAPAS:
        continue
    for _k in range(1, ival(_kv.get('NROITEMS')) + 1):
        _v = (_kv.get(f'OBJ{_k}') or '').split('-')
        if ival(_v[0]) in OBJ:
            TIRAN.setdefault(ival(_v[0]), []).append((_n, ival(_v[2]) if len(_v) > 2 else 9))
# Las armas que sólo salen del Cofre de Reliquias (D-644): objeto -> el cofre.
RELIQUIAS = {int(_x): _i for _i, _kv in OBJ.items() for _x in re.findall(r'\d+', _kv.get('RELIQUIAS', ''))}
# Las 20 armas del Cofre de la Legión (D-663): salen de él o se cambian por fragmentos.
_COF = ini(efectivo('Dat/Cofres.dat')).get('INIT', {}) if efectivo('Dat/Cofres.dat') else {}
LEGION = {int(_x): _k for _k in ('ARMAS', 'LEGENDARIAS') for _x in re.findall(r'\d+', _COF.get(_k, '').split(';')[0])}
for _l in TIRAN.values():
    _l.sort(key=lambda t: (ival(NPC[t[0]].get('MAXHP')), t[0]))


def tiran_txt(i, maximo=3):
    """"Orco (1 %), Jefe Orco (2 %)": las criaturas que tiran el objeto."""
    vistos, out = set(), []
    for n, p in TIRAN.get(i, []):
        nom = nombre_npc(n)
        if nom not in vistos:
            vistos.add(nom)
            out.append(f'{nom} ({p} %)')
    return ', '.join(out[:maximo]) + (' y otras' if len(out) > maximo else '')


def ciudades_de_npc(n):
    return sorted({ciudad_de_mapa(m) for m in NPC_MAPAS.get(n, ())})


def nombre_npc(n):
    return NPC[n].get('NAME', f'NPC {n}').strip()


# ------------------------------------------------------------------ oficios
def _lista(arch, clave, pref):
    p = efectivo('Dat/' + arch)
    if not p:
        return []
    s = ini(p)
    n = ival(s.get('INIT', {}).get(clave))
    out = []
    for k in range(1, n + 1):
        i = ival(s.get(f'{pref.upper()}{k}', {}).get('INDEX'))
        if i in OBJ and i not in out:
            out.append(i)
    return out


# (archivo, clave de cantidad, prefijo, taller, skill del objeto). Recetas válidas = el objeto
# tiene la skill > 0 (`recetas_validas`, ao-game/src/oficios.rs).
TALLERES = [('ArmasHerrero.dat', 'NUMARMAS', 'Arma', 'Herrería', 'SKHERRERIA'),
            ('ArmadurasHerrero.dat', 'NUMARMADURAS', 'Armadura', 'Herrería', 'SKHERRERIA'),
            ('ObjCarpintero.dat', 'NUMOBJS', 'Obj', 'Carpintería', 'SKCARPINTERIA'),
            ('ObjSastre.dat', 'NUMOBJS', 'Obj', 'Sastrería', 'SKSASTRERIA')]
CRAFT = {}  # objeto -> (taller, skill)
CRAFT_LISTADO_SIN_SKILL = []
for _a, _k, _p, _t, _sk in TALLERES:
    for _i in _lista(_a, _k, _p):
        if g(_i, _sk) > 0:
            CRAFT.setdefault(_i, (_t, g(_i, _sk)))
        else:
            CRAFT_LISTADO_SIN_SKILL.append((_i, _t))

MATERIALES = [('LINGH', 'lingotes de hierro'), ('LINGP', 'lingotes de plata'), ('LINGO', 'lingotes de oro'),
              ('MADERA', 'madera'), ('MADERAELFICA', 'madera élfica'), ('PIELLOBO', 'pieles de lobo'),
              ('PIELOSOPARDO', 'pieles de oso pardo'), ('PIELOSOPOLAR', 'pieles de oso polar')]


def materiales(i):
    return [(g(i, k), nm) for k, nm in MATERIALES if g(i, k) > 0]


# ------------------------------------------------------------------ misiones
QUEST_DA = {}  # objeto -> [(quest, nombre, nivelmin)]
for _q, _kv in QUESTS.items():
    for _k in range(1, 4):
        _v = _kv.get(f'OBJ{_k}')
        if _v:
            _i = ival(_v.split('-')[0])
            QUEST_DA.setdefault(_i, []).append((_q, _kv.get('NOMBRE', '').strip(), ival(_kv.get('NIVELMIN'))))


# ------------------------------------------------------------------ facciones
@functools.lru_cache(maxsize=None)
def ejercito(i):
    if g(i, 'REAL') == 1:
        return 'Armada Real'
    if g(i, 'CAOS') == 1:
        return 'Caos'
    if g(i, 'MILICIA') != 0:
        return 'Milicia'
    return None


def es_segunda(i):
    return bool(re.search(r'2\s*[ªa°º]|2da|segunda', nombre(i), re.I))


# `Ejercito::rango_segunda` (ao-game/src/armaduras_faccion.rs).
RANGO_SEGUNDA = {'Armada Real': 6, 'Caos': 6, 'Milicia': 4}
# Nivel y muertes para enlistarse ([compat] alineación, facciones.rs / PROGRESION-CLASES).
ENLISTAR = {'Armada Real': 'nivel 40', 'Milicia': 'nivel 40', 'Caos': 'nivel 40'}


# ------------------------------------------------------------------ de dónde sale un objeto
@functools.lru_cache(maxsize=None)
def fuentes(i):
    """Lista de fuentes: dicts con tipo 'tienda' | 'faccion' | 'oficio' | 'mision'."""
    out = []
    ej = ejercito(i)
    for n in VENDE.get(i, []):
        if ej:
            out.append({'tipo': 'faccion', 'npc': n, 'ejercito': ej, 'ciudades': ciudades_de_npc(n),
                        'rango': RANGO_SEGUNDA[ej] if es_segunda(i) else 1})
        else:
            out.append({'tipo': 'tienda', 'npc': n, 'ciudades': ciudades_de_npc(n)})
    if i in CRAFT:
        t, sk = CRAFT[i]
        out.append({'tipo': 'oficio', 'taller': t, 'skill': sk, 'mats': materiales(i)})
    for q, qn, lv in QUEST_DA.get(i, []):
        out.append({'tipo': 'mision', 'quest': q, 'nombre': qn, 'nivel': lv})
    return out


def obtenible(i):
    return bool(fuentes(i))


def en_tienda(i):
    return any(f['tipo'] == 'tienda' for f in fuentes(i))


def tramo(i):
    """Tienda / Fabricado / Sacro I–IV / Facción / Misión (PLAN-EQUIPAMIENTO: tramos)."""
    if ejercito(i):
        return 'Facción'
    fs = fuentes(i)
    if any(f['tipo'] == 'tienda' for f in fs):
        return 'Tienda'
    if i in CRAFT:
        lv = g(i, 'MINELV')
        if lv >= 50:
            return 'Sacro IV'
        if lv >= 43:
            return 'Sacro III'
        if lv >= 37:
            return 'Sacro II'
        if lv >= 30:
            return 'Sacro I'
        return 'Fabricado'
    if fs:
        return 'Misión'
    if i in RELIQUIAS:
        return 'Reliquia'
    if i in LEGION:
        return 'Cofre de la Legión'
    if i in TIRAN:
        return 'Criaturas'
    return 'Sin fuente'


# ------------------------------------------------------------------ ranuras y armas
# Arma principal de cada clase (rol de diseño, PLAN-EQUIPAMIENTO "Armas"): báculo, daga para
# apuñalar, arco o cuerpo a cuerpo. Los nudillos se suman a las clases que pegan más fuerte sin
# arma que con arma (Balance.dat: MODDAÑOWRESTLING > MODDAÑOARMAS).
ROL_ARMA = {2: 'baculo', 7: 'baculo', 18: 'baculo', 4: 'daga', 5: 'daga', 6: 'daga', 10: 'arco'}


def _bal_dano(sec_pat, c):
    for s in BAL:
        if re.fullmatch(sec_pat, _sin_tildes(s)):
            return _bal(s, c)
    return 0.0


# Guerrero y Mercenario: con una lanza o una alabarda (`Alcance`) pegan a dos casillas (D-595).
ALCANCE = (3, 17)
# A las que el hacha les alcanza a las criaturas de al lado (D-635).
GOLPE_AREA = (3, 8, 17)


def usa_nudillos(c):
    return _bal_dano(r'MODDA.OWRESTLING', c) > _bal_dano(r'MODDA.OARMAS', c)


@functools.lru_cache(maxsize=None)
def tipo_arma(i):
    if g(i, 'PROYECTIL') == 1:
        return 'arco'
    if g(i, 'APUÑALA') == 1 or g(i, 'APUNALA') == 1:
        return 'daga'
    if 'culo' in nombre(i).lower() or g(i, 'EFECTOMAGICO') == 14:
        return 'baculo'
    return 'melee'


@functools.lru_cache(maxsize=None)
def ranura(i):
    o = OBJ[i]
    t = ival(o.get('OBJTYPE'))
    st = g(i, 'SUBTIPO')
    if t == 3:
        return {0: 'Cuerpo', 1: 'Cabeza', 2: 'Escudo'}.get(st)
    if t == 17:
        return 'Cabeza'
    if t == 16:
        return 'Escudo'
    if t == 2:
        if g(i, 'HERRAMIENTA') or st in (5, 6) or g(i, 'MAXHIT') == 0:
            return None
        return 'Arma'
    if t == 46:
        return 'Nudillos'
    if t == 32:
        return 'Flechas'
    if t in (18, 47, 26):
        return 'Accesorio'
    return None


def defensa_media(i):
    return (g(i, 'MINDEF') + g(i, 'MAXDEF')) / 2


def golpe_medio(i):
    return (g(i, 'MINHIT') + g(i, 'MAXHIT')) / 2


def dano_magico(i):
    return g(i, 'CUANTOAUMENTO') if g(i, 'EFECTOMAGICO') == 14 else 0


@functools.lru_cache(maxsize=None)
def excluido(i):
    """Fuera de la progresión: facción (va aparte), newbie, de un solo sexo."""
    return bool(ejercito(i) or g(i, 'NEWBIE') or g(i, 'MUJER') or g(i, 'HOMBRE')
                or 'newbie' in nombre(i).lower())


def candidato(i, c, slot, bajo):
    if ranura(i) != slot or excluido(i) or not clase_puede(i, c):
        return False
    if slot == 'Cuerpo':
        if es_bajos(i) != bajo or defensa_media(i) <= 0:
            return False
    # D-464: los arcos y ballestas son de dos manos: el escudo del arquero, para dos manos.
    if slot == 'Escudo' and ROL_ARMA.get(c) == 'arco' and g(i, 'DOSMANOS') != 1:
        return False
    if slot == 'Arma':
        # D-440: las armas cazadoras (`MataFamilia=`) son para una familia de criaturas; contra
        # lo demás pegan menos que las de su nivel, así que no son un escalón.
        if OBJ[i].get('MATAFAMILIA', '').strip():
            return False
        rol = ROL_ARMA.get(c, 'melee')
        ta = tipo_arma(i)
        if rol == 'baculo':
            # El mago sin báculo lleva cualquier arma barata (pierde menos daño mágico).
            return True
        if rol == 'arco':
            return ta == 'arco'
        if rol == 'daga':
            return ta == 'daga'
        return ta in ('melee',)
    return True


def puntaje(i, slot, c):
    precio = -g(i, 'VALOR')
    if slot == 'Arma' and ROL_ARMA.get(c) == 'baculo':
        return (1 if tipo_arma(i) == 'baculo' else 0, dano_magico(i), golpe_medio(i), precio)
    if slot in ('Arma', 'Nudillos', 'Flechas'):
        return (golpe_medio(i), 0, 0, precio)
    return (defensa_media(i), g(i, 'RESISTENCIAMAGICA'), 0, precio)


def nivel_min(i):
    return g(i, 'MINELV')


# Lo que se arma con un oficio (tramo Fabricado / Sacro I–IV): la guía lo muestra como
# alternativa, no como lo principal (pedido del dueño: hasta el 40 se recomienda lo mejor de
# tienda; el Sacro aparece desde el 30 al lado, como "fabricado o comprado a un artesano").
def es_fabricado(i):
    return tramo(i) == 'Fabricado' or tramo(i).startswith('Sacro')


SACRO_DESDE = 30  # desde qué nivel se muestra la alternativa fabricada


@functools.lru_cache(maxsize=None)
def _candidatos(c, slot, bajo, solo_obtenible, origen=None):
    """`origen`: None (todo), 'comprable' (no fabricado) o 'fabricado'."""
    out = []
    for i in OBJ:
        if not candidato(i, c, slot, bajo) or not (obtenible(i) or not solo_obtenible):
            continue
        if origen == 'comprable' and es_fabricado(i):
            continue
        if origen == 'fabricado' and not es_fabricado(i):
            continue
        out.append(i)
    return out


def mejor(c, L, slot, bajo=False, solo_obtenible=True, origen=None):
    cand = [i for i in _candidatos(c, slot, bajo, solo_obtenible, origen) if nivel_min(i) <= L]
    if not cand:
        return None
    cand.sort(key=lambda i: (puntaje(i, slot, c), -i), reverse=True)
    return cand[0]


def slots_de(c):
    s = ['Cuerpo', 'Cuerpo (bajos)', 'Cabeza', 'Escudo', 'Arma']
    if usa_nudillos(c):
        s.append('Nudillos')
    if ROL_ARMA.get(c) == 'arco':
        s.append('Flechas')
    return s


def _mejor_principal(c, L, real, bajo):
    """Lo mejor que se compra (tienda, facción o misión); si la ranura no tiene nada así a ese
    nivel, lo mejor que se consigue."""
    return mejor(c, L, real, bajo, origen='comprable') or mejor(c, L, real, bajo)


@functools.lru_cache(maxsize=None)
def progresion(c):
    """{slot: [(nivel, objeto)]} con cada cambio de 1 a 50: lo mejor que se COMPRA (el Sacro y
    lo fabricado van aparte, en `progresion_fabricada`)."""
    out = {}
    for slot in slots_de(c):
        real = 'Cuerpo' if slot.startswith('Cuerpo') else slot
        bajo = slot == 'Cuerpo (bajos)'
        cur = None
        ev = []
        for L in range(1, 51):
            b = _mejor_principal(c, L, real, bajo)
            if b is not None and b != cur and (cur is None or puntaje(b, real, c)[:3] > puntaje(cur, real, c)[:3]):
                ev.append((L, b))
                cur = b
        out[slot] = ev
    return out


def principal_en(c, slot, L):
    """Objeto de `progresion` vigente en el nivel `L` (o None)."""
    cur = None
    for L2, i in progresion(c).get(slot, []):
        if L2 <= L:
            cur = i
    return cur


@functools.lru_cache(maxsize=None)
def progresion_fabricada(c):
    """{slot: [(nivel, objeto)]}: desde el nivel 30, lo mejor fabricado (Sacro) cuando le gana
    a lo que se compra a ese nivel. Un evento por cada cambio (o cuando deja de convenir: no se
    anota, simplemente no aparece un objeto nuevo)."""
    out = {}
    for slot in slots_de(c):
        real = 'Cuerpo' if slot.startswith('Cuerpo') else slot
        bajo = slot == 'Cuerpo (bajos)'
        cur = None
        ev = []
        for L in range(SACRO_DESDE, 51):
            f = mejor(c, L, real, bajo, origen='fabricado')
            p = principal_en(c, slot, L)
            if f is None or f == p or (p is not None and puntaje(f, real, c)[:3] <= puntaje(p, real, c)[:3]):
                continue
            if f != cur and (cur is None or puntaje(f, real, c)[:3] > puntaje(cur, real, c)[:3]):
                ev.append((L, f))
                cur = f
        out[slot] = ev
    return out


def fabricada_en(c, slot, L):
    cur = None
    for L2, i in progresion_fabricada(c).get(slot, []):
        if L2 <= L:
            cur = i
    return cur


def faccion_de_clase(c):
    """Armaduras de facción que la clase puede vestir: {ejército: [(objeto, bajos)]}."""
    out = {}
    for i in sorted(OBJ):
        ej = ejercito(i)
        if not ej or not es_ropa(i) or not clase_puede(i, c) or g(i, 'MUJER') or g(i, 'HOMBRE'):
            continue
        out.setdefault(ej, []).append(i)
    return out


def accesorios(c):
    return [i for i in sorted(OBJ, key=lambda i: (nivel_min(i), i))
            if ranura(i) == 'Accesorio' and clase_puede(i, c) and not excluido(i)]


def manuales(c):
    """Manuales de caza (D-512) de las clases de combate sin magia, en orden."""
    return [i for i in sorted(OBJ, key=lambda i: g(i, 'TECNICACAZA'))
            if g(i, 'TECNICACAZA') > 0 and clase_puede(i, c)]


def trofeos(c):
    """Equipo que sólo dan las criaturas (Escudo Legendario, Espada de Aire…) y la clase puede usar (D-507)."""
    rol = ROL_ARMA.get(c)

    def sirve(i):
        if ranura(i) == 'Arma' and rol and tipo_arma(i) != rol:
            return False  # una espada en manos de un mago no es una mejora
        return any(candidato(i, c, s, False) for s in slots_de(c) if s != 'Cuerpo (bajos)')
    return [i for i in sorted(TIRAN, key=lambda i: (nivel_min(i), i))
            if nivel_min(i) > 0 and not obtenible(i) and sirve(i)]


# ------------------------------------------------------------------ hechizos
PERGAMINOS = {i: g(i, 'HECHIZOINDEX') for i in OBJ
              if ival(OBJ[i].get('OBJTYPE')) == 24 and g(i, 'HECHIZOINDEX') > 0}


def hz(h, k):
    return ival(HZ.get(h, {}).get(k))


# Lo que dura en un jugador un hechizo sin `DuracionMs`: `IntervaloParalizado` (500) por 40 ms.
PARALISIS_MS = 20_000


def es_habilidad(h):
    """D-627: se usa sin maná y tiene su propia espera (`Hechizo::es_habilidad` de ao-data)."""
    return hz(h, 'ESPERAMS') > 0


ESPERA_COMUN_MS = 10_000  # entre una habilidad y otra (`ESPERA_COMUN_MS` de ao-game/src/habilidades.rs)


def _efecto_habilidad(h):
    """Lo que hace una habilidad: primero lo bueno y después lo que se paga. Ninguna parte lleva coma: la web las separa por ahí."""
    v = lambda k: hz(h, k)  # noqa: E731
    n, golpe, defensa = v('ACIERTOS'), v('GOLPEPCT'), v('DEFENSAPCT')
    # Contra criaturas la suba vale la tercera parte (`PARTE_CRIATURAS` de ao-game/src/habilidades.rs).
    cuanto = f'{golpe} % más ({golpe // 3} % a criaturas)' if golpe > 0 else f'{-golpe} % menos'
    out = []
    if v('PAUSAMS'):
        out.append(f"{v('PAUSAMS') // 1000} s sin que te paralicen de nuevo")
    if v('CURAPCT'):
        out.append(f"cura {v('CURAPCT')} % de tu vida")
    if n:
        out.append(('el próximo ataque no falla' if n == 1 else f'los próximos {n} ataques no fallan')
                   + (f" y {'pega' if n == 1 else 'pegan'} {cuanto}" if golpe else ''))
    elif golpe > 0:
        out.append(f'pegás {cuanto}')
    if v('ROBOVIDAPCT'):
        out.append(f"te cura {v('ROBOVIDAPCT')} % de lo que pegás")
    if v('ESQUIVAPCT'):
        out.append(f"golpes y flechas te aciertan {v('ESQUIVAPCT')} puntos menos")
    if defensa > 0:
        out.append(f'recibís {defensa} % menos de daño')
    if golpe < 0 and not n:
        out.append(f'pegás {cuanto}')
    if defensa < 0:
        out.append(f'recibís {-defensa} % más de daño')
    if v('EFECTOMS'):
        out.append(f"dura {v('EFECTOMS') // 1000} s")
    return out


def costo_habilidad(h):
    """"10 % de vida" o "50 % de energía" (de la barra máxima)."""
    return ' y '.join(f'{hz(h, k)} % de {t}' for k, t in (('VIDAPCT', 'vida'), ('ENERGIAPCT', 'energía')) if hz(h, k))


def efecto_hechizo(h):
    d = HZ.get(h, {})
    partes = []
    if hz(h, 'SUBEHP') == 2:
        partes.append(f"daño {hz(h, 'MINHP')}–{hz(h, 'MAXHP')}")
    elif hz(h, 'SUBEHP') == 1:
        partes.append(f"cura {hz(h, 'MINHP')}–{hz(h, 'MAXHP')}")
    for k, t in (('PARALIZA', 'paraliza'), ('INMOVILIZA', 'inmoviliza'), ('CEGUERA', 'ciega'),
                 ('ESTUPIDEZ', 'atonta'), ('INVISIBILIDAD', 'invisibilidad'), ('INVOCA', 'invoca'),
                 ('REVIVIR', 'revive'), ('CURAVENENO', 'cura veneno'), ('REMOVERPARALISIS', 'quita parálisis'),
                 ('MIMETIZA', 'mimetiza'), ('METAMORFOSIS', 'metamorfosis')):
        if hz(h, k):
            partes.append(t)
    if hz(h, 'SUBEAGILIDAD') == 1 or hz(h, 'SUBEFUERZA') == 1:
        partes.append('sube atributos')
    ms, npc_ms = hz(h, 'DURACIONMS'), hz(h, 'DURACIONNPCMS')
    if npc_ms and hz(h, 'TARGET') == 2:  # D-578: a las criaturas les dura otra cosa
        partes[-1] += f" {npc_ms // 1000} s"
    elif npc_ms:
        partes[-1] += f" {(ms or PARALISIS_MS) // 1000} s a un jugador y {npc_ms // 1000} s a una criatura"
    elif ms:
        partes[-1] += f" {ms // 1000} s"
    if hz(h, 'NIVELMAXIMO'):
        partes[-1] += f" (hasta nivel {hz(h, 'NIVELMAXIMO')})"
    if hz(h, 'TARGET') == 2 and (hz(h, 'PARALIZA') or hz(h, 'INMOVILIZA')):
        partes[-1] += ' (sólo criaturas)'
    if hz(h, 'HECHIZODEAREA'):
        partes.append('en área' + (f" (después, {hz(h, 'ESPERAAREAMS') // 1000} s de espera para otro de área)" if hz(h, 'ESPERAAREAMS') else ''))
    if es_habilidad(h):
        partes += _efecto_habilidad(h)
    if not partes:
        partes.append('utilidad')
    return ', '.join(partes)


def mana_por_clase(h):
    """D-615: {clase: maná} de `ManaClase=2:450,18:395` (vacío si les cuesta lo mismo a todas)."""
    t = HZ.get(h, {}).get('MANACLASE', '').split("'")[0]
    return {int(c): int(m) for c, m in re.findall(r'(\d+)\s*:\s*(\d+)', t)}


def mana_hechizo(h, c):
    """El maná que le cuesta el hechizo a la clase."""
    return mana_por_clase(h).get(c, hz(h, 'MANAREQUERIDO'))


def hechizos_de_clase(c):
    """[(nivel en que se puede usar, pergamino, hechizo)]. Las clases sin maná sólo aprenden habilidades (D-627)."""
    sin_mana = mana(c, 50) <= 0
    out = []
    vistos = set()
    for i, h in PERGAMINOS.items():
        if h not in HZ or not clase_puede(i, c) or h in vistos or (sin_mana and not es_habilidad(h)):
            continue
        L0 = None
        for L in range(1, 51):
            if nivel_min(i) > L or skill_tope(L) < hz(h, 'MINSKILL') or mana(c, L) < mana_hechizo(h, c):
                continue
            L0 = L
            break
        # Si hay varios pergaminos del mismo hechizo, el que se vende.
        alt = [j for j, hh in PERGAMINOS.items() if hh == h and clase_puede(j, c)]
        alt.sort(key=lambda j: (not obtenible(j), j))
        i = alt[0]
        vistos.add(h)
        out.append((L0, i, h))
    out.sort(key=lambda x: (x[0] or 99, mana_hechizo(x[2], c)))
    return out


# ------------------------------------------------------------------ familiares (familiares.rs)
FAM_RS = os.path.join(REPO, 'server-rs', 'crates', 'ao-game', 'src', 'familiares.rs')


def _familiares():
    src = open(FAM_RS, encoding='utf-8').read()
    npcs = {m.group(1): int(m.group(2)) for m in re.finditer(r'pub const (NPC_\w+): i16 = (\d+);', src)}
    consts = {m.group(1): m.group(2) for m in re.finditer(r'(\w+)\s*=>\s*(\w+),', src.split('pub fn mejoras')[1].split('}')[0])}
    tabla = {}
    for m in re.finditer(r'const (\w+): &\[Mejora\] = &\[(.*?)\n\];', src, re.S):
        pasos = []
        for mm in re.finditer(r'm\((\d+),\s*(\w+)\((.*?)\)\),?\s*$', m.group(2), re.M):
            pasos.append((int(mm.group(1)), mm.group(2), mm.group(3)))
        tabla[m.group(1)] = pasos
    # mejoras(): "NPC_ELY => ELY," y "NPC_TIGRE | NPC_LOBO | ... => BESTIA,"
    cuerpo = src.split('pub fn mejoras')[1].split('\n}\n')[0]
    tipo_tabla = {}
    for mm in re.finditer(r'((?:NPC_\w+\s*\|?\s*)+)=>\s*(\w+)', cuerpo):
        for nn in re.findall(r'NPC_\w+', mm.group(1)):
            tipo_tabla[nn] = mm.group(2)
    # tipos_de_clase()
    cuerpo = src.split('pub fn tipos_de_clase')[1].split('\n}\n')[0]
    magicos = re.search(r'const MAGICOS: \[i16; \d+\] = \[(.*?)\];', src).group(1)
    por_clase = {}
    for mm in re.finditer(r'((?:class::\w+\s*\|?\s*)+)=>\s*(&MAGICOS|&\[(.*?)\])', cuerpo, re.S):
        lista = re.findall(r'NPC_\w+', magicos if mm.group(2) == '&MAGICOS' else mm.group(3))
        for cl in re.findall(r'class::(\w+)', mm.group(1)):
            cn = clase_v09(cl)
            por_clase[cn] = lista
    desc = {}
    cuerpo = src.split('pub fn descripcion_tipo')[1].split('\n}\n')[0]
    for mm in re.finditer(r'(NPC_\w+)\s*=>\s*"(.*?)"', cuerpo):
        desc[mm.group(1)] = mm.group(2)
    return npcs, tabla, tipo_tabla, por_clase, desc


try:
    FAM_NPC, FAM_TABLA, FAM_TIPO_TABLA, FAM_POR_CLASE, FAM_DESC = _familiares()
except Exception:  # noqa: BLE001 - si cambia el formato del .rs la guía sale sin familiares
    FAM_NPC, FAM_TABLA, FAM_TIPO_TABLA, FAM_POR_CLASE, FAM_DESC = {}, {}, {}, {}, {}


def nombre_familiar(k):
    n = FAM_NPC.get(k)
    if n in NPC:
        return nombre_npc(n)
    return k.replace('NPC_', '').replace('_', ' ').title()


def _seg(ms):
    s = f'{int(ms) / 1000:.2f}'.rstrip('0').rstrip('.')
    return s.replace('.', ',')


def texto_paso(paso, args, nombres):
    """Una mejora de `familiares.rs` en castellano (como `texto_mejora`)."""
    a = [x.strip() for x in re.split(r',(?![^(]*\))', args)]
    q = lambda s: s.strip().strip('"')  # noqa: E731
    if paso == 'Aprende':
        mm = re.match(r'hab\("(\w+)",\s*"(.*?)",\s*"(.*?)"', args)
        if mm:
            nombres[mm.group(1)] = mm.group(2)
            return f'Aprende {mm.group(2)}: {mm.group(3)}'
        return 'Habilidad nueva'
    clave = q(a[0]) if a else ''
    nom = nombres.get(clave, clave)
    if paso == 'Hechizo':
        nuevo = q(a[2]) if len(a) > 2 else '?'
        r = f'{nom} pasa a ser {nuevo}'
        nombres[clave] = nuevo
        return r
    if paso == 'Cada':
        return f'{nom}: cada {_seg(a[1])} s'
    if paso == 'Potencia':
        return f'{nom}: {a[1]} % de potencia'
    if paso == 'Umbral':
        return f'{nom}: cura bajo el {a[1]} % de vida'
    if paso == 'Radio':
        return f'{nom}: alcance {a[1]} baldosas'
    if paso == 'Duracion':
        return f'{nom}: parálisis {a[1]} %'
    if paso == 'Defensa':
        return f'Defensa extra +{a[0]}'
    if paso == 'Golpe':
        return f'Golpe +{a[0]} %'
    return f'{paso}({args})'


def mejoras_familiar(k):
    nombres = {}
    out = []
    for lv, paso, args in FAM_TABLA.get(FAM_TIPO_TABLA.get(k, ''), []):
        out.append((lv, texto_paso(paso, args, nombres)))
    return out


# ------------------------------------------------------------------ plan (PLAN-EQUIPAMIENTO)
PLAN = os.path.join(REPO, 'docs-migracion', 'PLAN-EQUIPAMIENTO.md')


def objetos_del_plan():
    """{clase: {objeto}} de la sección "Progresión nivel a nivel" del plan (si existe)."""
    out = {}
    if not os.path.exists(PLAN):
        return out
    t = open(PLAN, encoding='utf-8').read()
    if '## Progresión nivel a nivel' not in t:
        return out
    t = t.split('## Progresión nivel a nivel', 1)[1].split('\n## ', 1)[0]
    cur = None
    por_nombre = {_sin_tildes(v): k for k, v in CLASES.items()}
    for ln in t.splitlines():
        m = re.match(r'#+\s+(.+)', ln)
        if m:
            cur = por_nombre.get(_sin_tildes(m.group(1).strip()))
            continue
        if cur and ln.startswith('|'):
            for mm in re.finditer(r'\((\d+)\)', ln):
                i = int(mm.group(1))
                if i in OBJ:
                    out.setdefault(cur, set()).add(i)
    return out


# ------------------------------------------------------------------ problemas
SLOTS_HUECO = ['Cuerpo', 'Cabeza', 'Escudo', 'Arma']


def huecos(c, prog, max_niveles=6, hasta=40):
    """Ranuras sin mejora durante más de `max_niveles` niveles entre 1 y `hasta`."""
    out = []
    for slot in SLOTS_HUECO + (['Cuerpo (bajos)'] if 'Cuerpo (bajos)' in prog else []):
        ev = [L for L, _ in prog.get(slot, []) if L <= hasta]
        if not prog.get(slot):
            continue  # la clase no usa esa ranura
        puntos = ([1] if not ev or ev[0] != 1 else []) + ev + [hasta]
        for a, b in zip(puntos, puntos[1:]):
            if b - a > max_niveles:
                out.append((slot, a, b))
    return out


def problemas():
    P = {'sin_fuente_plan': [], 'sin_fuente_mejor': [], 'huecos': [], 'sin_datos': [],
         'hechizos_sin_venta': [], 'accesorios_sin_fuente': [], 'receta_sin_skill': [],
         'creados_sin_fuente': [], 'faccion_sin_venta': []}
    plan = objetos_del_plan()
    for c, objs in sorted(plan.items()):
        for i in sorted(objs):
            if not obtenible(i):
                P['sin_fuente_plan'].append((c, i))
    usados = set()
    for c in ORDEN:
        prog = progresion(c)
        for slot, ev in prog.items():
            real = 'Cuerpo' if slot.startswith('Cuerpo') else slot
            for L, i in ev:
                usados.add(i)
                if real in ('Cuerpo', 'Cabeza', 'Escudo') and g(i, 'MAXDEF') == 0:
                    P['sin_datos'].append((c, i, 'sin defensa máxima'))
                if real in ('Arma', 'Nudillos', 'Flechas') and g(i, 'MAXHIT') == 0:
                    P['sin_datos'].append((c, i, 'sin golpe máximo'))
        for slot, a, b in huecos(c, prog):
            P['huecos'].append((c, slot, a, b))
        # Lo mejor "en teoría" (cualquier objeto usable) que no se consigue y le gana a lo que hay.
        for slot in ('Cuerpo', 'Cabeza', 'Escudo', 'Arma'):
            for L in (10, 20, 30, 40, 50):
                t = mejor(c, L, slot, solo_obtenible=False)
                r = mejor(c, L, slot)
                if t and not obtenible(t) and t not in TIRAN and t not in RELIQUIAS and t not in LEGION and g(t, 'VALOR') > 0 and (
                        r is None or puntaje(t, slot, c)[:3] > puntaje(r, slot, c)[:3]):
                    if (c, t) not in [(x[0], x[1]) for x in P['sin_fuente_mejor']]:
                        P['sin_fuente_mejor'].append((c, t, L, r))
        for L, i, h in hechizos_de_clase(c):
            if not obtenible(i):
                P['hechizos_sin_venta'].append((c, i, h))
    for i in sorted(OBJ):
        s = ranura(i)
        if s == 'Accesorio' and not obtenible(i) and i not in TIRAN and nivel_min(i) > 0:
            P['accesorios_sin_fuente'].append(i)
        if s in ('Cuerpo', 'Cabeza', 'Escudo', 'Arma', 'Nudillos', 'Flechas') and not excluido(i) \
                and not obtenible(i) and i not in TIRAN and i not in RELIQUIAS and i not in LEGION and nivel_min(i) > 0 and g(i, 'VALOR') > 0:
            P['creados_sin_fuente'].append(i)
        if ejercito(i) and es_ropa(i) and not VENDE.get(i):
            P['faccion_sin_venta'].append(i)
    P['receta_sin_skill'] = CRAFT_LISTADO_SIN_SKILL
    return P


# ------------------------------------------------------------------ ropa de facción por clase
FAC_RS = os.path.join(REPO, 'server-rs', 'crates', 'ao-game', 'src', 'facciones.rs')


def _reparto_faccion():
    """Bases y orden de `ropa_por_clase`, `tipo_ropa` y `ropa_milicia_por_tipo` (facciones.rs)."""
    src = open(FAC_RS, encoding='utf-8').read()
    orden = [clase_v09(x) for x in re.findall(r'class::(\w+)', src.split('pub fn ropa_por_clase')[1].split('];')[0])]
    bases = {}
    for ej, seg, base in re.findall(r'\(Ejercito::(\w+), (true|false)\) => self\.ropa_clase\((\d+)', src):
        bases[(ej, seg == 'true')] = int(base)
    tipos = {}
    cuerpo = src.split('pub fn tipo_ropa')[1].split('\n}\n')[0]
    for lista, tipo in re.findall(r'\[([^\]]*)\]\.contains\(&c\)\s*\{\s*TipoRopa::(\w+)', cuerpo):
        for cl in re.findall(r'class::(\w+)', lista):
            tipos[clase_v09(cl)] = tipo
    mil = {}
    for tipo, seg, base in re.findall(r'\(TipoRopa::(\w+), (true|false)\) => (\d+)', src):
        mil[(tipo, seg == 'true')] = int(base)
    return orden, bases, tipos, mil


try:
    FAC_ORDEN, FAC_BASES, FAC_TIPOS, FAC_MIL = _reparto_faccion()
except Exception:  # noqa: BLE001
    FAC_ORDEN, FAC_BASES, FAC_TIPOS, FAC_MIL = [], {}, {}, {}


def ropa_de_faccion(c):
    """Las ropas (altos) que el noble le da a la clase: Armada y Caos por clase, Milicia por tipo."""
    tipo = FAC_TIPOS.get(c, 'Pesada')
    cc = c if c in FAC_ORDEN else {'Pesada': 17, 'Liviana': 4, 'Tunica': 2}.get(tipo, 17)
    out = set()
    if cc in FAC_ORDEN:
        k = FAC_ORDEN.index(cc)
        for (ej, seg), base in FAC_BASES.items():
            out.add(base + 2 * k)
    for (t, seg), base in FAC_MIL.items():
        if t == tipo:
            out.add(base)
    return out


# ------------------------------------------------------------------ textos compartidos (PDF y cliente)
_POR_NOMBRE = {}
for _i in sorted(OBJ):
    _POR_NOMBRE.setdefault(nombre(_i).lower(), _i)


def version_bajos(i):
    """La versión "(Bajos)" de una ropa de altos, si existe."""
    n = nombre(i)
    for suf in (' (Bajos)', ' (Bajas)'):
        j = _POR_NOMBRE.get((n + suf).lower())
        if j:
            return j
    return None


def nombre_vendedor(n):
    """'Sastre de Rinkel' -> 'Sastre'; 'Herrero de Armas de Nix' -> 'Herrero de Armas'."""
    s = nombre_npc(n)
    for c in sorted(set(CIUDADES_PRINCIPALES) | {'Arghal', 'NuevaEsperanza', 'Nueva Esperanza'}, key=len,
                    reverse=True):
        s = re.sub(re.escape(c).replace(r'\ ', r'\s*'), '', s, flags=re.I)
        s = re.sub(re.escape(_sin_tildes(c)).replace(r'\ ', r'\s*'), '', s, flags=re.I)
    s = re.sub(r'([a-zñ])([A-Z])', r'\1 \2', s).strip()
    s = re.sub(r'\s+(de|del)$', '', s)  # D-451: 'Sastre de Rinkel' -> 'Sastre'
    s = re.sub(r'^Herrero Armas$', 'Herrero de Armas', s, flags=re.I)
    s = re.sub(r'^Herrero Armaduras$', 'Herrero de Armaduras', s, flags=re.I)
    s = re.sub(r'^Herreria General$', 'Herrería General', s, flags=re.I)
    s = re.sub(r'^Armaduras General$', 'Armaduras General', s, flags=re.I)
    return s or nombre_npc(n)


# ------------------------------------------------------------------ guía para el cliente (C-199)
# `Init/coverao-guia.json`: la misma progresión del PDF, compacta, para la ventana "Guía de mi
# clase" del cliente nuevo (`ao-client/src/guia_clase.rs`). La arma el pipeline al publicar el
# parche del cliente: `python3 server-rs/tools/guia_datos.py --json <salida>`.
VERSION_GUIA = 1


def _donde_json(i):
    """Fuentes de un objeto para el cliente: [{tipo, texto, ciudades, detalle}]."""
    out = []
    vend, cs = set(), set()
    for f in fuentes(i):
        if f['tipo'] == 'tienda':
            vend.add(nombre_vendedor(f['npc']))
            cs.update(f['ciudades'])
    if vend:
        out.append({'tipo': 'tienda', 'texto': ' / '.join(sorted(vend)), 'ciudades': sorted(cs)})
    for f in fuentes(i):
        if f['tipo'] == 'oficio':
            mats = ' + '.join(f'{n} {m}' for n, m in f['mats']) or 'sin materiales'
            out.append({'tipo': 'oficio', 'texto': f"{f['taller']} (skill {f['skill']})", 'detalle': mats})
        elif f['tipo'] == 'faccion':
            rango = f"rango {f['rango']}" if f['rango'] > 1 else 'enlistado'
            out.append({'tipo': 'faccion', 'texto': f"{nombre_npc(f['npc'])} ({f['ejercito']}, {rango})",
                        'ciudades': f['ciudades']})
        elif f['tipo'] == 'mision':
            out.append({'tipo': 'mision', 'texto': f"Misión «{f['nombre']}»"})
    return out


def _obj_json(i):
    r = ranura(i) or ''
    d = {'nombre': nombre(i), 'grh': g(i, 'GRHINDEX'), 'nivel': nivel_min(i), 'ranura': r, 'tramo': tramo(i),
         'precio': g(i, 'VALOR') if (en_tienda(i) or any(f['tipo'] == 'faccion' for f in fuentes(i))) else 0,
         'donde': _donde_json(i)}
    if r in ('Arma', 'Nudillos', 'Flechas'):
        d['golpe'] = [g(i, 'MINHIT'), g(i, 'MAXHIT')]
        if dano_magico(i):
            d['dano_magico'] = dano_magico(i)
    elif r in ('Cuerpo', 'Cabeza', 'Escudo'):
        d['defensa'] = [g(i, 'MINDEF'), g(i, 'MAXDEF')]
    if g(i, 'RESISTENCIAMAGICA'):
        d['rm'] = g(i, 'RESISTENCIAMAGICA')
    if r == 'Cuerpo':
        d['bajos'] = es_bajos(i)
    return d


def _hitos_clase(c, prog, hz_c):
    """Hitos de cada nivel, sacados de los datos: primer equipo de cada tramo, hechizos de
    caza nuevos, facciones, ropa de facción y skills a 100."""
    hitos = {}

    def add(L, t):
        if 1 <= L <= 50 and t not in hitos.setdefault(L, []):
            hitos[L].append(t)
    vistos = set()
    fab = progresion_fabricada(c)
    eventos = sorted((L, s, i) for p in (prog, fab) for s, ev in p.items() if s != 'Cuerpo (bajos)' for L, i in ev)
    for L, s, i in eventos:
        t = tramo(i)
        if t not in vistos:
            vistos.add(t)
            if t.startswith('Sacro'):
                add(L, f'Primer equipo {t} (fabricado, opcional)')
            elif t == 'Fabricado':
                add(L, 'Primer equipo fabricado (opcional)')
    ataque = {}
    for L, i, h in hz_c:
        if L and hz(h, 'SUBEHP') == 2:
            ataque.setdefault(L, []).append(HZ[h].get('NOMBRE', nombre(i)).strip())
    for L, ns in sorted(ataque.items()):
        add(L, ('Nuevo hechizo de caza: ' if len(ns) == 1 else 'Nuevos hechizos de caza: ') + ', '.join(ns))
    por_nivel = {}
    for ej, req in ENLISTAR.items():
        por_nivel.setdefault(ival(req.replace('nivel', '')), []).append(ej)
    for L, ejs in sorted(por_nivel.items()):
        add(L, 'Podés enlistarte: ' + ' o '.join(sorted(ejs)))
    ropa = [i for i in ropa_de_faccion(c) if i in OBJ]
    for seg in (False, True):
        xs = [nivel_min(i) for i in ropa if es_segunda(i) == seg]
        if xs:
            add(min(xs), f"Armadura de facción de {'2.ª' if seg else '1.ª'} jerarquía (/RECOMPENSA)")
    for i in accesorios(c) + trofeos(c):
        if i in TIRAN and nivel_min(i) > 0:
            add(nivel_min(i), f'{nombre(i)}: lo tiran {tiran_txt(i)}')
    rel = {}
    for i in RELIQUIAS:
        if clase_puede(i, c) and c not in TRABAJADORAS:
            rel.setdefault(nivel_min(i), []).append(nombre(i))
    for L, ns in sorted(rel.items()):
        add(L, ('Arma' if len(ns) == 1 else 'Armas') + f' del Cofre de Reliquias: {", ".join(ns)}')
    leg = [i for i in LEGION if clase_puede(i, c)] if c not in TRABAJADORAS else []
    for L in sorted({nivel_min(i) for i in leg}):
        add(L, 'Opcional, del Cofre de la Legión o por fragmentos: ' + ', '.join(nombre(i) for i in leg if nivel_min(i) == L))
    for i in manuales(c):
        ciudades = sorted({x for n in VENDE.get(i, ()) for x in ciudades_de_npc(n)})
        precio = f"{g(i, 'VALOR'):,}".replace(',', '.')
        add(nivel_min(i), f"{nombre(i)}: +{2 * g(i, 'TECNICACAZA')} % de daño a criaturas en total. "
                          f"{precio} de oro, se compra en Manuales de {', '.join(ciudades)}")
    if mana(c, 50) <= 0 and c not in TRABAJADORAS:  # D-523
        for i in sorted(OBJ):
            if ival(OBJ[i].get('OBJTYPE')) == 52 and clase_puede(i, c):
                add(nivel_min(i), f"{nombre(i)}: el que las recibe no camina por {g(i, 'INMOVILIZAMS') // 1000} s "
                                  f"({nombre_vendedor(80)})")
        add(5, f"{nombre(893)}: te suelta si no te podés mover, hasta el nivel {g(893, 'NIVELMAXIMO')} "
               f"({nombre_vendedor(14)})")
    L100 = next((L for L in range(1, 51) if skill_tope(L) >= 100), None)
    if L100:
        add(L100, 'Skills hasta 100')
    return hitos



def guia_json():
    """Diccionario de `Init/coverao-guia.json` (determinista: todo ordenado)."""
    objetos = {}
    hechizos = {}
    clases = []
    for c in range(1, 19):
        prog = progresion(c)
        fab = progresion_fabricada(c)
        hz_c = hechizos_de_clase(c)
        slots = [s for s in slots_de(c) if prog.get(s)]
        hitos = _hitos_clase(c, prog, hz_c)
        for s in slots:
            for _, i in prog[s] + fab.get(s, []):
                objetos[i] = None
                vb = version_bajos(i)
                if vb:
                    objetos[vb] = None
        nuevos_hz = {}
        sin_nivel = []
        for L, i, h in hz_c:
            objetos[i] = None
            hechizos[h] = None
            if L:
                nuevos_hz.setdefault(L, []).append({'hechizo': h, 'obj': i, **({'mana': mana_hechizo(h, c)} if mana_por_clase(h) else {})})
            else:
                sin_nivel.append({'hechizo': h, 'obj': i})
        niveles = []
        for L in range(1, 51):
            equipo, nuevos, fabricado, fab_nuevos = {}, [], {}, []
            for s in slots:
                cur = principal_en(c, s, L)
                if any(L2 == L for L2, _ in prog[s]):
                    nuevos.append(s)
                if cur is not None:
                    equipo[s] = cur
                # Alternativa fabricada (Sacro) mientras le gane a lo que se compra.
                f = fabricada_en(c, s, L)
                real = 'Cuerpo' if s.startswith('Cuerpo') else s
                if f is not None and (cur is None or puntaje(f, real, c)[:3] > puntaje(cur, real, c)[:3]):
                    fabricado[s] = f
                    if any(L2 == L for L2, _ in fab.get(s, [])) or s in nuevos:
                        fab_nuevos.append(s)
            niveles.append({'nivel': L, 'vida': vida(c, L), 'mana': mana(c, L), 'skill': skill_tope(L),
                            'equipo': equipo, 'nuevos': nuevos, 'fabricado': fabricado,
                            'fabricados_nuevos': fab_nuevos, 'hechizos': nuevos_hz.get(L, []),
                            'hitos': hitos.get(L, [])})
        rol = {'baculo': 'báculos', 'daga': 'dagas (apuñalar)', 'arco': 'arcos y flechas',
               'melee': 'armas cuerpo a cuerpo'}[ROL_ARMA.get(c, 'melee')] + (' (lanzas y alabardas: a dos casillas)' if c in ALCANCE else '') + (' (hachas: en área contra criaturas)' if c in GOLPE_AREA else '')
        clases.append({'numero': c, 'nombre': CLASES[c], 'vida_por_nivel': round(vida_por_nivel(c), 2),
                       'mana_por_nivel': mana_por_nivel(c), 'arma': rol, 'nudillos': usa_nudillos(c),
                       'ranuras': slots, 'familiares': [nombre_familiar(k) for k in FAM_POR_CLASE.get(c, [])],
                       'niveles': niveles, 'hechizos_sin_nivel': sin_nivel})
    # "Todas las ciudades" = las principales que tienen comerciantes (las avanzadas no tienen).
    con_tiendas = set()
    for n in VENDEDORES:
        con_tiendas.update(ciudades_de_npc(n))
    return {
        'version': VERSION_GUIA,
        'ciudades_principales': [c for c in CIUDADES_PRINCIPALES if c in con_tiendas],
        'objetos': {str(i): _obj_json(i) for i in sorted(objetos)},
        'hechizos': {str(h): {'nombre': HZ[h].get('NOMBRE', '').strip(), 'efecto': efecto_hechizo(h),
                              'mana': hz(h, 'MANAREQUERIDO'), 'skill': hz(h, 'MINSKILL'),
                              'ataque': hz(h, 'SUBEHP') == 2,
                              # D-627: cuesta % de la barra máxima y tiene su espera.
                              **({'vida_pct': hz(h, 'VIDAPCT'), 'energia_pct': hz(h, 'ENERGIAPCT'), 'espera_ms': hz(h, 'ESPERAMS')}
                                 if es_habilidad(h) else {})} for h in sorted(hechizos)},
        'clases': clases,
    }


def main():
    import argparse
    import json
    ap = argparse.ArgumentParser(description='Datos de la guía de progresión por clase.')
    ap.add_argument('--json', metavar='SALIDA', required=True,
                    help='escribe la guía compacta del cliente (Init/coverao-guia.json)')
    a = ap.parse_args()
    d = guia_json()
    # D-497: la guía del battle. `battle_datos` usa este mismo módulo, ya cargado.
    sys.modules.setdefault('guia_datos', sys.modules[__name__])
    sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
    import battle_datos
    d['batalla'], objetos = battle_datos.guia()
    for i in objetos:
        d['objetos'].setdefault(str(i), _obj_json(i))
    texto = json.dumps(d, ensure_ascii=False, sort_keys=False, separators=(',', ':'))
    os.makedirs(os.path.dirname(os.path.abspath(a.json)), exist_ok=True)
    with open(a.json, 'w', encoding='utf-8', newline='\n') as f:
        f.write(texto)
    print(f'{a.json}: {len(d["clases"])} clases, {len(d["objetos"])} objetos, {len(d["hechizos"])} hechizos, '
          f'{len(texto) // 1024} KB')


if __name__ == '__main__':
    main()
