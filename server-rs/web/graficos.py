"""Dibujos para la web y la wiki: íconos, criaturas, personajes y mapas, con los gráficos del cliente.

`Graficos(carpeta)` lee una carpeta armada como la del jugador (`Init/`, `Graficos/` con los gráficos
nuevos ya sumados). Los formatos son los de `crates/ao-recursos/src/indices.rs`; el orden en que se
dibuja un mapa, el de `crates/ao-editor/src/web/app.js` (`dibujar`).
"""
import os
import re
import struct

import numpy as np
from PIL import Image

T = 32
NORTE, ESTE, SUR, OESTE = range(4)


class Graficos:
    def __init__(self, carpeta):
        self.dir = carpeta
        ini = os.path.join(carpeta, 'Init')
        self.grh = self._graficos(os.path.join(ini, 'graficos.ind'))
        self.cuerpos = self._ind(os.path.join(ini, 'personajes.ind'), 6)
        self.cabezas = self._ind(os.path.join(ini, 'cabezas.ind'), 4)
        self.cascos = self._ind(os.path.join(ini, 'Cascos.ind'), 4)
        self.armas = self._dirs(os.path.join(ini, 'armas.dat'), 'ARMA')
        self.escudos = self._dirs(os.path.join(ini, 'escudos.dat'), 'ESC')
        # Lo que sólo ve el cliente nuevo (`LISTAS` de crates/ao-recursos/src/aspectos.rs).
        for f in ('coverao-monturas.txt', 'coverao-cuerpos.txt', 'coverao-armas.txt'):
            if os.path.exists(os.path.join(ini, f)):
                self._sumar(os.path.join(ini, f))
        self.archivos = {}
        for f in os.listdir(os.path.join(carpeta, 'Graficos')):
            n, ext = os.path.splitext(f)
            if n.isdigit() and ext.lower() in ('.bmp', '.png', '.jpg'):
                self.archivos[int(n)] = os.path.join(carpeta, 'Graficos', f)
        self._img, self._grh = {}, {}

    @staticmethod
    def _graficos(ruta):
        b = open(ruta, 'rb').read()
        g, p = {}, 10

        def i16(q):
            return struct.unpack_from('<h', b, q)[0]
        while p + 4 <= len(b):
            n, nf = i16(p), i16(p + 2)
            p += 4
            if n <= 0 or nf <= 0:
                break
            if nf > 1:
                g[n] = [i16(p + 2 * k) for k in range(nf)]
                p += 2 * nf + 2
            else:
                a, x, y, w, h = struct.unpack_from('<5h', b, p)
                g[n] = (a & 0xffff, x, y, w, h)
                p += 10
        return g

    @staticmethod
    def _ind(ruta, ancho):
        b = open(ruta, 'rb').read()
        n = struct.unpack_from('<h', b, 263)[0]
        fmt = f'<{ancho}h'
        return [None] + [struct.unpack_from(fmt, b, 265 + 2 * ancho * k) for k in range(n)]

    @staticmethod
    def _dirs(ruta, pref):
        out, act = {}, None
        for linea in open(ruta, encoding='cp1252', errors='replace'):
            linea = linea.split("'")[0].strip()
            m = re.match(r'\[' + pref + r'(\d+)\]', linea, re.I)
            if m:
                act = out.setdefault(int(m.group(1)), [0] * 4)
            elif linea.startswith('['):
                act = None
            else:
                m = re.match(r'Dir([1-4])\s*=\s*(\d+)', linea, re.I)
                if m and act is not None and not act[int(m.group(1)) - 1]:  # vale la primera, como en VB6
                    act[int(m.group(1)) - 1] = int(m.group(2))
        return out

    def _sumar(self, ruta):
        """Una lista de `aspectos.rs`: gráficos propios y el cuerpo o el arma que cambian."""
        for linea in open(ruta, encoding='cp1252'):
            m = re.match(r'(cuerpo |arma )?(\d+)=([^;]+)', linea)
            if not m:
                continue
            que, n, v = m.group(1), int(m.group(2)), m.group(3).strip().split(',')
            if v[0] == 'anim':
                self.grh[n] = [int(x) for x in v[2:]]
                continue
            v = [int(x) for x in v]
            if que == 'cuerpo ':
                self.cuerpos += [None] * (n + 1 - len(self.cuerpos))
                self.cuerpos[n] = tuple(v)
            elif que == 'arma ':
                self.armas[n] = v
            else:
                self.grh[n] = tuple(v[:5])

    def _archivo(self, a):
        if a not in self._img:
            r = self.archivos.get(a)
            self._img[a] = None if r is None else np.asarray(Image.open(r).convert('RGB'))
        return self._img[a]

    def imagen(self, n):
        """El primer cuadro del gráfico `n` en RGBA (el negro puro es transparente) o `None`."""
        if n in self._grh:
            return self._grh[n]
        d = self.grh.get(n)
        visto = set()
        while isinstance(d, list) and d and d[0] not in visto:
            visto.add(d[0])
            d = self.grh.get(d[0])
        im = None
        if isinstance(d, tuple):
            arr = self._archivo(d[0])
            if arr is not None:
                a, x, y, w, h = d
                c = arr[max(y, 0):y + h, max(x, 0):x + w]
                if c.size:
                    alfa = np.where(c.any(axis=2), 255, 0).astype(np.uint8)
                    im = Image.fromarray(np.dstack([c, alfa]), 'RGBA')
        self._grh[n] = im
        return im

    # ------------------------------------------------------------------ personajes
    def figura(self, cuerpo, cabeza=0, casco=0, arma=0, escudo=0, dir=SUR):
        """Un personaje parado, recortado a lo que se ve. `None` si no tiene dibujo."""
        lienzo = Image.new('RGBA', (512, 512))
        px, py = 240, 380
        c = self.cuerpos[cuerpo] if 0 < cuerpo < len(self.cuerpos) else None
        if not c or not self._pegar(lienzo, c[dir], px, py):
            return None

        def parte(tabla, i):
            return tabla[i][dir] if 0 < i < len(tabla) and tabla[i] else 0
        for g in (parte(self.cabezas, cabeza), parte(self.cascos, casco)):
            if g:
                self._pegar(lienzo, g, px + c[4], py + c[5])
        for tabla, i in ((self.armas, arma), (self.escudos, escudo)):
            if i in tabla and tabla[i][dir]:
                self._pegar(lienzo, tabla[i][dir], px, py)
        caja = lienzo.getbbox()
        return lienzo.crop(caja) if caja else None

    def _pegar(self, lienzo, g, px, py):
        im = self.imagen(g)
        if im is None:
            return False
        w, h = im.size
        x = px - (w // 2 - T // 2) if w != T else px
        y = py - (h - T) if h != T else py
        lienzo.alpha_composite(im, (max(x, 0), max(y, 0)), (max(-x, 0), max(-y, 0)))
        return True

    # ------------------------------------------------------------------ mapas
    def mapa(self, m, grh_objeto, caja=(1, 1, 100, 100), techos=True, gente=()):
        """El mapa `m` (de `csmio.leer`) a tamaño real. `grh_objeto(n)` da el gráfico de un objeto;
        `gente` son `(x, y, imagen)` parados en el mapa. `caja` = casillas x0, y0, x1, y1."""
        x0, y0, x1, y1 = caja
        borde = 8 * T
        ancho, alto = (x1 - x0 + 1) * T, (y1 - y0 + 1) * T
        out = Image.new('RGBA', (ancho + 2 * borde, alto + 2 * borde), (0, 0, 0, 255))

        def poner(g, x, y, centrar=True):
            im = self.imagen(g)
            if im is None or not (x0 - 8 <= x <= x1 + 8 and y0 - 2 <= y <= y1 + 14):
                return
            w, h = im.size
            px, py = (x - x0) * T + borde, (y - y0) * T + borde
            if centrar:
                px -= w // 2 - T // 2 if w != T else 0
                py -= h - T if h != T else 0
            if px + w <= 0 or py + h <= 0 or px >= out.width or py >= out.height:
                return
            out.alpha_composite(im, (max(px, 0), max(py, 0)), (max(-px, 0), max(-py, 0)))

        xmax, xmin, ymax, ymin = m.tam
        for y in range(max(ymin, y0 - 2), min(ymax, y1 + 6) + 1):
            for x in range(max(xmin, x0 - 8), min(xmax, x1 + 8) + 1):
                g = m.l1[(y - ymin) * (xmax - xmin + 1) + x - xmin]
                if g > 0:
                    poner(g, x, y, False)
        for x, y, g in sorted(m.capa2, key=lambda e: (e[1], e[0])):
            poner(g, x, y)
        filas = {}
        for x, y, o, _cant in m.objetos:
            g = grh_objeto(o)
            if g:
                filas.setdefault((y, x), []).insert(0, g)
        for x, y, g in m.capa3:
            filas.setdefault((y, x), []).append(g)
        for x, y, im in gente:
            filas.setdefault((y, x), []).append(im)
        for (y, x), gs in sorted(filas.items(), key=lambda e: e[0]):
            for g in gs:
                if isinstance(g, int):
                    poner(g, x, y)
                else:
                    px = (x - x0) * T + borde + T // 2 - g.width // 2
                    py = (y - y0 + 1) * T + borde - g.height
                    if 0 <= px <= out.width - g.width and 0 <= py <= out.height - g.height:
                        out.alpha_composite(g, (px, py))
        if techos:
            for x, y, g in sorted(m.capa4, key=lambda e: (e[1], e[0])):
                poner(g, x, y)
        return out.crop((borde, borde, borde + ancho, borde + alto)).convert('RGB')
