"""Los clanes en el mundo (P-142 y P-143, D-530): el Maestre de Clanes y la sede.

    python3 server-rs/tools/clanes_datos.py          # escribe en datos-editados/
    python3 server-rs/tools/clanes_datos.py --ver    # sólo dice dónde pone cada Maestre
    python3 server-rs/tools/clanes_datos.py --sede   # sólo rehace la sede (D-576)

- **NPC 643**, Maestre de Clanes (`NpcType=17`), cerca del banquero de cada ciudad.
- **Mapa 859**, la sede: un predio cercado con salón del trono, templo, taberna y plaza. Es el "Jardín
  Secreto" (248), un mapa de pruebas de CoverAO al que no se llegaba, sin los carteles y portales que
  llenaban el patio. Hasta D-576 era una sala del Panteón (828). El servidor hace una copia por clan; al
  cliente siempre le dice 859. Se sale por el portón del sur.
- `Dat/Map.dat` y `Dat/Clanes.dat`. Correrlo dos veces da lo mismo.
"""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import csmio  # noqa: E402
from dungeons_nuevos import EDITADOS, RAIZ, ruta_mapa  # noqa: E402

MAESTRE, BANQUERO, SUBASTADOR = 643, 24, 164
SEDE, PREDIO, NIX = 859, 248, 34
SACERDOTE, COMIDAS, BEBIDAS = 5, 8, 15
PUERTA, CARTEL_FUERTE = 247, 1386
CIUDADES = (1, 20, 34, 60, 64, 112, 151, 180, 184, 194, 218, 770, 815)
# Donde lo que elige `lugar` queda encimado con otro personaje o en el paso.
A_MANO = {64: (39, 20), 112: (13, 67), 151: (83, 70), 770: (71, 54)}
NPC = f'''[NPC{MAESTRE}]
Name=Clanes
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
Entrada=50-65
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


def lugar(m, npc=MAESTRE):
    """Una casilla libre cerca del banquero para `npc`, con lugar para pasar alrededor y bajo el mismo techo."""
    if any(k == npc for _, _, k in m.npcs):
        m.npcs = [n for n in m.npcs if n[2] != npc]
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
    m = csmio.leer(os.path.join(RAIZ, 'Servidor', 'Maps', f'mapa{PREDIO}.csm'))
    csmio.poner_nombre(m, 'Sede de clan')
    m.dat[64] = 1                                   # zona segura
    m.dat[66:70] = b'No  '
    m.dat[86:102] = b'CIUDAD'.ljust(16)
    m.dat[102:118] = b'BOSQUE'.ljust(16)
    m.dat[134:138] = csmio.leer(ruta_mapa(NIX)).dat[134:138]    # la luz de una ciudad
    m.dat[138:142] = b'\0' * 4                      # sin cartel con el nombre dibujado

    def plaza(x, y):
        return 40 <= x <= 60 and 68 <= y <= 86

    def limpiar(x, y):
        """Lo que se saca: el patio (menos la plaza), el costado del salón, los tronos sueltos y
        los cartelitos de la entrada, y la "Zona Pirata"."""
        return (27 <= x <= 76 and 61 <= y <= 94 and not plaza(x, y) or 60 <= x <= 76 and 52 <= y <= 60
                or 43 <= x <= 57 and 45 <= y <= 54 or 9 <= x <= 20 and 47 <= y <= 52)

    def quedan(capa, *grh):
        return [t for t in capa if not limpiar(t[0], t[1]) and t[2] not in grh]

    jardin = [[tuple(t) for t in c if 28 <= t[0] <= 40 and 52 <= t[1] <= 58] for c in (m.capa2, m.capa3, m.objetos)]
    charco = [b for b in m.bloqueos if 28 <= b[0] <= 40 and 52 <= b[1] <= 58]
    # Las antorchas y las paredes de los costados del salón (25233 a 25236) quedan.
    pared = [t for t in m.capa2 if 25233 <= t[2] <= 25236]
    m.capa2 = [t for t in quedan(m.capa2) if t not in pared] + pared
    m.capa3 = [t for t in quedan(m.capa3) if tuple(t[:2]) != (48, 95)]      # el portón
    m.capa4 = [t for t in m.capa4 if not (60 <= t[0] <= 76 and 52 <= t[1] <= 60)]
    m.objetos = quedan(m.objetos)
    m.bloqueos = [b for b in m.bloqueos if not limpiar(*b[:2])]
    m.luces = [t for t in m.luces if not limpiar(t[0], t[1])]
    # La 34 y la 42 son el brillo de los portales que había.
    m.particulas = [t for t in m.particulas if not limpiar(t[0], t[1]) and t[2] not in (34, 42)]
    m.triggers = [t for t in m.triggers if not (27 <= t[0] <= 76 and 61 <= t[1] <= 94)]
    for y in range(52, 101):
        for x in range(27, 77):
            i = (y - 1) * 100 + x - 1
            if y >= 87 and x in (49, 50):
                m.l1[i] = 8734 + y % 2 * 2 + x - 49                         # el camino al portón
            elif 61 <= y <= 94 and not plaza(x, y) and x not in (49, 50) or 60 <= x <= 76 and y <= 60:
                m.l1[i] = 6000 + (y - 1) % 4 * 4 + x % 4                    # pasto
    # El estanque del otro lado del salón, igual al que ya estaba, y árboles, bancos y antorchas.
    for capa, nuevo in zip((m.capa2, m.capa3, m.objetos), jardin):
        capa += [(t[0] + 34, *t[1:]) for t in nuevo]
    m.bloqueos += [(x + 34, y) for x, y in charco]
    for y in range(53, 57):
        for x in range(30, 38):
            m.l1[(y - 1) * 100 + x + 33] = m.l1[(y - 1) * 100 + x - 1]      # el agua
    for x, y in ((31, 66), (37, 75), (31, 84), (36, 91), (70, 66), (64, 75), (70, 84), (65, 91)):
        m.capa3.append((x, y, 644))
        m.bloqueos.append((x, y))
    m.capa2 += [(x, y, 947) for x, y in ((43, 66), (56, 66), (43, 89), (56, 89))]
    m.capa2 += [(x, y, 729 + k % 5) for k, (x, y) in enumerate(
        ((29, 63), (34, 69), (28, 73), (33, 79), (29, 88), (38, 84), (45, 92), (62, 64), (73, 70), (67, 71),
         (74, 78), (62, 82), (68, 88), (74, 92), (55, 93), (39, 64)))]
    for x, y in ((47, 63), (52, 63), (47, 93), (52, 93)):
        m.objetos.append((x, y, 565, 1))
        m.bloqueos.append((x, y))
    # Las casas tenían la puerta dibujada y se entraba por un portal: ahora es una puerta de verdad.
    puertas = [t[:2] for t in m.capa3 if t[2] == 9194]
    assert len(puertas) == 6
    m.capa3 = [t for t in m.capa3 if t[2] != 9194]
    paso = {(x - a, y - b) for x, y in puertas for a in (0, 1) for b in (1, 2, 3)}
    # Al patio de arena no se entraba: un hueco en las piedras y otro al lado del cerco.
    paso |= {(27, 21), (26, 13), (26, 14), (26, 15)}
    m.bloqueos = [b for b in m.bloqueos if tuple(b[:2]) not in paso]
    m.capa2 = [t for t in m.capa2 if tuple(t[:2]) not in ((26, 13), (26, 14), (26, 15))]
    m.capa3 = [t for t in m.capa3 if tuple(t[:2]) != (27, 21)]
    # Los árboles (605) y el buzón (898) del mapa viejo no van en la sede.
    m.objetos = [o for o in m.objetos if o[2] not in (CARTEL_FUERTE, 605, 898)] + [(x, y, PUERTA, 1) for x, y in puertas]
    m.npcs = [(45, 48, BANQUERO), (55, 48, MAESTRE), (45, 52, SUBASTADOR), (68, 13, SACERDOTE), (30, 12, COMIDAS), (33, 12, BEBIDAS)]
    m.salidas = [(x, 94, 1, 50, 50) for x in (49, 50)]
    for capa in (m.capa2, m.capa3, m.objetos):
        capa.sort(key=lambda t: (t[1], t[0]))
    m.bloqueos = sorted(set(map(tuple, m.bloqueos)), key=lambda t: (t[1], t[0]))
    return m


def escribir_texto(rel, s):
    open(os.path.join(EDITADOS, rel), 'w', encoding='cp1252', newline='').write(s)


def leer_texto(rel):
    return open(os.path.join(EDITADOS, rel), encoding='cp1252', newline='').read()


def main():
    if '--sede' in sys.argv:
        csmio.escribir(sede(), os.path.join(EDITADOS, 'Maps', f'mapa{SEDE}.csm'))
        s, k = re.subn(r'(?m)^Entrada=\d+-\d+', 'Entrada=50-65', leer_texto('Dat/Clanes.dat'))
        assert k == 1
        escribir_texto('Dat/Clanes.dat', s)
        return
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
