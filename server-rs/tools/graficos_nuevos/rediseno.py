"""D-447 (P-73): rediseño de lo que era un recoloreo de otro objeto.

Pedido del dueño: *"Hay nuevos ítems que no tienen nuevo estilo ni nada, son réplicas de otros
en otros colores. Un ejemplo muy bruto es el escudo de tortuga para cazadores, lo multiplicaste y
cambiaste de color N veces nomás."*

Correr con `python3 -I rediseno.py` desde esta carpeta (Cliente/ del repo, Pillow y numpy). No
llama a PixelLab: usa las salidas guardadas en `pixellab/rediseno/` (las pide `rediseno_pl.py`;
pedidos, semillas y costo en `pixellab/rediseno/costos_pixellab.log`).

* Íconos: cada GrhIndex de `rediseno_prompts.ICONOS` (los 143 recoloreos de D-440, los de facción
  de D-415, el Gorro de Hechicería y algunas piezas de los sets que salían iguales al original)
  pasa a un dibujo propio de PixelLab (bitforge 32x32 sin imagen inicial, con el ícono original
  como estilo). **Los números no cambian**: se reescribe su línea de `graficos-nuevos.txt` para
  que apunte a las hojas nuevas (`Graficos/19600.bmp` en adelante), así obj.dat no se toca.
* Escudos en la mano: la cara del escudo (sur y oeste) es el ícono nuevo achicado dentro de la
  silueta de un escudo del juego (cada uno elige una silueta que va con su nombre); el dorso
  (este) y el canto (norte), con los tonos oscuros y el borde del ícono. Los sets (33-36) cambian
  sus cuadros; los broqueles de madera 1909-1918 (que usaban el del Escudo de Tortuga, el 6)
  tienen escudos nuevos 40-49.
* Armas en la mano, cascos y gorros de los sets y cuerpos para bajos y de facción: bitforge sobre
  la hoja entera (el recoloreo como imagen inicial, el original o la versión alta rediseñada como
  estilo y la paleta del ícono nuevo), recortado a la silueta del original (+1 px en armas y
  cascos) para que cada cuadro quede donde estaba.

Lo que reescriben otros scripts (set_glacial.py, sets_tematicos.py, gen.py) lo vuelve a apuntar
este: los dos primeros lo llaman al terminar."""
import sys, os, re, json, colorsys
AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
import numpy as np
from PIL import Image
import aoidx as a

RAIZ = a.RAIZ
ED = os.path.join(RAIZ, 'cliente-editado')
PLD = os.path.join(AQUI, 'pixellab', 'rediseno')
OBJDAT = os.path.join(RAIZ, 'datos-editados', 'Dat', 'obj.dat')
ARCH0, ARCH_FIN = 19600, 19699
GRH0, GRH_FIN = 28100, 29999


# ------------------------------------------------------------------ listas de cliente-editado
def leer_lineas(nombre):
    p = os.path.join(ED, nombre)
    return open(p, 'rb').read().decode('cp1252').splitlines() if os.path.exists(p) else []


def graficos():
    g = {}
    for ln in leer_lineas('graficos-nuevos.txt') + leer_lineas('cuerpos-cliente.txt'):
        m = re.match(r'\s*(\d+)=anim,(\d+),([\d,]+)', ln)
        if m:
            g[int(m.group(1))] = {'frames': [int(x) for x in m.group(3).split(',') if x], 'speed': int(m.group(2))}
            continue
        m = re.match(r'\s*(\d+)=(\d+),(-?\d+),(-?\d+),(\d+),(\d+)', ln)
        if m:
            n, ar, x, y, w, h = map(int, m.groups())
            g[n] = {'archivo': ar, 'x': x, 'y': y, 'w': w, 'h': h}
    return g


def lista_ind(nombre):
    out = {}
    for ln in leer_lineas(nombre):
        m = re.match(r'\s*(\d+)=([-\d,]+)', ln)
        if m:
            out[int(m.group(1))] = [int(x) for x in m.group(2).split(',') if x]
    return out


_bmp = {}


def bmp(ar):
    if ar not in _bmp:
        p = os.path.join(ED, 'Graficos', f'{ar}.bmp')
        if os.path.exists(p):
            x = np.array(Image.open(p).convert('RGB'))
            _bmp[ar] = np.dstack([x, np.where((x == 0).all(axis=2), 0, 255).astype(np.uint8)])
        else:
            _bmp[ar] = a.bmp(ar)
    return _bmp[ar]


def img(grh, G=None):
    d = (G or GN).get(grh) or a.G[grh]
    if 'frames' in d:
        d = (G or GN).get(d['frames'][0]) or a.G[d['frames'][0]]
    x = bmp(d['archivo'])
    return Image.fromarray(x[d['y']:d['y'] + d['h'], d['x']:d['x'] + d['w']].copy(), 'RGBA')


def cuadros(anim, G=None):
    G = G or GN
    d = G.get(anim) or a.G[anim]
    return d['frames'] if 'frames' in d else [anim]


GN = graficos()


# ------------------------------------------------------------------ utilidades de color
def lum(rgb):
    rgb = np.asarray(rgb, float)
    return 0.299 * rgb[..., 0] + 0.587 * rgb[..., 1] + 0.114 * rgb[..., 2]


def rampa(icono, n=7, desde=0.0, hasta=1.0):
    """Colores del ícono ordenados por brillo (n escalones entre los cuantiles desde..hasta)."""
    x = np.array(icono.convert('RGBA')); c = x[x[:, :, 3] > 0][:, :3].astype(float)
    c = c[np.argsort(lum(c))]
    return [c[min(len(c) - 1, int((desde + (hasta - desde) * k / max(1, n - 1)) * (len(c) - 1)))].astype(int) for k in range(n)]


def a_rampa(frame, ram):
    """Cada píxel del cuadro al color de `ram` de su brillo relativo (para el dorso y el canto)."""
    x = np.array(frame.convert('RGBA')); m = x[:, :, 3] > 0
    if not m.any():
        return frame
    l = lum(x[:, :, :3]); lo, hi = l[m].min(), l[m].max()
    t = (l - lo) / max(1.0, hi - lo)
    idx = np.clip(np.round(t * (len(ram) - 1)).astype(int), 0, len(ram) - 1)
    out = x.copy()
    for k, c in enumerate(ram):
        out[m & (idx == k), :3] = c
    return Image.fromarray(out, 'RGBA')


def paleta_de(icono):
    x = np.array(icono.convert('RGBA'))
    return np.unique(x[x[:, :, 3] > 0][:, :3], axis=0).astype(int)


def a_paleta(rgb, pal):
    d = ((rgb[:, :, None, :].astype(int) - pal[None, None, :, :]) ** 2).sum(axis=3)
    return pal[d.argmin(axis=2)]


def recorte(icono):
    x = np.array(icono.convert('RGBA')); ys, xs = np.nonzero(x[:, :, 3] > 0)
    return icono.crop((xs.min(), ys.min(), xs.max() + 1, ys.max() + 1))


def achicar(icono, w, h):
    """El ícono (recortado) a w x h: promedio por área y vuelta a la paleta del ícono."""
    ic = recorte(icono).convert('RGBA'); x = np.array(ic).astype(float)
    al = x[:, :, 3:] / 255.0; pre = np.dstack([x[:, :, :3] * al, al * 255]).astype(np.uint8)
    r = np.array(Image.fromarray(pre, 'RGBA').resize((w, h), Image.BOX)).astype(float)
    a_ = r[:, :, 3] / 255.0; rgb = r[:, :, :3] / np.maximum(a_[:, :, None], 1e-3)
    rgb = a_paleta(np.clip(rgb, 0, 255), paleta_de(ic))
    return rgb, a_ >= 0.35


# ------------------------------------------------------------------ escudos en la mano
def escudo_desde_icono(base, icono):
    """Cuadros de un escudo (filas N, E, S, O) con la silueta del escudo `base` del juego y la cara
    del ícono nuevo. Devuelve la lista de filas de cuadros RGBA (mismo tamaño que el original)."""
    from set_glacial import ESCUDOS, anim_frames
    fr = anim_frames(ESCUDOS[base])
    oscuro = rampa(icono, 4, 0.0, 0.35)
    borde = rampa(icono, 5, 0.05, 0.7)
    out = []
    for r, fila in enumerate(fr):
        nf = []
        for f in fila:
            x = np.array(f.convert('RGBA')); m = x[:, :, 3] > 0
            if not m.any():
                nf.append(f); continue
            ys, xs = np.nonzero(m); x0, x1, y0, y1 = xs.min(), xs.max() + 1, ys.min(), ys.max() + 1
            w, h = x1 - x0, y1 - y0
            cara = r in (2, 3) and w >= 5
            if not cara:
                nf.append(a_rampa(f, oscuro if r == 1 else borde)); continue
            rgb, op = achicar(icono, w, h)
            o = np.zeros_like(x)
            sub = m[y0:y1, x0:x1]
            blk = o[y0:y1, x0:x1]
            blk[:, :, :3] = rgb; blk[:, :, 3] = 255
            # lo que la silueta tiene y el ícono achicado no: el borde del ícono
            falta = sub & ~op
            blk[falta, :3] = borde[1]
            blk[~sub] = 0
            o[y0:y1, x0:x1] = blk
            # contorno oscuro como los escudos del juego
            mm = o[:, :, 3] > 0
            pad = np.pad(mm, 1)
            interior = pad[:-2, 1:-1] & pad[2:, 1:-1] & pad[1:-1, :-2] & pad[1:-1, 2:]
            o[mm & ~interior, :3] = (np.array(oscuro[0]) * 0.6).astype(int)
            nf.append(Image.fromarray(o.astype(np.uint8), 'RGBA'))
        out.append(nf)
    return out


# ------------------------------------------------------------------ piezas puestas registradas
def anims_puestos(tipo, num):
    lista = {'cuerpo': 'cuerpos-nuevos.txt', 'casco': 'cascos-nuevos.txt', 'escudo': 'escudos-nuevos.txt', 'arma': 'armas-nuevas.txt'}[tipo]
    return lista_ind(lista)[num][:4]


def frames_puestos(tipo, num, original=False):
    """Cuadros registrados (filas N, E, S, O) de un cuerpo/casco/escudo/arma de cliente-editado."""
    return [[img(f) for f in cuadros(g)] for g in anims_puestos(tipo, num)]


def frames_base(tipo, num, base):
    if base is None:
        return frames_puestos(tipo, num)
    if tipo == 'cuerpo':
        return a.body_frames(base)[0]
    raise ValueError(tipo)


ELEGIDOS_PATH = os.path.join(PLD, 'elegidos.json')


def elegidos():
    return json.load(open(ELEGIDOS_PATH, encoding='utf-8')) if os.path.exists(ELEGIDOS_PATH) else {}


def limpiar_icono(im):
    from prueba_pixellab import limpiar_icono as li
    return li(im)


def icono_nuevo(g):
    """El ícono rediseñado del GrhIndex g (la semilla elegida), o el que tiene hoy."""
    from rediseno_prompts import ICONOS
    if g in ICONOS:
        s = elegidos().get('iconos', {}).get(str(g), 11)
        p = os.path.join(PLD, 'iconos', f'{g}_s{s}.png')
        if os.path.exists(p):
            im = limpiar_icono(Image.open(p))
            import rediseno_pl as RP
            return sin_cabeza(im) if RP.tipo(g) == 'cuerpo' else im
    return img(g)


# ------------------------------------------------------------------ armado de las piezas
# Escudos de los sets (número -> silueta del juego, ícono del escudo).
ESCUDOS_SETS = {33: (29, 24087), 34: (16, 20653), 35: (7, 24338), 36: (23, 24480)}
# Broqueles livianos de D-440 (usaban el escudo 6, el del Escudo de Tortuga): objeto -> (escudo
# nuevo, silueta del juego que va con el nombre, ícono).
BROQUELES = {
    1909: (40, 16, 24615),  # Broquel de Roble: redondo de madera
    1910: (41, 20, 24616),  # Broquel de Fresno: redondo
    1911: (42, 16, 24617),  # Rodela de Mimbre Trenzado
    1912: (43, 20, 24618),  # Broquel Tachonado
    1913: (44, 6, 24619),   # Broquel de Corteza Élfica: ovalado
    1914: (45, 10, 24620),  # Rodela del Trovador: octogonal
    1915: (46, 18, 24621),  # Broquel de Ébano
    1916: (47, 12, 24622),  # Égida del Bosque: escudo de punta
    1917: (48, 24, 24623),  # Égida de Madera Élfica: almendrado
    1918: (49, 23, 24624),  # Égida del Árbol Ancestral (D-458: el 26 tapa la espalda)
}


def dilatar(m, n=1):
    for _ in range(n):
        p = np.pad(m, 1)
        m = p[1:-1, 1:-1] | p[:-2, 1:-1] | p[2:, 1:-1] | p[1:-1, :-2] | p[1:-1, 2:]
    return m


def puesta_final(clave, tipo, frames):
    """La salida de PixelLab (hoja entera) recortada a la silueta del original: en cuerpos, la
    silueta exacta con la piel del original (`set_glacial.dentro`); en armas y cascos, la silueta
    + 1 píxel."""
    import set_glacial as S
    s = elegidos().get('puestos', {}).get(clave, 7)
    p = os.path.join(PLD, 'puestos', f'{clave}_s{s}.png')
    if not os.path.exists(p):
        return None
    ai = Image.open(p).convert('RGBA')
    init = Image.open(os.path.join(PLD, 'init', clave + '.png')).convert('RGBA')
    if tipo == 'cuerpo':
        return S.cortar(S.dentro(ai, init), frames)
    x = np.array(ai); b = np.array(init)
    m = dilatar(b[:, :, 3] > 0, 1) & (x[:, :, 3] >= 128)
    out = np.zeros_like(x); out[m] = x[m]; out[m, 3] = 255
    falta = (b[:, :, 3] > 0) & ~m; out[falta] = b[falta]
    return S.cortar(Image.fromarray(out, 'RGBA'), frames)


def a_rgb(im):
    from prueba_pixellab import a_rgb as f
    return f(im)


def color_mm(rgb, op):
    from prueba_pixellab import color_mm as f
    return f(rgb, op)


def objdat_anim(cambios):
    """Cambia `Anim=` de objetos de datos-editados/Dat/obj.dat (UTF-16 LE con BOM, CRLF)."""
    b = open(OBJDAT, 'rb').read(); t = b[2:].decode('utf-16-le'); antes = t
    for i, v in cambios.items():
        m = re.search(r'(?im)^\[OBJ%d\][^\r\n]*\r\n' % i, t)
        fin = re.search(r'\r\n(?=\r\n|\[|\')', t[m.end() - 2:])
        e = m.end() - 2 + fin.start() + 2 if fin else len(t)
        sec = t[m.start():e]
        sec2, k = re.subn(r'(?im)^Anim=[^\r\n]*', f'Anim={v}', sec, count=1)
        assert k == 1, i
        t = t[:m.start()] + sec2 + t[e:]
    if t != antes:
        open(OBJDAT, 'wb').write(b'\xff\xfe' + t.encode('utf-16-le'))


def reescribir_lista(nombre, nuevas, es_mio, cab=''):
    p = os.path.join(ED, nombre)
    viejas = leer_lineas(nombre) or ([cab] if cab else [])
    quedan = []
    for l in viejas:
        t = l.strip()
        try:
            num = int(t.split('=')[0]) if t and t[0] not in "';#[" and '=' in t else None
        except ValueError:
            num = None
        if (num is None or not es_mio(num)) and 'D-447' not in l:
            quedan.append(l)
    open(p, 'wb').write(('\r\n'.join(quedan + nuevas) + '\r\n').encode('cp1252'))


def main():
    from rediseno_prompts import ICONOS
    import set_glacial as S
    global GN
    GN = graficos()
    os.makedirs(os.path.join(ED, 'Graficos'), exist_ok=True)
    reemplazo = {}   # grh -> (archivo, x, y, w, h, color)
    nuevas = []      # líneas de gráficos nuevos (broqueles)
    ar = [ARCH0]
    resumen = {'iconos': [], 'escudos': [], 'puestos': [], 'sin_cambio': []}

    def archivo():
        n = ar[0]; ar[0] += 1; assert n <= ARCH_FIN, n; return n

    # 1. íconos: hojas de 8x8
    gs = [g for g in sorted(ICONOS) if g in GN]
    lista = [(g, icono_nuevo(g)) for g in gs]
    lista = [(g, im) for g, im in lista if im.size == (32, 32)]
    for h in range(0, len(lista), 64):
        n_ar = archivo(); hoja = Image.new('RGBA', (256, 32 * ((len(lista[h:h + 64]) + 7) // 8)))
        for k, (g, im) in enumerate(lista[h:h + 64]):
            x, y = (k % 8) * 32, (k // 8) * 32; hoja.alpha_composite(im, (x, y))
            rgb, op = a_rgb(im)
            reemplazo[g] = (n_ar, x, y, 32, 32, color_mm(rgb, op))
            resumen['iconos'].append(g)
        a_rgb(hoja)[0].save(os.path.join(ED, 'Graficos', f'{n_ar}.bmp'))

    def guardar_hoja(frames_por_dir, grhs_por_dir):
        img_ = S.hoja(frames_por_dir); W, H = S.celdas(frames_por_dir); n_ar = archivo()
        a_rgb(img_)[0].save(os.path.join(ED, 'Graficos', f'{n_ar}.bmp'))
        for r, (fila, gfila) in enumerate(zip(frames_por_dir, grhs_por_dir)):
            for k, (f, g) in enumerate(zip(fila, gfila)):
                rgb, op = a_rgb(f)
                reemplazo[g] = (n_ar, k * W, r * H, f.width, f.height, color_mm(rgb, op))
        return n_ar

    # 2. escudos de los sets: mismos números, cuadros nuevos
    for num, (base, ic) in ESCUDOS_SETS.items():
        grhs = [cuadros(g) for g in anims_puestos('escudo', num)]
        fr = escudo_desde_icono(base, icono_nuevo(ic))
        assert [len(x) for x in fr] == [len(x) for x in grhs], num
        fr = [[f.crop((0, 0) + img(g).size) for f, g in zip(fila, gf)] for fila, gf in zip(fr, grhs)]
        guardar_hoja(fr, grhs); resumen['escudos'].append(num)

    # 3. broqueles: escudos nuevos 40-49 (gráficos nuevos en el hueco 28100-29999 del cliente)
    propios = {int(m.group(1)) for m in (re.match(r'\s*(\d+)=', l) for l in leer_lineas('graficos-nuevos.txt') if '(D-447)' in l) if m}
    libres = [n for n in range(GRH0, GRH_FIN + 1) if n not in a.G and (n not in GN or n in propios)]
    sig = [0]

    def nuevo():
        n = libres[sig[0]]; sig[0] += 1; return n
    escudos_l, anim_obj = [], {}
    for obj, (num, base, ic) in sorted(BROQUELES.items()):
        fr = escudo_desde_icono(base, icono_nuevo(ic))
        grhs = [[nuevo() for _ in fila] for fila in fr]
        n_ar = guardar_hoja(fr, grhs)
        anims = []
        for r, gf in enumerate(grhs):
            for g in gf:
                d = reemplazo.pop(g)
                nuevas.append(f'{g}={d[0]},{d[1]},{d[2]},{d[3]},{d[4]},{d[5]} ; escudo {num} {"NESO"[r]} (D-447)')
            n = nuevo(); anims.append(n)
            vel = a.G[S.ESCUDOS[base][r]].get('speed', 1)
            nuevas.append(f'{n}=anim,{vel},' + ','.join(map(str, gf)) + f' ; escudo {num} caminar {"NESO"[r]} (D-447)')
        escudos_l.append(f'{num}={anims[0]},{anims[1]},{anims[2]},{anims[3]} ; {NOMBRES_BROQUEL[obj]} (D-447)')
        anim_obj[obj] = num
        resumen['escudos'].append(num)

    # 4. cuerpos, cascos y armas de PixelLab
    import rediseno_pl as RP
    for p in RP.piezas_puestas():
        clave, tipo, num = p[:3]
        if tipo == 'casco':  # a 16x25 PixelLab sólo los agrisaba: quedan como estaban (ver D-447)
            resumen['sin_cambio'].append(clave); continue
        grhs = [cuadros(g) for g in anims_puestos(tipo, num)]
        orig = [[img(g) for g in gf] for gf in grhs]  # sólo se usa el tamaño de cada cuadro
        fr = puesta_final(clave, tipo, orig)
        if fr is None:
            resumen['sin_cambio'].append(clave); continue
        guardar_hoja(fr, grhs); resumen['puestos'].append(clave)

    # 5. escribir: líneas reemplazadas, nuevas, listas y obj.dat
    lineas = leer_lineas('graficos-nuevos.txt'); out = []
    for ln in lineas:
        if '(D-447)' in ln or ln.startswith("' D-447"):
            continue
        m = re.match(r'\s*(\d+)=(\d+),(-?\d+),(-?\d+),(\d+),(\d+),(\d+)(.*)$', ln)
        if m and int(m.group(1)) in reemplazo:
            g = int(m.group(1)); d = reemplazo[g]; resto = m.group(8)
            if '[D-447]' not in resto:
                resto += ' [D-447]'
            ln = f'{g}={d[0]},{d[1]},{d[2]},{d[3]},{d[4]},{d[5]}{resto}'
        out.append(ln)
    out.append("' D-447 (P-73): escudos propios de los broqueles de madera (antes, el del Escudo de Tortuga)")
    out += nuevas
    open(os.path.join(ED, 'graficos-nuevos.txt'), 'wb').write(('\r\n'.join(out) + '\r\n').encode('cp1252'))
    reescribir_lista('escudos-nuevos.txt', escudos_l, lambda n: n in {v[0] for v in BROQUELES.values()})
    objdat_anim(anim_obj)
    resumen['archivos'] = [ARCH0, ar[0] - 1]
    resumen['graficos_nuevos'] = [libres[0], libres[sig[0] - 1]] if sig[0] else []
    json.dump(resumen, open(os.path.join(AQUI, 'rediseno.json'), 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    print({k: (len(v) if isinstance(v, list) else v) for k, v in resumen.items()}, resumen['sin_cambio'])


NOMBRES_BROQUEL = {1909: 'Broquel de Roble', 1910: 'Broquel de Fresno', 1911: 'Rodela de Mimbre Trenzado',
                   1912: 'Broquel Tachonado', 1913: 'Broquel de Corteza Élfica', 1914: 'Rodela del Trovador',
                   1915: 'Broquel de Ébano', 1916: 'Égida del Bosque', 1917: 'Égida de Madera Élfica',
                   1918: 'Égida del Árbol Ancestral'}


def sin_cabeza(im):
    """Los íconos de armadura del juego no tienen cabeza; PixelLab casi siempre la dibuja. Se
    borra lo que asoma por encima de los hombros (filas angostas y centradas arriba del primer
    renglón ancho) y se cierra el cuello con el contorno."""
    x = np.array(im.convert('RGBA')); m = x[:, :, 3] > 0
    if not m.any():
        return im
    anchos = m.sum(axis=1); ys = np.nonzero(anchos)[0]; top, bot = ys[0], ys[-1]
    maxw = anchos.max()
    hombro = next((y for y in range(top, bot + 1) if anchos[y] >= 0.6 * maxw), top)
    if hombro - top < 3:
        return im
    # borrar sólo la parte central (la cabeza); hombreras altas a los costados quedan
    cols = np.nonzero(m[hombro])[0]; cx = (cols.min() + cols.max()) / 2; half = max(3, 0.22 * (cols.max() - cols.min() + 1))
    for y in range(top, hombro):
        for xx in np.nonzero(m[y])[0]:
            if abs(xx - cx) <= half + 1:
                x[y, xx] = 0
    # cuello: los píxeles del hombro debajo de lo borrado pasan a contorno oscuro
    m2 = x[:, :, 3] > 0
    for xx in range(x.shape[1]):
        if m2[hombro, xx] and abs(xx - cx) <= half + 1 and (hombro == 0 or not m2[hombro - 1, xx]):
            x[hombro, xx, :3] = (x[hombro, xx, :3] * 0.35).astype(np.uint8)
    # píxeles sueltos que quedaron
    m2 = x[:, :, 3] > 0; p = np.pad(m2, 1)
    vec = p[:-2, 1:-1].astype(int) + p[2:, 1:-1] + p[1:-1, :-2] + p[1:-1, 2:]
    x[m2 & (vec == 0)] = 0
    return Image.fromarray(x, 'RGBA')


def parecido(a_, b_):
    """Qué tan "recoloreo" es b de a (0..1): misma silueta (IoU del alfa) y mismo dibujo en
    brillo (correlación de la luminancia dentro de la silueta común). Lo mismo que mira el test
    `equipamiento::ningun_icono_es_recoloreo_de_otro`."""
    def arr(im):
        x = np.zeros((32, 32, 4)); y = np.array(im.convert('RGBA')).astype(float)[:32, :32]
        x[:y.shape[0], :y.shape[1]] = y; return x
    a1, b1 = arr(a_), arr(b_)
    ma, mb = a1[:, :, 3] > 0, b1[:, :, 3] > 0
    u = (ma | mb).sum()
    if u == 0:
        return 0.0
    iou = (ma & mb).sum() / u
    m = ma & mb
    if m.sum() < 8:
        return 0.0
    la, lb = lum(a1[:, :, :3])[m], lum(b1[:, :, :3])[m]
    if la.std() < 1 or lb.std() < 1:
        return float(iou)
    return float(min(iou, np.corrcoef(la, lb)[0, 1]))


if __name__ == '__main__':
    main()
