"""P-314 (P-274, D-633) y P-316 (D-640): las monturas y las barcas nuevas, las que se consiguen jugando y las que son skins.

    python3 monturas.py                  escribe cliente-editado/monturas.txt y sus imágenes, los cuerpos del .exe viejo, los íconos, los objetos y los productos
    python3 monturas.py ver F [bajos|barcas]   las muestra con su jinete, caminando
    python3 tintes.py                    después: qué parte de cada skin cambia de color

No llama a PixelLab: usa lo que pidió `monturas_pl.py`. Volver a correrlo reemplaza lo suyo.
"""
import json
import os
import re
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
import numpy as np
from PIL import Image, ImageDraw, ImageOps

import aspectos_armas as W
import cuadros as Q
import emparejar as EM
import faccion as F
import monturas_pl as P

DIRS = ('north', 'east', 'south', 'west')
LADO, PIE = 128, 106                 # el lienzo de PixelLab y la fila del piso
BAJOS = .84                          # cuánto miden las de enanos y gnomos, como las que ya tenía el juego


# ------------------------------------------------------------------ las monturas
def piel(x, oscura=False):
    r, g, b = (x[..., k].astype(int) for k in range(3))
    return (x[..., 3] > 0) & (r > (170 if oscura else 225)) & (g > (115 if oscura else 150)) & (b > (85 if oscura else 110)) & (r - b > 50) & (r - g > 20) & (r - g < 75)


def cabeza_de(x, oscura=False):
    """Dónde está la cabeza calva del jinete: (x0, x1, y0, y1)."""
    p = piel(x, oscura).astype(int); c = np.pad(p.cumsum(0).cumsum(1), ((1, 0), (1, 0))); w, h = 11, 12
    s = c[h:, w:] - c[:-h, w:] - c[h:, :-w] + c[:-h, :-w]; y, a = np.unravel_index(s.argmax(), s.shape); assert s.max() > 60
    y, a = max(0, y - 1), max(0, a - 1); ys, xs = np.nonzero(p[y:y + h + 2, a:a + w + 2]); return a + xs.min(), a + xs.max(), y + ys.min(), y + ys.max()


# Los rumbos donde PixelLab dibujó mal algún cuadro: se usa el espejo del otro lado.
ESPEJO = {('ciervo', 'west'): 'east'}
# De espaldas, el tigre se va para un costado en la mitad de los cuadros: los tres buenos, y los mismos en espejo.
CUADROS = {('tigre', 'north'): (0, 4, 5)}
# Donde la cabeza del jinete vino en sombra.
SOMBRA = {('tigre', 'north'), ('pegaso', 'north')}
ALAS = {'pegaso'}


def leer(k, d, j):
    if (k, d) in ESPEJO:
        return leer(k, ESPEJO[k, d], j)[:, ::-1].copy()
    if (k, d) in CUADROS:
        c = CUADROS[k, d]; vuelta, j = j >= len(c), c[j % len(c)]
    else:
        vuelta = False
    im = Image.open(f'{P.SAL}/{k}/{d}_{j}.png').convert('RGBA'); q = Image.new('RGBA', (LADO, LADO)); q.alpha_composite(im, ((LADO - im.width) // 2, 5 if im.height < LADO else 0))
    x = np.array(q); x[x[..., 3] < 128] = 0; x[x[..., 3] > 0, 3] = 255; return x[:, ::-1].copy() if vuelta else x


def sin_cabeza(x, c, oscura=False):
    """La saca, con su contorno: el cliente dibuja encima la del personaje."""
    x0, x1, y0, y1 = c; osc = x[..., :3].max(-1) < 70; z = np.zeros(x.shape[:2], bool); z[y0 - 1:y1 + 1, x0 - 1:x1 + 2] = True
    p = piel(x, oscura); borde = z & osc; borde[y0 + 9:] = False
    x[z & (p | borde | (x[..., 0].astype(int) > x[..., 2] + 40))] = 0


def correr(x, dy, filas):
    """Sube o baja lo que está arriba de `filas` y saca o repite ahí las que hagan falta: el piso no se mueve."""
    a, b = filas; n = abs(dy)
    if not n:
        return x
    ys = {int(round(a + (b - a) * (i + .5) / n)) for i in range(n)}; assert len(ys) == n, (dy, filas)
    orden = [y for y in range(LADO) for _ in range((0 if dy > 0 else 2) if y in ys else 1)]
    orden = [-1] * dy + orden if dy > 0 else orden[n:]
    o = np.concatenate([x, np.zeros((1, LADO, 4), np.uint8)])[orden]; assert len(o) == LADO; return o


def altos(k):
    """({rumbo: cuadros}, la fila de la frente): la cabeza queda en el mismo lugar en todos, al medio."""
    x = {d: [leer(k, d, j) for j in range(6)] for d in DIRS}; c = {d: [cabeza_de(q, (k, d) in SOMBRA) for q in x[d]] for d in DIRS}
    alto = {d: int(np.median([q[2] for q in c[d]])) for d in DIRS}; Y = int(round(float(np.median(list(alto.values()))))); r = {}
    for d in DIRS:
        r[d] = []
        for q, (x0, x1, y0, y1) in zip(x[d], c[d]):
            sin_cabeza(q, (x0, x1, y0, y1), (k, d) in SOMBRA); fijo = Y - alto[d]; suelto = alto[d] - y0
            q = correr(q, suelto, (92, 101)); q = correr(q, fijo, (alto[d] + 13, 100) if abs(fijo) > 3 else (90, 101))
            q = np.roll(q, LADO // 2 - (x0 + x1 + 1) // 2, 1); r[d].append(Image.fromarray(q, 'RGBA'))
    if k in ALAS:
        r['north'] = [con_alas(n, s, Y) for n, s in zip(r['north'], r['south'])]
    return r, Y


def con_alas(n, s, Y):
    """De espaldas vino sin alas: las del cuadro de frente, por detrás del jinete."""
    x = np.array(s); m = LADO // 2; x[:, m - 9:m + 10] = 0; x[Y + 36:] = 0; r, g, b = (x[..., i].astype(int) for i in range(3)); c = x[..., 3] > 0
    ala = c & ((np.minimum(r, g) > 105) | (r > b + 60) & (g > 90)); q = np.pad(ala, 1); cerca = q[1:-1, 1:-1] | q[2:, 1:-1] | q[:-2, 1:-1] | q[1:-1, 2:] | q[1:-1, :-2]
    x[~(c & cerca)] = 0; x[:, 4:m] = x[:, :m - 4].copy(); x[:, m:LADO - 4] = x[:, m + 4:].copy()      # más cerca, que el jinete de espaldas es más angosto
    o = Image.fromarray(x, 'RGBA'); n = np.array(n); n[:Y + 11, m - 14:m + 15] = 0; o.alpha_composite(Image.fromarray(n, 'RGBA')); return o


def achicar(im, f):
    """Cada punto nuevo es el color que más se repite en lo que tapa: no inventa colores ni bordes borrosos."""
    x = np.asarray(im).astype(int); H, W = x.shape[:2]; h, w = round(H * f), round(W * f); n = 6; o = np.zeros((h, w, 4), np.uint8)
    g = x[((np.arange(h * n) + .5) / (h * n) * H).astype(int)][:, ((np.arange(w * n) + .5) / (w * n) * W).astype(int)]
    for i, j in np.argwhere(g[..., 3].reshape(h, n, w, n).mean((1, 3)) >= 127):
        b = g[i * n:i * n + n, j * n:j * n + n].reshape(-1, 4); b = b[b[:, 3] > 127][:, :3]
        o[i, j, :3] = b[(np.abs(b[:, None] - b[None]).sum(2) < 40).sum(1).argmax()]; o[i, j, 3] = 255
    return Image.fromarray(o, 'RGBA')


def alto_cabeza():
    """Cuántas filas hay entre el mentón de una cabeza del juego y el pie de su dibujo."""
    h = Q.cabeza(20, 2); return h.height - h.getbbox()[3]


def montura(k, bajo=False):
    """(cuadros del norte, este, sur y oeste en celdas iguales, dónde va la cabeza)."""
    r, Y = altos(k); pie, menton = PIE, Y + 12
    if bajo:
        r = {d: [achicar(i, BAJOS) for i in q] for d, q in r.items()}; pie, menton = round(PIE * BAJOS), round(menton * BAJOS)
    v = np.stack([np.array(i)[..., 3] for q in r.values() for i in q]).any(0); m = v.shape[1] // 2; xs, ys = np.nonzero(v.any(0))[0], np.nonzero(v.any(1))[0]
    w = max(m - xs[0], xs[-1] + 1 - m); pie = max(pie, ys[-1] + 1)
    return [[i.crop((m - w, ys[0], m + w, pie)) for i in r[d]] for d in DIRS], menton - pie + alto_cabeza()


# ------------------------------------------------------------------ las barcas
def barca_quieta(k):
    L = P.L; hoja = Image.open(f'{P.SAL}/barcos.png').convert('RGBA'); cel = lambda c, f: hoja.crop((c * L, f * L, c * L + L, f * L + L))
    if k == 'dragon':
        return [cel(3, 1), cel(0, 0), cel(1, 0), ImageOps.mirror(cel(0, 0))]
    if k == 'elfica':
        x = np.array(cel(3, 3)); r, b = x[..., 0].astype(int), x[..., 2].astype(int); c = (x[..., 3] > 0) & (b > r + 40) & (b > x[..., 1].astype(int) + 10)     # de espaldas no se ve el cristal
        x[c, :3] = (x[c, :3] @ np.array([.3, .4, .2]))[:, None].astype(np.uint8); return [Image.fromarray(x, 'RGBA'), cel(0, 2), cel(3, 2), ImageOps.mirror(cel(0, 2))]
    r = [P.vista(k, d) for d in DIRS]
    return [velas_claras(i) for i in r] if k == 'pirata' else [llamas(i) for i in r] if k == 'fantasma' else r


def velas_claras(im):
    """Los pliegues más oscuros de las velas negras eran iguales al contorno: se separan, para que se vean y se puedan teñir."""
    x = np.array(im); c = x[..., :3].astype(int); m = (x[..., 3] > 0) & (c.max(-1) - c.min(-1) < 14) & (c.max(-1) > 21) & (c.max(-1) < 48); x[m, :3] = (c[m] * .6 + 28).astype(np.uint8); return Image.fromarray(x, 'RGBA')


def llamas(im):
    """El fuego vino de un verde solo: el borde queda más oscuro y el medio, casi blanco."""
    x = np.array(im); r, g, b = (x[..., k].astype(int) for k in range(3)); m = (x[..., 3] > 0) & (g > 150) & (g > r + 25) & (g > b + 25); q = np.pad(m, 2)
    def adentro(q):
        return q & np.roll(q, 1, 0) & np.roll(q, -1, 0) & np.roll(q, 1, 1) & np.roll(q, -1, 1)
    u = adentro(q); d = adentro(u); u, d = u[2:-2, 2:-2], d[2:-2, 2:-2]
    x[m & ~u, :3] = (62, 178, 84); x[u & ~d, :3] = (134, 240, 134); x[d, :3] = (218, 255, 206); return Image.fromarray(x, 'RGBA')


def barca(k):
    """Cuatro cuadros por rumbo: se mece, como las del juego. De frente se inclina y de costado cabecea."""
    r = []
    for d, im in enumerate(barca_quieta(k)):
        x = np.array(im); x[x[..., 3] < 128] = 0; x[x[..., 3] > 0, 3] = 255; im = Image.fromarray(x, 'RGBA'); x0, y0, x1, y1 = im.getbbox(); m = (x0 + x1) // 2; w = max(m - x0, x1 - m) + 3
        q = Image.new('RGBA', (2 * w, y1 - y0 + 2)); q.alpha_composite(im.crop((x0, y0, x1, y1)), (w - (m - x0), 2)); x = np.array(q); H, W = x.shape[:2]; fila = []
        for s in (0, 1, 0, -1):
            o = np.zeros_like(x)
            if d in (0, 2):
                for y in range(H):
                    o[y] = np.roll(x[y], int(round(2 * s * (H - 1 - y) / H)), 0)
            else:
                for c in range(W):
                    n = int(round(1.4 * s * (c - W / 2) / (W / 2))); o[max(0, n):H + min(0, n), c] = x[max(0, -n):H - max(0, n), c]
            fila.append(Image.fromarray(o, 'RGBA'))
        r.append(fila)
    return r


# ------------------------------------------------------------------ lo que se escribe
GRH0, ARCH0, LISTA = 46001, 46000, 'monturas.txt'
MARCA = '(D-633)'
# Las que se consiguen jugando. El cuerpo es propio; el `.exe` viejo ve ahí la montura o la barca de siempre que se le parece.
OBJ0, CUERPO0, ICO0, ARCH_ICO = 2080, 624, 32761, 20010
COMPRA = {  # nombre, los cuerpos que ve el .exe viejo (altos, bajos), nivel, skill, golpe, defensa, precio
    'corcel': ('Corcel de Batalla', (416, 415), 34, 85, 32, (40, 42), 1200000),
    'oso': ('Oso de Guerra', (416, 415), 40, 100, 34, (43, 46), 2000000),
    'leon': ('León Blanco', (416, 415), 46, 100, 36, (47, 50), 3500000)}
FABRICA = {  # nombre, cuerpo viejo, navegación, carpintería, madera, golpe y defensa
    'drakar': ('Drakar', 84, 48, 50, 15000, 22),
    'carabela': ('Carabela', 85, 60, 72, 25000, 40),
    'fragata': ('Fragata de Guerra', 86, 75, 90, 32000, 60)}
# Las skins: se ven sobre cualquier montura o barca. El número de un producto no cambia: los nuevos se agregan al final.
MONT0, BARC0, PROD0 = 1101, 1151, 340
SKINS = [('ciervo', 'Ciervo Sagrado', 500, 'Un ciervo blanco de astas doradas, con un manto de hojas.'),
         ('lobo', 'Lobo de la Escarcha', 500, 'Un lobo gigante con cristales de hielo en el lomo.'),
         ('grifo', 'Grifo Real', 600, 'Cabeza de águila, cuerpo de león y las alas plegadas.'),
         ('pesadilla', 'Pesadilla', 600, 'Un caballo negro con la crin y los cascos en llamas.'),
         ('draco', 'Draco', 700, 'Un dragón sin alas, con cuernos y montura de cuero.'),
         ('pirata', 'Barco Pirata', 400, 'Velas negras con una calavera y un mascarón de oro.'),
         ('cisne', 'Barca del Cisne', 400, 'Una barca blanca con cuello de cisne y corona.'),
         ('elfica', 'Navío Élfico', 500, 'Casco de plata, velas de hoja y un cristal en la proa.'),
         ('fantasma', 'Barco Fantasma', 500, 'Un casco podrido, velas rotas y fuego verde.'),
         ('dragon', 'Barco Dragón', 600, 'Casco de escamas de jade, cabeza de dragón y vela roja.')]
# Las que se consiguen jugando, también como skin (P-316): con el mismo cuerpo.
TAMBIEN = [('corcel', 400, 'Caballo de guerra con barda de acero. También se consigue jugando, en el establo.'),
           ('oso', 450, 'Un oso pardo con placas de hierro. También se consigue jugando, en el establo.'),
           ('leon', 500, 'Melena blanca y arnés de oro. También se consigue jugando, en el establo.'),
           ('drakar', 300, 'Escudos en la borda y vela a rayas. También la hace un carpintero.'),
           ('carabela', 350, 'Dos mástiles y una estrella azul en la vela. También la hace un carpintero.'),
           ('fragata', 400, 'Tres mástiles y una fila de cañones. También la hace un carpintero.')]
# Las premium: lo que corren está en `ao-protocol/src/cuerpos.rs`, por el número de cuerpo.
PMONT0, PBARC0 = 1121, 1171
CORRE, NAVEGA = 'Corre un 25 % más que a pie; las otras monturas, un 20 %.', 'Navega un 5 % más rápido que las otras.'
PREMIUM = [('pegaso', 'Pegaso', 1000, f'Un corcel blanco con alas de puntas doradas. {CORRE}'),
           ('tigre', 'Tigre de la Tormenta', 1000, f'Un tigre negro con rayas de relámpago. {CORRE}'),
           ('behemot', 'Behemot de Lava', 1000, f'Una bestia de piedra con lava entre las grietas. {CORRE}'),
           ('osario', 'Dragón de Hueso', 1000, f'Un esqueleto de dragón con fuego violeta en las costillas. {CORRE}'),
           ('leviatan', 'Leviatán', 800, f'Casco de serpiente marina y velas que brillan. {NAVEGA}'),
           ('solar', 'Galera del Sol', 800, f'Casco de oro y un sol en la vela. {NAVEGA}'),
           ('glaciar', 'Barco de Hielo', 800, f'Casco de cristales de hielo y velas de escarcha. {NAVEGA}'),
           ('infernal', 'Barco Infernal', 800, f'Hierro negro con lava y una calavera con cuernos en la proa. {NAVEGA}')]
CUAL_ICONO = {'oso': 1, 'leon': 1, 'lobo': 1, 'carabela': 1, 'fantasma': 1, 'cisne': 1, 'dragon': 1, 'pegaso': 1, 'tigre': 1, 'behemot': 1, 'osario': 1, 'leviatan': 1, 'solar': 3, 'glaciar': 3}
INICIO = '; Skins de monturas y barcas (P-314, D-633). Las escribe tools/graficos_nuevos/monturas.py.'
RACIAL = {False: 'Altos', True: 'Bajos'}


def icono(k):
    cuales, hoja = (P.ICONO, 'iconos') if k in P.ICONO else (P.ICONO2, 'iconos2'); c, f = list(cuales).index(k), CUAL_ICONO.get(k, 0); return F.limpiar(Image.open(f'{P.SAL}/{hoja}.png').crop((c * 32, f * 32, c * 32 + 32, f * 32 + 32)))


def reescribir(nombre, nuevas):
    mios = {l.split('=')[0] for l in nuevas}; t = open(f'{W.ED}/{nombre}', encoding='cp1252', newline='').read().replace('\r', '').rstrip('\n').split('\n')
    t = [l for l in t if MARCA not in l and l.split('=')[0].strip() not in mios] + nuevas; open(f'{W.ED}/{nombre}', 'w', encoding='cp1252', newline='').write('\r\n'.join(t) + '\r\n')


def main():
    g, ar = iter(range(GRH0, 50000)), iter(range(ARCH0, 50000)); lineas, puestos, viejos = [], [], []
    for f in os.listdir(f'{W.ED}/Graficos'):
        if re.fullmatch(r'4[6-9]\d{3}\.bmp', f):
            os.remove(f'{W.ED}/Graficos/{f}')

    def poner(cuerpo, fr, cabeza, nombre):
        """Una imagen por cuerpo: una fila por rumbo. Los cuadros que se repiten van una vez."""
        ar_, dirs, vistos, col = next(ar), [], {}, max(len({f.tobytes() for f in d}) for d in fr); w = max(d[0].width for d in fr); h = max(d[0].height for d in fr); img = Image.new('RGBA', (w * col, h * 4))
        for r, d in enumerate(fr):
            ids, fw, fh = [], *d[0].size; c = 0
            for f in d:
                b = (r, f.tobytes())
                if b not in vistos:
                    vistos[b] = next(g); img.paste(f, (c * w, r * h)); lineas.append(f'{vistos[b]}={ar_},{c * w},{r * h},{fw},{fh},0 ; {nombre} {"NESO"[r]}{c + 1}'); c += 1
                ids.append(vistos[b])
            n = next(g); dirs.append(n); lineas.append(f'{n}=anim,1,' + ','.join(map(str, ids)) + f' ; {nombre} caminar {"NESO"[r]}')
        W.guardar(img, ar_); puestos.append(f'cuerpo {cuerpo}={",".join(map(str, dirs))},0,{cabeza} ; {nombre}')

    dibujadas = SKINS + PREMIUM; skin_ico = Image.new('RGBA', (32 * len(dibujadas), 32)); n_ico = next(ar); ico, suyo = {}, {}
    for n, (k, nombre, _, _) in enumerate(dibujadas):
        skin_ico.alpha_composite(icono(k), (n * 32, 0)); ico[k] = next(g); lineas.append(f'{ico[k]}={n_ico},{n * 32},0,32,32,0 ; {nombre} (ícono)')
    W.guardar(skin_ico, n_ico)
    objetos, cuerpo, obj = [], CUERPO0, OBJ0; tira = Image.new('RGB', (32 * 6, 32)); ico_l = []; cajas = {b: ','.join(map(str, Q.a.CUERPOS[b][:6])) for b in (84, 85, 86, 415, 416)}
    for n, k in enumerate([*COMPRA, *FABRICA]):
        nombre = (COMPRA.get(k) or FABRICA[k])[0]; suyo[k] = nombre, cuerpo; ico[k] = ICO0 + n; im = EM.clasico(W.a_rgb(icono(k))[0], ICO0 + n, **EM.FUERTE); tira.paste(im, (n * 32, 0)); m = np.array(im); m = m[m.any(2)].mean(0).astype(int)
        ico_l.append(f'{ICO0 + n}={ARCH_ICO},{n * 32},0,32,32,{m[0] + m[1] * 256 + m[2] * 65536} ; {nombre} (ícono) {MARCA}')
        if k in COMPRA:
            _, viejo, nivel, skill, golpe, defensa, precio = COMPRA[k]
            for bajo in (False, True):
                nom = f'{nombre} ({RACIAL[bajo]})'; poner(cuerpo, *montura(k, bajo), nom); viejos.append(f'{cuerpo}={cajas[viejo[bajo]]} ; {nom} {MARCA}')
                objetos.append((obj, [f'Name={nom}', f'GrhIndex={ICO0 + n}', f'NumRopaje={cuerpo}', 'ObjType=44', f'Valor={precio}', f'MinSkill={skill}', f'MinELV={nivel}', f'MinHIT={golpe}', f'MaxHIT={golpe}',
                                      f'MINDEF={defensa[0]}', f'MAXDEF={defensa[1]}', 'NoSeCae=1', 'Crucial=1', f'RazaTipo={2 if bajo else 1}'])); cuerpo += 1; obj += 1
        else:
            _, viejo, nav, carp, madera, x = FABRICA[k]; poner(cuerpo, barca(k), 0, nombre); viejos.append(f'{cuerpo}={cajas[viejo]} ; {nombre} {MARCA}')
            objetos.append((obj, [f'Name={nombre}', f'GrhIndex={ICO0 + n}', f'NumRopaje={cuerpo}', 'ObjType=31', f'SkCarpinteria={carp}', f'Madera={madera}', 'Valor=0', f'MinSkill={nav}', f'MinHIT={x}',
                                  f'MaxHIT={x}', f'MINDEF={x}', f'MAXDEF={x}', 'Subastable=1', 'Crucial=1', 'NoSeCae=1'])); cuerpo += 1; obj += 1
    tira.save(f'{W.ED}/Graficos/{ARCH_ICO}.bmp'); reescribir('graficos-nuevos.txt', ico_l); reescribir('cuerpos-nuevos.txt', viejos)
    out = [INICIO]; mc, bc = MONT0, BARC0
    for prod, (k, nombre, precio, texto) in enumerate(SKINS + [(k, suyo[k][0], p, t) for k, p, t in TAMBIEN] + PREMIUM, PROD0):
        if k == PREMIUM[0][0]:
            mc, bc = PMONT0, PBARC0
        out += [f'[PRODUCTO{prod}]', f'Nombre={nombre}', f'Tipo={"Montura" if k in P.MONTURAS else "Barca"}', f'Precio={precio}', f'Icono={ico[k]}']
        if k in suyo:
            out += [f'Cuerpo={suyo[k][1]}'] + ([f'CuerpoBajo={suyo[k][1] + 1}'] if k in P.MONTURAS else [])
        elif k in P.MONTURAS:
            for bajo in (False, True):
                poner(mc + bajo, *montura(k, bajo), nombre + (' (Bajos)' if bajo else ''))
            out += [f'Cuerpo={mc}', f'CuerpoBajo={mc + 1}']; mc += 2
        else:
            poner(bc, barca(k), 0, nombre); out.append(f'Cuerpo={bc}'); bc += 1
        out += [f'Descripcion={texto}', '']
    p = os.path.join(W.DATOS, 'Tienda.dat'); s = open(p, encoding='cp1252', newline='').read().split(INICIO)[0].rstrip('\n') + '\n'
    assert max(int(x) for x in re.findall(r'(?m)^\[PRODUCTO(\d+)\]', s)) < PROD0
    s = re.sub(r'(?m)^NumProductos=\d+', f'NumProductos={prod}', s + '\n' + '\n'.join(out).rstrip('\n') + '\n'); open(p, 'w', encoding='cp1252', newline='').write(s)
    cab = ['; Las monturas y barcas que dibujamos nosotros (D-633): las escribe server-rs/tools/graficos_nuevos/monturas.py. No se editan a mano.',
           '; Las que se consiguen jugando (cuerpos 624 a 632) el .exe viejo las ve como en cuerpos-nuevos.txt. El formato está en server-rs/crates/ao-recursos/src/aspectos.rs.']
    open(f'{W.ED}/{LISTA}', 'w', encoding='cp1252', newline='').write('\r\n'.join(cab + lineas + puestos) + '\r\n')
    datos(objetos); print(len(lineas), 'gráficos;', len(puestos), 'cuerpos; objetos hasta', obj - 1, '; productos hasta', prod)


def datos(objetos):
    """Los objetos en obj.dat, las monturas en el establo (NPC147) y las barcas en la carpintería."""
    p = os.path.join(W.DATOS, 'obj.dat'); b = open(p, 'rb').read(); assert b[:2] == b'\xff\xfe'; t = b[2:].decode('utf-16-le')
    for n, _ in objetos:
        t = re.sub(r'(?ms)^\[OBJ%d\]\r\n.*?(?=^\[OBJ|\Z)' % n, '', t)
    ultimo = max(int(x) for x in re.findall(r'(?m)^\[OBJ(\d+)\]', t)); t = t.rstrip('\r\n') + '\r\n\r\n' + '\r\n\r\n'.join('\r\n'.join([f'[OBJ{n}]', *ls]) for n, ls in objetos) + '\r\n'
    t, k = re.subn(r'(?im)^(NumOBJs)=\d+', r'\g<1>=%d' % max(ultimo, objetos[-1][0]), t); assert k == 1; open(p, 'wb').write(b'\xff\xfe' + t.encode('utf-16-le'))
    nombre = {n: ls[0].removeprefix('Name=') for n, ls in objetos}; monturas = [n for n, ls in objetos if 'ObjType=44' in ls]; barcas = [n for n, ls in objetos if 'ObjType=31' in ls]
    p = os.path.join(W.DATOS, 'NPCs.dat'); q = open(p, 'rb').read().decode('cp1252'); m = re.search(r'(?m)^\[NPC147\]\n(?:(?!\[).*\n)*', q); s = m.group(0)
    items = [x for x in re.findall(r"(?m)^(?:'(.*)\n)?Obj\d+=(\d+)-(\d+)\n", s) if int(x[1]) not in nombre] + [(nombre[n], str(n), '100') for n in monturas]
    ini, fin = re.search(r'(?m)^NROITEMS=\d+\n', s), max(x.end() for x in re.finditer(r'(?m)^Obj\d+=.*\n', s))
    s = s[:ini.start()] + f'NROITEMS={len(items)}\n' + ''.join((f"'{c}\n" if c else '') + f'Obj{i}={o}-{a}\n' for i, (c, o, a) in enumerate(items, 1)) + s[fin:]; open(p, 'wb').write((q[:m.start()] + s + q[m.end():]).encode('cp1252'))
    p = os.path.join(W.DATOS, 'ObjCarpintero.dat'); q = open(p, 'rb').read().decode('cp1252'); fl = '\r\n' if '\r\n' in q else '\n'
    for n in barcas:
        q = re.sub(r"(?m)^\[Obj\d+\][^\n]*\n(?:'.*\n)?Index=%d\r?(?:\n|\Z)(?:\r?\n)*" % n, '', q)
    k = max(int(x) for x in re.findall(r'(?mi)^\[Obj(\d+)\]', q)); q = q.rstrip('\r\n') + fl + ''.join(f"{fl}[Obj{k + i}] ' {nombre[n]}{fl}Index={n}{fl}" for i, n in enumerate(barcas, 1))
    q, c = re.subn(r'(?mi)^(NumObjs)=\d+', r'\g<1>=%d' % (k + len(barcas)), q); assert c == 1; open(p, 'wb').write(q.encode('cp1252'))


def ver(sal, que='altos', z=2):
    ks = list(P.BARCAS) if que == 'barcas' else list(P.MONTURAS); poses = [(2, 0), (2, 1), (2, 3), (1, 0), (1, 1), (1, 3), (0, 0), (0, 2), (3, 0), (3, 3)]; z = int(z); w, h = 112, 112
    o = Image.new('RGBA', (w * len(poses), h * (len(ks) + (que != 'barcas'))), (74, 84, 74, 255)); t = ImageDraw.Draw(o)
    for n, k in enumerate(ks + ([] if que == 'barcas' else ['416'])):
        if k == '416':
            b = 415 if que == 'bajos' else 416; fr, hy = [[Q.cuerpo(b, d, j) for j in range(6)] for d in range(4)], Q.a.CUERPOS[b][5]
        else:
            fr, hy = (barca(k), None) if que == 'barcas' else montura(k, que == 'bajos')
        for m, (d, j) in enumerate(poses):
            f = fr[d][j % len(fr[d])]; o.alpha_composite(f, (m * w + (w - f.width) // 2, (n + 1) * h - f.height - 2))
            if hy is not None:
                c = Q.cabeza(20, d); o.alpha_composite(c, (m * w + (w - c.width) // 2, (n + 1) * h - 2 + hy - c.height))
        t.text((2, n * h + 2), f'{k} {hy}', fill='yellow')
    o.resize((o.width * z, o.height * z), 0).save(sal); print(o.size)


if __name__ == '__main__':
    if sys.argv[1:2] == ['ver']:
        ver(*sys.argv[2:])
    else:
        main()
