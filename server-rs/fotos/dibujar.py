"""De una foto a la cara propia de un personaje (D-553/D-554), con PixelLab.

1. PixelLab mira la foto y dice lo que se VE (color y largo de pelo, barba, anteojos, tono de piel). No se
   le pide nombre, edad ni origen; sólo si es claramente un chico, para no dibujarlo.
2. Redibuja con eso una cabeza del juego en sus cuatro direcciones, ampliada 4 veces, y se vuelve a 16×16.
   Los colores del pelo y los rasgos de la cara los corrige `retoque.py` (D-588).
3. Aparte, hace un retrato de 96×96 con la foto.

Cuesta 11 generaciones (1 es del retrato), o 21 si la cabeza sale incompleta y hay que pedirla de nuevo. Lo usan `servicio.py` (la foto que manda el jugador) y
`tools/foto_personaje.py` (a mano).
"""
import base64
import io
import json
import os
import re
import time
import urllib.error
import urllib.request

import numpy as np
from PIL import Image

import retoque

API = 'https://api.pixellab.ai/v2'
LADO, AMPLIA, RETRATO = 16, 4, 96
# En el orden de `race` (ao-data/src/consts.rs), desde 1.
RAZAS = ('humano', 'elfo', 'drow', 'gnomo', 'enano', 'orco')
# Las cabezas de las que parte el dibujo, que dan la forma, el tamaño y las orejas de la raza: en `bases.png`
# hay una por fila (norte, este, sur, oeste). Son de Cliente/Init/cabezas.ind.
BASES = [(r, f) for r in ('humano', 'elfo', 'drow', 'enano', 'gnomo', 'orco') for f in ('corto', 'largo', 'pelado')]
# `shows` va primero: sin eso, a una foto vacía le inventaba una cara.
PREGUNTA = '''This picture will be turned into a tiny fantasy game character. Describe only what is VISIBLE, for drawing.
Do not guess identity, name, age, ethnicity, religion or health. Answer ONLY with JSON:
{"shows": "<what the picture shows, few words>",
"faces": <how many human faces are clearly visible; 0 for a blank picture, an object, an animal or a landscape>, "small_child": <true only if the person is clearly a small child>,
"hair_color": "<one simple colour, as seen in good light>", "hair_hex": "<#rrggbb, average colour of the lit hair in the picture, or null>", "hair_length": "bald|shaved|short|medium|long",
"hair_style": "<few words>", "facial_hair": "none|stubble|moustache|goatee|short beard|full beard",
"facial_hair_color": "<one simple colour, or null>", "facial_hair_hex": "<#rrggbb, average colour of the lit beard or moustache, or null>", "skin_color": "very pale|pale|light tan|tan|olive|brown|dark brown", "eye_color": "<plain words>",
"glasses": "none|thin frame|thick frame|sunglasses", "glasses_color": "<#rrggbb of the frame, or null>", "headwear": "<colour and kind, or none>",
"extra": "<other visible features of the face itself, few words; never clothes, jewellery or background>"}'''


class Rechazada(Exception):
    """La foto no sirve: el texto es para el jugador."""


class NoSePudo(Exception):
    """Falló PixelLab. `sin_saldo`: no va a andar hasta que alguien lo arregle."""

    def __init__(self, m, sin_saldo=False):
        super().__init__(m)
        self.sin_saldo = sin_saldo


def pedir(ruta, cuerpo=None, clave=None, intentos=4):
    """Sin `clave` no manda autorización (en las sesiones de desarrollo la pone el proxy)."""
    cab = {'Content-Type': 'application/json', **({'Authorization': 'Bearer ' + clave} if clave else {})}
    datos = None if cuerpo is None else json.dumps(cuerpo).encode()
    for i in range(intentos):
        try:
            with urllib.request.urlopen(urllib.request.Request(API + ruta, data=datos, headers=cab), timeout=120) as x:
                return json.loads(x.read())
        except urllib.error.HTTPError as e:
            m = f'PixelLab contestó {e.code}: {e.read().decode(errors="replace")[:300]}'
            # Ocupado o caído un momento: esos pedidos no se cobran.
            if e.code not in (429, 502, 503, 529) or i == intentos - 1:
                raise NoSePudo(m, e.code in (401, 402, 403)) from None
        except (OSError, ValueError) as e:
            if i == intentos - 1:
                raise NoSePudo(f'sin respuesta de PixelLab: {e}') from None
        time.sleep(5 * (i + 1))


def saldo(clave=None):
    """Generaciones que quedan."""
    d = pedir('/balance', clave=clave, intentos=1)
    return float((d.get('subscription') or {}).get('generations') or 0)


def b64(im, formato='PNG'):
    b = io.BytesIO()
    im.save(b, formato)
    return {'type': 'base64', 'base64': base64.b64encode(b.getvalue()).decode(), 'format': formato.lower()}


def imagen(d):
    return Image.open(io.BytesIO(base64.b64decode(d['base64'].split(',', 1)[-1]))).convert('RGBA')


def achicar(im):
    """Cada bloque de AMPLIA×AMPLIA vuelve a un píxel: su color más repetido."""
    a = np.array(im)
    o = np.zeros((LADO, LADO, 4), np.uint8)
    for y in range(LADO):
        for x in range(LADO):
            b = a[y * AMPLIA:(y + 1) * AMPLIA, x * AMPLIA:(x + 1) * AMPLIA].reshape(-1, 4)
            v = b[b[:, 3] > 127]
            if len(v) * 2 < len(b):
                continue
            tono, cuantos = np.unique(v // 24, axis=0, return_counts=True)
            c = np.median(v[(v // 24 == tono[cuantos.argmax()]).all(1)], axis=0)[:3]
            # El negro puro es transparente en los gráficos del juego.
            o[y, x] = [*(np.maximum(c, 8) if c.max() < 8 else c), 255]
    return Image.fromarray(o)


def sin_hombros(im, base):
    """A veces dibuja también los hombros o el cuello de la ropa, que quedarían encima del cuerpo: abajo de
    todo no puede pasarse de la cabeza de la que partió."""
    a = np.array(im)
    b = np.array(base)[..., 3] > 127
    abajo = int(np.flatnonzero(b.any(1))[-1])
    a[abajo + 1:] = 0
    for y in (abajo - 1, abajo):
        x = np.flatnonzero(b[abajo - 1])
        a[y, :max(x[0] - 1, 0)] = 0
        a[y, x[-1] + 2:] = 0
    return Image.fromarray(a)


def rasgos(foto, clave=None):
    d = pedir('/image-to-text', {'image': b64(foto, 'JPEG'), 'prompt': PREGUNTA}, clave)
    try:
        r = json.loads(re.search(r'\{.*\}', d['text'], re.S).group(0))
        caras = int(r['faces'])
        r = {k: r.get(k) for k in ('hair_color', 'hair_length', 'hair_style', 'facial_hair', 'facial_hair_color', 'skin_color',
                                   'eye_color', 'glasses', 'headwear', 'extra', 'small_child', 'hair_hex', 'facial_hair_hex', 'glasses_color')}
    except (AttributeError, KeyError, TypeError, ValueError) as e:
        raise NoSePudo(f'no se entendió la descripción de la foto: {e}') from None
    if caras == 0:
        raise Rechazada('En la foto no se ve ninguna cara. Probá con otra, de frente y con buena luz. No perdiste el intento.')
    if caras > 1:
        raise Rechazada('En la foto se ve más de una cara. Encuadrá sólo la tuya. No perdiste el intento.')
    if r.pop('small_child') is True:
        raise Rechazada('La foto tiene que ser tuya, de una persona adulta. No perdiste el intento.')
    r = {k: str(v)[:80] if v else 'none' for k, v in r.items()}
    if r['hair_length'] == 'none':
        r['hair_length'] = 'short'
    return r


def forma(r):
    return 'pelado' if r['hair_length'] in ('bald', 'shaved') else 'largo' if r['hair_length'] in ('medium', 'long') else 'corto'


def describir(r, con_anteojos=True):
    p = [f"{r['hair_length']} {r['hair_color']} hair ({r['hair_style']})" if r['hair_length'] != 'bald' else 'bald head']
    if r['facial_hair'] != 'none':
        p.append(f"{r['facial_hair']}, {r['facial_hair_color'] if r['facial_hair_color'] != 'none' else r['hair_color']}")
    else:
        p.append('no beard, no moustache')
    p += [f"{r['skin_color']} skin", f"{r['eye_color']} eyes"]
    if con_anteojos and r['glasses'] != 'none':
        p.append('wearing sunglasses' if 'sun' in r['glasses'] else f"wearing {r['glasses']} glasses")
    if r['headwear'] != 'none':
        p.append(f"wearing {r['headwear']}")
    return ', '.join(p + ([r['extra']] if r['extra'] != 'none' else []))


def bases(raza, forma):
    hoja = Image.open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'bases.png')).convert('RGBA')
    y = BASES.index((raza, forma)) * LADO
    return [hoja.crop((x * LADO, y, (x + 1) * LADO, y + LADO)) for x in range(4)]


def completa(hoja, partida):
    """¿Dibujó las cabezas enteras? A veces, al sacar el fondo, se lleva un gorro blanco."""
    for k, b in enumerate(partida):
        falta = (np.array(b)[..., 3] > 127) & (np.array(hoja)[:, k * LADO:(k + 1) * LADO, 3] <= 127)
        if falta.sum() > (np.array(b)[..., 3] > 127).sum() * .2:
            return False
    return True


def completar(hoja, partida):
    """Lo que falta de la cabeza de la que partió, con el color más cercano."""
    a = np.array(hoja)
    for k, b in enumerate(partida):
        v = a[:, k * LADO:(k + 1) * LADO]
        ys, xs = np.nonzero(v[..., 3] > 127)
        if not len(ys):
            v[:] = np.array(b)
            continue
        for y, x in zip(*np.nonzero((np.array(b)[..., 3] > 127) & (v[..., 3] <= 127))):
            n = ((ys - y) ** 2 + (xs - x) ** 2).argmin()
            v[y, x] = v[ys[n], xs[n]]
    return Image.fromarray(a)


def cabeza(r, raza, clave=None):
    """La cabeza en 64×16: norte, este, sur, oeste."""
    f = forma(r)
    partida = bases(raza, f)
    hoja = dibujar_cabeza(r, raza, f, partida, clave)
    if not completa(hoja, partida):
        hoja = dibujar_cabeza(r, raza, f, partida, clave)
        if not completa(hoja, partida):
            hoja = completar(hoja, partida)
    return retoque.retocar(hoja, r, raza, f)


def dibujar_cabeza(r, raza, f, partida, clave):
    lado = LADO * AMPLIA
    # A las razas con cara humana los anteojos se los pone `retoque`: PixelLab los hacía como un antifaz.
    con_anteojos = (raza, f) not in retoque.FRENTE
    orejas = '' if raza in ('humano', 'enano') else ' Keep the ears and the skin of the original race.'
    d = pedir('/edit-images-v2', {
        'method': 'edit_with_text', 'image_size': {'width': lado, 'height': lado}, 'no_background': True,
        'edit_images': [{'image': b64(i.resize((lado, lado), 0)), 'width': lado, 'height': lado} for i in partida],
        'description': f'Redraw this character head as a person with: {describir(r, con_anteojos)}. Keep the same tiny floating head without neck, shoulders or clothes, '
                       f'same size, same position and same viewing direction in every image.{orejas} Back, sides and front of '
                       'the same person, flat colours, large square pixels like the original.'}, clave)
    trabajo = d['background_job_id']
    for _ in range(75):
        time.sleep(4)
        d = pedir('/background-jobs/' + trabajo, clave=clave)
        if d['status'] == 'completed':
            hoja = Image.new('RGBA', (LADO * 4, LADO))
            for k, x in enumerate(d['last_response']['images'][:4]):
                hoja.paste(sin_hombros(achicar(imagen(x)), partida[k]), (k * LADO, 0))
            return hoja
        if d['status'] == 'failed':
            raise NoSePudo('PixelLab no pudo hacer la cabeza.')
    raise NoSePudo('PixelLab tardó más de 5 minutos.')


def retrato(foto, clave=None):
    lado = min(foto.size)
    izq = (foto.width - lado) // 2
    f = foto.crop((izq, 0, izq + lado, lado)).resize((512, 512), Image.Resampling.LANCZOS)
    d = pedir('/image-to-pixelart', {'image': b64(f), 'image_size': {'width': 512, 'height': 512},
                                     'output_size': {'width': RETRATO, 'height': RETRATO}}, clave)
    return imagen(d['image'])


def dibujo(im):
    """Un dibujo de un `.cara` (`ao-protocol/src/cara.rs`): cuántos colores, los colores y un byte por píxel."""
    a = np.array(im.convert('RGBA'))
    visible = a[..., 3] > 127
    if len(np.unique(a[visible][:, :3], axis=0)) > 255:
        p = im.convert('RGB').quantize(255, dither=Image.Dither.NONE).convert('RGB')
        a[..., :3] = np.array(p)
    colores, cual = np.unique(a[visible][:, :3], axis=0, return_inverse=True)
    px = np.zeros(visible.shape, np.uint8)
    px[visible] = cual.reshape(-1) + 1
    return bytes([len(colores)]) + colores.astype(np.uint8).tobytes() + px.tobytes()


def cara(hoja, ret=None):
    """El archivo `.cara`."""
    if hoja.size != (LADO * 4, LADO) or ret and ret.size != (RETRATO, RETRATO):
        raise ValueError('la cabeza tiene que medir 64×16 y el retrato 96×96')
    return b'CARA1' + dibujo(hoja) + (dibujo(ret) if ret else b'\0')
