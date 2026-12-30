#!/usr/bin/env python3
"""Los dibujos de las tarjetas del lanzador (C-309): escenas del juego de verdad, `crates/ao-client/assets/lanzador/*.jpg`.

Cada escena es un lugar de un mapa con personajes, armas y hechizos del juego (la orden `escena` de `src/bench.rs`). Hace
falta un cliente de 800x600 corriendo con `COVERAO_DEMO=1` y `COVERAO_DEMO_ORDENES=<archivo>`, con los recursos publicados.

    lanzador.py ARCHIVO_DE_ORDENES CARPETA_TEMPORAL [escena ...]

Una tarjeta nueva: agregar la escena acá, el archivo en `DIBUJOS` (`src/lanzador.rs`) y usarla en `web/novedades.md` con
`### Título <!-- nombre -->`.
"""
import os
import sys
import time

from PIL import Image

DESTINO = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../crates/ao-client/assets/lanzador')
TAM = (560, 220)
# El visor del mundo en la captura de 800x600.
VISOR = (14, 137, 558, 553)

# nombre: (centro x, centro y y ancho del recorte en el visor, segundos de espera, la escena)
ESCENAS = {
    'reliquias': (271, 232, 290, 1.1, '''
mapa 40 70 28
pj 70 28 3 536 1 54 196 0 5,20200,6FB4FF
pj 68 29 2 528 1 61 183 57 5,20200,FFF050
pj 72 29 4 623 1 60 201 0 5,20133,1EE0C8
obj 70 30 17464
'''),
    'flechas': (350, 200, 330, 0.75, '''
mapa 37 30 86
pj 30 86 2 536 1 54 196 0 5,20200,6FB4FF
pj 34 86 4 171 0 0 0 0
pj 36 85 4 148 0 0 0 0
pj 35 87 4 43 0 0 0 0
conjuro 9 1 2
'''),
    'ejercitos': (271, 205, 300, 1.1, '''
mapa 59 45 40
pj 38 33 3 169 1 54 49 50
pj 35 34 3 497 1 58 57 54
pj 41 34 3 322 1 56 53 52
'''),
    'monturas': (271, 165, 330, 1.1, '''
mapa 194 62 43
pj 62 43 3 628 1 61 0 0
pj 59 43 3 624 1 54 0 0
pj 65 43 3 626 1 60 0 0
'''),
    'criaturas': (367, 165, 507, 1.1, '''
mapa 48 45 35
pj 45 35 2 528 1 61 183 57 5,20200,FFF050
pj 48 37 3 357 0 0 0 0
pj 44 37 2 534 1 52 190 0 5,20133,6A4CFF
pj 51 35 4 623 1 60 201 0 5,20133,1EE0C8
pj 52 37 4 536 1 54 196 0 5,20200,6FB4FF
'''),
    'oficios': (320, 215, 280, 1.1, '''
mapa 33 29 34
pj 28 27 2 1 1 0 1 0
pj 32 28 4 1 5 0 1 0
obj 30 27 8616
obj 30 29 8613
obj 34 26 8618
obj 25 28 8618
'''),
    'ciudad': (290, 160, 400, 1.1, '''
mapa 194 51 51
pj 51 51 3 169 1 0 0 0
pj 49 52 2 130 12 0 0 0
pj 53 52 4 536 5 54 0 0
pj 55 50 3 623 9 60 0 0
'''),
    'skins': (271, 140, 400, 1.1, '''
mapa 180 55 79
pj 49 79 3 534 1 52 190 0 5,20133,6A4CFF
pj 46 79 3 528 1 61 187 57 5,20147,E61E1E
pj 52 79 3 623 1 60 201 0 5,20133,1EE0C8
'''),
    'combate': (271, 205, 400, 0.35, '''
mapa 36 31 41
pj 31 41 2 528 1 61 187 57 5,20147,E61E1E
pj 34 41 4 534 1 52 183 57 5,20200,FFF050
pj 28 41 2 623 1 60 201 0 5,20133,1EE0C8
conjuro 25 3 2
'''),
    'taller': (250, 215, 280, 1.1, '''
mapa 34 51 42
pj 51 42 3 1 9 0 1 0
obj 49 42 17399
obj 52 43 600
'''),
}


def orden(archivo, texto):
    with open(archivo, 'w', encoding='utf-8') as f:
        f.write(texto + '\n')
    while os.path.getsize(archivo):
        time.sleep(0.02)


def main():
    ordenes, tmp = sys.argv[1:3]
    for n in sys.argv[3:] or ESCENAS:
        x, y, w, espera, escena = ESCENAS[n]
        txt, png = (os.path.join(os.path.abspath(tmp), n + e) for e in ('.txt', '.png'))
        with open(txt, 'w', encoding='utf-8') as f:
            f.write(escena.strip() + '\n')
        orden(ordenes, f'escena {txt}')
        time.sleep(espera)
        orden(ordenes, f'captura {png}')
        time.sleep(0.4)
        im = Image.open(png).convert('RGB').crop(VISOR)
        h = w * TAM[1] / TAM[0]
        x0, y0 = min(max(x - w / 2, 0), im.width - w), min(max(y - h / 2, 0), im.height - h)
        im = im.crop((int(x0), int(y0), int(x0 + w), int(y0 + h)))
        im = im.resize((im.width * 3, im.height * 3), Image.NEAREST).resize(TAM, Image.LANCZOS)
        im.save(os.path.join(DESTINO, n + '.jpg'), quality=82, optimize=True)


if __name__ == '__main__':
    main()
