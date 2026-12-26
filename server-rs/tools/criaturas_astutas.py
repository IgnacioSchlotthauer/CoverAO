"""Cómo pelean las criaturas (P-150 a P-153; reglas en `astutas.rs`, D-537, y `zonas.rs`, D-536).

    python3 server-rs/tools/criaturas_astutas.py     # escribe en datos-editados/Dat/NPCs.dat

Un ataque en el piso para cada jefe y, en algunas criaturas comunes, guardar distancia, llamar a las
suyas, escapar, soltarse de la parálisis, curar a otras y más hechizos. Correrlo dos veces da lo mismo.
`jefes_nuevos.py` lo llama al terminar.
"""
import os
import re

RUTA = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../datos-editados/Dat/NPCs.dat')
VENENO, CEGUERA, FUEGO, TEMBLOR = 1, 2, 3, 4
PIES, ALREDEDOR, FRANJA, TODOS = 1, 2, 3, 4

# jefe: (tipo, forma, radio, cada, aviso, % de vida, dura, furia, al marcar, al enfurecerse)
ZONAS = {
    644: (VENENO, PIES, 1, 14, 2200, 6, 0, 0, '¡Ssshk!', ''),  # Rata Madre
    646: (CEGUERA, PIES, 2, 16, 2000, 8, 0, 40, '¡Que no vean nada!', '¡Se terminó el juego!'),  # Bruja de Huesos
    648: (VENENO, PIES, 2, 20, 2000, 8, 3, 25, '¡Prueben mi veneno!', '¡De mi tela no sale nadie!'),  # Tejedora
    650: (TEMBLOR, FRANJA, 1, 20, 1800, 10, 0, 25, '¡Abran paso!', '¡Por la legión!'),  # Centurión Maldito
    570: (VENENO, FRANJA, 1, 22, 2000, 6, 2, 20, '¡Respiren hondo!', '¡Mi aliento los va a pudrir!'),  # Gran Dragón Verde
    652: (FUEGO, TODOS, 1, 14, 1800, 15, 4, 35, '¡Que llueva ceniza!', '¡Arde todo!'),  # Heraldo de la Ceniza
    633: (CEGUERA, ALREDEDOR, 2, 15, 1800, 12, 0, 35, '¡Que caiga la noche!', '¡Su sangre es mía!'),  # Conde Varkhul
    547: (FUEGO, FRANJA, 1, 12, 1800, 15, 3, 35, '¡Ardan!', '¡Ahora sí van a arder!'),  # Draco
    614: (CEGUERA, TODOS, 1, 26, 1800, 8, 0, 35, '¡Luz de los arcanos!', '¡Ya no me contengo!'),  # Garveloth
    641: (TEMBLOR, ALREDEDOR, 3, 17, 2000, 15, 0, 35, '¡Tiembla, tierra!', '¡Los voy a aplastar!'),  # Coloso de Zafiro
    582: (CEGUERA, FRANJA, 1, 12, 1800, 14, 0, 35, '¡Miren el rayo!', '¡Soy la tormenta!'),  # Gran Dragón Azul
    626: (CEGUERA, PIES, 2, 13, 1700, 14, 0, 40, '¡Oscuridad eterna!', '¡Nadie sale vivo de acá!'),  # Señor de la Oscuridad
    597: (FUEGO, FRANJA, 2, 20, 1800, 12, 2, 35, '¡Fuego del rey!', '¡Arrodíllense!'),  # Rey Dragón
    590: (FUEGO, FRANJA, 2, 20, 1800, 12, 2, 35, '¡Fuego del rey!', '¡Arrodíllense!'),  # Rey Dragón
    542: (VENENO, TODOS, 1, 28, 1900, 8, 0, 25, '¡Beban mi sombra!', '¡Púdranse!'),  # Gran Dragón Negro
    511: (FUEGO, TODOS, 1, 28, 1900, 10, 0, 25, '¡Lluvia de fuego!', '¡Que no quede nada!'),  # Dragón Legendario
}
# Avisan a las suyas y rodean.
MANADA = [545, 580, 540, 523, 530, 605, 606, 636, 568, 616]
# Las que tiran hechizos o flechas y retroceden: a cuántas casillas.
DISTANCIA = {549: 4, 551: 4, 603: 4, 550: 5, 553: 4, 629: 3, 567: 5, 630: 3, 578: 4, 632: 3, 554: 4, 586: 3,
             512: 5, 610: 5, 611: 5, 612: 5, 613: 4}
# Con ese % de vida escapan dos segundos y medio.
HUYE = {540: 25, 530: 20, 531: 20, 604: 15}
# Segundos que aguantan paralizadas (desde nivel 30).
SE_SUELTA = {603: 30, 550: 25, 553: 25, 578: 20, 632: 20, 512: 20, 610: 20, 611: 20, 612: 20, 613: 18, 615: 18,
             619: 18, 618: 15, 620: 15, 617: 15, 591: 15}
# % de vida que le devuelven a la más herida.
CURA = {549: 8, 603: 10, 550: 8, 613: 8}
# Listas de hechizos: 9 Paralizar, 92 Misil mágico, 93 Descarga eléctrica, 94 Ráfaga ígnea, 100 Llamarada.
HECHIZOS = {
    586: [92], 537: [92, 93], 549: [6, 7, 92], 554: [92, 93], 604: [92], 603: [92, 93, 9], 630: [94, 93], 631: [93, 94],
    632: [94, 93, 9], 595: [93, 92], 543: [94, 93], 612: [78, 94], 572: [94, 100], 596: [94, 100], 581: [25, 94],
    619: [25, 94, 9], 613: [25, 94, 9], 615: [25, 94, 9], 618: [25, 94, 9], 620: [25, 94, 9], 617: [25, 94, 9],
}


def claves(n):
    L = []
    if n in ZONAS:
        tipo, forma, radio, cada, aviso, dano, dura, furia, frase, furioso = ZONAS[n]
        L += [('ZonaTipo', tipo), ('ZonaForma', forma), ('ZonaRadio', radio), ('ZonaCada', cada), ('ZonaAviso', aviso),
              ('ZonaDano', dano), ('ZonaDura', dura), ('ZonaFrase', frase), ('ZonaFuria', furia), ('FuriaFrase', furioso)]
    if n in MANADA:
        L.append(('Manada', 1))
    L += [(k, d[n]) for k, d in (('GuardaDistancia', DISTANCIA), ('Huye', HUYE), ('SeSuelta', SE_SUELTA), ('CuraAliados', CURA)) if n in d]
    if n in HECHIZOS:
        L += [('LanzaSpells', len(HECHIZOS[n]))] + [(f'Sp{i}', h) for i, h in enumerate(HECHIZOS[n], 1)]
    return [f'{k}={v}' for k, v in L if v]


def aplicar():
    s = open(RUTA, encoding='cp1252', newline='').read()
    fin = '\r\n' if '\r\n' in s else '\n'
    todos = set(ZONAS) | set(MANADA) | set(DISTANCIA) | set(HUYE) | set(SE_SUELTA) | set(CURA) | set(HECHIZOS)
    partes = re.split(r'(?m)^(?=\[NPC\d+\])', s)
    vistos = set()
    for i, b in enumerate(partes):
        m = re.match(r'\[NPC(\d+)\]', b)
        if not m:
            continue
        n = int(m[1])
        saca = r'Zona\w+|FuriaFrase|Manada|Huye|SeSuelta|CuraAliados'
        if n in DISTANCIA:
            saca += '|GuardaDistancia'
        if n in HECHIZOS:
            saca += r'|LanzaSpells|Sp\d+'
        b = re.sub(rf'(?mi)^(?:{saca})\s*=.*\r?\n', '', b)
        if n in todos:
            vistos.add(n)
            b, k = re.subn(r'(?mi)^(Name=.*?\r?\n)', lambda x: x[1] + ''.join(c + fin for c in claves(n)), b, count=1)
            assert k == 1, n
        partes[i] = b
    assert vistos == todos, todos - vistos
    open(RUTA, 'w', encoding='cp1252', newline='').write(''.join(partes))
    print(f'{len(ZONAS)} jefes con ataque en el piso, {len(todos) - len(ZONAS)} criaturas que pelean distinto')


if __name__ == '__main__':
    aplicar()
