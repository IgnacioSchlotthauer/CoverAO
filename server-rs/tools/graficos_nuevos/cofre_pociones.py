"""D-641 (P-317): ícono propio del Cofre de Pociones (OBJ2089).
`python3 -I cofre_pociones.py pedir [semilla ...]` llama a PixelLab (no repite lo que ya está);
`python3 -I cofre_pociones.py armar 2_s1` escribe el BMP y la línea de graficos-nuevos.txt: la caja es la de
PixelLab y las pociones que asoman, las del juego achicadas, para que se reconozcan."""
import os, sys
AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
from PIL import Image

SAL = os.path.join(AQUI, 'pixellab', 'rediseno', 'iconos')
DESC = {
    1: 'small old wooden treasure chest with iron bands, lid open, full of red and blue glass potion bottles with corks',
    2: 'small brown wooden crate chest with rusty iron corners, open lid, one red potion flask and one blue potion flask sticking out',
}
GRH, ARCHIVO = 17499, 20011  # un hueco de graficos.ind


def pedir(seeds):
    import pl_api as P
    import iconos_unicos as U
    P.iniciar_saldo()
    for d, desc in DESC.items():
        for s in seeds:
            P.generar('/generate-image-bitforge', f'cofre_pociones_{d}_s{s}', 'icono', {
                'description': f'inventory icon of a {desc}, medieval fantasy rpg item, dark realistic pixel art',
                'negative_description': 'background, text, person, hand, blur, frame, gold coins, cute, cartoon',
                'image_size': {'width': 32, 'height': 32}, 'no_background': True, 'text_guidance_scale': 8, 'seed': s,
                'outline': 'single color black outline', 'shading': 'medium shading', 'detail': 'highly detailed',
                'style_image': P.b64(U.icono(866)), 'style_strength': 30,
            }, os.path.join(SAL, f'cofre_pociones_{d}_s{s}.png'))
    print('saldo', P.saldo())


def dibujo(nombre):
    import iconos_unicos as U
    caja = Image.open(os.path.join(SAL, f'cofre_pociones_{nombre}.png')).convert('RGBA')
    borde = next(y for y in range(32) if sum(caja.getpixel((x, y))[3] > 127 for x in range(32)) >= 24)  # donde empieza la caja
    q = Image.new('RGBA', (32, 32))
    for grh, x, alto in ((543, 10, 13), (541, 2, 17), (542, 15, 17)):  # verde, azul y roja
        i = U.icono(grh); i = i.crop(i.getbbox()); i = i.resize((max(1, round(i.width * alto / i.height)), alto), Image.LANCZOS)
        q.alpha_composite(i, (x, borde + 7 - alto))
    q.alpha_composite(caja.crop((0, borde + 2, 32, 32)), (0, borde + 6))
    return q


def armar(nombre):
    from rediseno import color_mm
    import numpy as np
    raiz = os.path.join(AQUI, '..', '..', '..', 'cliente-editado')
    a = np.array(dibujo(nombre))
    op = a[..., 3] > 127
    rgb = a[..., :3].copy()
    rgb[op & (rgb.sum(axis=2) == 0)] = (1, 1, 1)  # el negro puro es transparente
    rgb[~op] = 0
    Image.fromarray(rgb, 'RGB').save(os.path.join(raiz, 'Graficos', f'{ARCHIVO}.bmp'))
    p = os.path.join(raiz, 'graficos-nuevos.txt')
    ls = [l for l in open(p, encoding='cp1252').read().split('\n') if l and not (l.startswith(f'{GRH}=') and 'D-641' in l)]
    assert not [l for l in ls if l.startswith(f'{GRH}=')], 'ese número ya es de otro gráfico'
    ls.append(f'{GRH}={ARCHIVO},0,0,32,32,{color_mm(rgb, op)} ; Cofre de Pociones (D-641)')
    open(p, 'w', encoding='cp1252', newline='').write('\n'.join(ls) + '\n')


if __name__ == '__main__':
    if sys.argv[1] == 'pedir':
        pedir([int(x) for x in sys.argv[2:]] or [1])
    else:
        armar(sys.argv[2])
