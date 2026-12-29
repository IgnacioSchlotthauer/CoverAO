"""P-265: los pedidos a PixelLab de las dos ropas que no tenían un cuerpo libre en el juego (ver `ropa_puesta.py`).
Gasta créditos: correr sólo para dibujar otra.

    python3 ropa_puesta_pl.py diseno                     16 personajes, 8 de cada una (10 generaciones)
    python3 ropa_puesta_pl.py caminar NOMBRE DISENO.png  las 4 direcciones y la caminata (1 + 12)
"""
import io, os, sys, zipfile
AQUI = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, AQUI)
from PIL import Image
import cuervo_pl as C

SAL = os.path.join(AQUI, 'pixellab', 'ropa')
VESTIDO = '''Two different outfits.
Rows 1 and 2: the ANCIENT FOREST MANTLE of an old druid: a long heavy mantle of layered moss green and ochre leaves over a brown robe that reaches the feet, wide shoulders made of big overlapping yellow-green leaves, a twisted brown root as belt, earthy muted colors. A robe, not armor.
Rows 3 and 4: the SERPENT SCALE COAT of an assassin: a tight knee-length coat of small overlapping dark olive and bronze snake scales, lighter beige belly scales down the center of the chest, a dark leather belt, brown leather sleeves, dark trousers and high dark boots. Light armor, no metal plates, no cape.'''
QUE = {'manto': 'old druid in a long mantle of layered green leaves with a bald bare head, empty hands',
       'sierpe': 'assassin in a knee-length coat of olive snake scales with a bald bare head, empty hands'}


def main():
    os.makedirs(SAL, exist_ok=True)
    if sys.argv[1] == 'diseno':
        ims = C.con_estilo([C.personaje(b) for b in (56, 344, 261, 287)], C.FIGURA + VESTIDO, 'small 64x64 pixel art RPG character of an old 2D game, soft shading, '
                           'outline of the same color as the clothes but darker, thin realistic body proportions, about 49 pixels tall, muted colors, no background', 21)
        o = Image.new('RGBA', (8 * ims[0].width, -(-len(ims) // 8) * ims[0].height))
        for k, i in enumerate(ims):
            o.paste(i, (k % 8 * i.width, k // 8 * i.height))
        o.save(f'{SAL}/diseno.png')
        print(len(ims), ims[0].size)
        return
    nombre, dis = sys.argv[2:4]
    d = C.req('/create-character-v3', {'description': QUE[nombre], 'n_directions': 4, 'reference_image': C.b64(Image.open(dis).convert('RGBA')),
                                       'view': 'low top-down', 'seed': 1})
    cid = d['character_id']
    C.esperar(d['background_job_id'])
    d = C.req('/characters/animations', {'character_id': cid, 'template_animation_id': 'walking-6-frames', 'mode': 'skeleton-v3',
                                         'directions': ['south', 'east', 'north', 'west'], 'seed': 3})
    for j in d['background_job_ids']:
        C.esperar(j)
    z = zipfile.ZipFile(io.BytesIO(C.req(f'/characters/{cid}/zip', crudo=True)))
    os.makedirs(f'{SAL}/{nombre}', exist_ok=True)
    for n in z.namelist():
        p = n.split('/')
        if n.endswith('.png') and '..' not in p:      # south.png y south_1.png, como en el conjunto del Cuervo
            f = p[-1] if 'rotations' in p else f'{p[-2]}_{int(p[-1][6:-4])}.png'
            open(f'{SAL}/{nombre}/{os.path.basename(f)}', 'wb').write(z.read(n))
    print(sorted(os.listdir(f'{SAL}/{nombre}')))


if __name__ == '__main__':
    main()
