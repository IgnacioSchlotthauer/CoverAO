"""Datos de los objetos de facción (P-80, P10 de docs-migracion/PROPUESTA-FACCIONES.md): re-equilibra
las 6 armas que existían, agrega 18 objetos (1962-1979) al final de `datos-editados/Dat/obj.dat` y los
pone en venta en los intendentes de `NPCs.dat` (622 Armada, 624 Caos, 625 Milicia).

Correr con `python3 -I faccion_objetos.py` después de `faccion.py` (lee los números de gráfico y de
animación de `faccion.json`). Se puede volver a correr: reemplaza lo suyo. Conserva UTF-16 LE con BOM
y CRLF en obj.dat, cp1252 y LF en NPCs.dat."""
import json, os, re, sys
AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
from faccion import EJERCITOS, NOMBRES

DAT = os.path.join(AQUI, '..', '..', '..', 'datos-editados', 'Dat')
PRIMERO = 1962
MARCA = "' P-80: armas, cascos, gorros y escudos de facción (RangoFaccion: rango que los da y con el que se compran)"
FIN = "' P-80: fin de los objetos de facción"
EJ = {'armada': ('Real', 'la Armada', 622), 'caos': ('Caos', 'el Caos', 624), 'milicia': ('Milicia', 'la Milicia', 625)}
VIEJOS = {('caos', 'espada'): 978, ('armada', 'espada'): 979, ('caos', 'arco'): 564, ('armada', 'arco'): 655,
          ('armada', 'baculo'): 1249, ('caos', 'baculo'): 1250}
PIEZAS = ('espada', 'arco', 'baculo', 'daga', 'casco', 'gorro', 'escudo', 'liviano')

# Clases prohibidas: las del objeto equivalente (entre paréntesis, de dónde se copian).
CP = {'espada': 1691, 'arco': 1613, 'baculo': 1611, 'daga': 1902, 'casco': 1276, 'gorro': 1203, 'escudo': 1717, 'liviano': 1918}
# rango, nivel y claves propias de cada tipo
ARMA = [('Objtype', 2)]
ROPA = [('NumRopaje', 2), ('ObjType', 3)]
DATOS = {
    'espada': (4, 40, ARMA + [('MinHIT', 19), ('MaxHIT', 25), ('Valor', 20000), ('peso', 100)]),
    'arco': (4, 40, ARMA + [('MinHIT', 17), ('MaxHIT', 24), ('Valor', 20000), ('peso', 35), ('Proyectil', 1), ('DosManos', 1), ('Municiones', 1)]),
    'baculo': (4, 40, ARMA + [('MinHIT', 19), ('MaxHIT', 23), ('Valor', 24000), ('peso', 20), ('EfectoMagico', 14), ('CuantoAumento', 7)]),
    'daga': (4, 40, ARMA + [('MinHIT', 12), ('MaxHIT', 15), ('Valor', 20000), ('peso', 15), ('Apuñala', 1)]),
    'casco': (7, 45, ROPA + [('Subtipo', 1), ('MAXDEF', 42), ('MINDEF', 38), ('Valor', 42000), ('peso', 250)]),
    'gorro': (7, 45, ROPA + [('Subtipo', 1), ('MAXDEF', 24), ('MINDEF', 21), ('Valor', 24000), ('peso', 8)]),
    'escudo': (8, 48, ROPA + [('Subtipo', 2), ('MAXDEF', 19), ('MINDEF', 17), ('Valor', 36000), ('peso', 190)]),
    'liviano': (8, 48, ROPA + [('Subtipo', 2), ('MAXDEF', 11), ('MINDEF', 10), ('Valor', 14000), ('peso', 30), ('DosManos', 1)]),
}
TEXTO = {
    ('armada', 'espada'): 'Acero bendecido con guarda de alas doradas, el arma de los oficiales de la Sagrada Orden.',
    ('caos', 'espada'): 'Hoja negra de filo dentado y rojo, con una calavera en la guarda: la llevan los guerreros del Abismo.',
    ('milicia', 'espada'): 'Alfanje ancho de acero con una cinta naranja en el puño, el arma de los soldados de la República.',
    ('armada', 'arco'): 'Arco de palas plateadas y remates de oro de los cazadores de la Sagrada Orden.',
    ('caos', 'arco'): 'Arco de madera negra con cuernos de demonio en las palas y cuerda roja.',
    ('milicia', 'arco'): 'Arco largo de tejo con la empuñadura vendada en naranja, el de los montaraces de la República.',
    ('armada', 'baculo'): 'Vara de plata coronada por un sol de oro con una gema celeste.',
    ('caos', 'baculo'): 'Vara negra coronada por una calavera con cuernos.',
    ('milicia', 'baculo'): 'Cayado de madera nudosa del que cuelga un cristal de ámbar.',
    ('armada', 'daga'): 'Daga ancha con un sol dorado en la guarda.',
    ('caos', 'daga'): 'Daga de hoja ondulada, roja como la sangre, con guarda de hueso.',
    ('milicia', 'daga'): 'Puñal de acero con el mango forrado en cuero naranja.',
    ('armada', 'casco'): 'Yelmo cerrado de plata y oro con penacho azul.',
    ('caos', 'casco'): 'Yelmo negro con cuernos de demonio y ojos encendidos.',
    ('milicia', 'casco'): 'Capelina de acero de ala ancha con una pluma naranja.',
    ('armada', 'gorro'): 'Gorro cónico azul bordado con estrellas de oro.',
    ('caos', 'gorro'): 'Sombrero negro de punta caída con una calavera en la cinta.',
    ('milicia', 'gorro'): 'Sombrero de cuero con cinta y pluma naranjas.',
    ('armada', 'escudo'): 'Escudo azul con el águila dorada de la Sagrada Orden.',
    ('caos', 'escudo'): 'Escudo de hierro negro con púas y la cara de un demonio.',
    ('milicia', 'escudo'): 'Pavés rectangular de tablas naranjas y marco de acero, con el martillo de la República.',
    ('armada', 'liviano'): 'Rodela azul con una estrella y dos alas de plata, tan liviana que se lleva junto a un arma de dos manos.',
    ('caos', 'liviano'): 'Broquel con alas de murciélago y una gema roja, tan liviano que se lleva junto a un arma de dos manos.',
    ('milicia', 'liviano'): 'Rodela de tablas con aro de hierro, tan liviana que se lleva junto a un arma de dos manos.',
}


def seccion(t, n):
    """(inicio, fin) del cuerpo de [OBJn]: hasta la primera línea vacía, comentario o sección."""
    m = re.search(r'(?im)^\[OBJ%d\][^\r\n]*\r\n' % n, t); assert m, n
    f = re.compile(r"^(?:[ \t]*\r\n|\[|'|[ \t]*\Z)", re.M).search(t, m.end())
    return m.end(), f.start() if f else len(t)


def clave(cuerpo, k):
    m = re.search(r'(?im)^%s=([^\r\n]*)' % re.escape(k), cuerpo)
    return m.group(1).strip() if m else None


def cps(t, n):
    a_, b_ = seccion(t, n)
    return re.findall(r'(?im)^CP\d+=([^\r\n]*?)\s*\r\n', t[a_:b_])


def cuerpo(t, ej, p, g):
    rango, nivel, datos = DATOS[p]; clave_ej, _, _ = EJ[ej]
    nom = NOMBRES[(ej, p)] + (f' (DM +{dict(datos)["CuantoAumento"]})' if p == 'baculo' else '')
    ls = [f'Name={nom}', f'GrhIndex={g["iconos"][f"{ej} {p}"]}', f'Anim={g["anim"][f"{ej} {p}"]}']
    ls += [f'{k}={v}' for k, v in datos]
    ls += [f'MinELV={nivel}', f'{clave_ej}=1', f'RangoFaccion={rango}', 'NoSeCae=1', 'Crucial=1']
    txt = TEXTO[(ej, p)]; pron = 'La' if txt.split()[0] in ('Hoja', 'Daga', 'Vara', 'Capelina', 'Rodela') else 'Lo'
    ls += [f'Texto={txt} {pron} da {EJ[ej][1]} en el rango {rango} (nivel {nivel}); no se cae al morir.']
    ls += [f'CP{i}={c}' for i, c in enumerate(cps(t, CP[p]), 1)]
    return nom, ls


def main():
    g = json.load(open(os.path.join(AQUI, 'faccion.json')))
    po = os.path.join(DAT, 'obj.dat'); b = open(po, 'rb').read(); assert b[:2] == b'\xff\xfe'
    t = b[2:].decode('utf-16-le')
    if MARCA in t:  # corrida anterior
        i = t.index(MARCA); j = t.index(FIN) + len(FIN) + 2; t = t[:i].removesuffix('\r\n') + t[j:]
    ids = dict(VIEJOS); nuevos = []; n = PRIMERO
    for ej in EJERCITOS:
        for p in PIEZAS:
            nom, ls = cuerpo(t, ej, p, g)
            if (ej, p) in VIEJOS:
                x = VIEJOS[(ej, p)]; i, j = seccion(t, x)
                loc = clave(t[i:j], 'LocaleID')
                ls += [f'LocaleID={loc}'] if loc else []
                t = t[:i] + '\r\n'.join(ls) + '\r\n' + t[j:]
            else:
                assert not re.search(r'(?im)^\[OBJ%d\]' % n, t), n
                ids[(ej, p)] = n; nuevos.append(f'[OBJ{n}]\r\n' + '\r\n'.join(ls) + '\r\n'); n += 1
    t = t.rstrip('\r\n') + '\r\n\r\n' + MARCA + '\r\n' + '\r\n'.join(nuevos) + FIN + '\r\n'
    t, k = re.subn(r'(?im)^(NumOBJs)=\d+', r'\g<1>=%d' % (n - 1), t); assert k == 1, k
    open(po, 'wb').write(b'\xff\xfe' + t.encode('utf-16-le'))

    pn = os.path.join(DAT, 'NPCs.dat'); q = open(pn, 'rb').read().decode('cp1252'); assert '\r' not in q
    for ej in EJERCITOS:
        npc = EJ[ej][2]; mios = {ids[(ej, p)] for p in PIEZAS}
        m = re.search(r'(?m)^\[NPC%d\]\n(?:(?!\[).*\n)*' % npc, q); s = m.group(0)
        items = re.findall(r"(?m)^(?:'(.*)\n)?Obj\d+=(\d+)-(\d+)\n", s)
        items = [x for x in items if int(x[1]) not in mios]
        for p in PIEZAS:
            items.append((NOMBRES[(ej, p)] + (' (DM +7)' if p == 'baculo' else ''), str(ids[(ej, p)]), '100'))
        lista = ''.join((f"'{c}\n" if c else '') + f'Obj{i}={o}-{a}\n' for i, (c, o, a) in enumerate(items, 1))
        ini = re.search(r'(?m)^NROITEMS=\d+\n', s)
        fin = max(x.end() for x in re.finditer(r'(?m)^Obj\d+=.*\n', s))
        s2 = s[:ini.start()] + f'NROITEMS={len(items)}\n' + lista + s[fin:]
        q = q[:m.start()] + s2 + q[m.end():]
        print(npc, len(items))
    open(pn, 'wb').write(q.encode('cp1252'))
    print({f'{e} {p}': i for (e, p), i in sorted(ids.items(), key=lambda x: x[1])})


if __name__ == '__main__':
    main()
