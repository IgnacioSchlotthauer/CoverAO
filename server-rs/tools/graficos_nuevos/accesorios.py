"""D-509 (P-116, P-117): íconos de los anillos, colgantes y orbes de nivel 35 a 55 (OBJ1997–2011).
`python3 -I accesorios.py pedir [semilla ...]` llama a PixelLab (no repite lo que ya está);
`python3 -I accesorios.py muestra` arma una hoja con todas las variantes;
`python3 -I accesorios.py armar` escribe los BMP y las líneas de graficos-nuevos.txt."""
import os, sys
from concurrent.futures import ThreadPoolExecutor
AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
from PIL import Image

SAL = os.path.join(AQUI, 'pixellab', 'rediseno', 'iconos')
GRH0, ARCHIVO0 = 17704, 19778
ANILLO, COLGANTE, ORBE = 'anillo', 'colgante', 'orbe'
# clave: (nombre del objeto, tipo, descripción, semilla elegida)
LISTA = {
    'invisibilidad': ('Anillo de Invisibilidad', ANILLO, 'one silver ring with a round pale violet glowing gem, front view', 31),
    'oso': ('Colgante del Oso', COLGANTE, 'one brown bear claw pendant on a leather cord necklace', 31),
    'zafiro': ('Pendiente de Zafiro', COLGANTE, 'one bright blue sapphire teardrop pendant on a silver chain necklace', 31),
    'granito': ('Anillo de Granito', ANILLO, 'one thick ring made of rough grey granite rock with a square grey stone, front view', 31),
    'furia': ('Anillo de la Furia', ANILLO, 'one dark iron ring with a big red ruby and small spikes, front view', 31),
    'brasas': ('Orbe de Brasas', ORBE, 'one round glass orb with orange fire embers inside, held by a black metal claw base', 31),
    'guarda': ('Amuleto de la Guarda Arcana', COLGANTE, 'one round golden medallion with a blue eye in the center, on a gold chain necklace', 31),
    'coloso': ('Colgante del Coloso', COLGANTE, 'one heavy bronze medallion with a fist emblem, on a thick dark chain necklace', 31),
    'lunar': ('Pendiente Lunar', COLGANTE, 'one big silver crescent moon amulet with a small cyan gem, short silver chain', 35),
    'escamas': ('Anillo de Escamas', ANILLO, 'one ring made of green dragon scales with an amber gem, front view', 31),
    'verdugo': ('Sello del Verdugo', ANILLO, 'one heavy golden ring with a white skull on top, front view', 32),
    'vacio': ('Orbe del Vacío', ORBE, 'one round orb, dark purple and black swirling void inside, bright violet core', 31),
    'titan': ('Corazón de Titán', ORBE, 'one dark red crystal heart wrapped in stone and iron bands', 31),
    'abismo': ('Lágrima del Abismo', COLGANTE, 'one dark teal teardrop crystal pendant glowing, on a black chain necklace', 31),
    'archimago': ('Amuleto del Archimago', COLGANTE, 'one golden star amulet with a big purple gem in the center, on a gold chain necklace', 31),
}


def pedir(seeds):
    import pl_api as P
    P.iniciar_saldo()

    def uno(t):
        k, s = t
        _, _, desc, _ = LISTA[k]
        # Sin imagen de estilo: con ella todos salían del color del ícono de muestra.
        P.generar('/generate-image-pixflux', f'acc_{k}_s{s}', 'icono', {
            'description': f'{desc}, single inventory icon, centered, fills the image, dark fantasy rpg, muted colors',
            'negative_description': 'background, text, person, hand, finger, blur, frame, border, several items',
            'image_size': {'width': 32, 'height': 32}, 'no_background': True, 'text_guidance_scale': 10, 'seed': s,
            'outline': 'single color black outline', 'shading': 'medium shading', 'detail': 'low detail',
        }, os.path.join(SAL, f'acc_{k}_s{s}.png'))
    with ThreadPoolExecutor(3) as ex:
        list(ex.map(uno, [(k, s) for s in seeds for k in LISTA]))
    print('saldo', P.saldo())


def muestra(sal):
    import glob
    from PIL import ImageDraw
    filas = [(k, sorted(glob.glob(os.path.join(SAL, f'acc_{k}_s*.png')))) for k in LISTA]
    n = max(len(f) for _, f in filas)
    W = Image.new('RGB', (2 * (110 + n * 100), 8 * 100), (40, 34, 28)); d = ImageDraw.Draw(W)
    for i, (k, fs) in enumerate(filas):
        x0, y = (i // 8) * (110 + n * 100), (i % 8) * 100
        d.text((x0 + 4, y + 40), k, fill=(255, 255, 255))
        for j, f in enumerate(fs):
            im = Image.open(f).convert('RGBA').resize((96, 96), Image.NEAREST)
            W.paste(im, (x0 + 100 + j * 100, y), im)
            d.text((x0 + 102 + j * 100, y + 86), f.split('_s')[-1][:-4], fill=(255, 255, 0))
    W.save(sal)


def armar():
    import numpy as np
    from rediseno import color_mm
    raiz = os.path.join(AQUI, '..', '..', '..', 'cliente-editado')
    p = os.path.join(raiz, 'graficos-nuevos.txt')
    nuevos = {GRH0 + i for i in range(len(LISTA))}
    ls = [l for l in open(p, encoding='cp1252', newline='').read().split('\r\n')
          if l and not (l.split('=')[0].isdigit() and int(l.split('=')[0]) in nuevos)]
    for i, (k, (nom, _, _, s)) in enumerate(LISTA.items()):
        a = np.array(Image.open(os.path.join(SAL, f'acc_{k}_s{s}.png')).convert('RGBA'))
        op = a[..., 3] > 127
        rgb = a[..., :3].copy()
        rgb[op & (rgb.sum(axis=2) == 0)] = (1, 1, 1)  # el negro puro es transparente
        rgb[~op] = 0
        Image.fromarray(rgb, 'RGB').save(os.path.join(raiz, 'Graficos', f'{ARCHIVO0 + i}.bmp'))
        ls.append(f'{GRH0 + i}={ARCHIVO0 + i},0,0,32,32,{color_mm(rgb, op)} ; {nom} (ícono, PixelLab)')
    open(p, 'w', encoding='cp1252', newline='').write('\r\n'.join(ls) + '\r\n')


def principal(args):
    if args[0] == 'pedir':
        pedir([int(x) for x in args[1:]] or [21])
    elif args[0] == 'muestra':
        muestra(args[1])
    else:
        armar()


if __name__ == '__main__':
    principal(sys.argv[1:])
