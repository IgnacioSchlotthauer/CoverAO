"""Los pedidos a PixelLab del conjunto del Cuervo (ver `cuervo.py`, que arma los gráficos con lo que
devolvieron). Gasta créditos: correr sólo para hacer otro conjunto, cambiando los textos.

    python3 cuervo_pl.py diseno SALIDA      16 personajes para elegir (10 generaciones)
    python3 cuervo_pl.py caminar DISENO.png SALIDA   las 4 direcciones y la caminata (1 + 12)
    python3 cuervo_pl.py iconos SALIDA      8 filas de íconos (10)
    python3 cuervo_pl.py puestos SALIDA     yelmo, capucha y escudo en las 4 direcciones (10 + 10)

Un conjunto completo con dos cuerpos costó 77 generaciones y unos diez minutos. La clave la pone el proxy
de la sesión. El ZIP del personaje se baja de la API: las direcciones sueltas de las imágenes dan 403.
"""
import base64, io, json, os, sys, time, urllib.error, urllib.request, zipfile
AQUI = os.path.dirname(os.path.abspath(__file__)); sys.path.insert(0, AQUI)
from PIL import Image
import aoidx as a
import rediseno as R
import set_glacial as S
from faccion_pl import CAB_CABEZA, CAB_ESCUDO, grilla

API = 'https://api.pixellab.ai/v2'
VESTIDO = '''The outfit is the RAVEN KNIGHT armor: elegant full plate armor of blackened steel with thin polished silver edges, shoulder pads made of layered black raven feathers, a silver raven head emblem on the chest, dark teal cloth tabard and a long tattered cape of black feathers with dark teal shine, black steel boots with silver knees. Dark, noble, detailed, high contrast between the silver trims and the black plates.'''
FIGURA = '''Full body game character sprite, facing the camera (south), standing straight, arms hanging at the sides, EMPTY HANDS, no weapon, no shield. Bald head with bare face, NO helmet, NO hood, NO hair.
'''
ICONOS = '''Set of medieval fantasy RPG inventory icons for the RAVEN KNIGHT set: blackened steel, polished silver edges, black feathers with dark teal shine, small teal gems. One single item per icon, big, centered, filling the icon, easy to recognize at a glance.
Row 1: elegant long straight sword, bright silver blade with a black fuller, crossguard shaped like two spread raven wings in black steel, teal gem pommel, diagonal.
Row 2: long wizard staff of black wood topped by a silver raven perched with spread wings holding a glowing teal crystal, diagonal.
Row 3: short curved dagger, silver blade shaped like a feather, black grip, raven head pommel, diagonal.
Row 4: closed black steel knight helmet with a silver raven beak visor and black feather crest, front view.
Row 5: black cloth pointed hood with silver trim, small raven skull brooch and black feathers on the sides, front view, empty inside.
Row 6: black steel kite shield with silver rim and a big silver raven with spread wings in the center, front view.
Row 7: black steel breastplate armor with large black feather shoulder pads and a silver raven head emblem on the chest, no person, front view.
Row 8: long dark teal and black robe with silver trims and a feathered shoulder cape, no person, front view.'''
YELMO = 'the closed black steel raven helmet with a long pointed silver beak visor and a black feather crest that falls backwards'
CAPUCHA = 'the black cloth pointed hood with silver trim around the face opening, small skull brooch and black feathers on the sides'
ESCUDO = ('the black steel kite shield with silver rim and a silver raven with spread wings', 'the same black shield with silver rim and silver raven')


def req(ruta, cuerpo=None, crudo=False):
    r = urllib.request.Request(API + ruta, data=None if cuerpo is None else json.dumps(cuerpo).encode(), headers={'Content-Type': 'application/json'})
    try:
        with urllib.request.urlopen(r, timeout=120) as x:
            d = x.read(); return d if crudo else json.loads(d)
    except urllib.error.HTTPError as e:
        sys.exit(f'PixelLab contestó {e.code}: {e.read().decode(errors="replace")[:400]}')


def esperar(job):
    while True:
        time.sleep(5); q = req('/background-jobs/' + job)
        if q['status'] == 'failed':
            sys.exit(json.dumps(q)[:600])
        if q['status'] == 'completed':
            return q.get('last_response') or q


def b64(im):
    b = io.BytesIO(); im.save(b, 'PNG'); return {'type': 'base64', 'base64': base64.b64encode(b.getvalue()).decode(), 'format': 'png'}


def imagenes(d):
    out = []
    for x in d['images']:
        raw = base64.b64decode(x['base64'].split(',', 1)[-1])
        out.append(Image.frombytes('RGBA', (x['width'], len(raw) // 4 // x['width']), raw) if x.get('type') == 'rgba_bytes' else Image.open(io.BytesIO(raw)).convert('RGBA'))
    return out


def con_estilo(estilo, desc, desc_estilo, semilla):
    d = req('/generate-with-style-v2', {'style_images': [{'image': b64(i), 'width': i.width, 'height': i.height} for i in estilo], 'description': desc,
                                        'style_description': desc_estilo, 'no_background': True, 'seed': semilla})
    return imagenes(esperar(d['background_job_id']))


def personaje(cuerpo, lado=64):
    """Un personaje del juego, calvo: le muestra a PixelLab el tamaño y las proporciones."""
    fr, c = a.body_frames(cuerpo); b = fr[2][0]; h = a.frame_img(a.grh_frames(a.leer_ind(a.CLI + '/Init/cabezas.ind', 4)[20][2])[0])
    im = Image.new('RGBA', (lado, lado)); y = lado - b.height - 4; hy = y + b.height + c[5] - h.height
    im.alpha_composite(b, ((lado - b.width) // 2, y)); im.alpha_composite(h.crop((0, max(0, -hy), h.width, h.height)), ((lado - h.width) // 2, max(0, hy)))
    return im


def puestos(refs, desc, estilo, **extra):
    r = lambda im: {'image': b64(im), 'size': {'width': im.width, 'height': im.height}}
    d = req('/generate-image-v2', {'description': desc, 'image_size': {'width': 24, 'height': 24}, 'no_background': True, 'seed': 11,
                                   'reference_images': [r(i) for i in refs], 'style_image': r(estilo), **extra})
    return imagenes(esperar(d['background_job_id']))


def en24(f, arriba=False):
    f = f.crop(f.getbbox()).crop((0, 0, 24, 24)) if arriba else f.crop(f.getbbox()); e = Image.new('RGBA', (24, 24))
    e.alpha_composite(f, (0, 0) if arriba else ((24 - f.width) // 2, (24 - f.height) // 2)); return e


def main():
    que, sal = sys.argv[1], sys.argv[-1]; os.makedirs(sal, exist_ok=True)
    if que == 'diseno':
        ims = con_estilo([personaje(b) for b in (106, 107, 94, 1)], FIGURA + VESTIDO, 'small 64x64 pixel art RPG character, dark one pixel outline, '
                         'thin realistic body proportions, about 49 pixels tall, limited palette, no background', 7)
        for k, i in enumerate(ims):
            i.save(f'{sal}/diseno_{k:02}.png')
    elif que == 'caminar':
        d = req('/create-character-v3', {'description': 'knight in black feathered plate armor with a bald bare head, empty hands', 'n_directions': 4,
                                         'reference_image': b64(Image.open(sys.argv[2]).convert('RGBA')), 'view': 'low top-down', 'seed': 1})
        cid = d['character_id']; esperar(d['background_job_id'])
        d = req('/characters/animations', {'character_id': cid, 'template_animation_id': 'walking-6-frames', 'mode': 'skeleton-v3',
                                           'directions': ['south', 'east', 'north', 'west'], 'seed': 3})
        for j in d['background_job_ids']:
            esperar(j)
        z = zipfile.ZipFile(io.BytesIO(req(f'/characters/{cid}/zip', crudo=True)))
        for n in z.namelist():
            p = n.split('/')
            if n.endswith('.png') and '..' not in p:  # norte.png y north_1.png, como los lee cuervo.py
                f = p[-1] if 'rotations' in p else f'{p[-2]}_{int(p[-1][6:-4])}.png'; open(f'{sal}/{os.path.basename(f)}', 'wb').write(z.read(n))
    elif que == 'iconos':
        grilla(con_estilo([R.img(g) for g in (24545, 24481, 24631, 24090)], ICONOS, '32x32 pixel art RPG inventory icons, dark one pixel outline, '
                          'crisp shading, limited palette, no background', 11)[:64]).save(f'{sal}/cuervo_iconos.png')
    elif que == 'puestos':
        import cuervo as C
        ic = lambda k: C.dibujo('cuervo_iconos', k)
        grilla(puestos([ic(27), ic(32)], CAB_CABEZA.format(casco=YELMO, gorro=CAPUCHA), en24(a.frame_img(S.CASCOS[22][2]), True))[:64]).save(f'{sal}/cuervo_cabeza.png')
        grilla(puestos([ic(40), ic(43)], CAB_ESCUDO.format(normal=ESCUDO[0], chico=ESCUDO[1]), en24(a.frame_img(a.grh_frames(S.ESCUDOS[23][2])[0])),
                       style_options={'color_palette': False})[:64]).save(f'{sal}/cuervo_escudo.png')


if __name__ == '__main__':
    main()
