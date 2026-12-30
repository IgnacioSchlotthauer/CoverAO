"""P-315 (D-638): más skins para cada arma, cada una con su dibujo y su efecto de fondo.

    python3 variantes_armas.py                    escribe cliente-editado/aspectos-armas2.txt, sus imágenes y los productos de Dat/Tienda.dat
    python3 variantes_armas.py --revisar          mira que esté todo como lo deja este programa
    python3 variantes_armas.py ver salida.png 0 48   las del 0 al 47 en la mano
    python3 tintes.py                             después: qué parte de cada una cambia de color

La lista está en `variantes.json` y los dibujos los pide `variantes_pl.py`; el elegido de los cuatro, en `variantes_elegidas.json`.
No llama a PixelLab. Corre después de `aspectos_armas.py`, `aspectos_ropa.py` y `monturas.py`: cada uno corta `Tienda.dat` donde empieza lo suyo.
"""
import json
import os
import re
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
from PIL import Image

import aoidx as a
import aspectos_armas as W
import faccion as F
import variantes_pl as P

GRH0, ARCH0, ARMA0, PROD0 = 70001, 70000, 1201, 400
LISTA = 'aspectos-armas2.txt'
INICIO = '; Más skins para cada arma (P-315, D-638). Las escribe tools/graficos_nuevos/variantes_armas.py.'
# {lugar en la lista: cuál de los cuatro, o [hoja, cuál de los 64]}. Si no está, el primero.
ELEGIDAS = {int(k): v for k, v in json.load(open(os.path.join(AQUI, 'variantes_elegidas.json'))).items()}
OTRAS = {k: (h, i) for h, ks in P.OTRAS.items() for i, k in enumerate(ks)}
PRECIO = {1: 200, 2: 300, 3: 400}


def sin_chispas(im):
    """Saca las chispas sueltas (5 píxeles o menos): en la mano serían manchas quietas, y el efecto de fondo ya lo mueve el cliente."""
    a_ = im.getchannel('A').load(); falta = {(x, y) for x in range(im.width) for y in range(im.height) if a_[x, y]}
    while falta:
        parte, borde = set(), [falta.pop()]
        while borde:
            x, y = borde.pop(); parte.add((x, y)); cerca = {(x + i, y + j) for i in (-1, 0, 1) for j in (-1, 0, 1)} & falta; falta -= cerca; borde += cerca
        for q in parte if len(parte) <= 5 else ():
            im.putpixel(q, (0, 0, 0, 0))
    return im


def icono(k):
    h, i = OTRAS.get(k) or (k // P.POR_HOJA, k % P.POR_HOJA); e = ELEGIDAS.get(k, 0); h, n = e if isinstance(e, list) else (h, i * 4 + e)
    return sin_chispas(F.limpiar(P.hoja(h).crop((n % 8 * 32, n // 8 * 32, n % 8 * 32 + 32, n // 8 * 32 + 32))))


def en_mano(k, ico=None):
    return W.en_mano(P.LISTA[k]['tipo'], ico or icono(k), 'Ballesta' in P.LISTA[k]['nombre'])


def ver(salida, de, hasta, z=2):
    fr, _ = a.body_frames(1); W_, H, COLS = 46, 60, 3; ks = range(de, min(hasta, len(P.LISTA))); filas = -(-len(ks) // COLS)
    w = Image.new('RGB', ((W_ * 6 * z + 76) * COLS, H * filas * z), (90, 110, 80))
    for n, k in enumerate(ks):
        q = en_mano(k); x0, y0 = n % COLS * (W_ * 6 * z + 76), n // COLS * H * z; i = icono(k).resize((64, 64), 0); w.paste(i, (x0, y0 + 20), i)
        for m, (d, j) in enumerate(((2, 0), (2, 2), (1, 0), (1, 2), (3, 0), (0, 0))):
            im = Image.new('RGBA', (W_, H)); b = fr[d][j]; p = q[d][min(j, len(q[d]) - 1)]
            capas = [(b, (W_ - b.width) // 2, H - 4 - b.height), (p, (W_ - p.width) // 2, H - 4 - p.height)]
            for g, x, y in capas if d != 0 else capas[::-1]:
                im.alpha_composite(g, (max(0, x), max(0, y)))
            im = im.resize((W_ * z, H * z), 0); w.paste(im, (x0 + 66 + m * W_ * z, y0), im)
    w.save(salida)


def armar():
    """El texto de la lista, {número: imagen} y el texto de los productos."""
    obj = W.objetos(); g = iter(range(GRH0, 200000)); ar = iter(range(ARCH0, 200000)); lineas, armas, imagenes, out = [], [], {}, [INICIO]
    n_ic = next(ar); hoja = Image.new('RGBA', (512, 32 * -(-len(P.LISTA) // 16))); imagenes[n_ic] = hoja
    for k, x in enumerate(P.LISTA):
        assert all(o in obj for o in x['objetos']), x['nombre']
        i, j = k % 16 * 32, k // 16 * 32; hoja.alpha_composite(icono(k), (i, j)); ic = next(g); lineas.append(f'{ic}={n_ic},{i},{j},32,32,0 ; {x["nombre"]} (ícono)')
        l, dirs, img = W.cuadros(en_mano(k), x['nombre'], g); n = next(ar); imagenes[n] = img; lineas += [y.replace('=@,', f'={n},') for y in l]
        nv = W.nivel(min(obj[o][1] for o in x['objetos'])); num = ARMA0 + k
        armas += [f'arma {num}=' + ','.join(map(str, dirs)) + f' ; {x["nombre"]}', f'brillo {num}={nv},{x["color"]},{x["efecto"]} ; {x["nombre"]}']
        out += [f'[PRODUCTO{PROD0 + k}]', f'Nombre={x["nombre"]}', 'Tipo=Arma', f'Precio={PRECIO[nv]}', f'Icono={ic}', f'Arma={num}',
                'Objetos=' + ','.join(map(str, x['objetos'])), f'Descripcion={x["texto"]}', '']
    cab = ['; Más skins para cada arma, con su efecto de fondo (D-638): las escribe server-rs/tools/graficos_nuevos/variantes_armas.py. No se editan a mano.',
           '; Qué quiere decir cada renglón está en server-rs/crates/ao-recursos/src/aspectos.rs.']
    return '\r\n'.join(cab + lineas + armas) + '\r\n', imagenes, '\n'.join(out).rstrip('\n') + '\n'


def main():
    revisar = sys.argv[1:] == ['--revisar']; lista, imagenes, productos = armar(); p = os.path.join(W.DATOS, 'Tienda.dat'); q = f'{W.ED}/{LISTA}'
    hay = open(p, encoding='cp1252', newline='').read(); s = hay.split(INICIO)[0].rstrip('\n') + '\n'
    assert W.ultimo(s) < PROD0; assert PROD0 + len(P.LISTA) <= W.A_MANO, 'hay que mover los escritos a mano'; s += '\n' + productos
    s = re.sub(r'(?m)^NumProductos=\d+', f'NumProductos={W.ultimo(s, True)}', s)
    if revisar:
        mal = [n for n, im in imagenes.items() if not os.path.exists(f'{W.ED}/Graficos/{n}.bmp')]
        if hay != s or mal or not os.path.exists(q) or open(q, encoding='cp1252', newline='').read() != lista:
            sys.exit(f'Las skins de variantes.json no están al día: correr variantes_armas.py. Imágenes que faltan: {mal[:5]}')
        return print(len(P.LISTA), 'skins más, al día')
    for f in os.listdir(f'{W.ED}/Graficos'):
        if re.fullmatch(r'7\d{4}\.bmp', f):
            os.remove(f'{W.ED}/Graficos/{f}')
    for n, im in imagenes.items():
        W.guardar(im, n)
    open(q, 'w', encoding='cp1252', newline='').write(lista); open(p, 'w', encoding='cp1252', newline='').write(s)
    print(len(P.LISTA), 'skins;', lista.count('\r\n'), 'renglones; productos hasta', PROD0 + len(P.LISTA) - 1)


if __name__ == '__main__':
    ver(sys.argv[2], int(sys.argv[3]), int(sys.argv[4])) if sys.argv[1:2] == ['ver'] else main()
