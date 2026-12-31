"""P-265 y P-314: los pedidos a PixelLab de las cuatro ropas que no tenían un cuerpo libre en el juego (ver `ropa_puesta.py`).
Gasta créditos: correr sólo para dibujar otra.

    python3 ropa_puesta_pl.py diseno                     16 personajes, 8 de cada una (10 generaciones); `diseno2`, las dos últimas
    python3 ropa_puesta_pl.py caminar NOMBRE DISENO.png  las 4 direcciones y la caminata (1 + 12)
"""
import os, sys
AQUI = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, AQUI)
from PIL import Image
import aspectos_ropa_pl as P
import cuervo_pl as C

SAL = P.SAL = os.path.join(AQUI, 'pixellab', 'ropa')
VESTIDO = '''Two different outfits.
Rows 1 and 2: the ANCIENT FOREST MANTLE of an old druid: a long heavy mantle of layered moss green and ochre leaves over a brown robe that reaches the feet, wide shoulders made of big overlapping yellow-green leaves, a twisted brown root as belt, earthy muted colors. A robe, not armor.
Rows 3 and 4: the SERPENT SCALE COAT of an assassin: a tight knee-length coat of small overlapping dark olive and bronze snake scales, lighter beige belly scales down the center of the chest, a dark leather belt, brown leather sleeves, dark trousers and high dark boots. Light armor, no metal plates, no cape.'''
VESTIDO2 = '''Two different outfits.
Rows 1 and 2: the ARCHMAGE TUNIC: a long dark indigo robe that reaches the feet, wide sleeves, a plain grey fur collar, a vertical band of small faded golden runes down the front, a dark leather belt with a small book. Sober, muted colors, no glow, no cape.
Rows 3 and 4: the BASILISK LEATHER ARMOR of a thief: a fitted sleeveless jacket of dark teal green reptile leather with a few big rough scales on the shoulders, brown leather straps crossing the chest, bracers, dark brown trousers and high boots. Soft light leather, no metal plates, no cape.'''
QUE = {'archimago': 'old archmage in a long dark indigo robe with a grey fur collar, with a bald bare head, empty hands',
       'basilisco': 'thief in a teal green reptile leather jacket and brown trousers, with a bald bare head, empty hands',
       'manto': 'old druid in a long mantle of layered green leaves with a bald bare head, empty hands',
       'sierpe': 'assassin in a knee-length coat of olive snake scales with a bald bare head, empty hands'}


def main():
    os.makedirs(SAL, exist_ok=True)
    if sys.argv[1] in ('diseno', 'diseno2'):
        ims = C.con_estilo([C.personaje(b) for b in (56, 344, 261, 287)], C.FIGURA + (VESTIDO if sys.argv[1] == 'diseno' else VESTIDO2), 'small 64x64 pixel art RPG character of an old 2D game, soft shading, '
                           'outline of the same color as the clothes but darker, thin realistic body proportions, about 49 pixels tall, muted colors, no background', 21)
        o = Image.new('RGBA', (8 * ims[0].width, -(-len(ims) // 8) * ims[0].height))
        for k, i in enumerate(ims):
            o.paste(i, (k % 8 * i.width, k // 8 * i.height))
        o.save(f'{SAL}/{sys.argv[1]}.png')
        print(len(ims), ims[0].size)
        return
    nombre, dis = sys.argv[2:4]
    d = C.req('/create-character-v3', {'description': QUE[nombre], 'n_directions': 4, 'reference_image': C.b64(Image.open(dis).convert('RGBA')),
                                       'view': 'low top-down', 'seed': 1})
    cid = d['character_id']
    C.esperar(d['background_job_id'])
    # A veces entrega una dirección sin caminar (y no la cobra): se piden de nuevo las que faltan.
    for _ in range(4):
        faltan = [q for q in P.DIRS if q not in P.bajar(cid, f'{SAL}/{nombre}')]
        if not faltan:
            break
        d = C.req('/characters/animations', {'character_id': cid, 'template_animation_id': 'walking-6-frames', 'mode': 'skeleton-v3', 'directions': faltan, 'seed': 3})
        for j in d['background_job_ids']:
            C.esperar(j)
    print(sorted(os.listdir(f'{SAL}/{nombre}')))


if __name__ == '__main__':
    main()
