"""D-539 (P-165, P-166): muebles y adornos para los locales de las ciudades.
`python3 -I muebles.py pedir [semilla ...] [--solo clave,clave]` llama a PixelLab (no repite lo que ya está);
`python3 -I muebles.py muestra salida.png [clave ...]` arma una hoja con todas las variantes;
`python3 -I muebles.py armar` escribe los BMP y las líneas de graficos-nuevos.txt (semilla elegida en LISTA)."""
import os, sys
from concurrent.futures import ThreadPoolExecutor
AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
from PIL import Image

SAL = os.path.join(AQUI, 'pixellab', 'rediseno', 'muebles')
# clave: (nombre, descripción, ancho, alto, semilla elegida)
LISTA = {
    'mostrador': ('Mostrador', 'long wooden shop counter with panels, medieval, front view', 128, 64, 7),
    'mostrador_corto': ('Mostrador corto', 'small wooden shop counter with panels, medieval, front view', 80, 64, 7),
    'boveda': ('Puerta de la bóveda', 'huge round iron bank vault door with wheel handle, set in grey stone frame, front view', 96, 96, 8),
    'caja_fuerte': ('Caja fuerte', 'iron strongbox safe with big lock and rivets, medieval, front view', 56, 56, 8),
    'monedas': ('Mesa del tesoro', 'wooden table covered with stacks of gold coins and coin bags, front view', 72, 56, 7),
    'forja': ('Forja', 'open blacksmith stone hearth with burning coals and leather bellows, front view', 80, 72, 7),
    'armero': ('Armero', 'wooden weapon rack holding swords, axes and spears, front view', 80, 72, 7),
    'armadura': ('Armadura en su pie', 'empty suit of plate armor displayed on a wooden stand, front view', 48, 72, 8),
    'escudos': ('Escudos en la pared', 'wooden wall rack with three medieval shields, front view', 80, 56, 8),
    'maniqui_rojo': ('Maniquí con túnica roja', 'headless tailor dress form on a wooden pole wearing a red robe, front view', 40, 64, 7),
    'maniqui_azul': ('Maniquí con túnica azul', 'headless tailor dress form on a wooden pole wearing a blue robe with gold trim, front view', 40, 64, 7),
    'telas': ('Estante de telas', 'wooden shelf full of folded colored cloth and fabric rolls, front view', 80, 72, 7),
    'telar': ('Telar', 'wooden weaving loom with half woven red cloth, front view', 72, 72, 8),
    'pociones': ('Estante de pociones', 'wooden shelf full of colorful potion bottles, front view', 80, 72, 7),
    'alquimia': ('Mesa de alquimia', 'alchemist wooden table with glass alembic, flasks and green bubbling liquid, front view', 80, 64, 7),
    'banco_madera': ('Banco de carpintero', 'carpenter workbench with saw, hammer and wooden planks on it, front view', 80, 56, 7),
    'tablones': ('Tablones', 'neat stack of wooden planks and logs, front view', 72, 48, 7),
    'montura': ('Montura en su caballete', 'brown leather horse saddle on a wooden stand, front view', 56, 56, 7),
    'heno': ('Fardos de pasto', 'pile of golden hay bales, front view', 64, 48, 8),
    'bebedero': ('Bebedero', 'long wooden water trough full of water, front view', 80, 40, 7),
    'comida': ('Mesa de comidas', 'wooden market table with bread, cheese, ham and apples, front view', 96, 56, 7),
    'cajones': ('Cajones de verdura', 'wooden crates full of vegetables and fruits, front view', 64, 48, 7),
    'atril_remate': ('Tarima del subastador', 'wooden auctioneer podium with a gavel on top, front view', 48, 64, 7),
    'mesa_guerra': ('Mesa de los clanes', 'big wooden table with an unrolled map, candles and a dagger, front view', 96, 64, 7),
    'orbe': ('Bola de cristal', 'crystal ball glowing purple on a small round table with dark cloth, front view', 48, 56, 7),
    'atril': ('Atril con libro', 'wooden lectern with an open glowing spell book, front view', 48, 64, 7),
    'cristal': ('Cristal arcano', 'big blue magic crystal floating over a stone pedestal, front view', 48, 72, 7),
    'altar': ('Altar', 'white stone altar with golden cloth and lit candles, front view', 96, 64, 7),
    'altar_oscuro': ('Altar oscuro', 'dark stone altar with a skull and purple candles, front view', 80, 64, 7),
    'plantas': ('Plantas del druida', 'wooden planter with glowing mushrooms, ferns and vines, front view', 72, 64, 7),
    'laud': ('Laúd', 'lute and small harp on a wooden stand, front view', 56, 64, 7),
    'blanco': ('Blanco de tiro', 'round straw archery target with arrows on wooden legs, front view', 56, 64, 7),
    'mercancias': ('Estante de almacén', 'wooden shelf full of assorted goods, ropes, lanterns, pots and bags, front view', 96, 72, 7),
    'pescado': ('Pescado colgado', 'wooden rack with hanging fish and a barrel of fish, front view', 72, 64, 7),
    'establo': ('Establo', 'wooden horse stable building with thatched roof and three open stalls with hay inside, medieval, front view', 224, 160, 8),
    'casilla': ('Casilla del establo', 'single wooden horse stall shelter with thatched roof, open front, straw on the floor, front view', 112, 112, 7),
    'mesa': ('Mesa', 'small wooden dining table with plate, mug and candle, front view', 64, 48, 8),
    'escalera_sube': ('Escalera hacia arriba', 'wooden staircase going up, seven steps with a handrail, front view', 64, 80, 7),
    'escalera_baja': ('Escalera hacia abajo', 'square hole in the floor with stone stairs going down into the dark, wooden frame, top view', 56, 56, 9),
    'mineral': ('Pila de mineral', 'pile of iron and gold ore rocks with a pickaxe, front view', 64, 48, 7),
}


def pedir(seeds, solo=None):
    import pl_api as P
    P.iniciar_saldo()

    def uno(t):
        k, s = t
        _, desc, w, h, _ = LISTA[k]
        P.generar('/generate-image-pixflux', f'mueble_{k}_s{s}', 'mueble', {
            'description': f'{desc}, single object, dark fantasy rpg, muted colors',
            'negative_description': 'person, text, floor, wall, background, room',
            'image_size': {'width': w, 'height': h}, 'no_background': True, 'text_guidance_scale': 8, 'seed': s,
            'outline': 'selective outline', 'shading': 'detailed shading', 'detail': 'highly detailed', 'view': 'low top-down',
        }, os.path.join(SAL, f'{k}_s{s}.png'))
    with ThreadPoolExecutor(3) as ex:
        list(ex.map(uno, [(k, s) for s in seeds for k in LISTA if not solo or k in solo]))
    print('saldo', P.saldo())


def muestra(sal, claves):
    import glob
    from PIL import ImageDraw
    W = Image.new('RGB', (1500, 1500), (120, 84, 56)); d = ImageDraw.Draw(W); x = y = h = 0
    for k in claves or LISTA:
        for p in sorted(glob.glob(os.path.join(SAL, f'{k}_s*.png'))):
            if k != os.path.basename(p).rsplit('_s', 1)[0]:
                continue
            i = Image.open(p).convert('RGBA')
            if x + i.width + 6 > W.width:
                x, y, h = 0, y + h + 14, 0
            W.paste(i, (x, y + 12), i); d.text((x, y), os.path.basename(p)[:-4], fill=(255, 255, 0))
            x += max(i.width, 6 * len(os.path.basename(p)[:-4])) + 6; h = max(h, i.height)
    W.crop((0, 0, 1500, y + h + 14)).save(sal)


GRH0, GRH_FIN, ARCHIVO = 17392, 17450, 19812
# Cuántas baldosas ocupa cada uno (lo que falta sale del ancho del dibujo).
BALDOSAS = {'escalera_sube': 1, 'escalera_baja': 1, 'establo': 7, 'boveda': 3, 'forja': 3, 'mesa_guerra': 3, 'altar': 3, 'mercancias': 3}


def recorte(k):
    from PIL import ImageFilter  # noqa: F401
    import numpy as np
    im = Image.open(os.path.join(SAL, f'{k}_s{LISTA[k][4]}.png')).convert('RGBA')
    a = np.array(im); a[a[..., 3] <= 127] = 0; a[a[..., 3] > 127, 3] = 255
    im = Image.fromarray(a)
    return im.crop(im.getbbox())


def piezas():
    """[(clave, nombre, dibujo, baldosas)]. Los de ancho par llevan 32 px vacíos a la izquierda: el juego
    centra el dibujo en su baldosa, así que quedan centrados entre esa y la de la derecha."""
    import numpy as np
    out = []
    m = recorte('mostrador'); a = np.array(m).astype(int); w = m.width
    # Centro del mostrador: el tramo de 32 px que mejor se repite y empalma con las dos puntas.
    def costo(c):
        izq, der = a[:, 31], a[:, w - 32]
        return (abs(a[:, c + 31] - a[:, c]).sum() + abs(izq - a[:, c]).sum() + abs(a[:, c + 31] - der).sum())
    c = min(range(24, w - 56), key=costo)
    for k, x in (('mostrador_izq', 0), ('mostrador_centro', c), ('mostrador_der', w - 32)):
        out.append((k, 'Mostrador', m.crop((x, 0, x + 32, m.height)), 1))
    for k in LISTA:
        if k == 'mostrador':
            continue
        im = recorte(k)
        n = BALDOSAS.get(k) or (1 if im.width <= 44 else 2 if im.width <= 74 else 3)
        if n % 2 == 0:
            b = Image.new('RGBA', (im.width + 32, im.height)); b.paste(im, (32, 0)); im = b
        out.append((k, LISTA[k][0], im, n))
    return out + carteles() + cercas()


def cercas():
    """La cerca del juego (gráficos 630 y 629) en tramos de una baldosa y sin la tabla caída, para poder
    cerrar corrales de cualquier tamaño: `a` y `b` se alternan."""
    import numpy as np
    d0 = os.path.join(AQUI, '..', '..', '..', 'Cliente', 'Graficos')
    arch = {f.lower(): f for f in os.listdir(d0)}

    def leer(n):
        a = np.array(Image.open(os.path.join(d0, arch[f'{n}.bmp'])).convert('RGBA'))
        a[(a[..., :3] == 0).all(axis=2), 3] = 0
        return a
    a = leer(638)
    alto = np.nonzero((a[..., 3] > 0).any(axis=1))[0]; y0, y1 = alto[0], alto[-1] + 1
    postes = {x for x in range(128) if a[y0 + 1:y0 + 4, x, 3].any() or a[y1 - 1, x, 3] or a[y1 - 2, x, 3]}
    rieles = [y for y in range(y0, y1) if (a[y, :, 3] > 0).mean() > 0.95]
    for x in range(128):
        if x not in postes:
            for y in range(y0, y1):
                if y not in rieles:
                    a[y, x] = 0
    v = leer(637); xs = np.nonzero((v[..., 3] > 0).any(axis=0))[0]
    im = Image.fromarray(a[y0:y1])
    return [('cerca_a', 'Cerca', im.crop((0, 0, 32, y1 - y0)), 1), ('cerca_b', 'Cerca', im.crop((32, 0, 64, y1 - y0)), 1),
            ('cerca_v', 'Cerca de costado', Image.fromarray(v[32:64, xs[0]:xs[-1] + 1]), 1)]


# Carteles de oficio que no existían, sobre la misma tabla que "Comidas", "Pesca", "Banco"...
CARTELES = {'cartel_establo': 'Establo', 'cartel_subastas': 'Subastas', 'cartel_clanes': 'Clanes',
            'cartel_general': 'General', 'cartel_taberna': 'Taberna', 'cartel_armas': 'Armas', 'cartel_intendencia': 'Intendencia'}
FUENTE = '/usr/share/fonts/opentype/urw-base35/Z003-MediumItalic.otf'  # paquete fonts-urw-base35


def carteles():
    import numpy as np
    from PIL import ImageDraw, ImageFont
    d0 = os.path.join(AQUI, '..', '..', '..', 'Cliente', 'Graficos')
    arch = {f.lower(): f for f in os.listdir(d0)}
    # La tabla sin letras: la mediana de seis carteles iguales salvo por el texto.
    pila = np.stack([np.array(Image.open(os.path.join(d0, arch[f'{n}.bmp'])).convert('RGB').crop((0, 0, 63, 32)))
                     for n in (668, 631, 666, 618, 577)])
    base = np.median(pila, axis=0).astype('uint8')
    lum = pila.sum(axis=3); minimo = pila[lum.argmin(axis=0), np.arange(32)[:, None], np.arange(63)[None]]
    claro = base.astype(int).sum(axis=2) > 330  # todavía queda letra: el más oscuro de los cinco
    base[claro] = minimo[claro]
    out = []
    for k, t in CARTELES.items():
        im = Image.fromarray(base).convert('RGBA'); a = np.array(im); a[(a[..., :3] == 0).all(axis=2), 3] = 0
        im = Image.fromarray(a)
        tam = 17 if len(t) < 8 else 15 if len(t) < 10 else 13
        f = ImageFont.truetype(FUENTE, tam); capa = Image.new('RGBA', im.size); d = ImageDraw.Draw(capa)
        x0, y0, x1, y1 = d.textbbox((0, 0), t, font=f)
        x, y = (62 - (x1 - x0)) // 2 - x0, 8 - (y1 - y0) // 2 - y0
        d.text((x + 1, y + 1), t, font=f, fill=(40, 22, 8, 255)); d.text((x, y), t, font=f, fill=(250, 246, 236, 255))
        im.alpha_composite(capa)
        a = np.array(im); a[a[..., 3] < 255] = 0
        out.append((k, 'Cartel ' + t, Image.fromarray(a), 1))
    return out


def armar():
    """Una sola hoja (19812.bmp), las líneas de graficos-nuevos.txt y `muebles.json` (clave -> [grh, baldosas])."""
    import json
    import numpy as np
    from rediseno import color_mm
    raiz = os.path.join(AQUI, '..', '..', '..', 'cliente-editado')
    ps = piezas(); assert GRH0 + len(ps) - 1 <= GRH_FIN
    W, x, y, h, pos = 512, 0, 0, 0, []
    for _, _, im, _ in ps:
        if x + im.width > W:
            x, y, h = 0, y + h + 2, 0
        pos.append((x, y)); x += im.width + 2; h = max(h, im.height)
    hoja = Image.new('RGB', (W, (y + h + 3) // 4 * 4)); lineas, js = [], {}
    for i, ((k, nom, im, n), (x, y)) in enumerate(zip(ps, pos)):
        a = np.array(im); op = a[..., 3] > 0; rgb = a[..., :3].copy()
        rgb[op & (rgb.sum(axis=2) == 0)] = (1, 1, 1)  # el negro puro es transparente
        rgb[~op] = 0
        hoja.paste(Image.fromarray(rgb, 'RGB'), (x, y))
        lineas.append(f'{GRH0 + i}={ARCHIVO},{x},{y},{im.width},{im.height},{color_mm(rgb, op)} ; {nom} (D-539)')
        js[k] = [GRH0 + i, n]
    hoja.save(os.path.join(raiz, 'Graficos', f'{ARCHIVO}.bmp'))
    p = os.path.join(raiz, 'graficos-nuevos.txt')
    mio = lambda l: l.split('=')[0].isdigit() and GRH0 <= int(l.split('=')[0]) <= GRH_FIN
    ls = [l for l in open(p, encoding='cp1252').read().split('\n') if l and not mio(l)]
    open(p, 'w', encoding='cp1252', newline='').write('\n'.join(ls + lineas) + '\n')
    json.dump(js, open(os.path.join(AQUI, 'muebles.json'), 'w'), indent=0, sort_keys=True)
    print(len(ps), 'muebles', hoja.size)


if __name__ == '__main__':
    a = sys.argv[2:]
    if sys.argv[1] == 'pedir':
        solo = a[a.index('--solo') + 1].split(',') if '--solo' in a else None
        pedir([int(x) for x in a if x.isdigit()] or [7], solo)
    elif sys.argv[1] == 'muestra':
        muestra(a[0], a[1:])
    elif sys.argv[1] == 'armar':
        armar()
