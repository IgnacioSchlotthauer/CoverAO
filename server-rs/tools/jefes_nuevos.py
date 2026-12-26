"""Jefes que llaman criaturas en la pelea (P-155 y P-156, D-535; reglas en `invocadores.rs`).

    python3 server-rs/tools/jefes_nuevos.py     # escribe en datos-editados/

Cinco jefes nuevos, uno por tramo de niveles, en dungeons que no tenían, y dos de los que ya estaban
(Conde Varkhul y Garveloth) con la misma mecánica. Los dibujos son cuerpos que el juego ya traía y
nadie usaba. La experiencia y el oro los pone `nivelar_criaturas.py --aplicar`, después de este.
Correrlo dos veces da lo mismo.
"""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import criaturas_astutas  # noqa: E402
import csmio  # noqa: E402
from dungeons_nuevos import AMARILLA, AZUL, EDITADOS, ORO, ROJA, VERDE, VIOLETA, ruta_mapa  # noqa: E402

HUESO = 1905
RATA, CRIA, BRUJA, ALZADO, TEJEDORA, ARANITA, CENTURION, CAIDO, HERALDO, LLAMA, SIERVA, ARCANO = range(644, 656)

# Lo que llama cada uno: (criatura, cuántas, cada, protege, cura, libera, al llamar, al soltar, al quedar solo).
# `cada` 0: al bajar a 75, 50 y 25 % de vida. `cura`: milésimas de su vida por segundo por cada una.
INVOCA = {
    RATA: (CRIA, 3, 20, 0, 0, 0, '¡Iiik! ¡Iiik!', '', ''),
    BRUJA: (ALZADO, 3, 25, 1, 0, 12, '¡Levántense, huesos míos!', '¡Despierten, inútiles!', '¡No! ¡Mis esqueletos!'),
    TEJEDORA: (ARANITA, 4, 20, 0, 3, 0, '¡Salgan, hijas mías!', '', '¡Mis hijas!'),
    CENTURION: (CAIDO, 2, 0, 0, 0, 10, '¡Legión, a mí!', '¡De pie, soldados!', '¡Cobardes! ¡Peleo solo!'),
    HERALDO: (LLAMA, 4, 30, 1, 0, 15, '¡Arde, ceniza!', '¡Ardan otra vez!', '¡Se apagan mis llamas!'),
    633: (SIERVA, 2, 0, 0, 2, 0, '¡Aliméntenme!', '', '¡Pagarán por mis siervas!'),
    614: (ARCANO, 3, 40, 1, 0, 0, '¡Fuegos arcanos, protéjanme!', '', '¡Imposible!'),
}
DISTANCIA = {BRUJA: 5, HERALDO: 4, 614: 4}

# (nombre, familia, cuerpo, vida, golpe, poder de ataque, evasión, defensa, hechizos, veneno, minutos, sonidos, objetos)
JEFES = {
    RATA: ('Rata Madre', '', 462, 1500, (18, 28), 60, 40, 0, [], 0, 10, {3: 510},
           [(ROJA, 10, 40), (AZUL, 10, 40), (1645, 1, 4), (1657, 1, 4), (1669, 1, 4), (1675, 1, 4), (858, 1, 3), (737, 1, 3)]),
    BRUJA: ('Bruja de Huesos', 'NoMuerto', 437, 14000, (80, 105), 150, 80, 0, [93, 94], 0, 15, {3: 511},
            [(AZUL, 15, 40), (ROJA, 15, 40), (HUESO, 2, 60), (992, 1, 4), (1248, 1, 4), (653, 1, 4), (739, 1, 3)]),
    TEJEDORA: ('Tejedora', '', 466, 26000, (130, 165), 200, 90, 0, [], 3, 20, {3: 512},
               [(VIOLETA, 10, 40), (ROJA, 15, 40), (57, 1, 4), (1672, 1, 4), (1631, 1, 3), (1632, 1, 3), (1654, 1, 4), (1660, 1, 4)]),
    CENTURION: ('Centurión Maldito', 'NoMuerto', 275, 55000, (205, 245), 250, 130, 20, [], 0, 25, {3: 513},
                [(ROJA, 15, 40), (VERDE, 3, 25), (HUESO, 3, 60), (489, 1, 3), (657, 1, 4), (1605, 1, 4), (1998, 1, 3), (1900, 1, 2)]),
    HERALDO: ('Heraldo de la Ceniza', 'Demonio', 459, 110000, (260, 320), 240, 150, 10, [25, 15], 0, 30, {3: 514},
              [(VERDE, 5, 30), (AMARILLA, 5, 30), (ORO, 8, 30), (2002, 1, 4), (1692, 1, 3), (1206, 1, 3), (1713, 1, 3), (1078, 1, 3), (2001, 1, 3)]),
}
# (nombre, familia, cuerpo, vida, golpe, poder de ataque, evasión, hechizos)
AYUDANTES = {
    CRIA: ('Cría de Rata', '', 71, 45, (4, 8), 45, 20, []),
    ALZADO: ('Esqueleto Alzado', 'NoMuerto', 475, 420, (60, 85), 130, 50, []),
    ARANITA: ('Cría de Tejedora', '', 465, 220, (25, 40), 130, 50, []),
    CAIDO: ('Legionario Caído', 'NoMuerto', 364, 2800, (100, 140), 220, 90, []),
    LLAMA: ('Llama Oscura', 'Demonio', 472, 2500, (80, 150), 210, 120, [93]),
    SIERVA: ('Sierva del Conde', 'NoMuerto', 438, 3200, (90, 150), 220, 130, []),
    ARCANO: ('Fuego Arcano', '', 473, 3000, (90, 150), 220, 120, [93]),
}
# Dónde: mapa -> (x, y, jefe, criaturas que se corren para dejarle la sala).
LUGARES = {
    52: (41, 80, RATA, {}),
    850: (76, 84, BRUJA, {}),  # Nÿmphaer: a las Catacumbas sólo llega el Imperio
    205: (63, 66, TEJEDORA, {(58, 69): (45, 76), (63, 51): (46, 40)}),
    752: (52, 20, CENTURION, {}),
    748: (49, 40, HERALDO, {(48, 41): (45, 56), (54, 41): (52, 58), (53, 47): (49, 64)}),
}
TITULO = "'**************************** JEFES QUE LLAMAN CRIATURAS (D-535) ****************************\n"


def invoca(n):
    L = []
    if n in INVOCA:
        npc, cuantos, cada, protege, cura, libera, llama, suelta, sola = INVOCA[n]
        L += [f'InvocaNpc={npc}', f'InvocaCuantos={cuantos}', f'InvocaCada={cada}']
        L += [f'{k}={v}' for k, v in (('InvocaProtege', protege), ('InvocaCura', cura), ('InvocaLibera', libera),
                                      ('InvocaFrase', llama), ('LiberaFrase', suelta), ('SolaFrase', sola)) if v]
    if n in DISTANCIA:
        L.append(f'GuardaDistancia={DISTANCIA[n]}')
    return L


def criatura(n, nombre, familia, body, hp, golpe, pa, pe, defensa=0, hechizos=(), veneno=0, minutos=0, sonidos=None, items=(), premio=(0, 0)):
    L = [f'[NPC{n}]', f'Name={nombre}'] + ([f'Familia={familia}'] if familia else [])
    L += ['NpcType=0', f'Body={body}', 'Heading=3', 'Movement=3', 'Alineacion=2', 'Hostile=1', 'Attackable=1']
    if minutos:
        L += [f'ReapareceMin={minutos}', 'PosOrig=1'] + invoca(n)
    if veneno:
        L.append(f'Veneno={veneno}')
    L += [f'GiveEXP={premio[0]}', f'GiveGLD={premio[1]}', f'MinHP={hp}', f'MaxHP={hp}', f'MaxHIT={golpe[1]}', f'MinHIT={golpe[0]}',
          f'DEF={defensa}', f'PoderAtaque={pa}', f'PoderEvasion={pe}']
    L += [f'SND{k}={v}' for k, v in sorted((sonidos or {}).items())]
    if hechizos:
        L += [f'LanzaSpells={len(hechizos)}'] + [f'Sp{i}={h}' for i, h in enumerate(hechizos, 1)]
    L += [f'miedo={10 if minutos else 5}', f'NROITEMS={len(items)}']
    return '\n'.join(L + [f'Obj{i}={o}-{c}-{p}' for i, (o, c, p) in enumerate(items, 1)]) + '\n'


def npcs_dat():
    ruta = os.path.join(EDITADOS, 'Dat/NPCs.dat')
    s = open(ruta, encoding='cp1252', newline='').read()
    antes, _, viejo = s.partition(TITULO)
    s = antes.rstrip('\n') + '\n\n'
    for n in (633, 614):  # los que ya estaban
        i = re.search(rf'(?m)^\[NPC{n}\].*\n', s).end()
        j = s.index('\n[', i)
        b = re.sub(r'(?m)^(Invoca\w+|LiberaFrase|SolaFrase|GuardaDistancia)=.*\n', '', s[i:j])
        b = re.sub(r'(?mi)^(ReapareceMin=.*\n)', lambda m: m[1] + '\n'.join(invoca(n)) + '\n', b, count=1)
        s = s[:i] + b + s[j:]
    s += TITULO + "' Los arma tools/jefes_nuevos.py: cambiarlos ahí. Los ayudantes no dan nada (invocadores.rs).\n"
    todos = {**JEFES, **AYUDANTES}
    for n in sorted(todos):
        m = re.search(rf'(?s)\[NPC{n}\]\n.*?GiveEXP=(\d+)\nGiveGLD=(\d+)', viejo)
        premio = (int(m[1]), int(m[2])) if m and n in JEFES else (1, 1) if n in JEFES else (0, 0)
        d = todos[n]
        s += criatura(n, *d, premio=premio) + '\n' if n in JEFES else criatura(n, *d[:7], hechizos=d[7]) + '\n'
    s, k = re.subn(r'(?m)^NumNPCs=\d+', f'NumNPCs={max(todos)}', s)
    assert k == 1
    open(ruta, 'w', encoding='cp1252', newline='').write(s)


def main():
    npcs_dat()
    for n, (x, y, jefe, corre) in LUGARES.items():
        m = csmio.leer(ruta_mapa(n))
        m.npcs = [(*corre.get((a, b), (a, b)), k) for a, b, k in m.npcs if k != jefe]
        ocupado = {(b[0], b[1]) for b in m.bloqueos} | {(a, b) for a, b, _ in m.npcs}
        assert (x, y) not in ocupado and len({(a, b) for a, b, _ in m.npcs}) == len(m.npcs), n
        assert not {tuple(v) for v in corre.values()} & {(b[0], b[1]) for b in m.bloqueos}, n
        m.npcs.append((x, y, jefe))
        csmio.escribir(m, os.path.join(EDITADOS, 'Maps', f'mapa{n}.csm'))
        print(n, csmio.nombre(m), JEFES[jefe][0], (x, y))
    criaturas_astutas.aplicar()  # los ataques en el piso (D-536)


if __name__ == '__main__':
    main()
