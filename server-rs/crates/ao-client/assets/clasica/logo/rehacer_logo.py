#!/usr/bin/env python3
"""Rehace los fondos con el nombre del juego dibujado (C-195).

    python3 -I rehacer_logo.py CARPETA_INTERFACES [NOMBRE]

CARPETA_INTERFACES es `Cliente/Interfaces` (no se toca). Escribe en `assets/clasica/`:

- `conectar.jpg`: el logo de arriba con NOMBRE y sin la dirección web de abajo a la derecha;
- `cuenta.jpg`: el logo de arriba con NOMBRE;
- `../lanzador/fondo.jpg` y `../lanzador/logo.png` (C-309): la pintura del castillo sin letras, al doble, y el logo con
  NOMBRE suelto, para el lanzador;
- `creapj.jpg`: "Cover AO 1.3.2" del encabezado cambiado por NOMBRE (sin versión), y la
  etiqueta "Nombr" de la caja del familiar (cortada en el original) escrita entera.

La pintura del castillo sin letras sale de dos imágenes del juego que tienen el logo en distinto lugar (`pintura`). En
`creapj` el texto viejo se borra rellenando el fondo (`cv2.inpaint` y, en el encabezado, interpolando fila por fila entre
los bordes); el nuevo se escribe con Almendra SC (OFL, ver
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


def pintura(abrir):
    """El castillo sin una letra: `Presentacion.jpg` tiene el logo en el medio y `cargando.jpg`, arriba y abajo. Lo demás es
    igual píxel por píxel."""
    a, b = (np.array(abrir(n)).astype(np.float32) for n in ('cargando.jpg', 'Presentacion.jpg'))
    m = np.zeros(600, np.float32)
    m[218:378] = 1
    m = np.convolve(m, np.ones(9) / 9, 'same')[:, None, None]
    return Image.fromarray(np.clip(b * (1 - m) + a * m, 0, 255).astype(np.uint8))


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


def logo_suelto(txt, tam):
    """El logo sobre transparente: se dibuja sobre negro y sobre blanco y de la diferencia sale la opacidad."""
    W, H = int(tam * 5.2), int(tam * 1.35)
    n, b = (np.array(texto_logo(Image.new('RGB', (W, H), (v,) * 3), txt, W / 2, H / 2, tam, halo=False)).astype(np.float32)
            for v in (0, 255))
    alfa = np.clip(255 - (b - n).mean(2), 0, 255)
    col = np.where(alfa[..., None] > 0, n * 255 / np.maximum(alfa[..., None], 1), 0)
    im = Image.fromarray(np.dstack([np.clip(col, 0, 255), alfa]).astype(np.uint8), 'RGBA')
    return im.crop(im.getchannel('A').point(lambda v: 255 if v > 8 else 0).getbbox())


def main():
    interfaces = sys.argv[1]
    nombre = sys.argv[2] if len(sys.argv) > 2 else 'Legion AO'
    abrir = lambda n: Image.open(os.path.join(interfaces, n)).convert('RGB')
    castillo = pintura(abrir)
    for n in ('conectar', 'cuenta'):
        im = abrir(n + '.jpg')
        # Alrededor de los paneles es la misma pintura: donde había letras se pone la limpia.
        for caja in [(200, 4, 600, 104)] + ([(664, 560, 800, 600), (560, 568, 664, 600)] if n == 'conectar' else []):
            im.paste(castillo.crop(caja), caja[:2])
        texto_logo(im, nombre, 400, 52, 78).save(os.path.join(SALIDA, n + '.jpg'), quality=92)
    lanzador = os.path.join(os.path.dirname(SALIDA), 'lanzador')
    castillo.resize((1600, 1200), Image.LANCZOS).filter(ImageFilter.UnsharpMask(2.2, 70, 2)).save(
        os.path.join(lanzador, 'fondo.jpg'), quality=86)
    logo_suelto(nombre, 132).save(os.path.join(lanzador, 'logo.png'))
    im = tapar_filas(abrir('creapj.jpg'), (52, 31, 232, 64))
    im = texto_logo(im, nombre, 130, 47, 32, halo=False, contorno=5, bisel=40)
    # La etiqueta "Nombr" de la caja del familiar (el arte la corta con el campo): "Nombre" entero.
    im = quitar_claro(im, (563, 63, 619, 87), umbral=95, dil=5, radio=6)
    texto_logo(im, 'Nombre', 588, 76, 17, halo=False, contorno=3, bisel=25).save(os.path.join(SALIDA, 'creapj.jpg'), quality=92)


if __name__ == '__main__':
    main()
