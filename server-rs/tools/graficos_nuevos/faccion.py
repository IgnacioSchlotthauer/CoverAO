"""Objetos de facción (P-80, P10 de docs-migracion/PROPUESTA-FACCIONES.md): 24 íconos propios, los
cascos, gorros y escudos puestos en las 4 direcciones y las armas en la mano de la Armada, el Caos y
la Milicia.

Correr con `python3 -I faccion.py` desde esta carpeta (Cliente/ del repo, Pillow y numpy). No llama a
PixelLab: usa los lotes guardados en `pixellab/faccion/` (los pide `faccion_pl.py`; pedidos, semillas
y costo en `pixellab/faccion/costos_pixellab.log`). Los números de gráfico van en huecos del cliente
(`HUECOS`) y los archivos desde el 19700. Volver a correrlo reemplaza lo suyo y deja lo
demás; no toca obj.dat (de eso se ocupa `faccion_objetos.py`)."""
import json, os, sys
AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
import numpy as np
from PIL import Image, ImageOps
import aoidx as a
import rediseno as R
import set_glacial as S
from faccion_pl import ic
from prueba_pixellab import a_rgb, color_mm

ED = os.path.join(a.RAIZ, 'cliente-editado')
HUECOS = [(24643, 24999), (16927, 17120)]  # no el 28100-29999: es de rediseno.py
ARCH0, ARCH_FIN = 19700, 19760

# ------------------------------------------------------------------ íconos: (lote, dibujo)
ICONOS = {
    ('armada', 'espada'): ('armada_lote1', 2), ('armada', 'arco'): ('armada_lote1', 14),
    ('armada', 'baculo'): ('armada_lote1', 19), ('armada', 'daga'): ('mixto_lote2', 0),
    ('armada', 'casco'): ('armada_lote1', 33), ('armada', 'gorro'): ('armada_lote1', 41),
    ('armada', 'escudo'): ('armada_lote1', 51), ('armada', 'liviano'): ('mixto_lote2', 8),
    ('caos', 'espada'): ('caos_lote1', 5), ('caos', 'arco'): ('caos_lote1', 11),
    ('caos', 'baculo'): ('caos_lote1', 16), ('caos', 'daga'): ('caos_lote1', 25),
    ('caos', 'casco'): ('caos_lote1', 33), ('caos', 'gorro'): ('caos_lote1', 43),
    ('caos', 'escudo'): ('caos_lote1', 50), ('caos', 'liviano'): ('mixto_lote2', 27),
    ('milicia', 'espada'): ('mixto_lote2', 40), ('milicia', 'arco'): ('milicia_lote1', 9),
    ('milicia', 'baculo'): ('milicia_lote1', 22), ('milicia', 'daga'): ('mixto_lote2', 48),
    ('milicia', 'casco'): ('milicia_lote1', 36), ('milicia', 'gorro'): ('milicia_lote1', 43),
    ('milicia', 'escudo'): ('mixto_lote2', 37), ('milicia', 'liviano'): ('milicia_lote1', 59),
}


def limpiar(im):
    """Alfa binario y sin píxeles sueltos."""
    x = np.array(im.convert('RGBA')); m = x[:, :, 3] >= 128
    p = np.pad(m, 1).astype(int)
    vec = sum(p[1 + dy:p.shape[0] - 1 + dy, 1 + dx:p.shape[1] - 1 + dx] for dy in (-1, 0, 1) for dx in (-1, 0, 1)) - m
    m &= vec > 0
    x[~m] = 0; x[m, 3] = 255
    return Image.fromarray(x, 'RGBA')


def aclarar(im, k):
    x = np.array(im).astype(float); m = x[:, :, 3] > 0
    osc = x[:, :, :3].max(axis=2) < 24  # el contorno queda como está
    gris = x[:, :, :3].max(axis=2) - x[:, :, :3].min(axis=2) < 40
    x[m & ~osc, :3] *= k; x[m & ~osc & gris, :3] += (k - 1) * 20
    x[:, :, :3] = np.clip(x[:, :, :3], 0, 255)
    return Image.fromarray(x.astype(np.uint8), 'RGBA')


def icono(ej, pieza):
    im = limpiar(ic(*ICONOS[(ej, pieza)]))
    # los del Caos salen tan oscuros que en la casilla negra del inventario no se leían
    if ej == 'caos':
        return aclarar(im, 1.4)
    if (ej, pieza) == ('milicia', 'arco'):  # la cuerda venía negra: en la casilla no se veía
        x = np.array(im); m = x[:, :, 3] > 0; p = np.pad(m, 1).astype(int)
        vec = sum(p[1 + dy:33 + dy, 1 + dx:33 + dx] for dy in (-1, 0, 1) for dx in (-1, 0, 1))
        x[m & (vec <= 4) & (x[:, :, :3].max(axis=2) < 40), :3] = (196, 178, 142)
        im = Image.fromarray(x, 'RGBA')
    return im


# ------------------------------------------------------------------ cascos y gorros puestos
# Por dirección (N, E, S, O): (dibujo del lote, dx, dy, filas de abajo que se borran). El cuadro es de
# 24x32: el cliente lo centra en la cabeza y apoya su última fila en la del cuello; `dy` sube el
# dibujo (los gorros quedan sobre la frente). El `dx` de frente y de espaldas deja el eje en el del
# cuerpo (P-248).
CW, CH = 24, 32
CASCOS = {
    ('armada', 'casco'): ('armada_cabeza1', [(1, 0, 0, 0), (7, 0, 0, 0), (8, -1, 0, 0), (3, 0, 0, 0)]),
    ('armada', 'gorro'): ('armada_cabeza1', [(35, 0, -9, 4), (50, 0, -9, 0), (42, -1, -9, 0), (57, 0, -9, 0)]),
    ('caos', 'casco'): ('caos_cabeza1', [(1, 0, -1, 0), (2, 0, 0, 0), (3, -1, 0, 0), (0, 0, 0, 0)]),
    ('caos', 'gorro'): ('caos_cabeza1', [(34, -1, -9, 0), (36, 0, -9, 0), (42, -2, -9, 0), (43, 0, -9, 0)]),
    ('milicia', 'casco'): ('milicia_cabeza1', [(7, 0, -8, 0), (12, 0, -8, 0), (5, 0, -8, 0), (10, 0, -8, 0)]),
    ('milicia', 'gorro'): ('milicia_cabeza1', [(52, 0, -9, 0), (63, 0, -9, 0), (42, 1, -9, 0), (59, 0, -9, 0)]),
}


def casco(ej, pieza):
    lote, vistas = CASCOS[(ej, pieza)]
    out = []
    for d, (k, dx, dy, borrar) in enumerate(vistas):
        im = limpiar(ic(lote, k, 24)); b = im.getbbox()
        c = im.crop((b[0], b[1], b[2], b[3] - borrar))
        f = Image.new('RGBA', (CW, CH))
        if (ej, pieza) == ('armada', 'casco') and d == 2:  # de frente: el penacho asoma por arriba
            p = limpiar(ic(lote, 1, 24)); pb = p.getbbox(); p = p.crop((pb[0], pb[1], pb[2], pb[1] + 10))
            f.alpha_composite(p, (pb[0] + dx, CH - c.height - 5))
        f.alpha_composite(c, (b[0] + dx, CH - c.height + dy))
        out.append([f])
    return out


# ------------------------------------------------------------------ escudos en el brazo
# (lote, de frente [sur], de costado [oeste], dorso [este]); el canto que asoma de espaldas (norte) sale
# del dorso: sólo 5 columnas al costado, nunca sobre la espalda (D-458). La posición en cada cuadro es
# la del escudo 23 del juego (Escudo Mediano). None: se deriva del de frente.
EW, EH, BASE_ESC = 32, 46, 23
ESCUDOS = {
    ('armada', 'escudo'): ('armada_escudo1', 2, 4, 6), ('armada', 'liviano'): ('armada_escudo1', 50, None, None),
    ('caos', 'escudo'): ('caos_escudo1', 20, 22, 17), ('caos', 'liviano'): ('caos_escudo1', 52, 58, 57),
    ('milicia', 'escudo'): ('milicia_escudo1', 9, 12, 14), ('milicia', 'liviano'): ('milicia_escudo1', 47, 50, 45),
}
MADERA = [np.array([int(h[i:i + 2], 16) for i in (0, 2, 4)]) for h in ('120c08', '241811', '34241a', '46342a', '584436')]


def angosto(im, ancho):
    """El dibujo con menos columnas (visto de costado): saca columnas repartidas y conserva el borde."""
    x = np.array(im); w = x.shape[1]
    cols = np.unique(np.round(np.linspace(0, w - 1, ancho)).astype(int))
    return Image.fromarray(x[:, cols], 'RGBA')


def recortar(im):
    return im.crop(im.getbbox())


def escudo(ej, pieza):
    lote, kf, kc, kd = ESCUDOS[(ej, pieza)]
    frente = recortar(limpiar(ic(lote, kf, 24)))
    costado = recortar(limpiar(ic(lote, kc, 24))) if kc is not None else angosto(frente, round(frente.width * 0.72))
    dorso = recortar(limpiar(ic(lote, kd, 24))) if kd is not None else ImageOps.mirror(R.a_rampa(frente, MADERA))
    if ej == 'caos':  # PixelLab los devuelve muy oscuros: sobre la ropa negra no se veían
        frente, costado, dorso = (aclarar(x, 1.35) for x in (frente, costado, dorso))
    base = S.anim_frames(S.ESCUDOS[BASE_ESC]); out = []
    for d, fila in enumerate(base):
        nf = []
        for f in fila:
            o = Image.new('RGBA', (EW, EH)); b = f.getbbox()
            if b:
                # huérfanos del cuadro original (píxeles sueltos) no mueven el centro
                b = limpiar(f).getbbox() or b
                if d == 0:
                    n = 5; c = ImageOps.mirror(dorso).crop((0, 0, n, dorso.height))
                    o.alpha_composite(c, (max(0, b[2] + 1 - n), max(0, min(EH - c.height, (b[1] + b[3] - c.height) // 2))))
                else:
                    c = {1: dorso, 2: frente, 3: costado}[d]
                    cx, cy = (b[0] + b[2]) / 2 + 3, (b[1] + b[3]) / 2
                    px = int(max(0, min(EW - c.width, round(cx - c.width / 2))))
                    o.alpha_composite(c, (px, int(max(0, min(EH - c.height, round(cy - c.height / 2))))))
            nf.append(o)
        out.append(nf)
    return out


# ------------------------------------------------------------------ armas en la mano
# El dibujo del ícono llevado al eje del arma del juego en cada cuadro (la mano y el balanceo quedan
# como en el original). Por arma: gráfico base, punto del ícono que va en la mano (la guarda) y
# punta, escala a lo ancho y ancho máximo a cada lado. Los báculos van del pie a la cabeza.
# Los originales miden 25-26x46; el cuadro es más ancho y más alto (el cliente centra y apoya abajo)
# para que entren las guardas y las cabezas de los báculos: OX, OY es el corrimiento.
AW, AH, OX, OY = 40, 52, 7, 6
MANO = {
    ('armada', 'espada'): (1, (10, 20), (30, 1), 0.62, 5.5), ('caos', 'espada'): (1, (10, 21), (30, 2), 0.66, 6.5),
    ('milicia', 'espada'): (1, (10, 20), (30, 1), 0.72, 6),
    ('armada', 'daga'): (8, (12, 20), (30, 1), 0.6, 7), ('caos', 'daga'): (8, (11, 20), (30, 1), 0.7, 5),
    ('milicia', 'daga'): (8, (13, 18), (30, 1), 0.62, 5),
    ('armada', 'baculo'): (23, (2, 30), (30, 2), 0.72, 9), ('caos', 'baculo'): (23, (2, 30), (30, 2), 0.72, 11),
    ('milicia', 'baculo'): (23, (2, 30), (30, 2), 0.72, 12),
}


def mayor(f):
    """La pieza conexa más grande del cuadro (los originales traen píxeles sueltos en las esquinas)."""
    x = np.array(limpiar(f)); m = x[:, :, 3] > 0; visto = np.zeros_like(m); mejor = []
    for y0, x0 in zip(*np.nonzero(m)):
        if visto[y0, x0]:
            continue
        pila, g = [(y0, x0)], []; visto[y0, x0] = True
        while pila:
            y, xx = pila.pop(); g.append((y, xx))
            for yy in range(max(0, y - 1), min(m.shape[0], y + 2)):
                for x2 in range(max(0, xx - 1), min(m.shape[1], xx + 2)):
                    if m[yy, x2] and not visto[yy, x2]:
                        visto[yy, x2] = True; pila.append((yy, x2))
        if len(g) > len(mejor):
            mejor = g
    q = np.zeros_like(m)
    for y, xx in mejor:
        q[y, xx] = True
    x[~q] = 0
    return Image.fromarray(x, 'RGBA')


def eje(f, tipo):
    """Extremos del arma del juego en el cuadro: (mano, punta) o None si está tapada por el cuerpo.
    En los báculos, (pie, cabeza)."""
    import recolor
    x = np.array(limpiar(f) if tipo == 'baculo' else mayor(f)); m = x[:, :, 3] > 0
    if m.sum() < 12:
        return None
    ys, xs = np.nonzero(m); P = np.stack([xs, ys], 1).astype(float); c = P.mean(axis=0)
    _, _, V = np.linalg.svd(P - c); u = V[0]; t = (P - c) @ u
    A, B = c + u * t.min(), c + u * t.max()
    if tipo == 'baculo':  # la cabeza es el extremo de arriba
        A, B = A + (OX, OY), B + (OX, OY)
        return (A, B) if A[1] > B[1] else (B, A)
    # espada y daga: la guarda es dorada o de color piel; la hoja, gris
    g = np.array([recolor.clase(*x[y, xx, :3]) in ('amarillo', 'marron', 'piel') and x[y, xx, :3].max() > 60 for y, xx in zip(ys, xs)])
    if g.sum() < 2:
        return None
    h = P[g].mean(axis=0) + (OX, OY); A, B = A + (OX, OY), B + (OX, OY)
    return (A, B) if np.hypot(*(A - h)) < np.hypot(*(B - h)) else (B, A)


def girar(ico, a_, b_, A, B, ancho, tope, espejo=1):
    """El ícono llevado al segmento A->B (mano->punta): `a_` y `b_` son la guarda y la punta en el
    ícono, `ancho` su escala a lo ancho y `tope` cuánto se mira a cada lado del eje. 4x4 muestras."""
    x = np.array(ico).astype(float); h, w = x.shape[:2]
    a_, b_ = np.array(a_, float), np.array(b_, float)
    li = np.hypot(*(b_ - a_)); ui = (b_ - a_) / li; vi = np.array([-ui[1], ui[0]])
    ld = np.hypot(*(B - A)); ud = (B - A) / ld; vd = np.array([-ud[1], ud[0]])
    out = np.zeros((AH, AW, 4), np.uint8)
    for y in range(AH):
        for xx in range(AW):
            acc = []
            for sy in range(4):
                for sx in range(4):
                    p = np.array([xx - 0.375 + sx / 4, y - 0.375 + sy / 4]) - A
                    t, s = p @ ud, p @ vd
                    if abs(s) > tope:
                        continue
                    q = a_ + ui * (t * li / ld) + vi * (espejo * s / ancho)
                    i, j = int(round(q[1])), int(round(q[0]))
                    if 0 <= i < h and 0 <= j < w and x[i, j, 3] > 0:
                        acc.append(x[i, j, :3])
            if len(acc) >= 7:
                c = np.array(acc); l = c.max(axis=1)
                claros = c[l > 40]  # el contorno negro no se come el dibujo
                out[y, xx, :3] = np.median(claros if len(claros) >= 6 else c, axis=0); out[y, xx, 3] = 255
    return contorno(limpiar(Image.fromarray(out, 'RGBA')))


def contorno(im):
    """Los píxeles del borde muy claros se dejan; sólo rellena agujeros de un píxel."""
    x = np.array(im); m = x[:, :, 3] > 0; p = np.pad(m, 1)
    hueco = ~m & p[:-2, 1:-1] & p[2:, 1:-1] & p[1:-1, :-2] & p[1:-1, 2:]
    for y, xx in zip(*np.nonzero(hueco)):
        x[y, xx] = x[y - 1, xx]
    return Image.fromarray(x, 'RGBA')


def dilatada(f, n):
    m = np.array(f)[:, :, 3] > 0
    m = np.pad(m, ((OY, AH - OY - m.shape[0]), (OX, AW - OX - m.shape[1])))
    return R.dilatar(m, n)


def parte(ico, a_, b_, t0, t1):
    """El ícono sin lo que queda fuera del tramo t0..t1 del eje mano->punta (para sacar su rampa)."""
    x = np.array(ico); a_, b_ = np.array(a_, float), np.array(b_, float); d = b_ - a_
    ys, xs = np.mgrid[0:x.shape[0], 0:x.shape[1]]
    t = ((xs - a_[0]) * d[0] + (ys - a_[1]) * d[1]) / (d @ d)
    x[(t < t0) | (t > t1)] = 0
    return Image.fromarray(x, 'RGBA')


def arma(ej, tipo):
    if tipo == 'arco':
        return arco(ej)
    base, a_, b_, ancho, tope = MANO[(ej, tipo)]
    ico = icono(ej, tipo); out = []
    # lo que asoma cuando el cuerpo tapa la mano es la hoja (o la vara del báculo)
    ram = R.rampa(parte(ico, a_, b_, *((0, 0.5) if tipo == 'baculo' else (0.35, 1.0))))
    largos = {'espada': (18, 24), 'daga': (9, 13), 'baculo': (22, 29)}[tipo]
    for d, fila in enumerate(S.anim_frames(S.ARMAS[base])):
        ejes = [eje(f, tipo) for f in fila]; nf = []
        for k, f in enumerate(fila):
            e = ejes[k]; o = Image.new('RGBA', (AW, AH))
            L = 0 if e is None else np.hypot(*(e[1] - e[0]))
            if tipo == 'baculo' and d == 3:  # al oeste el cuerpo tapa el pie de la vara
                A, B = e; u = (A - B) / L; A2 = B + u * 26
                o = np.array(girar(ico, a_, b_, A2, B, ancho, tope, -1))
                ys, xs = np.mgrid[0:AH, 0:AW]
                o[(xs - B[0]) * u[0] + (ys - B[1]) * u[1] > L + 1] = 0
                o = Image.fromarray(o, 'RGBA')
            elif tipo == 'baculo' and d == 0 and k < 3:  # de espaldas asoma la cabeza sobre el hombro
                A, B = ejes[1]
                if k == 0:
                    b0, b1 = fila[0].getbbox(), mayor(fila[1]).crop((0, 0, 40, 12)).getbbox()
                    v = np.array([(b0[0] + b0[2] - b1[0] - b1[2]) / 2, 0.0]); A, B = A + v, B + v
                elif k == 2:
                    A, B = e
                o = np.array(girar(ico, a_, b_, A, B, ancho, tope))
                ys, xs = np.mgrid[0:AH, 0:AW]  # la vara, sólo donde asoma en el original (el cuerpo la tapa)
                vara = (ys > B[1] + 10) & (abs(xs - B[0] - (A - B)[0] * (ys - B[1]) / (A - B)[1]) < 4)
                o[vara & ~dilatada(f, 1)] = 0
                o = Image.fromarray(o, 'RGBA')
            elif largos[0] <= L <= largos[1]:
                o = girar(ico, a_, b_, e[0], e[1], ancho, tope)
            elif f.getbbox():  # medio tapada por el cuerpo: la silueta del juego con los colores propios
                o.alpha_composite(R.a_rampa(mayor(f), ram), (OX, OY))
            nf.append(o)
        out.append(nf)
    return out


def arco(ej):
    """El arco del juego (animación 7) visto en cada pose es un trazo de 1-2 px: se conserva la pose y
    cada tramo toma los colores del mismo tramo del ícono (puntas, palas y empuñadura), con las
    partes gruesas del ícono (cuernos del Caos, remates de la Armada) engrosadas."""
    ico = np.array(icono(ej, 'arco')); m = ico[:, :, 3] > 0
    ys, xs = np.nonzero(m)
    # el eje del ícono va de abajo a la izquierda a arriba a la derecha; la cuerda es de 1 px y no cuenta
    p = np.pad(m, 1).astype(int); vec = sum(p[1 + dy:33 + dy, 1 + dx:33 + dx] for dy in (-1, 0, 1) for dx in (-1, 0, 1))
    ok = vec[ys, xs] >= 5; ys, xs = ys[ok], xs[ok]
    t = (xs - ys + 31) / 62.0; t = (t - t.min()) / (t.max() - t.min()); col = ico[ys, xs, :3].astype(float); l = col.max(axis=1)
    nb = 9; tr = np.minimum((t * nb).astype(int), nb - 1)
    pal = []
    for b in range(nb):
        q = (tr == b) & (l > 34)
        c = col[q] if q.sum() >= 3 else col[(np.abs(tr - b) <= 1) & (l > 34)]
        pal.append(c[np.argsort(c.max(axis=1))])
    grueso = np.array([(tr == b).sum() for b in range(nb)]); grueso = grueso > np.median(grueso) * 1.15
    out = []
    for fila in S.anim_frames(S.ARMAS[7]):
        nf = []
        for f in fila:
            o = np.zeros((AH, AW, 4), np.uint8)
            if f.getbbox():
                g_ = Image.new('RGBA', (AW, AH)); g_.alpha_composite(mayor(f), (OX, OY))
                x = np.array(g_); mm = x[:, :, 3] > 0
                yy, xx = np.nonzero(mm); P = np.stack([xx, yy], 1).astype(float); c = P.mean(axis=0)
                _, _, V = np.linalg.svd(P - c); u = V[0] * (1 if V[0][1] < 0 else -1)
                s = (P - c) @ u; s = (s - s.min()) / max(1e-6, s.max() - s.min())
                lum = x[yy, xx, :3].max(axis=1).astype(float)
                rango = np.argsort(np.argsort(lum)) / max(1, len(lum) - 1)
                for i in range(len(yy)):
                    b = min(int(s[i] * nb), nb - 1); pb = pal[b]
                    o[yy[i], xx[i], :3] = pb[int(round((0.25 + 0.75 * rango[i]) * (len(pb) - 1)))]; o[yy[i], xx[i], 3] = 255
                    if grueso[b] and len(yy) > 24 and xx[i] + 1 < AW and not (xx[i] + 1 < mm.shape[1] and mm[yy[i], xx[i] + 1]):
                        o[yy[i], xx[i] + 1, :3] = pb[len(pb) // 4]; o[yy[i], xx[i] + 1, 3] = 255
            nf.append(Image.fromarray(o, 'RGBA'))
        out.append(nf)
    return out


# ------------------------------------------------------------------ registro en cliente-editado/
# pieza: (ejército, objeto) -> nombre; el orden da los números (casco 54-59, escudo 50-55, arma 49-60)
EJERCITOS = ('armada', 'caos', 'milicia')
NOMBRES = {
    ('armada', 'espada'): 'Espada Imperial', ('caos', 'espada'): 'Espada de Guerrero Abismal',
    ('milicia', 'espada'): 'Alfanje del Miliciano',
    ('armada', 'arco'): 'Arco de Cazador Imperial', ('caos', 'arco'): 'Arco de Cazador Abismal',
    ('milicia', 'arco'): 'Arco del Montaraz Miliciano',
    ('armada', 'baculo'): 'Báculo del Orden', ('caos', 'baculo'): 'Báculo de la Destrucción',
    ('milicia', 'baculo'): 'Cayado de la Milicia',
    ('armada', 'daga'): 'Daga del Alba Imperial', ('caos', 'daga'): 'Kris Abismal',
    ('milicia', 'daga'): 'Puñal del Miliciano',
    ('armada', 'casco'): 'Yelmo del Águila Imperial', ('caos', 'casco'): 'Yelmo del Demonio Abismal',
    ('milicia', 'casco'): 'Capelina del Miliciano',
    ('armada', 'gorro'): 'Capirote Estrellado Imperial', ('caos', 'gorro'): 'Sombrero de la Calavera Abismal',
    ('milicia', 'gorro'): 'Sombrero de Plumas Miliciano',
    ('armada', 'escudo'): 'Escudo del Águila Imperial', ('caos', 'escudo'): 'Escudo del Demonio Abismal',
    ('milicia', 'escudo'): 'Pavés del Miliciano',
    ('armada', 'liviano'): 'Rodela Alada Imperial', ('caos', 'liviano'): 'Broquel de Alas Abismales',
    ('milicia', 'liviano'): 'Rodela de Tablas Miliciana',
}
CASCO0, ESCUDO0, ARMA0 = 54, 50, 49


def main():
    libres = [n for x, y in HUECOS for n in range(x, y + 1)]
    mio = lambda n: any(x <= n <= y for x, y in HUECOS)
    ajenos = [n for n in R.GN if mio(n)]
    previo = os.path.join(AQUI, 'faccion.json')
    mios = set(json.load(open(previo))['grhs']) if os.path.exists(previo) else set()
    assert set(ajenos) <= mios, sorted(set(ajenos) - mios)[:5]
    assert not [n for n in libres if n in a.G]
    pos = {'g': 0, 'ar': ARCH0}; lineas = []; res = {'iconos': {}, 'anim': {}}
    listas = {'cascos-nuevos.txt': [], 'escudos-nuevos.txt': [], 'armas-nuevas.txt': []}
    d_bmp = os.path.join(ED, 'Graficos')
    for n in range(ARCH0, ARCH_FIN + 1):
        if os.path.exists(f'{d_bmp}/{n}.bmp'):
            os.remove(f'{d_bmp}/{n}.bmp')

    def nuevo():
        n = libres[pos['g']]; pos['g'] += 1; return n

    def archivo(img):
        n = pos['ar']; pos['ar'] += 1; assert n <= ARCH_FIN
        a_rgb(img)[0].save(f'{d_bmp}/{n}.bmp'); return n

    for ej in EJERCITOS:
        for p in ('espada', 'arco', 'baculo', 'daga', 'casco', 'gorro', 'escudo', 'liviano'):
            im = icono(ej, p); n_ar = archivo(im); n = nuevo(); rgb, op = a_rgb(im)
            res['iconos'][f'{ej} {p}'] = n
            lineas.append(f'{n}={n_ar},0,0,32,32,{color_mm(rgb, op)} ; {NOMBRES[(ej, p)]} (ícono, PixelLab) (P-80)')

    def hoja(fr, nombre, base):
        """Una hoja por pieza; los cuadros repetidos (o vacíos) comparten número."""
        w, h = fr[0][0].size; img = Image.new('RGBA', (w * max(map(len, fr)), h * 4)); vistos = {}; out = []
        for r, d in enumerate(fr):
            for k, f in enumerate(d):
                img.alpha_composite(f, (k * w, r * h))
        n_ar = archivo(img)
        for r, d in enumerate(fr):
            ids = []
            for k, f in enumerate(d):
                b = f.tobytes()
                if b not in vistos:
                    n = vistos[b] = nuevo(); rgb, op = a_rgb(f)
                    lineas.append(f'{n}={n_ar},{k * w},{r * h},{w},{h},{color_mm(rgb, op)} ; {nombre} {"NESO"[r]}{k + 1} (P-80)')
                ids.append(vistos[b])
            if base is None:
                out.append(ids[0]); continue
            n = nuevo(); out.append(n)
            lineas.append(f'{n}=anim,{a.G[base[r]].get("speed", 1)},' + ','.join(map(str, ids)) + f' ; {nombre} caminar {"NESO"[r]} (P-80)')
        return out

    k = {'cascos-nuevos.txt': CASCO0, 'escudos-nuevos.txt': ESCUDO0, 'armas-nuevas.txt': ARMA0}
    for ej in EJERCITOS:
        for p in ('casco', 'gorro', 'escudo', 'liviano', 'espada', 'arco', 'baculo', 'daga'):
            nom = NOMBRES[(ej, p)]
            if p in ('casco', 'gorro'):
                f, ids = 'cascos-nuevos.txt', hoja(casco(ej, p), nom + ' (puesto)', None)
            elif p in ('escudo', 'liviano'):
                f, ids = 'escudos-nuevos.txt', hoja(escudo(ej, p), nom + ' (en el brazo)', S.ESCUDOS[BASE_ESC])
            else:
                b = 7 if p == 'arco' else MANO[(ej, p)][0]
                f, ids = 'armas-nuevas.txt', hoja(arma(ej, p), nom + ' (en la mano)', S.ARMAS[b])
            listas[f].append(f'{k[f]}=' + ','.join(map(str, ids)) + f' ; {nom} (P-80)')
            res['anim'][f'{ej} {p}'] = k[f]; k[f] += 1
    reescribir('graficos-nuevos.txt', lineas)
    for f, l in listas.items():
        reescribir(f, l)
    res['grhs'] = libres[:pos['g']]; res['archivos'] = [ARCH0, pos['ar'] - 1]
    json.dump(res, open(previo, 'w'), indent=0)
    print({x: y for x, y in res.items() if x != 'grhs'}, pos['g'], 'gráficos')


def reescribir(nombre, nuevas):
    """Saca lo marcado `(P-80)` y agrega lo nuevo al final (cp1252, CRLF)."""
    p = os.path.join(ED, nombre)
    v = [l for l in open(p, 'rb').read().decode('cp1252').splitlines() if not l.rstrip().endswith('(P-80)')]
    open(p, 'wb').write(('\r\n'.join(v + nuevas) + '\r\n').encode('cp1252'))


if __name__ == '__main__':
    main()
