"""El efecto de fondo de las armas (P-253, D-591): a mejor arma, mejor efecto.

    python3 tools/brillo_armas.py             # escribe `Brillo=nivel,figura,RRGGBB` en datos-editados/Dat/obj.dat
    python3 tools/brillo_armas.py --revisar   # sólo mira que los datos estén como los deja este programa

En el VB6 el efecto dependía del dibujo del arma (`PonerAura`): el Báculo de Larzüll, de nivel 24, brillaba, y la Espada
Astral no. Acá sale de lo que rinde: el golpe promedio o, en los báculos, el daño mágico. Se compara cada arma con las de su
tipo, así que una mejor nunca tiene menos efecto que una peor. Las cazadoras (`MataFamilia`) llevan al menos el nivel 1; las
reliquias, uno alto. Las del Cofre de la Legión llegan todas al nivel 5: las legendarias se distinguen por la figura (chispas, hielo,
estrella), más viva que el resplandor o el polvo de las otras doce.
Los anillos, colgantes, amuletos y orbes (P-272, D-604) tienen el suyo, que se ve junto con el del arma: va por el nivel que
piden y es del color de lo que hacen.
La figura es un `Grh` de los del juego (`Graficos/10093.bmp` a `10097.bmp`) y el nivel dice cuánto brilla y si se mueve
(`ao-client/src/brillos.rs`). Correrlo dos veces da lo mismo.
"""
import os
import re
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import guia_datos as D  # noqa: E402

OBJ = os.path.join(D.REPO, 'datos-editados', 'Dat', 'obj.dat')
# Desde cuánto rinde un arma para cada nivel, del 1 al 5.
ESCALA = {
    'mano': (20, 21.5, 22.5, 24.5, 26.5),
    'larga': (18, 19.5, 20.5, 22.5, 25),  # lanzas y alabardas (`Alcance`): pegan un 10 % menos que las de mano de su nivel
    'daga': (12, 13.5, 15.5, 16.5, 17.5),
    'arco': (18, 20, 22, 24, 26),
    'baculo': (3, 7, 10, 11, 12),
    'nudillos': (8, 9, 9.5, 10, 11),
}
RESPLANDOR, REMOLINO, POLVO, ESPIRAL, ESTRELLA = 20152, 20146, 20153, 20133, 20128
LLAMA, ROMBO, CHISPAS, CRUZ, ESQUIRLAS, COPO = 20147, 20151, 20200, 20155, 20185, 16134
ACERO, FUEGO, HIELO, BOSQUE = 'B8C8E0', 'FF5A1E', '2FA8FF', '5CD65C'
CELESTIAL, ABISMO, ASTRAL, ORO = 'FFE08A', '9A3CFF', '8FB4FF', 'FFC22E'
IMPERIO, CAOS, MILICIA, ARCANO = '3C78FF', 'E61E1E', 'FF8C14', 'C060FF'
# Las que tienen algo propio. Las demás llevan el resplandor del acero.
FIGURA = {
    402: (CRUZ, 'FF0000'), 668: (ESQUIRLAS, 'FF0000'), 740: (RESPLANDOR, 'FF0000'), 905: (COPO, HIELO),
    1095: (LLAMA, '3050FF'), 1147: (ESPIRAL, 'FF3300'), 1257: (ROMBO, 'FFFF00'), 1259: (REMOLINO, ORO),
    710: (ESTRELLA, 'FFCC33'), 1181: (ESTRELLA, 'FFCC33'), 1693: (ESPIRAL, ARCANO), 1694: (ESPIRAL, ARCANO),
    904: (LLAMA, FUEGO), 1261: (LLAMA, FUEGO), 1689: (LLAMA, FUEGO), 1596: (LLAMA, FUEGO), 1797: (LLAMA, FUEGO), 1798: (LLAMA, FUEGO),
    1766: (COPO, HIELO), 1774: (COPO, HIELO), 1775: (COPO, HIELO), 1192: (REMOLINO, 'A8E0FF'),
    1785: (POLVO, BOSQUE), 1786: (POLVO, BOSQUE), 1787: (POLVO, BOSQUE),
    1808: (ESTRELLA, CELESTIAL), 1809: (ESTRELLA, CELESTIAL), 1810: (ESTRELLA, CELESTIAL), 1811: (ESTRELLA, CELESTIAL),
    1818: (ESPIRAL, ABISMO), 1819: (ESPIRAL, ABISMO), 1820: (ESPIRAL, ABISMO), 1821: (ESPIRAL, ABISMO),
    1988: (REMOLINO, ASTRAL), 1989: (REMOLINO, ASTRAL), 1990: (REMOLINO, ASTRAL), 1991: (REMOLINO, ASTRAL), 1996: (REMOLINO, ASTRAL),
    655: (RESPLANDOR, IMPERIO), 979: (RESPLANDOR, IMPERIO), 1249: (RESPLANDOR, IMPERIO), 1962: (RESPLANDOR, IMPERIO),
    564: (RESPLANDOR, CAOS), 978: (RESPLANDOR, CAOS), 1250: (RESPLANDOR, CAOS), 1967: (RESPLANDOR, CAOS),
    1972: (RESPLANDOR, MILICIA), 1973: (RESPLANDOR, MILICIA), 1974: (RESPLANDOR, MILICIA), 1975: (RESPLANDOR, MILICIA),
    666: (CRUZ, 'FF7800'), 1900: (CRUZ, CELESTIAL), 1901: (CRUZ, 'D89050'), 1902: (CRUZ, CELESTIAL),
    1691: (ESTRELLA, CELESTIAL), 1692: (ESTRELLA, CELESTIAL), 1690: (RESPLANDOR, '6FE0D0'), 1995: (RESPLANDOR, '6FE0D0'),
    1610: (ESPIRAL, ARCANO), 1611: (POLVO, 'BFF4FF'), 1679: (RESPLANDOR, 'FFB040'), 1680: (RESPLANDOR, '9060C0'),
    2055: (RESPLANDOR, 'E0D070'), 2056: (LLAMA, FUEGO), 2057: (REMOLINO, ASTRAL),
    744: (RESPLANDOR, '4C7CFF'), 747: (RESPLANDOR, '4C7CFF'),
    # Las reliquias (D-644), cada una con lo suyo.
    2091: (REMOLINO, 'BFF4FF'), 2092: (ESQUIRLAS, 'C81E1E'), 2093: (CHISPAS, 'FFD27A'), 2094: (CHISPAS, 'FFF050'), 2095: (POLVO, BOSQUE),
    2096: (LLAMA, CAOS), 2097: (POLVO, '7CFF3C'), 2098: (ESQUIRLAS, 'FFA01E'), 2099: (ESPIRAL, '6A4CFF'), 2100: (ROMBO, 'FF3C6E'),
    2101: (REMOLINO, 'FFE6B0'), 2102: (ROMBO, BOSQUE), 2103: (CHISPAS, '6FB4FF'), 2104: (ESTRELLA, 'D89050'), 2105: (POLVO, '4FC3FF'),
    2106: (REMOLINO, 'E8F4FF'), 2107: (ESPIRAL, '1EE0C8'), 2108: (LLAMA, 'FFA01E'), 2109: (CHISPAS, 'FF8C14'), 2110: (LLAMA, 'FF6A1E'),
    2111: (REMOLINO, 'C8D2E6'), 2112: (ESQUIRLAS, 'FF2828'), 2113: (ESTRELLA, 'FF3C3C'), 2114: (ESTRELLA, 'FFF0A0'), 2115: (ROMBO, '6FA0FF'),
    2116: (ESTRELLA, 'D2E6FF'), 2117: (ESPIRAL, BOSQUE), 2118: (LLAMA, 'FF3C1E'),
    # Las del Cofre de la Legión (D-663): primero las doce de una clase, después las ocho legendarias.
    2124: (RESPLANDOR, 'E8A02C'), 2125: (RESPLANDOR, 'FFEBAA'), 2126: (RESPLANDOR, 'D8E4F4'), 2127: (RESPLANDOR, 'C8141E'),
    2128: (POLVO, 'E0B070'), 2129: (POLVO, '3CDC96'), 2130: (POLVO, 'E07828'), 2131: (RESPLANDOR, '7C8CA8'), 2132: (POLVO, 'FFD23C'),
    2133: (POLVO, '50B4FF'), 2134: (RESPLANDOR, '5AB432'), 2135: (RESPLANDOR, '9682D2'),
    2136: (CHISPAS, 'E6F0FF'), 2137: (COPO, '78D2FF'), 2138: (ESQUIRLAS, 'FFE632'), 2139: (ESPIRAL, 'FFC850'),
    2140: (CRUZ, 'FFC878'), 2141: (ESPIRAL, 'C8E6F0'), 2142: (LLAMA, '3C8CC8'), 2143: (REMOLINO, '5AC8FF'),
}
# Una reliquia rinde más de lo que dice su golpe: al menos este nivel, según el que pide.
RELIQUIA = {30: 2, 40: 4, 50: 5}


def num(o, k):
    m = re.match(r'\s*-?\d+', o.get(k, ''))
    return int(m.group()) if m else 0


def tipo(o):
    """El tipo con el que se compara; None si no es un arma (las herramientas tampoco)."""
    if num(o, 'OBJTYPE') == 46:
        return 'nudillos'
    if num(o, 'OBJTYPE') != 2 or num(o, 'HERRAMIENTA'):
        return None
    if num(o, 'PROYECTIL'):
        return 'arco'
    if num(o, 'EFECTOMAGICO') == 14 or 'culo' in o['NAME'] or 'Cayado' in o['NAME']:
        return 'baculo'
    if num(o, 'APUÑALA'):
        return 'daga'
    return 'larga' if num(o, 'ALCANCE') > 1 else 'mano'


def rinde(o):
    if tipo(o) == 'baculo':
        return num(o, 'CUANTOAUMENTO') if num(o, 'EFECTOMAGICO') == 14 else 0
    return (num(o, 'MINHIT') + num(o, 'MAXHIT')) / 2


def nivel(o):
    t = tipo(o)
    if t is None:
        return 0
    n = sum(rinde(o) >= x for x in ESCALA[t])
    if o.get('POTENCIADOR'):
        return max(n, RELIQUIA[num(o, 'MINELV')])
    return max(n, 1) if o.get('MATAFAMILIA') else n


# Lo que va en el lugar del anillo: desde qué nivel de personaje tiene cada nivel de efecto, y el color según `EfectoMagico`.
JOYA_ESCALA = (15, 25, 38, 48, 55)
JOYA_COLOR = {
    2: ORO, 3: ACERO, 4: BOSQUE, 5: CELESTIAL, 6: 'D89050', 7: ARCANO, 9: ABISMO, 10: FUEGO, 11: HIELO, 13: ABISMO, 15: CAOS,
    16: ARCANO, 17: CELESTIAL, 18: ORO, 19: BOSQUE, 20: 'D8F0FF', 21: 'FF4646', 22: '4C8CFF', 23: 'C8B89A', 24: 'FF3C1E', 25: 'FF8C14',
}
NO_SON_JOYAS = {752, 653, 880}  # botas, vara y carro


def joya(i, o):
    if num(o, 'OBJTYPE') != 18 or i in NO_SON_JOYAS:
        return None
    # El Pendiente del Sacrificio no pide nivel: que se note que se lo lleva puesto.
    n = 2 if i == 1081 else sum(num(o, 'MINELV') >= x for x in JOYA_ESCALA)
    return (n, RESPLANDOR, JOYA_COLOR[num(o, 'EFECTOMAGICO')]) if n else None


def brillos():
    t = {i: (nivel(o), *FIGURA.get(i, (RESPLANDOR, ACERO))) for i, o in D.OBJ.items() if nivel(o)}
    return t | {i: j for i, o in D.OBJ.items() if (j := joya(i, o))}


def poner(s, tabla):
    """`obj.dat` con la clave de cada arma, al final de lo suyo."""
    s = re.sub(r'(?m)^Brillo=.*\r?\n', '', s)
    partes = re.split(r'(?m)^(?=\[OBJ\d+\])', s)
    faltan = dict(tabla)
    for k, p in enumerate(partes):
        m = re.match(r'\[OBJ(\d+)\]', p)
        if m and int(m.group(1)) in faltan:
            n, g, c = faltan.pop(int(m.group(1)))
            lineas = p.split('\r\n')
            j = max(i for i, l in enumerate(lineas) if re.match(r'\w[^=]*=', l))
            lineas.insert(j + 1, f'Brillo={n},{g},{c}')
            partes[k] = '\r\n'.join(lineas)
    assert not faltan, faltan
    return ''.join(partes)


def main():
    with open(OBJ, encoding='utf-16', newline='') as f:
        s = f.read()
    t = brillos()
    nuevo = poner(s, t)
    if '--revisar' in sys.argv:
        if nuevo != s:
            sys.exit('obj.dat: el efecto de algún objeto no corresponde a lo que rinde; corré tools/brillo_armas.py')
        print(f'{len(t)} objetos con efecto')
        return
    with open(OBJ, 'wb') as f:
        f.write(b'\xff\xfe' + nuevo.encode('utf-16-le'))
    for x in ESCALA:
        print(x)
        for n in range(1, 6):
            print(f'  {n}:', ', '.join(f'{D.OBJ[i]["NAME"]} ({num(D.OBJ[i], "MINELV")})' for i in sorted(t, key=lambda i: rinde(D.OBJ[i])) if t[i][0] == n and tipo(D.OBJ[i]) == x))


if __name__ == '__main__':
    main()
