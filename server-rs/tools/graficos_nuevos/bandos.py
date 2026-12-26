"""D-521: los emblemas de la guerra de bandos del battle: el sol del Alba y la luna del Ocaso.
`python3 -I bandos.py pedir [semilla ...]` llama a PixelLab (no repite lo que ya está);
`python3 -I bandos.py armar <semilla alba> <semilla ocaso>` escribe los BMP, con los chicos que van al
lado del nombre, y las líneas de graficos-nuevos.txt."""
import os, sys
AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
from PIL import Image

SAL = os.path.join(AQUI, 'pixellab', 'bandos')
DESC = {
    'alba': 'golden rising sun with pointed rays, on a round heraldic shield with polished gold rim, warm amber and cream colors',
    'ocaso': 'silver crescent moon with one small star, on a round heraldic shield with dark iron rim, deep violet and indigo colors',
}
# GRH y archivo del grande (64x64) y del chico (11x11).
GRH = {'alba': (17729, 19803, 17731, 19805), 'ocaso': (17730, 19804, 17732, 19806)}
NOMBRE = {'alba': 'Alba', 'ocaso': 'Ocaso'}
CHICO = {
    'alba': ['.....o.....', '.o...a...o.', '..o.ooo.o..', '...oaaao...', '..oawwaao..', 'oaoawwaaoao',
             '..oaaaaao..', '...oaaao...', '..o.ooo.o..', '.o...a...o.', '.....o.....'],
    'ocaso': ['...oooo....', '..olll.....', '.ollv......', 'olllv......', 'ollv...o...', 'ollv..olo..',
              'ollv...o...', 'olllv......', '.ollvv..oo.', '..olllllo..', '...oooo....'],
}
COLOR = {'alba': {'o': (150, 84, 10), 'a': (255, 190, 50), 'w': (255, 244, 190)},
         'ocaso': {'o': (92, 52, 170), 'l': (214, 190, 255), 'v': (156, 116, 232)}}


def pedir(seeds):
    import pl_api as P
    P.iniciar_saldo()
    os.makedirs(SAL, exist_ok=True)
    for d, desc in DESC.items():
        for s in seeds:
            P.generar('/generate-image-pixflux', f'bando_{d}_s{s}', 'icono', {
                'description': f'emblem of a {desc}, centered, front view, medieval fantasy rpg, pixel art',
                'negative_description': 'text, letters, person, face, hand, blur, frame, multiple items, background',
                'image_size': {'width': 64, 'height': 64}, 'no_background': True, 'text_guidance_scale': 8, 'seed': s,
                'outline': 'single color black outline', 'shading': 'medium shading', 'detail': 'medium detail',
            }, os.path.join(SAL, f'{d}_s{s}.png'))
    print('saldo', P.saldo())


def guardar(im, grh, archivo, que):
    from rediseno import color_mm
    import numpy as np
    raiz = os.path.join(AQUI, '..', '..', '..', 'cliente-editado')
    a = np.array(im.convert('RGBA'))
    op = a[..., 3] > 127
    rgb = a[..., :3].copy()
    rgb[op & (rgb.sum(axis=2) == 0)] = (1, 1, 1)  # el negro puro es transparente
    rgb[~op] = 0
    Image.fromarray(rgb, 'RGB').save(os.path.join(raiz, 'Graficos', f'{archivo}.bmp'))
    p = os.path.join(raiz, 'graficos-nuevos.txt')
    ls = [l for l in open(p, encoding='cp1252', newline='').read().split('\r\n') if l and not l.startswith(f'{grh}=')]
    ls.append(f'{grh}={archivo},0,0,{im.width},{im.height},{color_mm(rgb, op)} ; {que} (D-521)')
    open(p, 'w', encoding='cp1252', newline='').write('\r\n'.join(ls) + '\r\n')


def armar(semillas):
    for d, s in semillas.items():
        g, f, gc, fc = GRH[d]
        guardar(Image.open(os.path.join(SAL, f'{d}_s{s}.png')), g, f, f'Emblema del {NOMBRE[d]}')
        im = Image.new('RGBA', (11, 11))
        for y, l in enumerate(CHICO[d]):
            for x, c in enumerate(l):
                if c != '.':
                    im.putpixel((x, y), COLOR[d][c] + (255,))
        guardar(im, gc, fc, f'Emblema chico del {NOMBRE[d]}')


if __name__ == '__main__':
    if sys.argv[1] == 'pedir':
        pedir([int(x) for x in sys.argv[2:]] or [11])
    else:
        armar({'alba': sys.argv[2], 'ocaso': sys.argv[3]})
