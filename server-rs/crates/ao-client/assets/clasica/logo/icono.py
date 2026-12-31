"""Ícono de LegionAO: la L del logo, con la letra del juego. Arma `assets/icono.ico` (el del .exe) y los tres
tamaños crudos RGBA que pide la ventana (`assets/icono-<n>.rgba`).

    python3 assets/clasica/logo/icono.py        (desde crates/ao-client; necesita Pillow)
"""
import os

from PIL import Image, ImageDraw, ImageFilter, ImageFont

AQUI = os.path.dirname(os.path.abspath(__file__))
ASSETS = os.path.dirname(os.path.dirname(AQUI))
LETRA = os.path.join(AQUI, 'AlmendraSC-Regular.ttf')
FONDO, BORDE, CLARO, BRILLO = (24, 32, 35, 255), (112, 128, 120, 255), (240, 240, 232, 255), (168, 92, 40)


def icono(n):
    g = max(4, 1024 // n) * n                         # se dibuja grande y se achica
    im = Image.new('RGBA', (g, g), BORDE)
    b = max(1, round(n / 26)) * g // n
    ImageDraw.Draw(im).rectangle([b, b, g - b - 1, g - b - 1], fill=FONDO)
    letra = ImageFont.truetype(LETRA, int(g * (0.98 if n > 24 else 1.08)))
    x0, y0, x1, y1 = letra.getbbox('L')
    pos = ((g - x1 - x0) / 2, (g - y1 - y0) / 2)
    capa = Image.new('RGBA', im.size, BRILLO + (0,))
    ImageDraw.Draw(capa).text(pos, 'L', font=letra, fill=BRILLO + (255,))
    im.alpha_composite(capa.filter(ImageFilter.GaussianBlur(g / 60)))
    ImageDraw.Draw(im).text(pos, 'L', font=letra, fill=CLARO, stroke_width=0 if n > 24 else g // 60, stroke_fill=CLARO)
    return im.resize((n, n), Image.LANCZOS)


if __name__ == '__main__':
    tamanos = [16, 24, 32, 48, 64, 128, 256]
    ims = [icono(n) for n in tamanos]
    ims[-1].save(os.path.join(ASSETS, 'icono.ico'), sizes=[(n, n) for n in tamanos], append_images=ims[:-1])
    for n in (16, 32, 64):
        with open(os.path.join(ASSETS, f'icono-{n}.rgba'), 'wb') as f:
            f.write(icono(n).tobytes())
