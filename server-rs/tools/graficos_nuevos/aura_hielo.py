#!/usr/bin/env python3
"""Aura de la Espada de Hielo (P-217): un copo de nieve con un halo suave.

En CoverAO la Espada de Hielo y la Espada Argentum comparten la misma aura (el GRH 20147, azul).
Escribe `cliente-editado/Graficos/19842.bmp`: 128x128 en grises sobre negro, como las auras del juego
(el cliente la suma al fondo y le da el color).
"""
import os

import numpy as np
from PIL import Image, ImageFilter

RAIZ = os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../..'))
SALIDA = os.path.join(RAIZ, 'cliente-editado/Graficos/19842.bmp')
N, K = 128, 4


def copo():
    n = N * K
    y, x = np.mgrid[0:n, 0:n].astype(float)
    x, y = (x - n / 2 + 0.5) / K, (y - n / 2 + 0.5) / K
    luz = np.zeros((n, n))

    def raya(x0, y0, ang, largo, ancho, fuerza):
        """Una aguja de hielo: finita en la punta y con un poco de brillo alrededor."""
        nonlocal luz
        c, s = np.cos(ang), np.sin(ang)
        a = (x - x0) * c + (y - y0) * s
        b = -(x - x0) * s + (y - y0) * c
        t = np.clip(a / largo, 0, 1)
        d = np.hypot(a - t * largo, b)
        w = ancho * (1 - 0.65 * t)
        v = fuerza * (1 - 0.55 * t) * (np.exp(-(d / w) ** 2) + 0.28 * np.exp(-(d / (w * 3.2)) ** 2))
        luz = np.maximum(luz, v)

    for i in range(6):
        ang = np.pi / 2 + i * np.pi / 3
        c, s = np.cos(ang), np.sin(ang)
        raya(0, 0, ang, 50, 2.2, 0.8)
        for lejos, largo in ((15, 9), (26, 13), (37, 8)):
            for lado in (-1, 1):
                raya(c * lejos, s * lejos, ang + lado * np.pi / 3, largo, 1.6, 0.62)
    r = np.hypot(x, y)
    # El centro y el halo.
    luz = luz + 0.45 * np.exp(-(r / 9) ** 2) + 0.42 * np.exp(-(r / 32) ** 2)
    luz *= np.clip((63 - r) / 14, 0, 1)
    im = np.clip(luz, 0, 1).reshape(N, K, N, K).mean(axis=(1, 3))
    # Sin bordes duros: las auras del juego son luz, no dibujo.
    return np.array(Image.fromarray((im * 225).round().astype(np.uint8)).filter(ImageFilter.GaussianBlur(1.1)))


if __name__ == '__main__':
    g = copo()
    Image.fromarray(np.dstack([g, g, g]), 'RGB').save(SALIDA)
    print(SALIDA)
