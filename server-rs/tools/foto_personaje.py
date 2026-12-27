#!/usr/bin/env python3
"""Prueba de "armar el personaje con una foto" (P-178): de una foto a una cabeza del juego y un retrato.

    foto_personaje.py FOTO SALIDA [--raza humano|elfo|drow|enano|gnomo|orco] [--sin-retrato]
    foto_personaje.py --armar SALIDA     (sólo vuelve a escribir `personaje.cara` con los PNG de SALIDA)

1. PixelLab mira la foto y dice lo que se VE (color y largo de pelo, barba, anteojos, tono de piel). No se
   le pide nombre, edad ni origen.
2. Redibuja con eso una cabeza del juego en sus cuatro direcciones, ampliada 4 veces, y se vuelve a 16×16.
3. Aparte, hace un retrato de 96×96 con la foto.

En SALIDA quedan `cabeza.png` (64×16: norte, este, sur, oeste), `retrato.png`, `rasgos.json`, `muestra.png` y
`personaje.cara` (D-553), que es lo que el staff carga en el juego con `/CARA nombre`. Los PNG se pueden
retocar a mano y volver a armar con `--armar`.
La foto se achica y se manda sin los datos del archivo (lugar, fecha, teléfono); no se guarda. Cuesta 11
generaciones (1 es del retrato). La clave la pone el proxy de la sesión.
"""
import argparse
import base64
import io
import json
import os
import re
import sys
import time
import urllib.error
import urllib.request

import numpy as np
from PIL import Image, ImageOps

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), 'graficos_nuevos'))
import aoidx  # noqa: E402

API = 'https://api.pixellab.ai/v2'
LADO, AMPLIA = 16, 4
# Cabeza de la que parte el dibujo: da la forma, el tamaño y las orejas de la raza.
BASES = {
    'humano': {'corto': 8, 'largo': 78, 'pelado': 20},
    'elfo': {'corto': 102, 'largo': 179, 'pelado': 111},
    'drow': {'corto': 208, 'largo': 213, 'pelado': 212},
    'enano': {'corto': 309, 'largo': 373, 'pelado': 306},
    'gnomo': {'corto': 401, 'largo': 481, 'pelado': 409},
    'orco': {'corto': 512, 'largo': 514, 'pelado': 509},
}
PREGUNTA = '''This picture will be turned into a tiny fantasy game character. Describe only what is VISIBLE, for drawing.
Do not guess identity, name, age, ethnicity, religion or health. Answer ONLY with JSON:
{"faces": <number of human faces>, "hair_color": "<one simple colour, as seen in good light>", "hair_length": "bald|shaved|short|medium|long",
"hair_style": "<few words>", "facial_hair": "none|stubble|moustache|goatee|short beard|full beard",
"facial_hair_color": "<one simple colour, or null>", "skin_color": "very pale|pale|light tan|tan|olive|brown|dark brown", "eye_color": "<plain words>",
"glasses": "<colour and shape, or none>", "headwear": "<colour and kind, or none>",
"extra": "<other visible features that make the face recognisable, few words>"}'''


def pedir(ruta, cuerpo=None):
    r = urllib.request.Request(API + ruta, data=None if cuerpo is None else json.dumps(cuerpo).encode(),
                               headers={'Content-Type': 'application/json'})
    try:
        with urllib.request.urlopen(r, timeout=120) as x:
            return json.loads(x.read())
    except urllib.error.HTTPError as e:
        sys.exit(f'PixelLab contestó {e.code}: {e.read().decode(errors="replace")[:400]}')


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


def rasgos(foto):
    d = pedir('/image-to-text', {'image': b64(foto, 'JPEG'), 'prompt': PREGUNTA})
    r = json.loads(re.search(r'\{.*\}', d['text'], re.S).group(0))
    if r['faces'] != 1:
        sys.exit(f"La foto tiene que mostrar una sola cara (se ven {r['faces']}).")
    return r


def describir(r):
    p = [f"{r['hair_length']} {r['hair_color']} hair ({r['hair_style']})" if r['hair_length'] != 'bald' else 'bald head']
    if r['facial_hair'] != 'none':
        p.append(f"{r['facial_hair']}, {r['facial_hair_color'] or r['hair_color']}")
    else:
        p.append('no beard, no moustache')
    p += [f"{r['skin_color']} skin", f"{r['eye_color']} eyes"]
    p += [f"wearing {r[k]}" + (' glasses' if k == 'glasses' else '') for k in ('glasses', 'headwear') if r[k] not in (None, 'none')]
    return ', '.join(p + ([r['extra']] if r['extra'] else []))


def cabezas(n):
    fila = aoidx.leer_ind(aoidx.CLI + '/Init/cabezas.ind', 4)[n]
    return [aoidx.frame_img(aoidx.grh_frames(g)[0]) for g in fila]


def dibujar(r, raza):
    forma = 'pelado' if r['hair_length'] in ('bald', 'shaved') else 'largo' if r['hair_length'] in ('medium', 'long') else 'corto'
    base = [i.resize((LADO * AMPLIA,) * 2, 0) for i in cabezas(BASES[raza][forma])]
    lado = LADO * AMPLIA
    orejas = '' if raza in ('humano', 'enano') else ' Keep the ears and the skin of the original race.'
    d = pedir('/edit-images-v2', {
        'method': 'edit_with_text', 'image_size': {'width': lado, 'height': lado}, 'no_background': True,
        'edit_images': [{'image': b64(i), 'width': lado, 'height': lado} for i in base],
        'description': f'Redraw this character head as a person with: {describir(r)}. Keep the same tiny floating head without neck, '
                       f'same size, same position and same viewing direction in every image.{orejas} Back, sides and front of '
                       'the same person, flat colours, large square pixels like the original.'})
    trabajo = d['background_job_id']
    for _ in range(60):
        time.sleep(4)
        d = pedir('/background-jobs/' + trabajo)
        if d['status'] == 'completed':
            return base, [achicar(imagen(x)) for x in d['last_response']['images']]
        if d['status'] == 'failed':
            sys.exit('PixelLab no pudo hacer la cabeza.')
    sys.exit('PixelLab tardó más de 4 minutos.')


def retrato(foto):
    lado = min(foto.size)
    izq = (foto.width - lado) // 2
    f = foto.crop((izq, 0, izq + lado, lado)).resize((512, 512))
    d = pedir('/image-to-pixelart', {'image': b64(f), 'image_size': {'width': 512, 'height': 512},
                                     'output_size': {'width': 96, 'height': 96}})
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


def armar(salida):
    cabeza = Image.open(os.path.join(salida, 'cabeza.png'))
    if cabeza.size != (LADO * 4, LADO):
        sys.exit('cabeza.png tiene que medir 64×16.')
    b = b'CARA1' + dibujo(cabeza)
    r = os.path.join(salida, 'retrato.png')
    if os.path.exists(r):
        retrato = Image.open(r)
        if retrato.size != (96, 96):
            sys.exit('retrato.png tiene que medir 96×96.')
        b += dibujo(retrato)
    else:
        b += b'\0'
    p = os.path.join(salida, 'personaje.cara')
    open(p, 'wb').write(b)
    return p


def main():
    if sys.argv[1:2] == ['--armar'] and len(sys.argv) == 3:
        return print(armar(sys.argv[2]))
    a = argparse.ArgumentParser()
    a.add_argument('foto')
    a.add_argument('salida')
    a.add_argument('--raza', choices=BASES, default='humano')
    a.add_argument('--sin-retrato', action='store_true')
    a = a.parse_args()
    foto = ImageOps.exif_transpose(Image.open(a.foto)).convert('RGB')
    foto.thumbnail((768, 768))
    foto = Image.fromarray(np.array(foto))  # sin los datos del archivo
    os.makedirs(a.salida, exist_ok=True)
    r = rasgos(foto)
    json.dump(r, open(os.path.join(a.salida, 'rasgos.json'), 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    base, caras = dibujar(r, a.raza)
    hoja = Image.new('RGBA', (LADO * 4, LADO))
    for k, c in enumerate(caras):
        hoja.paste(c, (k * LADO, 0))
    hoja.save(os.path.join(a.salida, 'cabeza.png'))
    muestra = Image.new('RGB', (620, 260), (90, 110, 80))
    chica = foto.copy()
    chica.thumbnail((170, 240))
    muestra.paste(chica, (10, 10))
    if not a.sin_retrato:
        cara = retrato(foto)
        cara.save(os.path.join(a.salida, 'retrato.png'))
        grande = cara.resize((192, 192), 0)
        muestra.paste(grande, (190, 10), grande)
    for k, c in enumerate(caras):
        c = c.resize((96, 96), 0)
        muestra.paste(c, (400 + k % 2 * 105, 10 + k // 2 * 110), c)
    muestra.save(os.path.join(a.salida, 'muestra.png'))
    armar(a.salida)
    print(json.dumps(r, ensure_ascii=False))


if __name__ == '__main__':
    main()
