"""P-257 (C-286): los dibujos de los efectos de los hechizos, pedidos a PixelLab. Los arma `conjuros.py`.

    python3 conjuros_pl.py [vuelan simbolos circulos]

Cada hoja cuesta 10 generaciones. Se muestran cuadros de efectos del juego para que salgan con su mismo aire: luz sobre negro, sin contorno.
"""
import os
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
from PIL import Image

import aoidx as a
from cuervo_pl import con_estilo

SAL = os.path.join(AQUI, 'pixellab', 'conjuros')
# Lo que vuela del que lanza al objetivo: 16, con cuatro dibujos de cada uno. Todos hacia la derecha.
VUELAN = [('fuego', 'ball of orange fire with a long flame tail'), ('hielo', 'sharp light blue ice shard with frost trail'),
          ('rayo', 'crackling electric blue white energy ball with small lightning arcs'), ('calavera', 'flying ghostly violet skull with smoky tail'),
          ('hueso', 'sharp white bone dart with faint trail'), ('espina', 'sharp green and brown thorn spear with small leaves'),
          ('lanza', 'spear of golden holy light, bright white core'), ('nota', 'glowing golden pink musical note with a wavy trail'),
          ('viento', 'crescent blade of pale green white wind'), ('roca', 'brown rock boulder with small stones and dust behind'),
          ('agua', 'ball of blue water with splashing drops tail'), ('veneno', 'bubbling toxic green slime glob with drops'),
          ('avispas', 'small swarm of yellow and black wasps'), ('vacio', 'black hole orb with a dark purple glowing ring'),
          ('arcano', 'arcane violet magic missile, bright star head and sparkling tail'), ('daga', 'translucent dark violet spectral dagger with shadow trail')]
# Lo que sube alrededor del personaje: 16, con cuatro dibujos de cada uno.
SIMBOLOS = [('cruz', 'glowing white and green healing cross'), ('corazon', 'glowing red heart'), ('ala', 'small golden winged boot'),
            ('fuerza', 'glowing orange clenched fist'), ('flecha_arriba', 'glowing green arrow pointing up'),
            ('flecha_abajo', 'glowing red arrow pointing down'), ('estrella', 'yellow dizzy star with a small swirl'),
            ('ojo', 'glowing blue mystic eye, open'), ('ojo_tapado', 'dark violet closed eye with a black tear'), ('pluma', 'glowing white angel feather'),
            ('calavera', 'small green ghost skull'), ('huella', 'glowing green animal paw print'), ('escudo', 'glowing blue magic shield'),
            ('cadena', 'glowing blue broken chain links'), ('hoja', 'glowing green leaf'), ('destello', 'golden four pointed sparkle')]
# Lo que se dibuja en el piso: ocho, con dos dibujos de cada uno.
CIRCULOS = [('arcano', 'arcane blue violet circle, runes and a star inside'), ('sagrado', 'holy golden circle, a cross and sun rays inside'),
            ('natural', 'green nature circle made of vines and leaves'), ('sombrio', 'dark purple shadow circle with a skull inside'),
            ('fuego', 'burning orange fire circle with flame runes'), ('hielo', 'light blue ice circle, snowflake inside'),
            ('demonio', 'red demonic pentagram circle'), ('agua', 'blue water ripples circle')]
ESTILO = 'glowing magic spell effect sprites of an old school 2D RPG, bright core, soft edges fading out, no outline, no background'


def refs(lado):
    """Cuadros de efectos del cliente, centrados en `lado`."""
    r = []
    for fx, k in ((7, 3), (10, 6), (17, 5), (32, 6)):
        n = a.i16(open(a.CLI + '/Init/fxs.ind', 'rb').read(), 265 + 6 * (fx - 1)); i = a.frame_img(a.grh_frames(n)[k]); i = i.crop(i.getbbox())
        s = min(1, lado / max(i.size)); i = i.resize((max(1, int(i.width * s)), max(1, int(i.height * s))), Image.LANCZOS)
        im = Image.new('RGBA', (lado, lado)); im.alpha_composite(i, ((lado - i.width) // 2, (lado - i.height) // 2)); r.append(im)
    return r


PEDIDOS = {
    'vuelan': (32, 'Magic projectiles for a fantasy RPG, one per icon, each one flying horizontally to the right: head on the right side, trail to the left. '
               '8 icons per row, 4 icons of the same projectile side by side.\n', VUELAN, 2, 31),
    'simbolos': (32, 'Small glowing magic symbols for spell effects, one single centered symbol per icon, simple and readable. 8 icons per row, 4 icons of the '
                 'same symbol side by side.\n', SIMBOLOS, 2, 32),
    'circulos': (64, 'Magic circles drawn on the ground for spell effects, seen exactly from above, perfectly round, filling the whole icon, thin glowing lines, '
                 'empty transparent spaces between the lines. 4 icons per row, 2 icons of the same circle side by side.\n', CIRCULOS, 2, 33),
}


def main():
    os.makedirs(SAL, exist_ok=True)
    for que in sys.argv[1:] or PEDIDOS:
        lado, cab, lista, por_fila, semilla = PEDIDOS[que]
        d = cab + '\n'.join(f'Row {k // por_fila + 1} {("left", "right")[k % por_fila]}: {x}.' for k, (_, x) in enumerate(lista))
        assert len(d) <= 2000, len(d)
        ims = con_estilo(refs(lado), d, ESTILO, semilla); cols = 8 if lado == 32 else 4
        h = Image.new('RGBA', (cols * lado, -(-len(ims) // cols) * lado))
        for k, i in enumerate(ims):
            h.paste(i.convert('RGBA'), (k % cols * lado, k // cols * lado))
        h.save(f'{SAL}/{que}.png'); print(que, len(ims), flush=True)


if __name__ == '__main__':
    main()
