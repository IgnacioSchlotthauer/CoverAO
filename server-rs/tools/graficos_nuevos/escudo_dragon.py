"""D-507 (P-111): ícono propio del Escudo del Dragón (OBJ736), que compartía el del Caballero.
`python3 -I escudo_dragon.py pedir [semilla ...]` llama a PixelLab (no repite lo que ya está);
`python3 -I escudo_dragon.py armar 2_s12` escribe el BMP y la línea de graficos-nuevos.txt."""
import os, sys
AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
from PIL import Image

SAL = os.path.join(AQUI, 'pixellab', 'rediseno', 'iconos')
DESC = {
    3: 'crimson red kite shield with a thick gold border and a big golden dragon head emblem in the center',
    5: 'big crimson red kite shield that fills the whole image, thick gold border, golden dragon head emblem in the center',
}
GRH, ARCHIVO = 17703, 19777


def pedir(seeds):
    import pl_api as P
    import iconos_unicos as U
    P.iniciar_saldo()
    for d, desc in DESC.items():
        for s in seeds:
            P.generar('/generate-image-bitforge', f'escudo_dragon_{d}_s{s}', 'icono', {
                'description': f'inventory icon of a {desc}, one shield only, front view, medieval fantasy rpg item, pixel art',
                'negative_description': 'white shield, grey, sword, background, text, person, hand, blur, frame, multiple items',
                'image_size': {'width': 32, 'height': 32}, 'no_background': True, 'text_guidance_scale': 8, 'seed': s,
                'outline': 'single color black outline', 'shading': 'medium shading', 'detail': 'medium detail',
                'style_image': P.b64(U.icono(24657)), 'style_strength': 12,
            }, os.path.join(SAL, f'escudo_dragon_{d}_s{s}.png'))
    print('saldo', P.saldo())


def armar(nombre):
    """`nombre` = `2_s12`: escribe el BMP y la línea de graficos-nuevos.txt (la reemplaza si ya está)."""
    import numpy as np
    from rediseno import color_mm
    raiz = os.path.join(AQUI, '..', '..', '..', 'cliente-editado')
    a = np.array(Image.open(os.path.join(SAL, f'escudo_dragon_{nombre}.png')).convert('RGBA'))
    op = a[..., 3] > 127
    rgb = a[..., :3].copy()
    rgb[op & (rgb.sum(axis=2) == 0)] = (1, 1, 1)  # el negro puro es transparente
    rgb[~op] = 0
    Image.fromarray(rgb, 'RGB').save(os.path.join(raiz, 'Graficos', f'{ARCHIVO}.bmp'))
    p = os.path.join(raiz, 'graficos-nuevos.txt')
    ls = [l for l in open(p, encoding='cp1252', newline='').read().split('\r\n') if l and not l.startswith(f'{GRH}=')]
    ls.append(f'{GRH}={ARCHIVO},0,0,32,32,{color_mm(rgb, op)} ; Escudo del Dragón (ícono, PixelLab)')
    open(p, 'w', encoding='cp1252', newline='').write('\r\n'.join(ls) + '\r\n')


if __name__ == '__main__':
    if sys.argv[1] == 'pedir':
        pedir([int(x) for x in sys.argv[2:]] or [11])
    else:
        armar(sys.argv[2])
