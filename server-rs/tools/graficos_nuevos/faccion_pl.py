"""Pedidos a PixelLab de los objetos de facción (P-80, P10 de PROPUESTA-FACCIONES.md).

Sólo lo corre quien tenga la API (la clave la pone el proxy de la sesión):
`python3 -I faccion_pl.py lote NOMBRE` pide un lote de íconos 32x32 (v2 `/generate-with-style-v2`,
con el estilo de los íconos del juego), `cabeza NOMBRE` las vistas de un casco y un gorro puestos y
`escudo NOMBRE` las de dos escudos (v2 `/generate-image-v2`, 24x24, con los íconos elegidos de
referencia). Cada pedido cuesta 10 generaciones y devuelve 64 dibujos; tarda 60-100 s y corre en
segundo plano: el `<nombre>.job` permite retomarlo sin volver a pagarlo. Las salidas quedan en
`pixellab/faccion/` (no se repiten si ya están) y cada llamada, con su costo, en
`pixellab/faccion/costos_pixellab.log`. `faccion.py` arma todo sin llamar a la API."""
import base64, io, json, os, sys, time, urllib.request
AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
from PIL import Image

API = 'https://api.pixellab.ai/v2'
PLD = os.path.join(AQUI, 'pixellab', 'faccion')
LOG = os.path.join(PLD, 'costos_pixellab.log')


def _req(path, body=None, timeout=180):
    data = None if body is None else json.dumps(body).encode()
    r = urllib.request.Request(API + path, data=data, method='GET' if body is None else 'POST',
                               headers={'Content-Type': 'application/json'})
    try:
        with urllib.request.urlopen(r, timeout=timeout) as resp:
            return resp.status, json.loads(resp.read())
    except urllib.error.HTTPError as e:
        return e.code, {'error': e.read().decode('utf-8', 'replace')[:600]}


def saldo():
    return _req('/balance')[1]['subscription']['generations']


def b64(im):
    buf = io.BytesIO(); im.convert('RGBA').save(buf, 'PNG')
    return {'type': 'base64', 'base64': base64.b64encode(buf.getvalue()).decode()}


def _imagenes(x):
    """Todas las imágenes base64 de una respuesta, en orden."""
    out = []
    if isinstance(x, dict):
        if isinstance(x.get('base64'), str):
            s = x['base64'].split(',')[-1]
            raw = base64.b64decode(s)
            if x.get('type') == 'rgba_bytes':
                w = x.get('width'); h = x.get('height') or len(raw) // 4 // w
                out.append(Image.frombytes('RGBA', (w, h), raw))
            else:
                out.append(Image.open(io.BytesIO(raw)).convert('RGBA'))
        else:
            for v in x.values(): out += _imagenes(v)
    elif isinstance(x, list):
        for v in x: out += _imagenes(v)
    return out


def trabajo(path, nombre, body, espera=600):
    """Pide un trabajo en segundo plano y espera sus imágenes."""
    antes = saldo()
    pend = os.path.join(PLD, nombre + '.job')  # si se corta la espera, la próxima vez lo retoma
    if os.path.exists(pend):
        st, d = 200, {'background_job_id': open(pend).read().strip()}
    else:
        st, d = _req(path, body)
    job = d.get('background_job_id')
    if job:
        open(pend, 'w').write(job)
    ims, estado = [], d
    if job:
        t0 = time.time()
        while time.time() - t0 < espera:
            time.sleep(6)
            st, j = _req('/background-jobs/' + job)
            estado = j.get('status')
            if estado == 'completed':
                ims = _imagenes(j.get('last_response')); break
            if estado == 'failed':
                estado = json.dumps(j)[:600]; break
    if job and (ims or estado != 'processing'):
        os.remove(pend)
    desp = saldo()
    sin = {k: v for k, v in body.items() if k not in ('style_images', 'first_frame', 'direction_images', 'reference_images', 'style_image')}
    with open(LOG, 'a', encoding='utf-8') as f:
        f.write(f"{time.strftime('%Y-%m-%d %H:%M:%S')} {path} {nombre} http={st} estado={estado} imagenes={len(ims)} "
                f"saldo {antes}->{desp} ({antes - desp:g}) {json.dumps(sin, ensure_ascii=False)}\n")
    print(nombre, st, estado if not ims else f'{len(ims)} imágenes', 'costo', antes - desp, 'saldo', desp)
    return ims


def grilla(ims, cols=8):
    w, h = ims[0].size
    W = Image.new('RGBA', (cols * w, ((len(ims) + cols - 1) // cols) * h))
    for k, im in enumerate(ims):
        W.alpha_composite(im, ((k % cols) * w, (k // cols) * h))
    return W


# ------------------------------------------------------------------ lotes de íconos (8x8 de 32x32)
ESTILO_ICONO = ('32x32 pixel art RPG inventory icons, dark one pixel outline, crisp shading, limited palette, '
                'no background')
CAB = ('Set of medieval fantasy RPG inventory icons for the {e}. One single item per icon, big, centered, '
       'filling the icon, easy to recognize at a glance.\n')
REFS_ICONO = (24545, 24481, 24631, 24090)  # Yelmo de Acero, Espada Celestial, Escudo Imperial +2, gorro

LOTES = {
    'armada_lote1': ('IMPERIAL ARMY: royal blue, polished silver and gold', 11, '''Row 1: long straight silver sword with golden winged crossguard and blue gem, diagonal.
Row 2: silver recurve bow with golden tips, blue grip and visible string.
Row 3: wizard staff, silver shaft topped by a golden sun holding a glowing blue orb, diagonal.
Row 4: short thin silver stiletto dagger with golden hilt and blue pommel, diagonal.
Row 5: closed silver knight helmet with golden trim and a tall blue plume, front view.
Row 6: tall pointed royal blue wizard hat with silver band and golden stars, wide brim.
Row 7: large royal blue kite shield with golden eagle and silver rim, front view.
Row 8: small round buckler of silver and blue with golden boss, front view.'''),
    'caos_lote1': ('CHAOS LEGION of demons: black iron, blood red and crimson, with thin bone or dark steel details', 11, '''Row 1: evil black greatsword with a jagged serrated blade, glowing red edge and horned spiked crossguard, diagonal.
Row 2: demonic black bow made of two curved horns with spikes, red grip and visible red string.
Row 3: twisted black staff topped by a horned skull with glowing red eyes, diagonal.
Row 4: curved wavy kris dagger, short crimson blade, black claw shaped hilt, diagonal.
Row 5: black iron demon helmet with two big curved horns and glowing red eye slits, front view.
Row 6: ragged black witch hat with crooked bent tip, crimson band and small bone skull, front view.
Row 7: black iron shield with jagged spiked edges and a red demon face, pointed bottom, front view.
Row 8: small crescent moon shaped black buckler with red spikes and a red eye in the center, front view.'''),
    'milicia_lote1': ('REPUBLIC MILITIA, humble citizen soldiers: orange cloth, brown leather, plain steel and wood', 11, '''Row 1: broad heavy steel falchion, wide single edged curved blade, brown leather grip with orange ribbon, diagonal.
Row 2: sturdy brown wooden longbow, simple D shaped arc, orange cloth wraps, leather grip and visible string.
Row 3: wooden walking staff with a hooked crook top holding a hanging amber orange lantern crystal, diagonal.
Row 4: wide hunting knife, short broad steel blade, thick brown leather handle with orange cord, diagonal.
Row 5: steel kettle hat helmet with wide flat brim, leather chin straps and an orange feather, front view.
Row 6: soft floppy brown leather hood hat with orange band and a feather, front view.
Row 7: tall rectangular orange and steel tower shield with a white hammer emblem and iron rivets, front view.
Row 8: small round wooden shield covered in brown leather with orange stripes and iron boss, front view.'''),
    'mixto_lote2': ('three rival armies; every row says the colors of its item', 23, '''Row 1: SHORT dagger, wide triangular silver blade barely longer than the handle, golden sun shaped guard, thick royal blue handle, diagonal, compact.
Row 2: small oval parade shield, royal blue with a golden star in the center and two short silver wings on its left and right sides, front view.
Row 3: small diamond shaped (rhombus) black iron shield with a spike on each of its four points and one glowing red eye in the center, front view.
Row 4: small black and crimson shield shaped like two bat wings joined by a red gem, front view.
Row 5: tall rectangular tower shield (roman scutum), flat top and flat bottom, straight long sides, orange wooden planks with a steel frame and a white hammer emblem, front view.
Row 6: broad heavy falchion sword, single edged blade that widens and curves near the tip, bright orange cloth wrapped grip with a hanging orange ribbon, diagonal.
Row 7: SHORT stubby hunting knife, wide leaf shaped steel blade barely longer than the handle, bright orange cord wrapped handle ending in an iron ring, diagonal, compact.
Row 8: tall royal blue mitre hat without brim, golden sun emblem on the front, golden band and silver trims, front view.'''),
}


def pedir_lote(nombre):
    import rediseno as R
    ejercito, semilla, filas = LOTES[nombre]
    salida = os.path.join(PLD, nombre + '.png')
    if os.path.exists(salida):
        print(nombre, 'ya está'); return
    ims = trabajo('/generate-with-style-v2', nombre, {
        'style_images': [{'image': b64(R.img(g)), 'width': 32, 'height': 32} for g in REFS_ICONO],
        'description': CAB.format(e=ejercito) + filas, 'style_description': ESTILO_ICONO,
        'no_background': True, 'seed': semilla})
    if ims:  # vienen 128: los 64 dos veces
        grilla(ims[:64]).save(salida)


# ------------------------------------------------------------------ puestos: 64 dibujos chicos por pedido
# (v2 `/generate-image-v2` con el ícono elegido como referencia y un casco del juego como estilo; el
# modelo no respeta el orden de las columnas, pero trae todas las vistas: se eligen a mano)
CAB_CABEZA = '''Tiny helmet sprites worn on the head of a 2D top-down RPG character, seen from the four walking directions. No head, no face, no body: only the headgear.
Columns 1 and 5: seen from the FRONT. Columns 2 and 6: PROFILE side view facing right. Columns 3 and 7: seen from BEHIND (back of the headgear, no eyes, no face opening). Columns 4 and 8: PROFILE side view facing left.
Rows 1 to 4: {casco} (first reference image).
Rows 5 to 8: {gorro} (second reference image).
Same size and same design in the whole row.'''
CABEZAS = {
    'caos_cabeza1': (('caos_lote1', 33), ('caos_lote1', 43), 11,
                     'the black iron demon helmet with two big curved dark red horns, bone crest on top and glowing red eye slits',
                     'the ragged black witch hat with crooked bent tip, crimson band and small bone skull on the side'),
    'armada_cabeza1': (('armada_lote1', 33), ('armada_lote1', 41), 11,
                       'the closed silver knight helmet with golden trims, golden T shaped visor and a big royal blue plume that falls backwards',
                       'the tall straight pointed royal blue wizard hat with golden stars, golden band and wide brim'),
    'milicia_cabeza1': (('milicia_lote1', 36), ('milicia_lote1', 43), 11,
                        'the steel kettle hat helmet, round dome with rivets and a wide flat brim, brown leather band and one bright orange feather on the side, without chin straps',
                        'the floppy pointed brown leather hat with folded tip, bright orange band and one orange feather on the side'),
}


CAB_ESCUDO = '''Tiny shield sprites carried on the arm of a 2D top-down RPG character. Only the shield: no person, no hand, no arm.
Columns 1, 2 and 3: seen from the FRONT. Columns 4, 5 and 6: turned THREE QUARTERS to the left, narrower. Columns 7 and 8: seen from BEHIND, the dark wooden inner side with leather straps, no emblem.
Rows 1 to 4: {normal} (first reference image).
Rows 5 to 8: {chico} (second reference image), smaller.
Same size and same design in the whole row.'''
ESCUDOS_P = {
    'armada_escudo1': (('armada_lote1', 51), ('mixto_lote2', 8), 11,
                       'the royal blue kite shield with a golden eagle and golden rim',
                       'the small oval royal blue shield with a golden star, golden rim and two short silver wings on its sides'),
    'caos_escudo1': (('caos_lote1', 50), ('mixto_lote2', 27), 11,
                     'the black iron shield with jagged spiked edges and a red demon face',
                     'the small black shield with a red gem in the center and two crimson bat wings on its sides'),
    'milicia_escudo1': (('mixto_lote2', 37), ('milicia_lote1', 59), 11,
                        'the tall rectangular tower shield of orange planks with steel frame, rivets and a white hammer emblem',
                        'the small round shield of brown and orange horizontal planks with an iron rim and iron boss'),
}


def ic(lote, k, t=32):
    im = Image.open(os.path.join(PLD, lote + '.png')).convert('RGBA'); n = im.width // t
    return im.crop(((k % n) * t, (k // n) * t, (k % n) * t + t, (k // n) * t + t))


def ref(im):
    return {'image': b64(im), 'size': {'width': im.width, 'height': im.height}}


def pedir_cabeza(nombre):
    import set_glacial as S, aoidx as a
    (l1, k1), (l2, k2), semilla, d1, d2 = CABEZAS[nombre]
    salida = os.path.join(PLD, nombre + '.png')
    if os.path.exists(salida):
        print(nombre, 'ya está'); return
    f = a.frame_img(S.CASCOS[22][2])  # Casco Nórdico de frente, a su tamaño
    est = Image.new('RGBA', (24, 24)); est.alpha_composite(f.crop(f.getbbox()).crop((0, 0, 24, 24)), (0, 0))
    ims = trabajo('/generate-image-v2', nombre, {
        'description': CAB_CABEZA.format(casco=d1, gorro=d2), 'image_size': {'width': 24, 'height': 24},
        'no_background': True, 'seed': semilla, 'reference_images': [ref(ic(l1, k1)), ref(ic(l2, k2))],
        'style_image': ref(est)})
    if ims:
        grilla(ims[:64]).save(salida)


def pedir_escudo(nombre):
    import set_glacial as S, aoidx as a
    (l1, k1), (l2, k2), semilla, d1, d2 = ESCUDOS_P[nombre]
    salida = os.path.join(PLD, nombre + '.png')
    if os.path.exists(salida):
        print(nombre, 'ya está'); return
    f = a.frame_img(a.grh_frames(S.ESCUDOS[23][2])[0])  # Escudo Mediano de frente, a su tamaño
    f = f.crop(f.getbbox()); est = Image.new('RGBA', (24, 24)); est.alpha_composite(f, ((24 - f.width) // 2, (24 - f.height) // 2))
    ims = trabajo('/generate-image-v2', nombre, {
        'description': CAB_ESCUDO.format(normal=d1, chico=d2), 'image_size': {'width': 24, 'height': 24},
        'no_background': True, 'seed': semilla, 'reference_images': [ref(ic(l1, k1)), ref(ic(l2, k2))],
        'style_image': ref(est), 'style_options': {'color_palette': False}})
    if ims:
        grilla(ims[:64]).save(salida)


if __name__ == '__main__':
    if sys.argv[1] == 'escudo':
        for n in sys.argv[2:]:
            pedir_escudo(n)
    if sys.argv[1] == 'cabeza':
        for n in sys.argv[2:]:
            pedir_cabeza(n)
    if sys.argv[1] == 'lote':
        for n in sys.argv[2:]:
            pedir_lote(n)
