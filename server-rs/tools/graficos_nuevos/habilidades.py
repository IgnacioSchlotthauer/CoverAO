"""D-627 (P-292): los 22 íconos de las habilidades de las clases guerreras.
El pergamino de siempre (GrhIndex 26048) con las puntas y el papel del color de la clase, y encima un símbolo de
`ao-client/assets/conjuros.png`, la hoja de los efectos. No gasta PixelLab: es todo recoloreo.
`python3 -I habilidades.py` escribe la tira 20009.bmp y sus líneas en graficos-nuevos.txt (idempotente);
`--muestra F.png` sólo dibuja la tira ampliada en F."""
import colorsys, os, sys
AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI); sys.path.insert(0, os.path.join(AQUI, '..'))
import numpy as np
from PIL import Image

RAIZ = os.path.join(AQUI, '..', '..', '..', 'cliente-editado')
HOJA = os.path.join(AQUI, '..', '..', 'crates', 'ao-client', 'assets', 'conjuros.png')
ARCHIVO, GRH = 20009, 17076
LADO = 16          # el símbolo: más grande tapa las puntas, que son las que dicen la clase

# Los mismos nombres y el mismo orden que SIMBOLOS en ao-client/src/conjuros.rs.
SIMBOLOS = ['cruz', 'corazon', 'ala', 'fuerza', 'flecha_arriba', 'flecha_abajo', 'estrella', 'ojo', 'ojo_tapado', 'pluma', 'craneo',
            'huella', 'escudo', 'cadena', 'hoja', 'destello']

# La cadena de la hoja es azul sobre un disco azul y achicada no se entiende: ésta es la misma idea, dos eslabones que se cortan.
CADENA = [
    '.........#####..',
    '........#cccmm#.',
    '.......#ccmmmmm#',
    '.......#cm##mmo#',
    '........##..#mo#',
    '......r.....#mo#',
    '...r.rr..##mmmo#',
    '....rrr..#mmoo#.',
    '..###.rrr.####..',
    '.#ccm#.rr.......',
    '#ccmm#..r.r.....',
    '#cm##...........',
    '#cm#..##........',
    '#cmm##mm#.......',
    '.#mmmmoo#.......',
    '..#####.........',
]
METAL = {'#': (26, 24, 30), 'c': (226, 232, 240), 'm': (150, 160, 176), 'o': (98, 106, 124), 'r': (255, 206, 84)}

# Color de cada clase: tono y saturación de las puntas, cuánto brillan, y cuánto se tiñe el papel.
CLASES = {
    'todas': (212, 0.18, 0.95, 0.55),       # gris hierro
    'Guerrero': (357, 0.86, 1.05, 0.42),    # rojo
    'Mercenario': (36, 0.78, 0.98, 0.42),   # ocre
    'Gladiador': (22, 0.95, 1.45, 0.45),    # naranja
    'Cazador': (112, 0.75, 1.00, 0.38),     # verde
    'Paladín': (50, 0.80, 1.60, 0.45),      # dorado
    'Asesino': (283, 0.70, 1.15, 0.42),     # violeta
    'Ladrón': (222, 0.80, 0.85, 0.45),      # azul noche
}

# En el orden de los hechizos 156 a 177: nombre, clase, símbolo. Cada una usa el GrhIndex que le toca por su lugar.
QUE = [
    ('Romper cadenas', 'todas', 'cadena'),
    ('Grito de guerra', 'Guerrero', 'fuerza'),
    ('Segundo aliento', 'Guerrero', 'corazon'),
    ('Muro de acero', 'Guerrero', 'escudo'),
    ('Pulso firme', 'Mercenario', 'estrella'),
    ('Vendaje de campaña', 'Mercenario', 'cruz'),
    ('Precio de sangre', 'Mercenario', 'fuerza'),
    ('Sed de arena', 'Gladiador', 'corazon'),
    ('Juego de piernas', 'Gladiador', 'ala'),
    ('Golpe de arena', 'Gladiador', 'ojo_tapado'),
    ('Hierbas del monte', 'Cazador', 'hoja'),
    ('Ojo de halcón', 'Cazador', 'ojo'),
    ('Paso del zorro', 'Cazador', 'huella'),
    ('Voto del cruzado', 'Paladín', 'fuerza'),
    ('Égida de la fe', 'Paladín', 'escudo'),
    ('Plegaria de batalla', 'Paladín', 'cruz'),
    ('Punto débil', 'Asesino', 'craneo'),
    ('Paso de sombra', 'Asesino', 'ojo_tapado'),
    ('Filo hambriento', 'Asesino', 'corazon'),
    ('Ensañarse', 'Ladrón', 'fuerza'),
    ('Escurrirse', 'Ladrón', 'huella'),
    ('Remiendo apurado', 'Ladrón', 'corazon'),
]


def pergamino(clase):
    """El pergamino de Inmovilizar con lo violeta (las puntas) del color de la clase y el papel apenas teñido."""
    import iconos_unicos as U
    tono, sat, luz, papel = CLASES[clase]
    a = np.array(U.icono(26048).convert('RGBA')).copy()
    for y in range(32):
        for x in range(32):
            if not a[y, x, 3]:
                continue
            h, s, v = colorsys.rgb_to_hsv(*(a[y, x, :3] / 255.0).tolist())
            if s > 0.15 and 0.55 < h < 0.95:
                c = colorsys.hsv_to_rgb(tono / 360, min(1, sat * (0.55 + 0.6 * s)), min(1, v * luz))
            else:
                del_papel, teñido = colorsys.hsv_to_rgb(h, s, v), colorsys.hsv_to_rgb(tono / 360, sat * 0.6, v)
                c = [p * (1 - papel) + t * papel for p, t in zip(del_papel, teñido)]
            a[y, x, :3] = [round(k * 255) for k in c]
    return a


def sin_motas(im):
    """Sólo la mancha más grande: las chispitas sueltas de la hoja, achicadas, son basura."""
    a = np.array(im)
    op, visto, mejor = a[..., 3] > 60, set(), []
    for y, x in zip(*np.nonzero(op)):
        if (y, x) in visto:
            continue
        visto.add((y, x))
        pila, mancha = [(y, x)], []
        while pila:
            j, i = pila.pop()
            mancha.append((j, i))
            for v in ((j - 1, i), (j + 1, i), (j, i - 1), (j, i + 1)):
                if 0 <= v[0] < op.shape[0] and 0 <= v[1] < op.shape[1] and op[v] and v not in visto:
                    visto.add(v)
                    pila.append(v)
        mejor = max(mejor, mancha, key=len)
    queda = np.zeros(op.shape, bool)
    queda[tuple(np.array(mejor).T)] = True
    a[~queda] = 0
    return Image.fromarray(a, 'RGBA')


def simbolo(nombre):
    """El símbolo de la hoja de los conjuros, achicado a LADO."""
    if nombre == 'cadena':
        return Image.fromarray(np.array([[(*METAL[c], 255) if c in METAL else (0, 0, 0, 0) for c in f] for f in CADENA], np.uint8), 'RGBA')
    k = SIMBOLOS.index(nombre)
    hoja = Image.open(HOJA).convert('RGBA')
    im = sin_motas(hoja.crop((k % 8 * 32, 256 + k // 8 * 32, k % 8 * 32 + 32, 288 + k // 8 * 32)))
    im = im.crop(im.getbbox())
    e = LADO / max(im.size)
    return im.resize((max(1, round(im.width * e)), max(1, round(im.height * e))), Image.LANCZOS)


def icono(clase, nombre):
    """El pergamino de la clase con el símbolo en el medio, y un borde oscuro para que se despegue del papel."""
    a = pergamino(clase)
    s = np.array(simbolo(nombre))
    op = s[..., 3] > 110
    alto, ancho = op.shape
    x0, y0 = 16 - ancho // 2, 16 - alto // 2
    for y in range(alto):
        for x in range(ancho):
            if op[y, x]:
                for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1)):
                    if 0 <= y + dy < alto and 0 <= x + dx < ancho and op[y + dy, x + dx]:
                        continue
                    a[y0 + y + dy, x0 + x + dx] = (26, 18, 16, 255)
    a[y0:y0 + alto, x0:x0 + ancho][op, :3] = s[op, :3]
    a[y0:y0 + alto, x0:x0 + ancho][op, 3] = 255
    return a


def tira():
    a = np.concatenate([icono(c, s) for _, c, s in QUE], axis=1)
    op = a[..., 3] > 127
    rgb = a[..., :3].copy()
    rgb[op & (rgb.sum(axis=2) == 0)] = (1, 1, 1)  # el negro puro es transparente
    rgb[~op] = 0
    return rgb, op


def muestra(f, rgb, op):
    """Los 22 en su tamaño y ampliados, sobre el gris de las ranuras."""
    fondo = np.where(op[..., None], rgb, np.uint8(38)).astype(np.uint8)
    im = Image.new('RGB', (8 * 134, 3 * 134 + 40), (70, 70, 70))
    im.paste(Image.fromarray(fondo), (4, 4))
    for k in range(len(QUE)):
        c = Image.fromarray(fondo[:, k * 32:k * 32 + 32]).resize((128, 128), Image.NEAREST)
        im.paste(c, (k % 8 * 134 + 3, k // 8 * 134 + 43))
    im.save(f)


def main():
    from rediseno import color_mm
    rgb, op = tira()
    if '--muestra' in sys.argv:
        muestra(sys.argv[sys.argv.index('--muestra') + 1], rgb, op)
        return
    Image.fromarray(rgb, 'RGB').save(os.path.join(RAIZ, 'Graficos', f'{ARCHIVO}.bmp'))
    p = os.path.join(RAIZ, 'graficos-nuevos.txt')
    texto = open(p, encoding='cp1252', newline='').read()
    ls = [l for l in texto.split('\r\n') if l]
    ls = [l for l in ls if f'={ARCHIVO},' not in l.split(' ;')[0]]
    for k, (nombre, clase, _) in enumerate(QUE):
        c = np.s_[:, k * 32:k * 32 + 32]
        ls.append(f'{GRH + k}={ARCHIVO},{k * 32},0,32,32,{color_mm(rgb[c], op[c])} ; {nombre} (D-627)')
    open(p, 'w', encoding='cp1252', newline='').write('\r\n'.join(ls) + '\r\n')


if __name__ == '__main__':
    main()
