"""P-257 (C-286): arma `crates/ao-client/assets/conjuros.png`, los dibujos de los efectos de los hechizos, con lo que hizo PixelLab
(`conjuros_pl.py`). Va adentro del cliente nuevo: no usa números de gráficos y el .exe viejo no lo ve.

    python3 conjuros.py

La hoja mide 256 de ancho: 16 dibujos que vuelan (cuatro cuadros de 32, dos por fila), 16 símbolos de 32 (ocho por fila) y ocho círculos de
64 (cuatro por fila), en el orden de `conjuros_pl.py`, que es el de `conjuros.rs`.
"""
import os

from PIL import Image

from conjuros_pl import AQUI, CIRCULOS, SAL, SIMBOLOS, VUELAN

# Los cuadros que sirven de cada uno que vuela (en los otros el dibujo cambió de lugar o de forma).
CUADROS = {'hueso': (0, 1), 'roca': (1,), 'agua': (0, 1, 3), 'veneno': (0, 1), 'vacio': (0,), 'arcano': (0, 1, 3), 'lanza': (0, 1), 'daga': (0,)}


def acostada(i):
    """La daga salió en diagonal: se la gira para que apunte a la derecha, como el resto."""
    g = i.resize((256, 256), Image.NEAREST).rotate(-45, Image.BICUBIC).resize((32, 32), Image.BOX)
    return Image.merge('RGBA', (*g.split()[:3], g.getchannel('A').point(lambda a: 255 if a > 110 else 0)))


def main():
    v, s, c = (Image.open(f'{SAL}/{n}.png').convert('RGBA') for n in ('vuelan', 'simbolos', 'circulos'))
    o = Image.new('RGBA', (256, 448))
    for k, (n, _) in enumerate(VUELAN):
        sirven = CUADROS.get(n, (0, 1, 2, 3))
        for j in range(4):
            x, y = (k % 2 * 4 + sirven[j % len(sirven)]) * 32, k // 2 * 32; i = v.crop((x, y, x + 32, y + 32))
            o.paste(acostada(i) if n == 'daga' else i, ((k % 2 * 4 + j) * 32, y))
    for k in range(len(SIMBOLOS)):
        x, y = k % 2 * 128, k // 2 * 32; o.paste(s.crop((x, y, x + 32, y + 32)), (k % 8 * 32, 256 + k // 8 * 32))
    for k in range(len(CIRCULOS)):
        x, y = k % 2 * 128, k // 2 * 64; o.paste(c.crop((x, y, x + 64, y + 64)), (k % 4 * 64, 320 + k // 4 * 64))
    o.save(os.path.join(AQUI, '..', '..', 'crates', 'ao-client', 'assets', 'conjuros.png'), optimize=True)


if __name__ == '__main__':
    main()
