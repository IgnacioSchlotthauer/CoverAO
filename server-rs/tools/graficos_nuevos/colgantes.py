"""Los íconos de los colgantes de la tienda (D-551).

    python3 -I colgantes.py pedir     8 variantes de cada uno, a `pixellab/colgantes/iconos.png` (10 generaciones)
    python3 -I colgantes.py           arma el BMP y las líneas de graficos-nuevos.txt
"""
import os, sys
AQUI = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, AQUI)
from PIL import Image
import aoidx as a
import cuervo as C
import rediseno as R
from prueba_pixellab import a_rgb, color_mm

MARCA = '(D-551)'
HOJA = os.path.join(AQUI, 'pixellab', 'colgantes', 'iconos.png')
ARCHIVO = 19850
# (GrhIndex, nombre, casilla de la hoja)
ICONOS = [(15558, 'Colgante del Vampiro', 37), (15559, 'Colgante de la Luna Azul', 15), (15560, 'Colgante de Midas', 21), (15561, 'Colgante del Buscador', 30)]
PEDIDO = '''Set of medieval fantasy RPG inventory icons: magic PENDANTS (necklaces with a big pendant hanging from a short chain loop). One single pendant per icon, front view, big, centered, filling the icon, easy to recognize at a glance, dark outline, high contrast.
Row 1: vampire pendant, silver bat with spread wings holding a big glowing blood red drop shaped ruby, dark silver chain.
Row 2: mana pendant, golden crescent moon hugging a big round glowing blue crystal orb, golden chain.
Row 3: midas pendant, big thick solid gold coin medallion with a crown engraved and a green emerald on top, golden chain.
Row 4: treasure hunter pendant, small open golden key shape crossed with a green four leaf clover jewel, leather cord.'''


def pedir():
    import cuervo_pl as P
    ims = P.con_estilo([R.img(g) for g in (24545, 24481, 24631, 24090)], PEDIDO, 'pixel art RPG inventory icon, 32x32, crisp pixels, dark outline, no text, no background', 551)
    h = Image.new('RGBA', (256, 256))
    for i, x in enumerate(ims[:64]):
        h.paste(x, (i % 8 * 32, i // 8 * 32))
    os.makedirs(os.path.dirname(HOJA), exist_ok=True); h.save(HOJA)


def armar():
    libres = {n for x, y in C.HUECOS for n in range(x, y + 1)}
    hoja = Image.open(HOJA); img = Image.new('RGBA', (32 * len(ICONOS), 32)); lineas = []
    for k, (g, nombre, c) in enumerate(ICONOS):
        im = hoja.crop((c % 8 * 32, c // 8 * 32, c % 8 * 32 + 32, c // 8 * 32 + 32))
        assert g in libres and g not in a.G
        img.alpha_composite(im, (k * 32, 0))
        lineas.append(f'{g}={ARCHIVO},{k * 32},0,32,32,{color_mm(*a_rgb(im))} ; {nombre} (ícono) {MARCA}')
    a_rgb(img)[0].save(os.path.join(C.ED, 'Graficos', f'{ARCHIVO}.bmp'))
    C.reescribir('graficos-nuevos.txt', lineas, MARCA)


if __name__ == '__main__':
    pedir() if sys.argv[1:] == ['pedir'] else armar()
