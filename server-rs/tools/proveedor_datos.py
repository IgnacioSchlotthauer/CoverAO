"""El Proveedor (P-249, D-585): el mercader que compra de una vez la lista de cada personaje.

    python3 server-rs/tools/proveedor_datos.py          # escribe en datos-editados/
    python3 server-rs/tools/proveedor_datos.py --ver    # sólo dice dónde lo pone

**NPC 659** (`NpcType=20`), cerca del banquero de cada ciudad, como el Maestre de Clanes. No tiene inventario: vende
lo de los comerciantes de su ciudad (`ao-game/src/compras.rs`). Correrlo dos veces da lo mismo.
"""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import csmio  # noqa: E402
from clanes_datos import BANQUERO, CIUDADES, alcanza, escribir_texto, leer_texto, lugar  # noqa: E402
from dungeons_nuevos import EDITADOS, ruta_mapa  # noqa: E402

PROVEEDOR = 659
# Donde lo que elige `lugar` le tapa el nombre al banquero o no hay casilla con pared atrás.
A_MANO = {1: (72, 37), 34: (16, 46), 112: (12, 70), 151: (79, 69), 180: (19, 69), 194: (66, 49)}
TITULO = "'**************************** PROVEEDOR (D-585) ****************************\n\n"
NPC = f'''[NPC{PROVEEDOR}]
Name=Proveedor
NpcType=20
Desc=Dejame tu lista y te consigo todo lo que venden en esta ciudad, sin que la recorras. Hacé doble clic en mí.
Head=9
Body=128
Heading=3
Movement=1
Attackable=0
Comercia=0
Hostile=0
NROITEMS=0

'''


def del_banco(m, zona, banquero, p):
    """Cuántos pasos hay desde donde se le habla al banquero hasta donde se le habla al que está en `p`."""
    def cerca(a, k):
        return {(x, y) for x, y in zona if 1 <= abs(x - a[0]) + abs(y - a[1]) <= k}
    zona = zona - {k[:2] for k in m.npcs}
    # Las puertas no cuentan: tiene que estar en el mismo lugar.
    zona -= {(o[0] + i, o[1]) for o in m.objetos for i in (-1, 0, 1)} & set(m.bloqueos)
    van, llegar, visto = cerca(banquero, 3), cerca(p, 2), set()
    for pasos in range(100):
        if van & llegar:
            return pasos
        visto |= van
        van = {v for x, y in van for v in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)) if v in zona} - visto
    return 100


def main():
    ver = '--ver' in sys.argv
    for n in CIUDADES:
        m = csmio.leer(ruta_mapa(n))
        m.npcs = [k for k in m.npcs if k[2] != PROVEEDOR]
        if n in A_MANO:
            x, y = A_MANO[n]
            ocupadas = set(m.bloqueos) | {k[:2] for k in m.npcs + m.objetos + m.salidas}
            # Se le habla de adelante, de al lado o por arriba del mostrador, y sin salir del banco: en Nix estaba del otro
            # lado del mostrador y sólo se llegaba por la casa de al lado (D-592).
            zona, (bx, by) = alcanza(m), next(k[:2] for k in m.npcs if k[2] == BANQUERO)
            assert (x, y) not in ocupadas and {(x, y + 1), (x, y + 2), (x + 1, y), (x - 1, y)} & zona, n
            assert del_banco(m, zona, (bx, by), (x, y)) <= 12, n
        else:
            (x, y), _ = lugar(m, PROVEEDOR)
        m.npcs.append((x, y, PROVEEDOR))
        print(n, csmio.nombre(m), (x, y))
        if not ver:
            csmio.escribir(m, os.path.join(EDITADOS, 'Maps', f'mapa{n}.csm'))
    if ver:
        return
    s = leer_texto('Dat/NPCs.dat')
    s = re.sub(rf'(?ms)^\[NPC{PROVEEDOR}\].*?(?=^\[|\Z)', '', s).replace(TITULO, '').rstrip('\n') + '\n\n' + TITULO + NPC
    total = max(int(k) for k in re.findall(r'(?m)^\[NPC(\d+)\]', s))
    s, k = re.subn(r'(?m)^NumNPCs=\d+', f'NumNPCs={total}', s)
    assert k == 1
    escribir_texto('Dat/NPCs.dat', s)


if __name__ == '__main__':
    main()
