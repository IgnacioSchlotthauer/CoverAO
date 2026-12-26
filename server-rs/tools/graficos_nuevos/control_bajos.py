"""D-523 (P-126): íconos de Enredar, Soltarse, Traba, Boleadoras y Boleadoras Reforzadas.
Los pergaminos son el original de Inmovilizar (GrhIndex 26048) con las puntas de otro color, como los
demás del juego; las boleadoras están dibujadas acá (PixelLab las hacía como espadas).
`python3 -I control_bajos.py` escribe los BMP y las líneas de graficos-nuevos.txt (idempotente)."""
import colorsys, os, sys
AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI); sys.path.insert(0, os.path.join(AQUI, '..'))
import numpy as np
from PIL import Image

RAIZ = os.path.join(AQUI, '..', '..', '..', 'cliente-editado')


def pergamino(tono, sat, luz):
    """El pergamino de Inmovilizar con lo violeta (las puntas) en otro tono."""
    import iconos_unicos as U
    a = np.array(U.icono(26048).convert('RGBA')).copy()
    for y in range(32):
        for x in range(32):
            r, g, b = (a[y, x, :3] / 255.0).tolist()
            h, s, v = colorsys.rgb_to_hsv(r, g, b)
            if s > 0.15 and 0.55 < h < 0.95:
                a[y, x, :3] = [round(c * 255) for c in colorsys.hsv_to_rgb(tono / 360, min(1, s * sat), min(1, v * luz))]
    return a


def boleadoras(bola, brillo, sombra, cuerda, puas):
    """Tres bolas unidas por cuerdas en el centro."""
    a = np.zeros((32, 32, 4), np.uint8)

    def px(x, y, c):
        if 0 <= x < 32 and 0 <= y < 32:
            a[y, x] = (*c, 255)
    cx, cy = 16, 15
    centros = [(7, 7), (25, 9), (14, 25)]
    osc = tuple(c // 2 for c in cuerda)
    for bx, by in centros:
        n = max(abs(bx - cx), abs(by - cy)) * 2
        for i in range(n + 1):
            t = i / n
            # Un poco de comba para que parezca cuerda y no un palo.
            k = 2.2 * t * (1 - t) * 2
            x = cx + (bx - cx) * t + k * (1 if by < cy else -1)
            y = cy + (by - cy) * t + k
            xi, yi = round(x), round(y)
            px(xi, yi + 1, osc); px(xi, yi, cuerda)
    for dx in (-1, 0, 1):
        for dy in (-1, 0, 1):
            px(cx + dx, cy + dy, cuerda if dx + dy < 1 else osc)
    for bx, by in centros:
        if puas:
            for dx, dy in ((0, -6), (0, 6), (-6, 0), (6, 0), (-4, -4), (4, 4), (-4, 4), (4, -4)):
                px(bx + dx, by + dy, brillo); px(bx + dx - (dx > 0) + (dx < 0), by + dy - (dy > 0) + (dy < 0), sombra)
        for dy in range(-5, 6):
            for dx in range(-5, 6):
                d = (dx * dx + dy * dy) ** 0.5
                if d <= 5.2:
                    l = ((dx + 1.8) ** 2 + (dy + 1.8) ** 2) ** 0.5
                    c = (12, 10, 10) if d > 4.3 else brillo if l < 1.5 else bola if l < 4 else sombra
                    px(bx + dx, by + dy, c)
    return a


# archivo, GrhIndex, nombre, dibujo
QUE = [
    (19807, 17387, 'Enredar', lambda: pergamino(110, 1.1, 1.0)),
    (19808, 17388, 'Soltarse', lambda: pergamino(45, 1.3, 1.25)),
    (19809, 17389, 'Traba', lambda: pergamino(12, 1.3, 1.0)),
    (19810, 17390, 'Boleadoras', lambda: boleadoras((140, 134, 126), (206, 200, 190), (84, 78, 74), (150, 96, 48), False)),
    (19811, 17391, 'Boleadoras Reforzadas', lambda: boleadoras((92, 98, 112), (190, 200, 216), (48, 52, 64), (168, 52, 40), True)),
]


def main():
    from rediseno import color_mm
    p = os.path.join(RAIZ, 'graficos-nuevos.txt')
    ls = [l for l in open(p, encoding='cp1252', newline='').read().split('\r\n') if l]
    for archivo, grh, nombre, dibujo in QUE:
        a = dibujo()
        op = a[..., 3] > 127
        rgb = a[..., :3].copy()
        rgb[op & (rgb.sum(axis=2) == 0)] = (1, 1, 1)  # el negro puro es transparente
        rgb[~op] = 0
        Image.fromarray(rgb, 'RGB').save(os.path.join(RAIZ, 'Graficos', f'{archivo}.bmp'))
        ls = [l for l in ls if not l.startswith(f'{grh}=')]
        ls.append(f'{grh}={archivo},0,0,32,32,{color_mm(rgb, op)} ; {nombre} (D-523)')
    open(p, 'w', encoding='cp1252', newline='').write('\r\n'.join(ls) + '\r\n')


if __name__ == '__main__':
    main()
