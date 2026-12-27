"""El mundo de la portada: los mapas del juego por los que camina el personaje mientras se baja.

Cada `ZONA` es un mapa de verdad con el recorrido marcado por unos pocos puntos; el camino entre ellos
se busca esquivando lo bloqueado, así que si cambia el mapa el recorrido se acomoda solo (y si queda
cortado, la corrida falla). De cada mapa se guarda lo que se llega a ver: las casillas (`zona.json`) y
una lámina con los gráficos que usan (`zona.webp`). `estatico/mundo.js` los dibuja como el juego.
"""
import heapq
import json
import os

import csmio
import guia_datos as D
from PIL import Image

T = 32
NORTE, ESTE, SUR, OESTE = range(4)
MARGEN = (32, 19)      # casillas a cada lado del camino: lo que entra en una pantalla de 1920 de ancho
ANCHO_LAMINA = 2048

# `camino`: puntos por los que pasa. `parada`: (sección de la portada, casilla donde se queda).
# `gente`: figurantes que no están en el mapa: (qué es, x, y, hacia dónde mira, qué hace).
ZONAS = [
    dict(id='ullathorpe', mapa=1, musica='ullathorpe', camino=[(30, 8), (30, 26), (38, 34), (38, 45), (66, 45), (66, 71), (53, 72), (39, 72), (39, 65), (37, 65)],
         paradas=[('inicio', (30, 18)), ('clases', (53, 45)), ('bandos', (66, 58))],
         gente=[('clase', 2, 47, 43, SUR), ('clase', 1, 51, 47, NORTE), ('clase', 3, 56, 43, SUR), ('clase', 10, 58, 46, OESTE), ('clase', 9, 60, 43, SUR),
                ('clase', 4, 61, 46, OESTE), ('clase', 7, 44, 46, ESTE), ('clase', 17, 42, 44, ESTE),
                ('bando', 'imperio', 65, 54, SUR), ('bando', 'republica', 67, 54, SUR), ('bando', 'caos', 66, 62, NORTE)]),
    dict(id='newbie', mapa=37, musica='dungeon', oscura=.55, camino=[(56, 74), (56, 42)],
         paradas=[('empezar', (56, 53))],
         gente=[('presa', 500, 52, 51, ESTE), ('presa', 504, 60, 55, OESTE), ('presa', 506, 53, 56, ESTE), ('presa', 529, 60, 50, OESTE)]),
    dict(id='salon', mapa=828, musica='inframundo', brasas=True, oscura=.45, jefe=547, camino=[(23, 70), (23, 49), (50, 49), (50, 41)],
         paradas=[('jefes', (50, 42))], gente=[]),
    dict(id='rinkel', mapa=20, musica='rinkel', camino=[(68, 51), (62, 54), (62, 64), (50, 64), (50, 92)],
         paradas=[('wiki', (54, 64))], gente=[]),
    dict(id='puerto', mapa=99, musica='mar', camino=[(50, 8), (50, 36)], mar=[(50, 37), (50, 62)],
         paradas=[('jugar', (50, 58))], gente=[]),
]


class Lamina:
    """Acomoda gráficos en una imagen. Los iguales entran una sola vez."""

    def __init__(self):
        self.idx, self.ims = {}, []

    def poner(self, im):
        k = (im.size, im.tobytes())
        if k not in self.idx:
            self.idx[k] = len(self.ims)
            self.ims.append(im)
        return self.idx[k]

    def armar(self):
        """La lámina y, por gráfico, `[x, y, ancho, alto]`."""
        # Dos píxeles de borde repetido alrededor de cada uno: si no, la compresión mezcla los vecinos
        # y el piso queda con una raya en cada casilla.
        B = 2
        orden = sorted(range(len(self.ims)), key=lambda i: (-self.ims[i].height, -self.ims[i].width))
        rect, x, y, fila = [None] * len(self.ims), 0, 0, 0
        for i in orden:
            w, h = self.ims[i].size
            cw, ch = (w + 2 * B + 1) // 2 * 2, (h + 2 * B + 1) // 2 * 2
            if x + cw > ANCHO_LAMINA:
                x, y, fila = 0, y + fila, 0
            rect[i] = [x + B, y + B, w, h]
            x, fila = x + cw, max(fila, ch)
        out = Image.new('RGBA', (ANCHO_LAMINA, y + fila))
        for im, (rx, ry, w, h) in zip(self.ims, rect):
            for dx in (-B, B, 0):
                for dy in (-B, B, 0):
                    out.paste(im, (rx + dx, ry + dy))
        return out, rect


def camino(bloqueadas, puntos, agua=None):
    """Casillas del recorrido, de a una, sin pisar lo bloqueado y doblando lo menos posible."""
    out = [puntos[0]]
    for a, b in zip(puntos, puntos[1:]):
        cola, visto, antes = [(0, 0, a, None)], {}, {}
        while cola:
            _f, c, p, d = heapq.heappop(cola)
            if (p, d) in visto:
                continue
            visto[(p, d)] = c
            if p == b:
                break
            for nd, (dx, dy) in enumerate(((0, -1), (1, 0), (0, 1), (-1, 0))):
                q = (p[0] + dx, p[1] + dy)
                if not (1 <= q[0] <= 100 and 1 <= q[1] <= 100) or (q in bloqueadas and q != b) or (q, nd) in visto:
                    continue
                nc = c + 1 + (3 if d is not None and nd != d else 0)
                if nc < antes.get((q, nd), (1e9,))[0]:
                    antes[(q, nd)] = (nc, (p, d))
                    heapq.heappush(cola, (nc + abs(q[0] - b[0]) + abs(q[1] - b[1]), nc, q, nd))
        else:
            raise SystemExit(f'La portada no encuentra camino de {a} a {b}: cambió el mapa. Ver ZONAS en mundo.py')
        tramo, e = [], (p, d)
        while e[0] != a:
            tramo.append(e[0])
            e = antes[e][1]
        out += tramo[::-1]
    return out


class Mundo:
    def __init__(self, w):
        self.w, self.g = w, w.g
        self.grh_obj = {int(k): o['grh'] for k, o in w.datos['objetos'].items()}
        self.fichas = {}        # hoja de cuadros -> datos para mundo.js

    # ------------------------------------------------------------------ personajes
    def _cuadro(self, n, j):
        d = self.g.grh.get(n)
        return self.g.imagen(d[j % len(d)] if isinstance(d, list) and d else n)

    def hoja(self, nombre, cuerpo, cabeza=0, casco=0, arma=0, escudo=0):
        """Todos los cuadros de un personaje caminando, una fila por dirección."""
        if nombre in self.fichas:
            return nombre
        g, c = self.g, self.g.cuerpos[cuerpo]
        largo = [len(g.grh[c[d]]) if isinstance(g.grh.get(c[d]), list) else 1 for d in range(4)]
        cuadros = []
        for d in range(4):
            for j in range(largo[d]):
                li = Image.new('RGBA', (512, 512))

                def pegar(im, px, py):
                    if im is not None:
                        x = px - (im.width // 2 - T // 2) if im.width != T else px
                        y = py - (im.height - T) if im.height != T else py
                        li.alpha_composite(im, (max(x, 0), max(y, 0)), (max(-x, 0), max(-y, 0)))
                pegar(self._cuadro(c[d], j), 240, 380)
                for tabla, i in ((g.cabezas, cabeza), (g.cascos, casco)):
                    if 0 < i < len(tabla) and tabla[i][d]:
                        pegar(self._cuadro(tabla[i][d], 0), 240 + c[4], 380 + c[5])
                for tabla, i in ((g.armas, arma), (g.escudos, escudo)):
                    if i in tabla and tabla[i][d]:
                        pegar(self._cuadro(tabla[i][d], j), 240, 380)
                cuadros.append((d, j, li))
        cajas = [li.getbbox() for _d, _j, li in cuadros if li.getbbox()]
        x0, y0 = min(b[0] for b in cajas), min(b[1] for b in cajas)
        x1, y1 = max(b[2] for b in cajas), max(b[3] for b in cajas)
        an, al = x1 - x0, y1 - y0
        out = Image.new('RGBA', (an * max(largo), al * 4))
        for d, j, li in cuadros:
            out.paste(li.crop((x0, y0, x1, y1)), (j * an, d * al))
        ruta = self.w._guardar(out, f'img/mundo/{nombre}.webp', lossless=True, quality=100, method=5)
        self.fichas[nombre] = dict(i=ruta, w=an, h=al, n=largo, x=240 - x0, y=380 - y0)
        return nombre

    def hoja_npc(self, n):
        c, h = (D.ival(D.NPC[n].get(k)) for k in ('BODY', 'HEAD'))
        return self.hoja(f'npc-{c}-{h}', c, h)

    # ------------------------------------------------------------------ mapas
    def _leer(self, m):
        """El dibujo del mapa que tiene el cliente, con los objetos del servidor."""
        p = D.efectivo(f'Maps/mapa{m}.csm')
        rec = os.path.join(self.w.cliente, 'Recursos')
        f = next((f for f in os.listdir(rec) if f.lower() == f'mapa{m}.csm'), None)
        s = csmio.leer(p)
        c = csmio.leer(os.path.join(rec, f)) if f else s
        c.objetos, c.npcs = s.objetos, s.npcs
        c.bloqueos = s.bloqueos
        return c

    def zona(self, z):
        m = self._leer(z['mapa'])
        bloq = {(b[0], b[1]) for b in m.bloqueos}
        cam = camino(bloq, z['camino'])
        barca = len(cam)
        if 'mar' in z:
            cam += camino(set(), z['mar'])
        cerca = set()
        for x, y in cam[::3] + cam[-1:]:
            cerca.update((i, j) for i in range(x - MARGEN[0], x + MARGEN[0] + 1) for j in range(y - MARGEN[1], y + MARGEN[1] + 1))
        xs, ys = [p[0] for p in cerca], [p[1] for p in cerca]
        x0, x1, y0, y1 = max(min(xs), 1), min(max(xs), 100), max(min(ys), 1), min(max(ys), 100)
        lam, vistos, tabla = Lamina(), {}, []

        def grafico(n):
            """Índice en `tabla` del gráfico `n` (0 = nada); los animados llevan todos sus cuadros."""
            if n in vistos:
                return vistos[n]
            d = self.g.grh.get(n)
            ims = [self.g.imagen(k) for k in (dict.fromkeys(d) if isinstance(d, list) else [n])]
            ims = [lam.poner(i) for i in ims if i is not None and i.getbbox()]
            vistos[n] = 0
            if ims:
                tabla.append(ims)
                vistos[n] = len(tabla)
            return vistos[n]
        xmax, xmin, _ymax, ymin = m.tam
        piso = [grafico(m.l1[(y - ymin) * (xmax - xmin + 1) + x - xmin]) if (x, y) in cerca else 0
                for y in range(y0, y1 + 1) for x in range(x0, x1 + 1)]

        # Lo alto (árboles, techos) se asoma desde más abajo de lo que se ve.
        def entra(x, y):
            return any((x + dx, y - dy) in cerca for dx in (-4, 0, 4) for dy in (0, 4, 8))

        def capa(c):
            return [v for x, y, n in sorted(c, key=lambda e: (e[1], e[0])) if n and entra(x, y) for v in ((x, y, grafico(n)),) if v[2]]
        alto = [(x, y, self.grh_obj.get(o, 0)) for x, y, o, _c in m.objetos] + list(m.capa3)
        gente = []
        for x, y, n in m.npcs:
            k = D.NPC.get(n)
            if not k or (x, y) not in cerca or not 0 < D.ival(k.get('BODY')) < len(self.g.cuerpos):
                continue
            mala = D.ival(k.get('HOSTILE'))
            if n == z.get('jefe'):
                gente.append(dict(h=self.hoja_npc(n), x=x, y=y, d=SUR, t=D.nombre_npc(n), c='caos', jefe=self.w.npcs[n]['max_hit']))
                continue
            if mala and z['id'] == 'newbie':
                continue        # las de la portada las pone `gente`, en su lugar
            gente.append(dict(h=self.hoja_npc(n), x=x, y=y, d=(D.ival(k.get('HEADING')) or 3) - 1, t=D.nombre_npc(n),
                              c='caos' if mala else self.color(k), q=k.get('DESC') or '', v=int(D.ival(k.get('MOVEMENT')) > 1)))
        ocupado = bloq | set(cam) | {(p['x'], p['y']) for p in gente}
        for q, a, x, y, d in z['gente']:
            x, y = min(((i, j) for i in range(x - 4, x + 5) for j in range(y - 4, y + 5) if (i, j) not in ocupado),
                       key=lambda p: (abs(p[0] - x) + abs(p[1] - y), p))
            ocupado.add((x, y))
            if q == 'clase':
                gente.append(dict(h=f'clase-{a}', x=x, y=y, d=d, clase=a, t=D.CLASES[a], c='neutral'))
            elif q == 'presa':
                k = D.NPC[a]
                gente.append(dict(h=self.hoja_npc(a), x=x, y=y, d=d, t=D.nombre_npc(a), c='blanco', v=1, presa=min(D.ival(k['MAXHP']), 60), exp=self.w.npcs[a]['exp']))
            elif q == 'bando':
                n = self.guardia({'imperio': 'Sagrada Orden', 'republica': 'Milicia', 'caos': 'Caos'}[a])
                gente.append(dict(h=self.hoja_npc(n), x=x, y=y, d=d, t={'imperio': 'Sagrada Orden', 'republica': 'Milicia', 'caos': 'Caos'}[a], c=a, q=D.NPC[n].get('DESC') or ''))
        an = x1 - x0 + 1
        datos = dict(id=z['id'], nombre=csmio.nombre(m), x=x0, y=y0, an=an, piso=piso,
                     bloq=sorted((y - y0) * an + x - x0 for x, y in bloq & cerca), c2=capa(m.capa2), c3=capa(alto), c4=capa(m.capa4),
                     tabla=tabla, gente=gente, camino=cam, barca=barca, paradas=[[s, cam.index(min(cam, key=lambda p: abs(p[0] - q[0]) + abs(p[1] - q[1])))] for s, q in z['paradas']],
                     musica=z['musica'], oscura=z.get('oscura', 0), brasas=bool(z.get('brasas')))
        im, rect = lam.armar()
        datos['rect'] = rect
        datos['lamina'] = self.w._guardar(im, f'img/mundo/{z["id"]}.webp', quality=90, method=5, exact=False)
        return datos

    @staticmethod
    def color(k):
        t = (k.get('NAME') or '').lower()
        return 'imperio' if 'sagrada' in t or 'imperial' in t else 'republica' if 'milici' in t or 'republic' in t else 'caos' if 'caos' in t else 'neutral'

    @staticmethod
    def guardia(que):
        """Un guardia de esa facción con armadura y cabeza humana."""
        return next(n for of in ('paladín', 'guerrero', 'clérigo') for n, k in sorted(D.NPC.items())
                    if (k.get('NAME') or '').lower().startswith(of) and que.lower() in k['NAME'].lower() and 0 < D.ival(k.get('HEAD')) < 100)

    def armar(self, clases):
        for c, e in clases.items():
            self.hoja(f'clase-{c}', **e)
        self.hoja('barca', 84)
        self.hoja('fantasma', 8, 500)
        zonas = [self.zona(z) for z in ZONAS]
        for z in zonas:
            p = os.path.join(self.w.s.salida, 'img', 'mundo', z['id'] + '.json')
            with open(p, 'w', encoding='utf-8') as f:
                json.dump(z, f, ensure_ascii=False, separators=(',', ':'))
        p = os.path.join(self.w.s.salida, 'img', 'mundo', 'clases.json')      # el caminante de las demás páginas
        with open(p, 'w', encoding='utf-8') as f:
            json.dump({c: self.fichas[f'clase-{c}'] for c in clases}, f, separators=(',', ':'))
        return dict(hojas=self.fichas, zonas=[dict(id=z['id'], largo=len(z['camino']), paradas=z['paradas'], nombre=z['nombre']) for z in zonas])
