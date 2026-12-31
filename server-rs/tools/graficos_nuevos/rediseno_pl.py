"""D-447: pedidos a PixelLab del rediseño (íconos y gráficos puestos que eran recoloreos).
Sólo lo corre quien tenga la API: `python3 -I rediseno_pl.py iconos [semilla ...]`. Las salidas
quedan en pixellab/rediseno/ (no se repiten si ya están) y el registro de cada llamada en
pixellab/rediseno/costos_pixellab.log. `rediseno.py` arma todo sin llamar a la API."""
import sys, os, json
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from concurrent.futures import ThreadPoolExecutor
import pl_api as P
from PIL import Image
from rediseno_prompts import ICONOS, ESTILO, FUERZA_ESTILO, COBERTURA

AQUI = os.path.dirname(os.path.abspath(__file__))
PLD = os.path.join(AQUI, 'pixellab', 'rediseno')
_iu = {e['grh']: e for e in json.load(open(os.path.join(AQUI, 'iconos_unicos.json'), encoding='utf-8'))}

TIPO_ESTILO = {
    'arma': ('inventory icon of a {d}, weapon only, diagonal, medieval fantasy rpg item, pixel art',
             'background, text, character, person, hand, blur, frame, multiple items'),
    'cuerpo': ('inventory icon of a headless {d}, the armor alone as an item, empty neck, medieval fantasy rpg item, pixel art',
               'head, face, hair, hood up, helmet, person, background, text, blur, frame, multiple items'),
    'casco': ('inventory icon of a {d}, headgear alone, no face, medieval fantasy rpg item, pixel art',
              'face, head, person, background, text, blur, frame, multiple items'),
    'escudo': ('inventory icon of a {d}, front view, medieval fantasy rpg item, pixel art',
               'person, hand, background, text, blur, frame, multiple items'),
    'flecha': ('inventory icon of a {d}, diagonal, medieval fantasy rpg item, pixel art',
               'bow, person, hand, background, text, blur, frame'),
    'trofeo': ('inventory icon of a {d}, monster loot, medieval fantasy rpg item, pixel art',
               'person, hand, background, text, blur, frame'),
}
TIPO_EXTRA = {24083: 'cuerpo', 24476: 'cuerpo', 24085: 'casco', 24087: 'escudo', 24481: 'arma', 28014: 'arma', 20654: 'arma', 24090: 'casco'}


def tipo(g):
    if g in _iu: return _iu[g]['tipo']
    return TIPO_EXTRA.get(g, 'cuerpo')


def estilo(g):
    e = ESTILO.get(g) or _iu[g]['grh_antes']
    return 19343 if e == 24090 else e  # 24090 ya era un recoloreo del 19343


def salida_icono(g, seed):
    return os.path.join(PLD, 'iconos', f'{g}_s{seed}.png')


def pedir_icono(g, seed):
    import aoidx as a
    t = tipo(g); pos, neg = TIPO_ESTILO[t]
    import iconos_unicos as U
    ref = U.icono(estilo(g))
    body = {'description': pos.format(d=ICONOS[g]), 'negative_description': neg,
            'image_size': {'width': 32, 'height': 32}, 'no_background': True, 'text_guidance_scale': 8,
            'seed': seed,
            'outline': 'single color black outline', 'shading': 'medium shading', 'detail': 'medium detail'}
    if g in COBERTURA:
        body['coverage_percentage'] = COBERTURA[g]
    if FUERZA_ESTILO.get(g, 50):
        body['style_image'] = P.b64(ref); body['style_strength'] = FUERZA_ESTILO.get(g, 50)
    return P.generar('/generate-image-bitforge', f'ic_{g}_s{seed}', 'icono', body, salida_icono(g, seed))


# ---------------------------------------------------------------------------- gráficos puestos
DESC_SETS = {
    'Glacial': 'pale blue ice crystals and frost with silver trims',
    'Silvestre': 'dark green leaves, living bark wood and old gold',
    'Volcánico': 'black obsidian with glowing orange lava cracks',
    'Celestial': 'polished white ivory with ornate gold and sky blue gems',
    'Abisal': 'deep violet coral metal with glowing teal sea runes',
}
DESC_PIEZA = {
    'Armadura de Escamas': 'light scale armor', 'Armadura de Placas': 'heavy plate armor', 'Túnica': 'long mage robe',
    'Armadura de Cuero': 'light leather armor', 'Yelmo': 'helmet', 'Gorro': 'pointed wizard hat', 'Espada': 'sword',
    'Báculo': 'magic staff', 'Arco': 'bow', 'Daga': 'dagger',
}
DESC_415 = {
    483: 'imperial assassin light armor of dark royal blue leather with silver buckles',
    484: 'imperial assassin light armor of dark royal blue leather with silver buckles',
    485: 'imperial assassin light armor of royal blue leather with gold trim and a white sash',
    486: 'imperial assassin light armor of royal blue leather with gold trim and a white sash',
    487: 'chaos assassin light armor of black leather with blood red straps and spikes',
    488: 'chaos assassin light armor of black leather with blood red straps and spikes',
    489: 'chaos assassin light armor of black and crimson leather with gold skull buckles',
    490: 'chaos assassin light armor of black and crimson leather with gold skull buckles',
    491: 'militia assassin light armor of brown leather with an orange sash and silver buckles',
    492: 'militia assassin light armor of brown leather with an orange sash and silver buckles',
    493: 'militia assassin light armor of dark brown leather with orange and gold trim',
    494: 'militia assassin light armor of dark brown leather with orange and gold trim',
    495: 'militia plate armor of steel plates with an orange tabard',
    496: 'militia plate armor of steel plates with an orange tabard',
    497: 'militia warrior heavy armor of golden plates with an orange tabard',
    498: 'militia warrior heavy armor of golden plates with an orange tabard',
    499: 'militia sorcerer long robe of rust orange with gold trim',
    500: 'militia sorcerer long robe of rust orange with gold trim',
    501: 'imperial heavy plate armor of steel with royal blue and gold tabard',
    508: 'full plate armor of polished silver steel plates with engraved trim',
    509: 'full plate armor of polished silver and gold steel plates with engraved trim',
}


def _objetos():
    sys.path.insert(0, os.path.join(AQUI, '..'))
    import guia_datos as G
    return G


def piezas_puestas():
    """[(clave, tipo, número, nombre, ícono, base del juego para el estilo o ('cuerpo', alto))]"""
    G = _objetos(); import recetas
    out = []
    usa = {}
    for i in sorted(G.OBJ):
        t = G.ival(G.OBJ[i].get('OBJTYPE')); st = G.g(i, 'SUBTIPO')
        if t == 3 and st == 0: usa.setdefault(('cuerpo', G.g(i, 'NUMROPAJE')), i)
        if t == 3 and st == 1: usa.setdefault(('casco', G.g(i, 'ANIM')), i)
        if t == 2: usa.setdefault(('arma', G.g(i, 'ANIM')), i)
    base415 = {483 + n: c[2] for n, c in enumerate(recetas.CUERPOS)}
    for num in list(range(483, 502)) + [508, 509]:
        i = usa[('cuerpo', num)]
        out.append((f'cuerpo{num}', 'cuerpo', num, G.nombre(i), G.g(i, 'GRHINDEX'), base415[num], DESC_415[num]))
    for num in range(511, 538, 2):
        i = usa[('cuerpo', num)]; alto = usa[('cuerpo', num - 1)]
        out.append((f'cuerpo{num}', 'cuerpo', num, G.nombre(i), G.g(i, 'GRHINDEX'), ('cuerpo', num - 1), None))
    for num in range(44, 54):
        i = usa[('casco', num)]; out.append((f'casco{num}', 'casco', num, G.nombre(i), G.g(i, 'GRHINDEX'), None, None))
    for num in range(33, 49):
        i = usa[('arma', num)]; out.append((f'arma{num}', 'arma', num, G.nombre(i), G.g(i, 'GRHINDEX'), None, None))
    return out


def descripcion(nombre, desc):
    if desc: return desc
    n = nombre.replace(' (Bajos)', '')
    tema = next((v for k, v in DESC_SETS.items() if k.lower()[:5] in n.lower()), '')
    pieza = next((v for k, v in DESC_PIEZA.items() if n.startswith(k)), 'armor')
    return f'{pieza} made of {tema}'


def pedir_puesta(p, seed=7):
    import rediseno as RD, set_glacial as S
    clave, tipo, num, nombre, icono, base, desc = p
    ini = os.path.join(PLD, 'init', clave + '.png')
    if not os.path.exists(ini):
        os.makedirs(os.path.dirname(ini), exist_ok=True)
        S.hoja(RD.frames_puestos(tipo, num, original=True)).save(ini)
    init = Image.open(ini)
    if isinstance(base, tuple):
        sty = S.hoja(RD.frames_puestos(*base))  # la versión alta ya rediseñada
    else:
        sty = S.hoja(RD.frames_base(tipo, num, base))
    if sty.size != init.size:  # bitforge pide el estilo del mismo tamaño (si no, 422)
        sty = sty.resize(init.size, Image.NEAREST)
    d = descripcion(nombre, desc)
    pre = {'cuerpo': 'pixel art sprite sheet of tiny walking frames of a headless body in a {d}, thick black outline, 16-bit rpg sprite',
           'casco': 'pixel art sprite sheet of four tiny {d} seen from north, east, south and west, thick black outline, 16-bit rpg sprite',
           'arma': 'pixel art sprite sheet of a tiny {d} held by an invisible character in walking frames, thick black outline, 16-bit rpg sprite'}[tipo]
    import iconos_unicos as U
    body = {'description': pre.format(d=d), 'negative_description': 'head, face, background, text, blur, noise, person' if tipo != 'cuerpo' else 'head, face, helmet, hood, background, text, blur, noise, muddy colors',
            'image_size': {'width': init.width, 'height': init.height}, 'no_background': True, 'text_guidance_scale': 9,
            'seed': seed, 'init_image': P.b64(init), 'init_image_strength': 550 if tipo != 'cuerpo' else 600,
            'style_image': P.b64(sty), 'style_strength': 30, 'color_image': P.b64(RD.icono_nuevo(icono)),
            'outline': 'single color black outline', 'shading': 'medium shading', 'detail': 'medium detail'}
    return P.generar('/generate-image-bitforge', f'{clave}_s{seed}', tipo, body, os.path.join(PLD, 'puestos', f'{clave}_s{seed}.png'))


def _main():
    que = sys.argv[1]
    if que == 'iconos':
        seeds = [int(s) for s in sys.argv[2:]] or [11]
        solo = [int(x) for x in os.environ.get('SOLO', '').split(',') if x]
        print('saldo', P.iniciar_saldo())
        trabajos = [(g, s) for g in (solo or sorted(ICONOS)) for s in seeds if not os.path.exists(salida_icono(g, s))]
        print(len(trabajos), 'pedidos')
        with ThreadPoolExecutor(8) as ex:
            r = list(ex.map(lambda x: pedir_icono(*x), trabajos))
        print('fallaron', [t for t, x in zip(trabajos, r) if x is None], 'saldo', P.saldo())
    if que == 'puestos':
        solo = [x for x in os.environ.get('SOLO', '').split(',') if x]
        seeds = [int(s) for s in sys.argv[2:]] or [7]
        print('saldo', P.iniciar_saldo())
        ps = [p for p in piezas_puestas() if not solo or p[0] in solo]
        # primero los altos (de ellos sale el estilo de los gemelos para bajos)
        prim = [p for p in ps if not isinstance(p[5], tuple)]; seg = [p for p in ps if isinstance(p[5], tuple)]
        for grupo in (prim, seg):
            with ThreadPoolExecutor(6) as ex:
                r = list(ex.map(lambda x: pedir_puesta(*x), [(p, s) for p in grupo for s in seeds]))
        print('saldo', P.saldo())


if __name__ == '__main__':
    _main()
