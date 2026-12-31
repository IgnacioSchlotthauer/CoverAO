"""P-314: los pedidos a PixelLab de las skins de ropa, cascos y escudos. Los gráficos los arma `aspectos_ropa.py`. Gasta créditos: correr sólo
para sumar skins.

    python3 aspectos_ropa_pl.py diseno [0 1 ...]   una hoja de 16 personajes por cada cuatro ropas, en filas de cuatro (10 generaciones)
    python3 aspectos_ropa_pl.py caminar [357 ...]  las 4 direcciones y la caminata del dibujo elegido en `ELEGIDO` (1 + 12)
    python3 aspectos_ropa_pl.py iconos [cascos escudos]   una hoja con cuatro íconos de cada casco y de cada escudo (10)
    python3 aspectos_ropa_pl.py puestos [casco0 ...]      de a cuatro cascos o escudos, como se ven puestos (10)

No repite lo que ya está en `pixellab/aspectos_ropa/`. Cada pedido queda en `costos_pixellab.log`.
"""
import io
import json
import os
import re
import sys
import threading
import time
import urllib.error
import urllib.request
import zipfile
from concurrent.futures import ThreadPoolExecutor

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
from PIL import Image

import cuervo_pl as C

SAL = os.path.join(AQUI, 'pixellab', 'aspectos_ropa')
FIGURA = C.FIGURA + ('Exactly 4 outfits, one per row: the 4 characters of a row wear 4 variations of the same outfit. The outfit is luxurious, legendary and very '
                     'detailed, with one big ornament of a bright color that stands out from the rest.\n')
ESTILO = ('small 64x64 pixel art RPG character of an old 2D game, soft shading, dark one pixel outline, thin realistic body proportions, about 49 pixels tall, '
          'limited palette, no background')
# clave (el objeto más conocido de la ropa) -> pedido de la hoja, pedido corto para la caminata. En orden: cuatro por hoja.
ROPA = {
    357: ('ENCHANTED FOREST robe of a great druid: long flowing emerald green silk robe to the feet, wide collar and shoulders of big living leaves, a glowing amber jewel '
          'on the chest, golden vine embroidery down the front, brown wooden belt', 'druid in a long emerald robe with leaf shoulders and an amber jewel'),
    1643: ('ASTRONOMER robe of a wise man: long ivory white robe to the feet with a wide midnight blue mantle over the shoulders covered with golden stars, blue stole with a '
           'golden constellation down the front, golden belt', 'wise man in a long white robe with a blue mantle of golden stars'),
    1705: ('ARCHMAGE OF THE CONCLAVE robe: long deep purple robe to the feet with glowing magenta runes along the hem and the front, very high pointed golden collar, silver '
           'shoulder pieces with a purple crystal each', 'archmage in a long purple robe with glowing magenta runes and a high golden collar'),
    519: ('SUN KING robe: long white and gold ceremonial robe to the feet, big golden sun rays spreading from the collar and shoulders, large red ruby on the chest, crimson '
          'inner cloth visible in the front', 'king in a long white and gold robe with golden sun rays on the shoulders and a ruby on the chest'),
    1091: ('SPIRIT VEIL robe: long layered ghostly white veils to the feet with a bright cyan glow at the edges, silver chains across the chest, a cyan crystal at the waist, '
           'pale torn sleeves', 'spirit mage in long layered white veils with glowing cyan edges'),
    1231: ('CARDINAL robe: long crimson red robe to the feet with a short white cape over the shoulders, a wide golden stole with crosses down the front, golden cord belt',
           'cardinal in a long crimson robe with a white cape and a golden stole'),
    903: ('LICH KING robe-armor: long tattered black robe to the feet with a rib cage of white bones over the chest, a horned skull on each shoulder, bright green ghost fire '
          'burning inside the ribs and at the hem', 'necromancer in a black robe with a bone rib cage, skull shoulders and green fire'),
    1709: ('WHITE STAG mantle of an ancient druid: long heavy mantle of white fur to the feet over a dark green robe, small wooden antlers rising from both shoulders, red '
           'berries and moss on the collar', 'druid in a white fur mantle with wooden antlers on the shoulders over a green robe'),
    497: ('CRIMSON LION plate armor: full plate armor of bright crimson red steel with thick golden edges, a golden lion head on each shoulder, golden lion on the chest, long '
          'red cape behind', 'knight in crimson plate armor with golden lion shoulders and a red cape'),
    237: ('NEW MOON assassin outfit: tight black leather armor with silver buckles, a long bright violet scarf around the neck and a violet sash at the waist, silver crescent '
          'moon on the chest, black boots', 'person in plain black leather clothes with a bright violet scarf and a violet sash, unarmed'),
    1211: ('CHAMPION OF THE GODS plate armor: heavy full plate armor of shining gold and white enamel, huge winged golden shoulder plates, a big blue sapphire on the chest, '
           'short royal blue cape', 'champion in golden and white plate armor with winged shoulders and a blue sapphire'),
    1217: ('BLACK WYRM plate armor: full plate armor made of black dragon scales with glowing red cracks of lava between them, curved dragon horns on both shoulders, a red '
           'glowing dragon eye on the chest, torn black cape', 'knight in black dragon scale armor with glowing red cracks and horned shoulders'),
    876: ('BLIZZARD plate armor: full plate armor of pearl white dragon scales, big clusters of light blue ice crystals growing from both shoulders, a light blue ice crystal '
          'on the chest, long icy blue cape', 'knight in pearl white armor with blue ice crystal shoulders and a blue cape'),
    195: ('TOURNAMENT CHAMPION plate armor: polished bright steel full plate armor, over it a long royal blue cloth tabard with a golden fleur de lis down to the knees, blue '
          'feathers on the shoulders, golden belt', 'jousting knight in polished steel armor with a royal blue tabard'),
    1627: ('GRIFFIN GUARD plate armor: dark steel full plate armor with golden griffin wings on both shoulders, a golden griffin head on the chest, long emerald green cape and '
           'green cloth at the waist', 'royal guard in dark steel armor with golden griffin wings and a green cape'),
    1982: ('CONSTELLATION plate armor: elegant full plate armor of midnight blue metal with silver edges, bright white stars joined by thin lines on the chest and legs, a '
           'crescent of silver on each shoulder, a flowing cape that looks like the violet night sky', 'knight in midnight blue armor with bright stars and a violet starry cape'),
}
# clave -> cuál de los cuatro de su fila (0 a 3).
ELEGIDO = {357: 1, 1643: 3, 1705: 1, 519: 0, 1091: 2, 1231: 1, 903: 0, 1709: 2, 497: 0, 237: 3, 1211: 0, 1217: 0, 876: 0, 195: 0, 1627: 3, 1982: 0}
CAB_ICONOS = ('Medieval fantasy RPG inventory icons. One single {} per icon, big, centered, detailed, no head, no person, no hand. '
              '8 icons per row, 4 of each item: row 1 is 1a then 1b, and so on.\n')
EST_ICONOS = '32x32 pixel art RPG inventory icons, dark one pixel outline, crisp shading, limited palette, no background'
# clave (el objeto) -> el dibujo
CASCOS = {
    601: 'closed knight helmet of crimson red steel with a golden lion face as visor and a big red plume that falls backwards',
    1650: 'dark steel knight helmet with a golden eagle beak visor, a golden wing on each side and a green plume',
    1276: 'golden helmet with white enamel, two big raised golden wings on the sides and a big blue sapphire on the forehead',
    1079: 'viking helmet of dark steel with two huge white horns with golden tips and bright blue glowing runes around the band',
    1078: 'black dragon scale helmet with two long curved horns backwards and a glowing red eye slit',
    1713: 'smooth black closed helmet with a glowing violet eye slit and a silver crescent moon as crest',
    1985: 'midnight blue helmet with silver edges, small white stars, a silver crescent on the forehead and a violet plume',
    1266: 'steel helmet covered by the head of a white polar bear, white fur, round ears, light blue glowing eyes',
    991: 'tall pointed midnight blue wizard hat with wide brim, golden stars, a golden crescent moon and a golden band',
    1206: 'tall pointed purple wizard hat with glowing magenta runes, a high golden crown as band and a purple crystal in front',
    1203: 'pointed red hat with a brim made of orange and yellow phoenix feathers and a burning ember gem in front',
    1984: 'white and gold ceremonial pointed hat with golden sun rays spreading from the band and a red ruby in front',
    1656: 'pointed emerald green hat with a curled tip, a band of big living leaves and a glowing amber jewel in front',
    1714: 'black pointed hood with two bone horns, a small skull on the forehead and bright green ghost fire at the edges, empty inside',
    1202: 'white fur hood with two brown wooden antlers, green moss and red berries on the forehead, empty inside',
    1240: 'crimson red cardinal hat, flat with a very wide round brim, golden cord band and golden tassels',
}
ESCUDOS = {
    999: 'heater shield of crimson red enamel with a big golden lion head in the center and a thick golden rim',
    1003: 'tall rectangular dark steel tower shield with a golden griffin with open wings on a green field',
    657: 'royal blue heater shield with a big golden fleur de lis and a polished silver rim',
    1718: 'round white and gold holy shield with golden wings on both sides and a big blue sapphire in the center',
    1986: 'midnight blue kite shield with silver edges, white stars joined by thin lines and a silver crescent moon',
    1987: 'small round shield shaped like an eclipse: a black sun with a bright violet glowing ring and small golden rays',
    1267: 'shield made of black dragon scales with curved spikes on the edge and a big glowing red dragon eye in the center',
    1088: 'shield made of big light blue ice crystals with a mirror like frozen surface and a white frost rim',
    1918: 'round wooden shield with the white head of a stag with big antlers in relief, moss and red berries on the rim',
    1916: 'shield shaped like a big emerald green leaf with golden veins and a glowing amber jewel in the center',
    658: 'solid gold shield shaped like the roaring face of a lion with a long mane, two red ruby eyes',
    1661: 'round black steel shield with a big silver crescent moon and a violet gem',
}
# Los cuatro que PixelLab dibujó de más en la misma hoja.
ESCUDOS_DE_MAS = {
    1268: 'spiky shield of black volcanic rock with glowing orange lava cracks',
    1917: 'silver elven kite shield with a green emerald and small green vines',
    1358: 'dark steel spiked shield with a big grey skull in the center',
    404: 'bronze heater shield with golden engraved rings and an orange gem in the center',
}
CAB_CASCO = ('Tiny headgear sprites worn on the head of a 2D top-down RPG character, seen from the four walking directions. No head, no face, no body: only the headgear.\n'
             'Columns 1 and 5: seen from the FRONT. Columns 2 and 6: PROFILE side view facing right. Columns 3 and 7: seen from BEHIND (back of the headgear, no eyes, no '
             'face opening). Columns 4 and 8: PROFILE side view facing left.\n{}\nSame size and same design in all the drawings of an item.')
CAB_ESCUDO = ('Tiny shield sprites carried on the arm of a 2D top-down RPG character. Only the shield: no person, no hand, no arm.\n'
              'Columns 1, 2 and 3: seen from the FRONT. Columns 4, 5 and 6: turned THREE QUARTERS to the left, narrower. Columns 7 and 8: seen from BEHIND, the dark wooden '
              'inner side with leather straps, no emblem.\n{}\nSame size and same design in all the drawings of an item.')
# clave -> cuál de los cuatro íconos
ELEGIDO_ICONO = {**dict.fromkeys(ROPA, 0), 1217: 2, 601: 0, 1650: 0, 1276: 0, 1079: 1, 1078: 1, 1713: 1, 1985: 0, 1266: 2, 991: 0, 1206: 0, 1203: 1, 1984: 0, 1656: 1, 1714: 1, 1202: 1, 1240: 1,
                 999: 0, 1003: 1, 657: 0, 1718: 0, 1986: 3, 1987: 0, 1267: 1, 1088: 3, 1918: 3, 1916: 3, 658: 3, 1661: 3, 1268: 1, 1917: 2, 1358: 0, 404: 1}
_candado = threading.Lock()


def req(ruta, cuerpo=None, crudo=False):
    """Como el de `cuervo_pl`, pero espera cuando hay demasiados pedidos a la vez en lugar de cortar todo."""
    for k in range(60):
        r = urllib.request.Request(C.API + ruta, data=None if cuerpo is None else json.dumps(cuerpo).encode(), headers={'Content-Type': 'application/json'})
        try:
            with urllib.request.urlopen(r, timeout=180) as x:
                d = x.read()
            d = d if crudo else json.loads(d)
            if cuerpo is not None:
                with _candado, open(os.path.join(SAL, 'costos_pixellab.log'), 'a') as f:
                    f.write(f'{time.strftime("%m-%d %H:%M:%S")} {ruta} {json.dumps(d.get("usage"))} {str(cuerpo.get("description", cuerpo.get("character_id")))[:90]!r}\n')
            return d
        except urllib.error.HTTPError as e:
            if e.code not in (423, 429, 500, 502, 503, 504):
                raise RuntimeError(f'PixelLab contestó {e.code} en {ruta}: {e.read().decode(errors="replace")[:400]}')
        except (urllib.error.URLError, TimeoutError, ConnectionError):
            if cuerpo is not None and k > 3:
                raise
        time.sleep(10)
    raise RuntimeError(f'{ruta}: PixelLab no contesta')


def esperar(job):
    for _ in range(360):
        time.sleep(5); q = req('/background-jobs/' + job)
        if q['status'] == 'failed':
            raise RuntimeError(json.dumps(q)[:600])
        if q['status'] == 'completed':
            return q.get('last_response') or q
    raise RuntimeError(f'{job} no termina')


C.req, C.esperar = req, esperar


def persona(objeto, lado=64):
    """Un personaje del juego, calvo, con esa ropa: le muestra a PixelLab el tamaño, las proporciones y la prenda de la que sale la skin."""
    import cuadros as Q
    b = Q.sur(objeto); h = Q.cabeza(); im = Image.new('RGBA', (lado, lado)); y = lado - b.height - 4; hy = y + b.height - 38 - h.height
    im.alpha_composite(b, ((lado - b.width) // 2, y)); im.alpha_composite(h.crop((0, max(0, -hy), h.width, h.height)), ((lado - h.width) // 2, max(0, hy)))
    return im


def hojas():
    k = list(ROPA); return [k[i:i + 4] for i in range(0, len(k), 4)]


def diseno(n):
    p = f'{SAL}/diseno{n}.png'
    if os.path.exists(p):
        return
    claves = hojas()[n]; pedido = FIGURA + '\n'.join(f'Row {i + 1}: {ROPA[k][0]}.' for i, k in enumerate(claves))
    ims = C.con_estilo([persona(k) for k in claves], pedido, ESTILO, 41 + n); w, h = ims[0].size; o = Image.new('RGBA', (4 * w, -(-len(ims) // 4) * h))
    for k, i in enumerate(ims):
        o.paste(i, (k % 4 * w, k // 4 * h))
    o.save(p); print('hoja', n, claves, len(ims), ims[0].size, flush=True)


def elegido(k):
    n, f = divmod(list(ROPA).index(k), 4); c = ELEGIDO[k]
    h = Image.open(f'{SAL}/diseno{n}.png').convert('RGBA').crop((c * 64, f * 64, c * 64 + 64, f * 64 + 64))
    if k == 237:    # los cuchillos del cinto terminaban en una espada en la mano
        h = h.copy(); x = h.load()
        for i, j in ((i, j) for i in range(24, 33) for j in range(33, 43)):
            if x[i, j][3] and max(x[i, j][:3]) - min(x[i, j][:3]) < 40 and max(x[i, j][:3]) > 50 or 24 <= i <= 28 and j <= 36 and x[i, j][3]:
                x[i, j] = (30, 28, 32, 255)
    return h


DIRS = ('south', 'east', 'north', 'west')


def bajar(cid, d_):
    """El ZIP del personaje: south.png y south_1.png, como en el conjunto del Cuervo. Devuelve las direcciones que ya caminan."""
    z = zipfile.ZipFile(io.BytesIO(req(f'/characters/{cid}/zip', crudo=True))); os.makedirs(d_, exist_ok=True)
    for n in z.namelist():
        p = n.split('/')
        if n.endswith('.png') and '..' not in p:
            f = p[-1] if 'rotations' in p else f'{p[-2]}_{int(p[-1][6:-4])}.png'
            with open(f'{d_}/{os.path.basename(f)}', 'wb') as s:
                s.write(z.read(n))
    return [d for d in DIRS if os.path.exists(f'{d_}/{d}_5.png')]


def caminar(k):
    d_ = f'{SAL}/{k}'; ids = f'{SAL}/personajes.json'
    if all(os.path.exists(f'{d_}/{d}_5.png') for d in DIRS):
        return
    with _candado:
        cid = json.load(open(ids)).get(str(k)) if os.path.exists(ids) else None
    if not cid:
        d = req('/create-character-v3', {'description': ROPA[k][1] + ', bald bare head, empty hands', 'n_directions': 4, 'reference_image': C.b64(elegido(k)),
                                         'view': 'low top-down', 'seed': 1})
        cid = d['character_id']; esperar(d['background_job_id'])
        with _candado:
            t = json.load(open(ids)) if os.path.exists(ids) else {}
            t[str(k)] = cid
            json.dump(t, open(ids, 'w'), indent=0)
    # Con muchos pedidos a la vez entrega algunas direcciones sin caminar (y no las cobra): se piden de nuevo esas.
    for _ in range(4):
        faltan = [d for d in DIRS if d not in bajar(cid, d_)]
        if not faltan:
            break
        d = req('/characters/animations', {'character_id': cid, 'template_animation_id': 'walking-6-frames', 'mode': 'skeleton-v3', 'directions': faltan, 'seed': 3})
        for j in d['background_job_ids']:
            esperar(j)
    print(k, len(os.listdir(d_)), 'imágenes', flush=True)


GRUPOS = {'cascos': (CASCOS, 'headgear'), 'escudos': (ESCUDOS, 'shield'), 'ropa': ({k: v[1] for k, v in ROPA.items()}, 'empty outfit (only the clothes or armor, front view)')}


def iconos(que):
    p = f'{SAL}/iconos_{que}.png'
    if os.path.exists(p):
        return
    import cuadros as Q
    from faccion_pl import grilla
    cosas, nombre = GRUPOS[que]; k = list(cosas)
    pedido = CAB_ICONOS.format(nombre) + '\n'.join(f'{i // 2 + 1}{"b" if i % 2 else "a"}: {cosas[c]}.' for i, c in enumerate(k))
    assert len(pedido) <= 2000, len(pedido)
    ims = C.con_estilo([Q.cuadro(Q.D.g(c, 'GRHINDEX')) for c in k[:4]], pedido, EST_ICONOS, 51)
    grilla(ims[:64]).save(p); print(que, len(ims), flush=True)


def icono(c):
    que, lista = ('ropa', ROPA) if c in ROPA else ('cascos', CASCOS) if c in CASCOS else ('escudos', ESCUDOS | ESCUDOS_DE_MAS); n = list(lista).index(c) * 4 + ELEGIDO_ICONO[c]
    return Image.open(f'{SAL}/iconos_{que}.png').convert('RGBA').crop((n % 8 * 32, n // 8 * 32, n % 8 * 32 + 32, n // 8 * 32 + 32))


def puestos(que):
    """Cuatro cascos o escudos, dos filas de ocho dibujos de 24x24 para cada uno; con el número de un objeto (`casco601`), ése solo."""
    p = f'{SAL}/puesto_{que}.png'
    if os.path.exists(p):
        return
    import aoidx as a
    import set_glacial as S
    from faccion_pl import grilla
    es = que.startswith('casco'); cosas = CASCOS if es else ESCUDOS | ESCUDOS_DE_MAS; n = int(que.lstrip('acdeosu'))
    k = [n] if n in cosas else list(cosas)[n * 4:n * 4 + 4]
    filas = '\n'.join(f'Rows {i * 2 + 1} and {i * 2 + 2}: {cosas[c]} (reference image {i + 1}).' for i, c in enumerate(k)) if len(k) > 1 else f'All rows: {cosas[n]}.'
    est = C.en24(a.frame_img(S.CASCOS[22][2]), True) if es else C.en24(a.frame_img(a.grh_frames(S.ESCUDOS[23][2])[0]))
    ims = C.puestos([icono(c) for c in k], (CAB_CASCO if es else CAB_ESCUDO).format(filas), est, style_options={'color_palette': False})
    grilla(ims[:64]).save(p); print(que, k, len(ims), flush=True)


def main():
    os.makedirs(SAL, exist_ok=True); que, args = sys.argv[1], [int(x) if x.isdigit() else x for x in sys.argv[2:]]; mal = 0
    f, lista = {'diseno': (diseno, args or range(len(hojas()))), 'caminar': (caminar, args or list(ELEGIDO)), 'iconos': (iconos, args or list(GRUPOS)), 
                'puestos': (puestos, args or [f'casco{k}' for k in range(4)] + [f'escudo{k}' for k in range(4)])}[que]
    with ThreadPoolExecutor(3) as ex:
        for k, r in [(k, ex.submit(f, k)) for k in lista]:
            try:
                r.result()
            except Exception as e:
                mal += 1; print('MAL', k, repr(e)[:500], flush=True)
    sys.exit(mal)


if __name__ == '__main__':
    main()
