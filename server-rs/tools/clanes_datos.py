"""Los clanes en el mundo (P-142 y P-143, D-530): el Maestre de Clanes y la sede.

    python3 server-rs/tools/clanes_datos.py          # escribe en datos-editados/
    python3 server-rs/tools/clanes_datos.py --ver    # sólo dice dónde pone cada Maestre

- **NPC 643**, Maestre de Clanes (`NpcType=17`), cerca del banquero de cada ciudad.
- **Mapa 859**, la sede: la sala del trono del Salón Principal (828) sin criaturas. El servidor hace una
  copia por clan; al cliente siempre le dice 859. Se sale por los dos pasillos del sur.
- `Dat/Map.dat` y `Dat/Clanes.dat`. Correrlo dos veces da lo mismo.
"""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import csmio  # noqa: E402
from dungeons_nuevos import EDITADOS, ruta_mapa  # noqa: E402

MAESTRE, BANQUERO, SUBASTADOR = 643, 24, 164
SEDE, SALA = 859, 828
CIUDADES = (1, 20, 34, 60, 64, 112, 151, 180, 184, 194, 218, 770, 815)
# Donde lo que elige `lugar` queda encimado con otro personaje o en el paso.
A_MANO = {64: (39, 20), 112: (13, 67), 151: (83, 70), 770: (71, 54)}
NPC = f'''[NPC{MAESTRE}]
Name=Maestre de Clanes
NpcType=17
Desc=Llevo los libros de todos los clanes: fundaciones, tesoros, bóvedas y sedes. Hacé doble clic en mí y vemos el tuyo.
Head=17
Body=407
Heading=3
Movement=1
Attackable=0
Comercia=0
Hostile=0
NROITEMS=0

'''
CLANES = '''
'D-530: la bóveda y el cupo de miembros. Inicial = con lo que empieza el clan; MejoraN = nuevo tamaño - oro del
'clan que cuesta. La bóveda puede tener hasta 100 lugares.
[BOVEDA]
Inicial=20
Mejora1=40-10000000
Mejora2=60-25000000
Mejora3=80-60000000
[CUPO]
Inicial=20
Mejora1=30-10000000
Mejora2=40-25000000
Mejora3=50-60000000
'Espera: días sin poder sacar nada al entrar al clan o subir de rol. Ausencia: días sin entrar al juego con los
'que el líder pierde el mando.
[MIEMBROS]
Espera=3
Ausencia=30
'El mapa de la sede (cada clan tiene su copia) y dónde se aparece. Con Mapa=0 no hay sedes.
[SEDE]
Mapa=859
Entrada=51-50
'''


def alcanza(m):
    """La zona caminable más grande del mapa (las puertas cuentan como abiertas)."""
    paredes = set(m.bloqueos) - {(o[0] + i, o[1]) for o in m.objetos for i in (-1, 0, 1)}
    faltan = {(x, y) for x in range(1, 101) for y in range(1, 101)} - paredes
    mejor = set()
    while faltan:
        pila = [faltan.pop()]
        zona = set(pila)
        while pila:
            x, y = pila.pop()
            for v in ((x + 1, y), (x - 1, y), (x, y + 1), (x, y - 1)):
                if v in faltan:
                    faltan.discard(v)
                    zona.add(v)
                    pila.append(v)
        mejor = max(mejor, zona, key=len)
    return mejor


def lugar(m):
    """Una casilla libre cerca del banquero, con lugar para pasar alrededor y bajo el mismo techo."""
    if any(k == MAESTRE for _, _, k in m.npcs):
        m.npcs = [n for n in m.npcs if n[2] != MAESTRE]
    malas = set(m.bloqueos) | {(x, y) for x, y, _ in m.npcs} | {o[:2] for o in m.objetos} | {s[:2] for s in m.salidas}
    trig = {(x, y): t for x, y, t in m.triggers}
    bx, by = next((x, y) for x, y, k in m.npcs if k == BANQUERO)
    anda = alcanza(m)
    mejor = None
    for y in range(by - 3, by + 7):
        for x in range(bx - 8, bx + 9):
            if (x, y) in malas or (x, y + 1) not in anda or trig.get((x, y), 0) != trig.get((bx, by), 0) or not (11 < x < 90 and 9 < y < 92):
                continue
            vecinas = [(x + i, y + j) for i in (-1, 0, 1) for j in (-1, 0, 1) if (i, j) != (0, 0)]
            libres = sum(v not in malas for v in vecinas)
            # De espaldas a una pared y con el frente libre.
            frente = all((x + i, y + 1) not in malas for i in (-1, 0, 1)) and (x, y + 2) not in malas
            if not frente or libres < 5:
                continue
            d = max(abs(x - bx), abs(y - by))
            if d < 2:
                continue
            pared = (x, y - 1) in malas
            p = (not pared, d + abs(y - by), x)
            if mejor is None or p < mejor[0]:
                mejor = (p, (x, y))
    return mejor[1], (bx, by)


def sede():
    m = csmio.leer(ruta_mapa(SALA))
    csmio.poner_nombre(m, 'Sede de clan')
    m.dat[64] = 1                                   # zona segura
    m.dat[66:70] = b'No  '
    m.dat[86:102] = b'CIUDAD'.ljust(16)
    m.dat[102:118] = b'BOSQUE'.ljust(16)
    m.dat[134:138] = bytes((210, 210, 210, 0))      # un poco más de luz que el dungeon
    m.dat[138:142] = b'\0' * 4                      # sin cartel con el nombre dibujado
    m.npcs = [(46, 44, MAESTRE), (56, 44, BANQUERO), (66, 44, SUBASTADOR)]
    m.salidas = [(x, 77, 1, 50, 50) for x in (21, 22, 25, 26, 76, 77, 80, 81)]
    m.objetos = []
    return m


def escribir_texto(rel, s):
    open(os.path.join(EDITADOS, rel), 'w', encoding='cp1252', newline='').write(s)


def leer_texto(rel):
    return open(os.path.join(EDITADOS, rel), encoding='cp1252', newline='').read()


def main():
    ver = '--ver' in sys.argv
    for n in CIUDADES:
        m = csmio.leer(ruta_mapa(n))
        (x, y), banco = lugar(m)
        if n in A_MANO:
            x, y = A_MANO[n]
            ocupadas = set(m.bloqueos) | {k[:2] for k in m.npcs + m.objetos + m.salidas}
            assert not {(x, y), (x, y + 1)} & ocupadas and (x, y + 1) in alcanza(m), n
        m.npcs.append((x, y, MAESTRE))
        print(n, csmio.nombre(m), 'banquero', banco, 'maestre', (x, y))
        if not ver:
            csmio.escribir(m, os.path.join(EDITADOS, 'Maps', f'mapa{n}.csm'))
    if ver:
        return
    csmio.escribir(sede(), os.path.join(EDITADOS, 'Maps', f'mapa{SEDE}.csm'))
    s = leer_texto('Dat/NPCs.dat')
    s = re.sub(rf'(?ms)^\[NPC{MAESTRE}\].*?(?=^\[|\Z)', '', s).rstrip('\n') + '\n\n' + NPC
    s, k = re.subn(r'(?m)^NumNPCs=\d+', f'NumNPCs={MAESTRE}', s)
    assert k == 1
    escribir_texto('Dat/NPCs.dat', s)
    s, k = re.subn(r'NumMaps=\d+', f'NumMaps={SEDE}', leer_texto('Dat/Map.dat'))
    assert k == 1
    escribir_texto('Dat/Map.dat', s)
    s = leer_texto('Dat/Clanes.dat')
    fin = '\r\n' if '\r\n' in s else '\n'
    s = s.split("'D-530")[0].rstrip() + fin + CLANES.replace('\n', fin)
    escribir_texto('Dat/Clanes.dat', s)


if __name__ == '__main__':
    main()
