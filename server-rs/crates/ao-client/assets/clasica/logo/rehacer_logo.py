#!/usr/bin/env python3
"""Rehace los fondos con el nombre del juego dibujado (C-195).

    python3 -I rehacer_logo.py CARPETA_INTERFACES [NOMBRE]

CARPETA_INTERFACES es `Cliente/Interfaces` (no se toca). Escribe en `assets/clasica/`:

- `conectar.jpg`: el logo de arriba con NOMBRE y sin la dirección web de abajo a la derecha;
- `cuenta.jpg`: el logo de arriba con NOMBRE;
- `cargando.jpg` (C-283): el logo con NOMBRE, sin la dirección web ni el "Cargando...", para la pantalla de actualización;
- `creapj.jpg`: "Cover AO 1.3.2" del encabezado cambiado por NOMBRE (sin versión), y la
  etiqueta "Nombr" de la caja del familiar (cortada en el original) escrita entera.

El texto viejo se borra rellenando el fondo (`cv2.inpaint` y, en el encabezado de creapj,
interpolando fila por fila entre los bordes); el nuevo se escribe con Almendra SC (OFL, ver
`OFL-AlmendraSC.txt`), la más parecida de Google Fonts a la Morpheus de las imágenes del
juego: blanco plateado con bisel, contorno oscuro, sombra y (en los logos) halo claro.

Requiere Pillow, numpy y opencv-python-headless. Con NOMBRE por defecto "Legion AO" (el
cliente lo escribe "LegionAO" en los textos: `NOMBRE_JUEGO` en `src/app.rs`).
"""
import os, sys
import cv2, numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageFilter, ImageChops

AQUI = os.path.dirname(os.path.abspath(__file__))
FUENTE = os.path.join(AQUI, 'AlmendraSC-Regular.ttf')
SALIDA = os.path.dirname(AQUI)


def a_bgr(img):
    return cv2.cvtColor(np.array(img.convert('RGB')), cv2.COLOR_RGB2BGR)


def de_bgr(b):
    return Image.fromarray(cv2.cvtColor(b, cv2.COLOR_BGR2RGB))


def quitar_claro(img, caja, umbral=110, dil=9, radio=12):
    """Borra lo claro (letras, halo) dentro de caja con inpaint."""
    b = a_bgr(img)
    g = cv2.cvtColor(b, cv2.COLOR_BGR2GRAY)
    x0, y0, x1, y1 = caja
    m = np.zeros(g.shape, np.uint8)
    m[y0:y1, x0:x1] = (g[y0:y1, x0:x1] > umbral).astype(np.uint8) * 255
    m = cv2.dilate(m, np.ones((dil, dil), np.uint8))
    m[:y0, :] = 0; m[y1:, :] = 0; m[:, :x0] = 0; m[:, x1:] = 0
    return de_bgr(cv2.inpaint(b, m, radio, cv2.INPAINT_TELEA))


def quitar_fino(img, caja, dx_tex=-235, umbral=18, umbral_osc=22, med=21, radio=5):
    """Borra trazos de texto (claros y su sombra) sobre una textura y les devuelve el detalle
    fino de la misma franja corrida dx_tex."""
    b = a_bgr(img)
    g = cv2.cvtColor(b, cv2.COLOR_BGR2GRAY).astype(np.int16)
    x0, y0, x1, y1 = caja
    d = g - cv2.medianBlur(g.astype(np.uint8), med).astype(np.int16)
    m = np.zeros(g.shape, np.uint8)
    m[y0:y1, x0:x1] = (((d > umbral) | (d < -umbral_osc)).astype(np.uint8) * 255)[y0:y1, x0:x1]
    m = cv2.dilate(m, np.ones((3, 3), np.uint8), iterations=2)
    r = cv2.inpaint(b, m, radio, cv2.INPAINT_TELEA).astype(np.float32)
    src = b.astype(np.float32)
    det = np.roll(src - cv2.GaussianBlur(src, (0, 0), 2.0), -dx_tex, axis=1)
    mf = cv2.GaussianBlur(m.astype(np.float32) / 255, (0, 0), 1.5)[:, :, None]
    return de_bgr(np.clip(r + det * mf * 0.9, 0, 255).astype(np.uint8))


def tapar_filas(img, caja, ancho_borde=4, grano=2.0):
    """Rellena caja fila por fila interpolando entre el borde izquierdo y el derecho."""
    a = np.array(img.convert('RGB')).astype(np.float32)
    x0, y0, x1, y1 = caja
    rng = np.random.default_rng(7)
    t = np.linspace(0, 1, x1 - x0)[:, None]
    for y in range(y0, y1):
        izq = a[y, x0 - ancho_borde:x0].mean(0)
        der = a[y, x1:x1 + ancho_borde].mean(0)
        a[y, x0:x1] = izq * (1 - t) + der * t + rng.normal(0, grano, (x1 - x0, 3))
    return Image.fromarray(np.clip(a, 0, 255).astype(np.uint8))


def texto_logo(img, txt, cx, cy, tam, halo=True, contorno=3, bisel=70):
    """Texto plateado con bisel, contorno oscuro, sombra y halo, centrado en (cx, cy)."""
    W, H = img.size
    F = ImageFont.truetype(FUENTE, tam)
    m = Image.new('L', (W, H), 0)
    d = ImageDraw.Draw(m)
    bb = d.textbbox((0, 0), txt, font=F, anchor='ls')
    cap = d.textbbox((0, 0), 'L', font=F, anchor='ls')
    x = cx - (bb[2] - bb[0]) / 2 - bb[0]
    y = cy - cap[1] / 2
    d.text((x, y), txt, font=F, fill=255, anchor='ls')
    base = img.convert('RGBA')
    if halo:
        h = m.filter(ImageFilter.GaussianBlur(tam * 0.12)).point(lambda v: min(255, int(v * 1.6)))
        capa = Image.new('RGBA', (W, H), (235, 240, 245, 0))
        capa.putalpha(h.point(lambda v: int(v * 0.55)))
        base = Image.alpha_composite(base, capa)
    s = ImageChops.offset(m.filter(ImageFilter.GaussianBlur(2.2)), 3, 4)
    capa = Image.new('RGBA', (W, H), (0, 0, 0, 0))
    capa.putalpha(s.point(lambda v: int(v * 0.85)))
    base = Image.alpha_composite(base, capa)
    capa = Image.new('RGBA', (W, H), (18, 18, 20, 0))
    capa.putalpha(m.filter(ImageFilter.MaxFilter(contorno)))
    base = Image.alpha_composite(base, capa)
    # Relleno: degradé de blanco a plateado y bisel con la luz arriba a la izquierda.
    ty0, ty1 = m.getbbox()[1], m.getbbox()[3]
    t = np.clip((np.arange(H) - ty0) / max(1, ty1 - ty0), 0, 1)[:, None, None]
    col = np.broadcast_to(np.array([255, 255, 255]) * (1 - t) + np.array([205, 207, 214]) * t, (H, W, 3)).copy()
    mm = cv2.GaussianBlur(np.array(m).astype(np.float32) / 255, (0, 0), 1.2)
    luz = -(cv2.Sobel(mm, cv2.CV_32F, 1, 0, ksize=3) + cv2.Sobel(mm, cv2.CV_32F, 0, 1, ksize=3))
    col = np.clip(col - np.clip(luz, -1, 1)[:, :, None] * bisel, 0, 255)
    arr = np.zeros((H, W, 4), np.uint8)
    arr[..., :3] = col.astype(np.uint8)
    arr[..., 3] = np.array(m)
    return Image.alpha_composite(base, Image.fromarray(arr, 'RGBA')).convert('RGB')


def main():
    interfaces = sys.argv[1]
    nombre = sys.argv[2] if len(sys.argv) > 2 else 'Legion AO'
    abrir = lambda n: Image.open(os.path.join(interfaces, n)).convert('RGB')
    for n in ('conectar', 'cuenta'):
        im = quitar_claro(abrir(n + '.jpg'), (225, 8, 575, 100))
        if n == 'conectar':
            im = quitar_fino(im, (566, 566, 792, 598))
        texto_logo(im, nombre, 400, 52, 78).save(os.path.join(SALIDA, n + '.jpg'), quality=92)
    im = quitar_claro(abrir('cargando.jpg'), (130, 20, 665, 145), umbral=105, dil=11)
    im = quitar_claro(im, (205, 145, 595, 190), umbral=70, dil=7)
    im = quitar_claro(im, (270, 470, 530, 527), umbral=80, dil=9)
    texto_logo(im, nombre, 400, 80, 100).save(os.path.join(SALIDA, 'cargando.jpg'), quality=90)
    im = tapar_filas(abrir('creapj.jpg'), (52, 31, 232, 64))
    im = texto_logo(im, nombre, 130, 47, 32, halo=False, contorno=5, bisel=40)
    # La etiqueta "Nombr" de la caja del familiar (el arte la corta con el campo): "Nombre" entero.
    im = quitar_claro(im, (563, 63, 619, 87), umbral=95, dil=5, radio=6)
    texto_logo(im, 'Nombre', 588, 76, 17, halo=False, contorno=3, bisel=25).save(os.path.join(SALIDA, 'creapj.jpg'), quality=92)


if __name__ == '__main__':
    main()
