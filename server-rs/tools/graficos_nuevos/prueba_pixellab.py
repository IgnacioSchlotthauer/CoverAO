"""Prueba de PixelLab (calidad/costo): una armadura, un arma y un efecto de hechizo nuevos.

Correr con `python3 -I prueba_pixellab.py` desde esta carpeta (necesita Cliente/, Pillow y numpy).
No llama a PixelLab: usa las salidas ya generadas en pixellab/prueba/ (ver
docs-migracion/GRAFICOS-NUEVOS.md, sección «Prueba de PixelLab»), las limpia y las registra en
cliente-editado/ (graficos-nuevos.txt, cuerpos-nuevos.txt, armas-nuevas.txt, fxs-nuevos.txt).
Los números de gráfico van en un hueco del cliente (23800-23866): después del 32731 quedan muy
pocos. Volver a correrlo reemplaza lo suyo y deja lo demás como está.
"""
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import aoidx as a, recolor
from recolor import ramp
import numpy as np
from PIL import Image, ImageFilter

AQUI = os.path.dirname(os.path.abspath(__file__))
PL = os.path.join(AQUI, 'pixellab', 'prueba')
OUT = os.path.join(a.RAIZ, 'cliente-editado')
GRH0, GRH_FIN = 23800, 23866
ARCH = {'cuerpo': 19142, 'ic_arm': 19143, 'arma': 19144, 'ic_arma': 19145, 'fx': 19146}
CUERPO = 510  # sigue al último de cuerpos-nuevos.txt (509, D-415); Cliente/ tiene 482
BASE_CUERPO, BASE_ARMA, BASE_FX = 281, [4719, 4721, 4718, 4720], 10
NOMBRE_ARM, NOMBRE_ARMA, NOMBRE_FX = 'Armadura de Escamas Glaciales', 'Espada Glacial', 'Estallido Glacial'
W, H = 26, 46

HIELO = ramp('0c1a2e', '163252', '24507a', '3a74a4', '5ea0cc', '92cae6', 'd4f0fa')
NAVY = ramp('0a0e1c', '141c34', '202c4c', '2e3e66')
PLATA = ramp('1a1c22', '3a3e48', '666c78', '9aa0aa', 'c8ccd4', 'f0f2f6')


def a_rgb(im):
    """RGBA -> RGB de Cliente/Graficos: transparente = negro puro, negro opaco = (8,8,8)."""
    x = np.array(im.convert('RGBA')); rgb = x[:, :, :3].copy(); op = x[:, :, 3] >= 128
    neg = op & (rgb == 0).all(axis=2); rgb[neg] = 8; rgb[~op] = 0
    return Image.fromarray(rgb, 'RGB'), op


def color_mm(rgb, op):
    x = np.array(rgb)[op]
    if len(x) == 0: return 0
    m = x.mean(axis=0).astype(int); return int(m[0] + m[1] * 256 + m[2] * 65536)


def limpiar_icono(im):
    """Ícono de PixelLab: 32x32, alfa binario, sin píxeles sueltos."""
    x = np.array(im.convert('RGBA').resize((32, 32), Image.NEAREST)); x[:, :, 3] = np.where(x[:, :, 3] >= 128, 255, 0)
    op = x[:, :, 3] > 0; keep = op.copy()
    for y in range(32):
        for xx in range(32):
            if op[y, xx] and op[max(0, y - 1):y + 2, max(0, xx - 1):xx + 2].sum() == 1: keep[y, xx] = False
    x[~keep] = 0
    return Image.fromarray(x, 'RGBA')


def hoja(frames_por_dir):
    im = Image.new('RGBA', (6 * W, 4 * H))
    for r, d in enumerate(frames_por_dir):
        for k, f in enumerate(d): im.alpha_composite(f, (k * W, r * H))
    return im


def cuerpo():
    """Hoja del cuerpo: el 281 recoloreado (imagen inicial de PixelLab) + la salida de PixelLab
    dentro de la silueta original, con las manos del original y la paleta reducida."""
    fr, c = a.body_frames(BASE_CUERPO)
    todos = [f for d in fr for f in d]
    rec = recolor.recolor_frames(todos, {'gris': HIELO, 'marron': NAVY, 'amarillo': PLATA, 'rojo': NAVY})
    filas, i = [], 0
    for d in fr: filas.append(rec[i:i + len(d)]); i += len(d)
    init = np.array(hoja(filas)).astype(int)
    ia = np.array(Image.open(os.path.join(PL, 'arm1.png')).convert('RGBA')).astype(int)
    m = init[:, :, 3] > 0
    piel = np.zeros(m.shape, bool)
    for y, x in zip(*np.nonzero(m)):
        if recolor.clase(*init[y, x, :3]) == 'piel': piel[y, x] = True
    out = init.copy()
    usar = m & ~piel & (ia[:, :, 3] >= 128)
    out[usar, :3] = ia[usar, :3]
    tmp = out[:, :, :3].copy(); tmp[piel | ~m] = out[m & ~piel][0, :3]
    rgb = np.array(Image.fromarray(tmp.astype(np.uint8), 'RGB').quantize(20, method=Image.Quantize.MEDIANCUT).convert('RGB'))
    rgb[piel] = init[piel, :3]
    final = Image.fromarray(np.dstack([rgb, np.where(m, 255, 0)]).astype(np.uint8), 'RGBA')
    return final, fr, c


def arma():
    """Hoja del arma en la mano: la espada común (ARMA1) recoloreada y pasada por el inpaint de
    PixelLab (fuerza 850: deja cada espada en su lugar); se recorta al contorno original + 1 px."""
    fr = [[a.frame_img(f) for f in a.grh_frames(g)] for g in BASE_ARMA]
    orig = hoja(fr)
    ini = np.array(recolor.recolor_frames([orig], {'gris': HIELO, 'marron': PLATA, 'amarillo': PLATA, 'piel': PLATA, 'rojo': HIELO})[0])
    o = np.array(orig); g = np.array(Image.open(os.path.join(PL, 'wpn2.png')).convert('RGBA'))
    al = o[:, :, 3] > 0
    d1 = np.array(Image.fromarray((al * 255).astype(np.uint8)).filter(ImageFilter.MaxFilter(3))) > 0
    out = np.zeros_like(g); keep = d1 & (g[:, :, 3] >= 128)
    out[keep] = g[keep]; out[keep, 3] = 255
    falta = al & ~keep; out[falta] = ini[falta]; out[falta, 3] = 255
    # Cada cuadro conserva el tamaño del original (algunos miden 21 de ancho).
    return Image.fromarray(out, 'RGBA'), fr


def fx():
    """Efecto: cuadros de PixelLab (pixflux, sin imagen inicial) ordenados y escalados/apagados
    en código para armar la animación (orbe que crece, estallido de cristales, se apaga)."""
    src = Image.open(os.path.join(PL, 'fx3.png')).convert('RGB')
    cel = [src.crop(((i % 5) * 64, (i // 5) * 64, (i % 5) * 64 + 64, (i // 5) * 64 + 64)) for i in range(10)]

    def limpio(im):
        x = np.array(im).astype(int); x[x.max(axis=2) < 28] = 0
        return Image.fromarray(x.astype(np.uint8), 'RGB')

    def esc(im, s, luz=1.0):
        n = max(2, int(round(64 * s))); o = Image.new('RGB', (64, 64))
        o.paste(im.resize((n, n), Image.NEAREST), ((64 - n) // 2, (64 - n) // 2))
        return Image.fromarray((np.array(o) * luz).astype(np.uint8)) if luz != 1.0 else o
    cel = [limpio(c) for c in cel]
    seq = [esc(cel[0], .25), esc(cel[0], .45), esc(cel[0], .7), esc(cel[1], .55), esc(cel[1], .85), cel[3], cel[4],
           cel[6], cel[7], esc(cel[8], 1, .75), esc(cel[9], 1, .5), esc(cel[9], 1, .25)]
    return [limpio(s) for s in seq]


def main():
    os.makedirs(OUT + '/Graficos', exist_ok=True)
    g = [GRH0]

    def nuevo():
        n = g[0]; g[0] += 1; assert n <= GRH_FIN and n not in a.G, n; return n
    lineas = []

    def registrar_hoja(img, ar, frames_por_dir, nombre, vel):
        rgb, _ = a_rgb(img); rgb.save(f'{OUT}/Graficos/{ar}.bmp')
        anims = []
        for r, d in enumerate(frames_por_dir):
            ids = []
            for k, f in enumerate(d):
                cuadro = img.crop((k * W, r * H, k * W + f.width, r * H + f.height))
                n = nuevo(); ids.append(n); crgb, op = a_rgb(cuadro)
                lineas.append(f'{n}={ar},{k * W},{r * H},{f.width},{f.height},{color_mm(crgb, op)} ; {nombre} {"NESO"[r]}{k + 1}')
            anims.append(ids)
        caminar = []
        for r, ids in enumerate(anims):
            n = nuevo(); caminar.append(n)
            lineas.append(f'{n}=anim,{vel},' + ','.join(map(str, ids)) + f' ; {nombre} caminar {"NESO"[r]}')
        return caminar

    hc, frc, c = cuerpo()
    cam = registrar_hoja(hc, ARCH['cuerpo'], frc, NOMBRE_ARM, a.G[c[0]].get('speed', 1))
    cuerpo_l = f'{CUERPO}={cam[0]},{cam[1]},{cam[2]},{cam[3]},{c[4]},{c[5]} ; {NOMBRE_ARM} (PixelLab)'
    ha, fra = arma()
    cam_a = registrar_hoja(ha, ARCH['arma'], fra, NOMBRE_ARMA + ' (en la mano)', a.G[BASE_ARMA[0]].get('speed', 1))
    num_arma = 33  # Init/armas.dat tiene NumArmas=32
    arma_l = f'{num_arma}={cam_a[0]},{cam_a[1]},{cam_a[2]},{cam_a[3]} ; {NOMBRE_ARMA} (PixelLab)'
    seq = fx()
    tira = Image.new('RGB', (64 * len(seq), 64))
    for i, s in enumerate(seq): tira.paste(s, (i * 64, 0))
    tira.save(f'{OUT}/Graficos/{ARCH["fx"]}.bmp')
    ids = []
    for i, s in enumerate(seq):
        n = nuevo(); ids.append(n); op = np.array(s).max(axis=2) > 0
        lineas.append(f'{n}={ARCH["fx"]},{i * 64},0,64,64,{color_mm(s, op)} ; {NOMBRE_FX} (efecto) {i + 1}')
    fx_anim = nuevo()
    lineas.append(f'{fx_anim}=anim,{a.G[a.leer_ind(a.CLI + "/Init/fxs.ind", 3)[BASE_FX][0]].get("speed", 1)},' + ','.join(map(str, ids)) + f' ; {NOMBRE_FX} (efecto)')
    num_fx = len(a.leer_ind(a.CLI + '/Init/fxs.ind', 3))  # 55
    fx_l = f'{num_fx}={fx_anim},0,0 ; {NOMBRE_FX} (PixelLab)'
    iconos = {}
    for k, f, nombre in (('ic_arm', 'icarm1.png', NOMBRE_ARM), ('ic_arma', 'icwpn1.png', NOMBRE_ARMA)):
        im = limpiar_icono(Image.open(os.path.join(PL, f))); rgb, op = a_rgb(im); rgb.save(f'{OUT}/Graficos/{ARCH[k]}.bmp')
        n = nuevo(); iconos[k] = n
        lineas.append(f'{n}={ARCH[k]},0,0,32,32,{color_mm(rgb, op)} ; {nombre} (ícono, PixelLab)')

    def reescribir(nombre, cab, nuevas, es_mio):
        p = os.path.join(OUT, nombre); viejas = []
        if os.path.exists(p):
            viejas = open(p, encoding='cp1252').read().splitlines()
        else:
            viejas = [cab]
        quedan = []
        for l in viejas:
            t = l.strip()
            try: num = int(t.split('=')[0]) if t and t[0] not in "';#[" and '=' in t else None
            except ValueError: num = None
            if num is None or not es_mio(num): quedan.append(l)
        open(p, 'w', encoding='cp1252', newline='\r\n').write('\n'.join(quedan + nuevas) + '\n')
    reescribir('graficos-nuevos.txt', '', lineas, lambda n: GRH0 <= n <= GRH_FIN)
    reescribir('cuerpos-nuevos.txt', '', [cuerpo_l], lambda n: n == CUERPO)
    reescribir('armas-nuevas.txt', "' Armas nuevas (Init/armas.dat, Anim de obj.dat): arma=norte,este,sur,oeste ; nombre", [arma_l], lambda n: n == num_arma)
    reescribir('fxs-nuevos.txt', "' Efectos nuevos (Init/fxs.ind, FXgrh de Hechizos.dat): fx=animacion,offsetX,offsetY ; nombre", [fx_l], lambda n: n == num_fx)
    print({'grh': [GRH0, g[0] - 1], 'cuerpo': CUERPO, 'arma': num_arma, 'fx': num_fx, 'iconos': iconos,
           'caminar_cuerpo': cam, 'caminar_arma': cam_a, 'fx_anim': fx_anim})


if __name__ == '__main__':
    main()
