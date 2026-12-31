"""Leer y escribir mapas `.csm` completos (formato en docs-migracion/FORMATOS.md §2).

    import csmio
    m = csmio.leer('datos-editados/Maps/mapa20.csm')
    m.npcs.append((50, 50, 523))           # (x, y, número de NPC)
    m.salidas.append((10, 10, 34, 50, 50)) # (x, y, mapa, x, y)
    csmio.escribir(m, 'datos-editados/Maps/mapa20.csm')

Las capas, luces, partículas, triggers y bloqueos se escriben tal cual se leyeron (no cambia el
aspecto del mapa). Los bytes sobrantes del final (basura de escrituras viejas, que el juego
ignora) no se escriben.
"""
import struct


class Mapa:
    pass


SECCIONES = (('bloqueos', '2h'), ('capa2', '2hi'), ('capa3', '2hi'), ('capa4', '2hi'),
             ('triggers', '3h'), ('particulas', '2hi'), ('luces', '2hiB'), ('objetos', '4h'),
             ('npcs', '3h'), ('salidas', '5h'))
# Orden de los contadores en la cabecera.
CABECERA = ('bloqueos', 'capa2', 'capa3', 'capa4', 'triggers', 'luces', 'particulas', 'npcs',
            'objetos', 'salidas')


def leer(ruta):
    b = open(ruta, 'rb').read()
    cuenta = dict(zip(CABECERA, struct.unpack_from('<10i', b, 0)))
    m = Mapa()
    m.tam = struct.unpack_from('<4h', b, 40)
    xmax, xmin, ymax, ymin = m.tam
    m.dat = bytearray(b[48:48 + 182])
    p = 48 + 182
    n = (xmax - xmin + 1) * (ymax - ymin + 1)
    m.l1 = list(struct.unpack_from(f'<{n}i', b, p))
    p += 4 * n
    for k, fmt in SECCIONES:
        sz = struct.calcsize('<' + fmt)
        lst = [struct.unpack_from('<' + fmt, b, p + i * sz) for i in range(cuenta[k])]
        p += sz * cuenta[k]
        setattr(m, k, lst)
    return m


def escribir(m, ruta):
    out = bytearray(struct.pack('<10i', *[len(getattr(m, k)) for k in CABECERA]))
    out += struct.pack('<4h', *m.tam)
    out += bytes(m.dat)
    out += struct.pack(f'<{len(m.l1)}i', *m.l1)
    for k, fmt in SECCIONES:
        for r in getattr(m, k):
            out += struct.pack('<' + fmt, *r)
    open(ruta, 'wb').write(bytes(out))


def nombre(m):
    return m.dat[:64].split(b'\0')[0].decode('cp1252').strip()


def poner_nombre(m, s):
    m.dat[:64] = s.encode('cp1252').ljust(64, b' ')[:64]
