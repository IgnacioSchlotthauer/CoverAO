"""Set Astral (P-106, D-500): lo que faltaba en el nivel 50, y los nudillos nuevos.

Correr con `python3 -I set_astral.py` desde esta carpeta: arma y registra en cliente-editado/ con
las salidas de PixelLab guardadas en `pixellab/astral/` (sin llamar a la API).
`python3 set_astral.py pedir [semilla ...]` pide a PixelLab lo que falte (sólo con la API).

Mismo método que los sets temáticos (`sets_tematicos.py`), pero acá pasan por PixelLab todas las
piezas (también las de los bajos, el casco, el gorro, los escudos y las armas en la mano), así
ninguna es un recoloreo. Cada cuadro queda dentro de la silueta de su base.
"""
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import sets_tematicos as T
import aoidx as a
from recolor import ramp
from set_glacial import tono, dentro, hoja, cortar, recolorear
from prueba_pixellab import limpiar_icono
from PIL import Image

AQUI = os.path.dirname(os.path.abspath(__file__))
PLD = os.path.join(AQUI, 'pixellab', 'astral')

NOCHE = ramp('060818', '0e1434', '1a2458', '2a3a84', '4258b4', '6c88dc')
PLATA = ramp('1e2230', '4a5268', '7c88a4', 'b0bcd4', 'dce6f6', 'ffffff')
ORO = ramp('3a2606', '6e4a0e', 'a87a16', 'd8aa2a', 'f6d860', 'fff4b0')
ESTRELLA = ramp('1a3a6a', '3a78c0', '78b8f0', 'c0e4ff', 'ffffff')

METAL = {'gris': PLATA, 'violeta': NOCHE, 'azul': NOCHE, 'rojo': NOCHE, 'marron': NOCHE, 'amarillo': ORO, 'verde': NOCHE, 'piel': ORO}
TELA = {'gris': PLATA, 'violeta': NOCHE, 'azul': NOCHE, 'rojo': NOCHE, 'marron': NOCHE, 'amarillo': ORO, 'verde': NOCHE, 'piel': NOCHE}

T.SETS['astral'] = dict(
    nombre='Astral', grh=[(18147, 18300), (17574, 17732)], arch=(19750, 19799),
    tono=dict(hue=225, sat=1.1, mezcla=0.0),
    piezas=[
        ('cota', 'alto', 538, 94, METAL, 'Cota Astral'),
        ('cota_b', 'bajo', 539, 431, TELA, 'Cota Astral (Bajos)'),
        ('coraza', 'alto', 540, 106, METAL, 'Coraza Astral'),
        ('coraza_b', 'bajo', 541, 426, {'gris': NOCHE, 'amarillo': PLATA, 'verde': PLATA, 'marron': PLATA, 'rojo': ORO, 'azul': NOCHE, 'piel': ORO}, 'Coraza Astral (Bajos)'),
        ('gorro', 'casco', 60, 35, {'rojo': NOCHE, 'marron': NOCHE, 'amarillo': ORO, 'gris': PLATA, 'violeta': NOCHE, 'piel': ORO}, 'Gorro Astral'),
        ('yelmo', 'casco', 61, 28, {'gris': PLATA, 'azul': NOCHE, 'marron': NOCHE, 'amarillo': ORO, 'rojo': NOCHE, 'piel': ORO}, 'Yelmo Astral'),
        ('rodela', 'escudo', 56, 32, {'gris': NOCHE, 'marron': NOCHE, 'amarillo': ESTRELLA, 'rojo': ESTRELLA, 'piel': ESTRELLA, 'azul': NOCHE}, 'Rodela Astral'),
        ('escudo', 'escudo', 57, 25, {'gris': NOCHE, 'marron': NOCHE, 'amarillo': PLATA, 'rojo': NOCHE, 'piel': PLATA, 'azul': NOCHE}, 'Escudo Astral'),
        ('espada', 'arma', 61, 19, {'azul': PLATA, 'violeta': PLATA, 'gris': NOCHE, 'amarillo': ORO, 'marron': NOCHE, 'piel': ORO}, 'Espada Astral'),
        ('baculo', 'arma', 62, 29, {'marron': NOCHE, 'rojo': ESTRELLA, 'amarillo': ORO, 'gris': NOCHE, 'piel': PLATA, 'violeta': ESTRELLA, 'azul': NOCHE}, 'Báculo Astral'),
        ('arco', 'arma', 63, 7, {'marron': NOCHE, 'amarillo': PLATA, 'verde': NOCHE, 'gris': PLATA, 'piel': PLATA, 'rojo': NOCHE}, 'Arco Astral'),
        ('daga', 'arma', 64, 25, {'gris': PLATA, 'rojo': ORO, 'amarillo': ORO, 'marron': NOCHE, 'azul': ESTRELLA}, 'Daga Astral'),
    ],
    iconos={k: None for k in ('cota', 'coraza', 'gorro', 'yelmo', 'rodela', 'escudo', 'espada', 'baculo', 'arco', 'daga',
                              'nudillos', 'nud_puas', 'nud_acero', 'nud_onix', 'nud_mithril')},
    prompts={
        'cota': 'headless assassin body in light armor of midnight blue leather with silver and gold star shaped buckles and a dark night sky cape',
        'coraza': 'headless battle priest body in ornate armor of polished silver plates over midnight blue cloth, long midnight blue cape with a silver star emblem',
        'gorro': 'pointed wizard hat of midnight blue velvet with golden stars and a silver crescent moon',
        'yelmo': 'silver winged helmet with a midnight blue visor and a gold star',
        'rodela': 'small round buckler of midnight blue metal with a bright white blue star crystal in the center',
        'escudo': 'silver shield with a midnight blue border and a gold star in the center',
        'espada': 'greatsword with a shining silver star steel blade, midnight blue hilt and golden crossguard',
        'baculo': 'magic staff of midnight blue wood with a silver claw holding a glowing white blue star',
        'arco': 'longbow of midnight blue wood with silver tips and small golden stars',
        'daga': 'dagger with a silver crescent moon shaped blade and a midnight blue hilt with a gold star',
    },
)
NOMBRES_ICONO = {'nudillos': 'Nudillos Astrales', 'nud_puas': 'Nudillos con Púas', 'nud_acero': 'Nudillos de Acero',
                 'nud_onix': 'Nudillos de Ónix', 'nud_mithril': 'Nudillos de Mithril'}
ICONOS = {
    'cota': ('cuerpo', 'light assassin armor of midnight blue leather with silver studs, gold star buckles and a dark blue cape', 680),
    'coraza': ('cuerpo', 'ornate breastplate of polished silver over midnight blue cloth with a gold star on the chest and a blue cape', 1001),
    'gorro': ('casco', 'pointed wizard hat of midnight blue velvet with golden stars and a silver crescent moon', 25186),
    'yelmo': ('casco', 'silver winged helmet with a midnight blue visor and a gold star on the forehead', 21690),
    'rodela': ('escudo', 'small round buckler of midnight blue metal with a glowing white star crystal in the center', 24624),
    'escudo': ('escudo', 'kite shield of polished silver with a midnight blue border and a big gold star in the center', 5202),
    'espada': ('arma', 'long sword with a wide shining silver blade, golden winged crossguard and midnight blue grip', 713),
    'baculo': ('arma', 'long magic staff of midnight blue wood with a silver claw on top holding a glowing white blue star', 19592),
    'arco': ('arma', 'longbow of midnight blue wood with silver tips, silver string and golden stars, bow only, no arrow', 989),
    'daga': ('arma', 'dagger with a curved silver crescent moon blade and a midnight blue hilt with a gold star', 510),
    'nudillos': ('nudillos', 'brass knuckles of midnight blue steel with four glowing white star crystals on the finger rings', 25679),
    'nud_puas': ('nudillos', 'iron brass knuckles with four long sharp spikes and a brown leather grip', 25678),
    'nud_acero': ('nudillos', 'brass knuckles of shiny polished steel with four thick finger rings and rivets', 25680),
    'nud_onix': ('nudillos', 'brass knuckles of black onyx stone with four finger rings and purple gems', 25678),
    'nud_mithril': ('nudillos', 'brass knuckles of pale turquoise mithril metal with four finger rings and engraved runes', 25680),
}


# Lo elegido de cada pedido: semilla del puesto y archivo del ícono (`prueba/`).
PUESTO = {'cota': 11, 'cota_b': 13, 'coraza': 13, 'coraza_b': 11, 'gorro': 12, 'yelmo': 12, 'rodela': 12, 'escudo': 13,
          'espada': 11, 'baculo': 11, 'arco': 12, 'daga': 13}
ICONO = {'cota': 'ic_cota_s13', 'coraza': 'ic2_coraza_s22', 'gorro': 'ic_gorro_s13', 'rodela': 'ic2_rodela_s22',
         'escudo': 'ic_escudo_s13', 'espada': 'ic_espada_s13', 'baculo': 'ic2_baculo_s22', 'arco': 'ic2_arco_s21',
         'daga': 'ic_daga_s11', 'nudillos': 'ic2_nudillos_s22', 'nud_puas': 'ic2_nud_puas_s22',
         'nud_acero': 'ic2_nud_acero_s22', 'nud_onix': 'ic2_nud_onix_s22', 'nud_mithril': 'ic2_nud_mithril_s23'}


def sin_letras(im):
    """La capa del cuerpo 94 tiene unas letras doradas en la espalda: se tapan con el azul de la capa
    y en su lugar va una estrella."""
    im = im.convert('RGBA'); px = im.load(); w, h = im.size
    # sólo la capa (el tercio del medio): los hombros dorados quedan
    letras = [(x, y) for y in range(h // 4, h * 3 // 4) for x in range(w)
              if px[x, y][3] > 127 and px[x, y][0] > px[x, y][2] + 40]
    if len(letras) < 6:
        return im
    capa = NOCHE[2][:3]
    for x, y in letras:
        vec = [px[i, j][:3] for i in range(max(x - 2, 0), min(x + 3, w)) for j in range(max(y - 2, 0), min(y + 3, h))
               if px[i, j][3] > 127 and (i, j) not in letras]
        px[x, y] = (tuple(sorted(vec, key=sum)[len(vec) // 2]) if vec else capa) + (255,)
    cx = round(sum(x for x, _ in letras) / len(letras)); cy = round(sum(y for _, y in letras) / len(letras))
    for dx, dy, c in [(0, 0, 5), (1, 0, 4), (-1, 0, 4), (0, 1, 4), (0, -1, 4), (2, 0, 3), (-2, 0, 3), (0, 2, 3), (0, -2, 3), (0, -3, 2), (0, 3, 2)]:
        if 0 <= cx + dx < w and 0 <= cy + dy < h and px[cx + dx, cy + dy][3] > 127:
            px[cx + dx, cy + dy] = tuple(ORO[c][:3]) + (255,)
    return im


def con_puas(im):
    """Cuatro púas de acero saliendo de los anillos de los nudillos (hacia arriba a la derecha)."""
    im = im.convert('RGBA'); px = im.load()
    op = lambda x, y: 0 <= x < 32 and 0 <= y < 32 and px[x, y][3] > 127
    puntas = []
    for x0, y0 in ((8, 4), (15, 9), (21, 15), (27, 21)):
        # el pixel opaco más arriba-derecha cerca de cada anillo
        cand = [(x, y) for x in range(x0 - 4, x0 + 5) for y in range(y0 - 5, y0 + 5) if op(x, y)]
        puntas.append(max(cand, key=lambda c: (c[0] - c[1], -abs(c[0] - x0) - abs(c[1] - y0))))
    neg, osc, med, cla = (12, 10, 10, 255), (90, 86, 84, 255), (168, 164, 160, 255), (240, 240, 244, 255)
    for x, y in puntas:
        for i, c in ((1, osc), (2, med), (3, cla), (4, cla)):
            for q, col in (((x + i, y - i), c), ((x + i - 1, y - i), neg if i > 2 else med), ((x + i, y - i + 1), neg if i > 2 else osc)):
                if 0 <= q[0] < 32 and 0 <= q[1] < 32 and (col != neg or not op(*q)):
                    px[q] = col
    return im


def base_piezas():
    for k, tipo, num, base, reglas, nombre in T.SETS['astral']['piezas']:
        fr, extra = T.frames_base(tipo, base)
        yield k, tipo, num, base, reglas, nombre, fr, extra


def init_de(k):
    fr, reglas = next((fr, r) for kk, _, _, _, r, _, fr, _ in base_piezas() if kk == k)
    return hoja(recolorear(fr, reglas))


def piezas(clave):
    out = {}
    s = T.SETS['astral']
    for k, tipo, num, base, reglas, nombre, fr, extra in base_piezas():
        init = hoja(recolorear(fr, reglas))
        ai = Image.open(os.path.join(PLD, 'prueba', f'{k}_s{PUESTO[k]}.png'))
        d = cortar(tono(dentro(ai, init), init, **s['tono']), fr)
        if k == 'cota':
            d[0] = [sin_letras(f) for f in d[0]]
        out[k] = (d, extra)
    return out


def iconos(clave):
    out = {}
    for k, f in ICONO.items():
        out[k] = limpiar_icono(Image.open(os.path.join(PLD, 'prueba', f + '.png')))
    out['nud_puas'] = con_puas(out['nud_puas'])
    # la estrella roja del escudo, dorada
    e = out['escudo'].convert('RGBA')
    for y in range(32):
        for x in range(32):
            r, g, b, al = e.getpixel((x, y))
            if al and r > 1.6 * g and r > 1.3 * b:
                e.putpixel((x, y), tuple(ORO[min(5, 1 + r // 60)][:3]) + (al,))
    out['escudo'] = e
    # el yelmo alado: el mismo dibujo que se ve puesto, de frente
    f = piezas(clave)['yelmo'][0][2][0].convert('RGBA')
    f = f.crop(f.getbbox())
    yelmo = Image.new('RGBA', (32, 32), (0, 0, 0, 0))
    yelmo.paste(f, ((32 - f.width) // 2, (32 - f.height) // 2))
    out['yelmo'] = limpiar_icono(yelmo)
    return out


def pedir(semillas):
    import pl_api as P
    import iconos_unicos as U
    import rediseno_pl as R
    from concurrent.futures import ThreadPoolExecutor
    os.makedirs(PLD + '/prueba', exist_ok=True)
    P.LOG = os.path.join(PLD, 'costos_pixellab.log')
    print('saldo', P.iniciar_saldo())
    pr = T.SETS['astral']['prompts']
    pre = {'cuerpo': 'pixel art sprite sheet of tiny walking frames of a {d}, thick black outline, high contrast, 16-bit rpg sprite',
           'casco': 'pixel art sprite sheet of four tiny {d} seen from north, east, south and west, thick black outline, 16-bit rpg sprite',
           'escudo': 'pixel art sprite sheet of a tiny {d} held by an invisible character in walking frames, thick black outline, 16-bit rpg sprite',
           'arma': 'pixel art sprite sheet of a tiny {d} held by an invisible character in walking frames, thick black outline, 16-bit rpg sprite'}
    tareas = []
    for k, tipo, *_ in base_piezas():
        ini = init_de(k); t = 'cuerpo' if tipo in ('alto', 'bajo') else tipo
        for s in semillas:
            body = {'description': pre[t].format(d=pr[k.replace('_b', '')]),
                    'negative_description': 'head, face, helmet, hood, background, text, blur, noise, muddy colors' if t == 'cuerpo' else 'head, face, background, text, blur, noise, person',
                    'image_size': {'width': ini.width, 'height': ini.height}, 'no_background': True, 'text_guidance_scale': 9,
                    'seed': s, 'init_image': P.b64(ini), 'init_image_strength': 560 if t == 'cuerpo' else 500,
                    'color_image': P.b64(ini), 'outline': 'single color black outline', 'shading': 'medium shading', 'detail': 'medium detail'}
            tareas.append((f'astral_{k}_s{s}', t, body, os.path.join(PLD, 'prueba', f'{k}_s{s}.png')))
    R.TIPO_ESTILO['nudillos'] = ('inventory icon of {d}, front view, single weapon item, medieval fantasy rpg item, pixel art',
                                 'background, text, character, person, hand, sword, blur, frame, multiple items')
    for k, (t, d, est) in ICONOS.items():
        pos, neg = R.TIPO_ESTILO[t]
        for s in semillas:
            body = {'description': pos.format(d=d), 'negative_description': neg, 'image_size': {'width': 32, 'height': 32},
                    'no_background': True, 'text_guidance_scale': 8, 'seed': s,
                    'outline': 'single color black outline', 'shading': 'medium shading', 'detail': 'medium detail',
                    'style_image': P.b64(U.icono(est)), 'style_strength': 40}
            tareas.append((f'astral_ic_{k}_s{s}', 'icono', body, os.path.join(PLD, 'prueba', f'ic_{k}_s{s}.png')))
    with ThreadPoolExecutor(6) as ex:
        r = list(ex.map(lambda x: P.generar('/generate-image-bitforge', x[0], x[1], x[2], x[3]), tareas))
    print('fallaron', [t[0] for t, x in zip(tareas, r) if x is None], 'saldo', P.saldo())


PALETAS = {
    'astral': NOCHE + PLATA + ORO[2:], 'cristal': NOCHE + ESTRELLA + PLATA, 'hierro': ramp('14100c', '3a3430', '6a6460', '9a9490', 'd0ccc8', '7a4a22'),
    'acero': PLATA + ramp('202830', '586878', '98a8b8', 'e0ecf4', 'ffffff', 'ffffff'), 'onix': ramp('08060c', '1c1826', '342c48', '5a3c8c', '9a5ae0', 'd8b0ff'),
    'mithril': ramp('0c2a30', '1e5a62', '3c98a0', '78ccd0', 'b8f0ec', 'f4ffff'),
}
# Segunda vuelta: los que salieron con otro color o sin forma reconocible. Parten del ícono de un
# objeto que ya existe (forma) y de una paleta (color); la fuerza baja del init cambia el dibujo.
ICONOS2 = {
    'coraza': (1001, 260, 'astral', 'cuerpo', 'ornate breastplate of polished silver plates with midnight blue cloth and a gold star on the chest'),
    'yelmo': (21690, 260, 'astral', 'casco', 'silver knight helmet with two big white wings on the sides and a gold star on the forehead'),
    'rodela': (24624, 300, 'cristal', 'escudo', 'small round buckler of midnight blue metal with a big white star crystal in the center'),
    'escudo': (5202, 280, 'astral', 'escudo', 'silver kite shield with a midnight blue border and a big golden star in the center'),
    'baculo': (19592, 260, 'cristal', 'arma', 'long magic staff of dark blue wood with a big glowing white blue star on top'),
    'arco': (989, 420, 'astral', 'arma', 'curved longbow of midnight blue wood with silver tips and a silver string, golden star on the grip'),
    'nudillos': (25679, 330, 'cristal', 'nudillos', 'knuckle duster of midnight blue steel, four finger rings, each ring topped with a glowing white star'),
    'nud_puas': (25678, 330, 'hierro', 'nudillos', 'knuckle duster of dark iron, four finger rings, each ring topped with a long sharp spike'),
    'nud_acero': (25680, 330, 'acero', 'nudillos', 'heavy knuckle duster of shiny polished steel, four thick finger rings, flat striking plate'),
    'nud_onix': (25678, 330, 'onix', 'nudillos', 'knuckle duster of black onyx stone, four finger rings with purple gems'),
    'nud_mithril': (25680, 330, 'mithril', 'nudillos', 'knuckle duster of turquoise mithril, four finger rings, engraved plate'),
}


def pedir2(semillas):
    import pl_api as P
    import iconos_unicos as U
    import rediseno_pl as R
    from concurrent.futures import ThreadPoolExecutor
    P.LOG = os.path.join(PLD, 'costos_pixellab.log')
    print('saldo', P.iniciar_saldo())
    R.TIPO_ESTILO['nudillos'] = ('inventory icon of a {d}, front view, single weapon item, medieval fantasy rpg item, pixel art',
                                 'background, text, character, person, hand, sword, rope, chain, blur, frame, multiple items')
    tareas = []
    for k, (est, fuerza, pal, t, d) in ICONOS2.items():
        pos, neg = R.TIPO_ESTILO[t]
        cols = [c for c in PALETAS[pal]]
        im = Image.new('RGB', (32, 32))
        for i in range(32 * 32):
            im.putpixel((i % 32, i // 32), tuple(cols[(i // 32) * len(cols) // 32][:3]))
        ini = U.icono(est)
        # el dibujo de partida, ya con la paleta nueva (por luminosidad)
        pal_l = sorted({tuple(c[:3]) for c in cols}, key=sum)
        base = Image.new('RGBA', (32, 32), (0, 0, 0, 0))
        px = ini.convert('RGBA').resize((32, 32), 0)
        ls = [sum(px.getpixel((x, y))[:3]) for x in range(32) for y in range(32) if px.getpixel((x, y))[3] > 127]
        lo, hi = min(ls), max(ls)
        for x in range(32):
            for y in range(32):
                c = px.getpixel((x, y))
                if c[3] > 127:
                    base.putpixel((x, y), pal_l[(sum(c[:3]) - lo) * (len(pal_l) - 1) // max(hi - lo, 1)] + (255,))
        for s in semillas:
            tareas.append((f'astral_ic2_{k}_s{s}', 'icono', {
                'description': pos.format(d=d), 'negative_description': neg, 'image_size': {'width': 32, 'height': 32},
                'no_background': True, 'text_guidance_scale': 8, 'seed': s,
                'outline': 'single color black outline', 'shading': 'medium shading', 'detail': 'medium detail',
                'init_image': P.b64(base), 'init_image_strength': fuerza, 'color_image': P.b64(im),
            }, os.path.join(PLD, 'prueba', f'ic2_{k}_s{s}.png')))
    with ThreadPoolExecutor(6) as ex:
        r = list(ex.map(lambda x: P.generar('/generate-image-bitforge', x[0], x[1], x[2], x[3]), tareas))
    print('fallaron', [t[0] for t, x in zip(tareas, r) if x is None], 'saldo', P.saldo())


def registrar():
    T.piezas = piezas
    T.iconos = iconos
    # `registrar` nombra cada ícono con su pieza: los nudillos no tienen dibujo en la mano.
    orig = T.registrar.__globals__
    s = T.SETS['astral']
    orig['NOMBRES_EXTRA'] = NOMBRES_ICONO
    return T.registrar('astral')


if __name__ == '__main__':
    if sys.argv[1:2] == ['pedir']:
        pedir([int(x) for x in sys.argv[2:]] or [11, 12, 13])
    elif sys.argv[1:2] == ['pedir2']:
        pedir2([int(x) for x in sys.argv[2:]] or [21, 22, 23])
    else:
        registrar()
