#!/usr/bin/env python3
"""La cara propia de un personaje, a mano (D-553). El jugador la hace solo desde la tienda (D-554).

    foto_personaje.py FOTO SALIDA [--raza humano|elfo|drow|enano|gnomo|orco] [--sin-retrato]
    foto_personaje.py --armar SALIDA     (sólo vuelve a escribir `personaje.cara` con los PNG de SALIDA)

En SALIDA quedan `cabeza.png` (64×16: norte, este, sur, oeste), `retrato.png`, `rasgos.json`, `muestra.png` y
`personaje.cara`, que es lo que el staff carga en el juego con `/CARA nombre`. Los PNG se pueden retocar a mano
y volver a armar con `--armar`. Cómo se dibuja, en `fotos/dibujar.py`.
La foto se achica y se manda sin los datos del archivo (lugar, fecha, teléfono); no se guarda. La clave la pone
el proxy de la sesión o la variable PIXELLAB_CLAVE.
"""
import argparse
import json
import os
import sys

import numpy as np
from PIL import Image, ImageOps

sys.path.insert(0, os.path.join(os.path.dirname(os.path.abspath(__file__)), '..', 'fotos'))
import dibujar  # noqa: E402

LADO = dibujar.LADO


def armar(salida):
    r = os.path.join(salida, 'retrato.png')
    b = dibujar.cara(Image.open(os.path.join(salida, 'cabeza.png')), Image.open(r) if os.path.exists(r) else None)
    p = os.path.join(salida, 'personaje.cara')
    open(p, 'wb').write(b)
    return p


def main():
    if sys.argv[1:2] == ['--armar'] and len(sys.argv) == 3:
        return print(armar(sys.argv[2]))
    a = argparse.ArgumentParser()
    a.add_argument('foto')
    a.add_argument('salida')
    a.add_argument('--raza', choices=dibujar.RAZAS, default='humano')
    a.add_argument('--sin-retrato', action='store_true')
    a = a.parse_args()
    clave = os.environ.get('PIXELLAB_CLAVE')
    foto = ImageOps.exif_transpose(Image.open(a.foto)).convert('RGB')
    foto.thumbnail((768, 768))
    foto = Image.fromarray(np.array(foto))  # sin los datos del archivo
    os.makedirs(a.salida, exist_ok=True)
    try:
        r = dibujar.rasgos(foto, clave)
        json.dump(r, open(os.path.join(a.salida, 'rasgos.json'), 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
        hoja = dibujar.cabeza(r, a.raza, clave)
        hoja.save(os.path.join(a.salida, 'cabeza.png'))
        ret = None if a.sin_retrato else dibujar.retrato(foto, clave)
    except (dibujar.Rechazada, dibujar.NoSePudo) as e:
        sys.exit(str(e))
    muestra = Image.new('RGB', (620, 260), (90, 110, 80))
    chica = foto.copy()
    chica.thumbnail((170, 240))
    muestra.paste(chica, (10, 10))
    if ret:
        ret.save(os.path.join(a.salida, 'retrato.png'))
        grande = ret.resize((192, 192), 0)
        muestra.paste(grande, (190, 10), grande)
    for k in range(4):
        c = hoja.crop((k * LADO, 0, (k + 1) * LADO, LADO)).resize((96, 96), 0)
        muestra.paste(c, (400 + k % 2 * 105, 10 + k // 2 * 110), c)
    muestra.save(os.path.join(a.salida, 'muestra.png'))
    armar(a.salida)
    print(json.dumps(r, ensure_ascii=False))


if __name__ == '__main__':
    main()
