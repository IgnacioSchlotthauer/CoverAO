"""Set Glacial completo (D-437): las piezas que faltaban del set de la prueba de PixelLab.

Correr con `python3 -I set_glacial.py` desde esta carpeta (necesita Cliente/, Pillow y numpy).
No llama a PixelLab: usa las salidas ya generadas en pixellab/glacial/ (bitforge; los pedidos,
semillas y costos están en docs-migracion/GRAFICOS-NUEVOS.md, sección «Set Glacial completo»),
las limpia y las registra en cliente-editado/:

* cuerpos 512-515: Armadura de Placas Glaciales (alta: PixelLab sobre el recoloreo del cuerpo 45,
  Armadura de Placas Completa; bajos: recoloreo del 54, su versión corta) y Túnica Glacial (alta:
  PixelLab sobre el recoloreo del 130, Túnica Dorada; bajos: recoloreo del 428);
* cascos 44 (Yelmo Glacial, recoloreo del 30, Casco Legendario) y 45 (Gorro Glacial, recoloreo
  del 15, Gorro de Hechicería);
* escudo 33 (Escudo Glacial, recoloreo del 29, Escudo de Torre; `escudos-nuevos.txt`);
* armas en la mano 34 (Báculo Glacial, recoloreo del 23) y 35 (Arco Glacial, recoloreo del 7);
* íconos 32x32 de las siete piezas (PixelLab) y el del Gorro de Hechicería (Adepto/Avanzado/
  Experto), que se veía como un cuadrado azul (GrhIndex 1231): recoloreo del ícono del Aprendiz
  al azul de su casco (el 20).

Los números de gráfico van en el hueco 23893-24090 del cliente (después de la prueba de
PixelLab) y los archivos desde el 19148. Volver a correrlo reemplaza lo suyo y deja lo demás.
"""
import sys, os, colorsys; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import aoidx as a, recolor
from recolor import ramp
from prueba_pixellab import a_rgb, color_mm, limpiar_icono, OUT
import numpy as np
from PIL import Image

AQUI = os.path.dirname(os.path.abspath(__file__))
PL = os.path.join(AQUI, 'pixellab', 'glacial')
GRH0, GRH_FIN = 23893, 24090  # 24091+ es del set Volcánico (sets_tematicos.py)
ARCH0 = 19148
CASCOS = a.leer_ind(a.CLI + '/Init/Cascos.ind', 4)

HIELO = ramp('0c1a2e', '163252', '24507a', '3a74a4', '5ea0cc', '92cae6', 'd4f0fa')
ACERO = ramp('0a1424', '1a2e4a', '2e5078', '4a7aa6', '78a8cc', 'a8d0e8', 'e0f4fc')
NAVY = ramp('0a0e1c', '141c34', '202c4c', '2e3e66')
PLATA = ramp('1a1c22', '3a3e48', '666c78', '9aa0aa', 'c8ccd4', 'f0f2f6')
CRISTAL = ramp('0e2440', '1e4a78', '3a7ab0', '6cb0dc', 'a6daf2', 'e6f8ff')
AZUL_GORRO = ramp('0a0c30', '141c6c', '1e34a8', '3050d0', '5878e8', '90a8f4')

REGLAS_PLACAS = {'gris': ACERO, 'marron': NAVY, 'amarillo': PLATA, 'rojo': NAVY, 'azul': NAVY}
REGLAS_TUNICA = {'amarillo': (HIELO, 0.9), 'marron': HIELO, 'rojo': NAVY, 'gris': NAVY}


def _dat(nombre, pref):
    import re
    t = open(os.path.join(a.CLI, 'Init', nombre), encoding='cp1252').read(); out = {}; cur = None
    for l in t.splitlines():
        m = re.match(r'\s*\[' + pref + r'(\d+)\]', l, re.I)
        if m: cur = int(m.group(1)); out[cur] = [0, 0, 0, 0]; continue
        m = re.match(r'\s*Dir(\d)=(\d+)', l, re.I)
        if m and cur and not out[cur][int(m.group(1)) - 1]: out[cur][int(m.group(1)) - 1] = int(m.group(2))  # vale la primera, como en VB6
    return out


ARMAS, ESCUDOS = _dat('armas.dat', 'ARMA'), _dat('escudos.dat', 'ESC')


def es_piel(p):
    return recolor.clase(*p[:3]) == 'piel'


def tono(im, init, hue=205, sat=1.5, mezcla=0.6):
    """Lleva los colores a la paleta glacial: el tono se acerca a `hue` y sube la saturación (la
    salida de PixelLab sale grisácea); la piel y el contorno oscuro de `init` se conservan."""
    x = np.array(im.convert('RGBA')).astype(float); b = np.array(init.convert('RGBA')).astype(int)
    out = x.copy()
    for y, xx in zip(*np.nonzero(x[:, :, 3] > 0)):
        if es_piel(b[y, xx]): continue
        h, s, v = colorsys.rgb_to_hsv(*(x[y, xx, :3] / 255))
        dh = ((hue / 360 - h + 0.5) % 1) - 0.5; h = (h + dh * mezcla) % 1
        s = min(1, s * sat + 0.05)
        if recolor.lum(*b[y, xx, :3]) < 0.09: v = min(v, 0.12)
        out[y, xx, :3] = np.array(colorsys.hsv_to_rgb(h, s, v)) * 255
    return Image.fromarray(out.astype(np.uint8), 'RGBA')


def dentro(ai, init, ncol=20):
    """La salida de PixelLab dentro de la silueta del original (cada cuadro queda donde estaba),
    con la piel del original y la paleta reducida a `ncol` colores."""
    p = np.array(ai.convert('RGBA')).astype(int); b = np.array(init.convert('RGBA')).astype(int)
    m = b[:, :, 3] > 0
    piel = np.zeros(m.shape, bool)
    for y, x in zip(*np.nonzero(m)): piel[y, x] = es_piel(b[y, x])
    out = b.copy(); usar = m & ~piel & (p[:, :, 3] >= 128); out[usar, :3] = p[usar, :3]
    tmp = out[:, :, :3].copy(); tmp[piel | ~m] = out[m & ~piel][0, :3]
    rgb = np.array(Image.fromarray(tmp.astype(np.uint8), 'RGB').quantize(ncol, method=Image.Quantize.MEDIANCUT).convert('RGB'))
    rgb[piel] = b[piel, :3]
    return Image.fromarray(np.dstack([rgb, np.where(m, 255, 0)]).astype(np.uint8), 'RGBA')


def celdas(frames_por_dir):
    W = max(f.width for d in frames_por_dir for f in d); H = max(f.height for d in frames_por_dir for f in d)
    return W, H


def hoja(frames_por_dir):
    W, H = celdas(frames_por_dir); n = max(len(d) for d in frames_por_dir)
    im = Image.new('RGBA', (n * W, len(frames_por_dir) * H))
    for r, d in enumerate(frames_por_dir):
        for k, f in enumerate(d): im.alpha_composite(f.convert('RGBA'), (k * W, r * H))
    return im


def cortar(img, frames_por_dir):
    W, H = celdas(frames_por_dir)
    return [[img.crop((k * W, r * H, k * W + f.width, r * H + f.height)) for k, f in enumerate(d)] for r, d in enumerate(frames_por_dir)]


def recolorear(frames_por_dir, reglas):
    todos = [f for d in frames_por_dir for f in d]
    rec = recolor.recolor_frames(todos, reglas); out, i = [], 0
    for d in frames_por_dir: out.append(rec[i:i + len(d)]); i += len(d)
    return out


def anim_frames(dirs):
    return [[a.frame_img(f) for f in a.grh_frames(g)] for g in dirs]


# ----------------------------------------------------------------------------------- piezas
def cuerpo_alto(base, reglas, salida, **kw):
    fr, c = a.body_frames(base)
    init = hoja(recolorear(fr, reglas))
    ai = Image.open(os.path.join(PL, salida))
    final = tono(dentro(ai, init), init, **kw)
    return cortar(final, fr), c


def cuerpo_bajo(base, reglas, **kw):
    fr, c = a.body_frames(base)
    init = hoja(recolorear(fr, reglas))
    return cortar(tono(init, init, **kw), fr), c


def overlay(dirs, reglas, **kw):
    fr = anim_frames(dirs)
    init = hoja(recolorear(fr, reglas))
    return cortar(tono(init, init, **kw) if kw.get('mezcla', 1) else init, fr)


ICONOS = {  # clave: (archivo de PixelLab, nombre)
    'ic_placas': ('ic_placas.png', 'Armadura de Placas Glaciales'),
    'ic_tunica': ('ic_tunica.png', 'Túnica Glacial'),
    'ic_yelmo': ('ic_yelmo.png', 'Yelmo Glacial'),
    'ic_gorro': ('ic_gorro.png', 'Gorro Glacial'),
    'ic_escudo': ('ic_escudo.png', 'Escudo Glacial'),
    'ic_baculo': ('ic_baculo.png', 'Báculo Glacial'),
    'ic_arco': ('ic_arco.png', 'Arco Glacial'),
}


def icono_gorro_hechiceria():
    """El ícono del Gorro de Hechicería (Adepto/Avanzado/Experto) era el gráfico 1231, un
    cuadrado azul oscuro. Se usa el del Aprendiz (19343, gorro gris como su casco 19) pasado al
    azul del casco 20, el que se ve puesto."""
    o = a.frame_img(19343)
    return recolor.recolor_frames([o], {'gris': AZUL_GORRO, 'azul': AZUL_GORRO, 'violeta': AZUL_GORRO})[0]


def piezas():
    """Todo lo que se registra, en orden fijo (los números dependen del orden)."""
    p = {}
    p['placas'] = cuerpo_alto(45, REGLAS_PLACAS, 'placas.png')
    p['placas_b'] = cuerpo_bajo(54, dict(REGLAS_PLACAS, gris=(ACERO, 0.7)), sat=0.8, mezcla=0.3)  # el 54 es más oscuro que el 45
    p['tunica'] = cuerpo_alto(130, REGLAS_TUNICA, 'tunica.png', sat=1.3, mezcla=0.5)
    p['tunica_b'] = cuerpo_bajo(428, dict(REGLAS_TUNICA, amarillo=(HIELO, 0.7)), sat=0.85, mezcla=0.3)  # sin el grano de PixelLab queda más saturada
    p['yelmo'] = overlay(CASCOS[30], {'gris': ACERO, 'amarillo': PLATA, 'marron': NAVY, 'piel': ACERO})
    p['gorro'] = overlay(CASCOS[15], {'gris': CRISTAL, 'azul': CRISTAL, 'violeta': CRISTAL, 'amarillo': PLATA})
    p['escudo'] = overlay(ESCUDOS[29], {'gris': ACERO, 'rojo': NAVY, 'amarillo': PLATA, 'marron': NAVY})
    p['baculo'] = overlay(ARMAS[23], {'marron': PLATA, 'rojo': CRISTAL, 'amarillo': CRISTAL, 'gris': NAVY, 'piel': PLATA})
    p['arco'] = overlay(ARMAS[7], {'marron': PLATA, 'amarillo': CRISTAL, 'verde': CRISTAL, 'gris': NAVY, 'piel': PLATA, 'rojo': CRISTAL})
    return p


CUERPOS = [  # clave, número, nombre
    ('placas', 512, 'Armadura de Placas Glaciales'), ('placas_b', 513, 'Armadura de Placas Glaciales (Bajos)'),
    ('tunica', 514, 'Túnica Glacial'), ('tunica_b', 515, 'Túnica Glacial (Bajos)')]
CASCOS_N = [('yelmo', 44, 'Yelmo Glacial'), ('gorro', 45, 'Gorro Glacial')]
ESCUDOS_N = [('escudo', 33, 'Escudo Glacial')]
ARMAS_N = [('baculo', 34, 'Báculo Glacial'), ('arco', 35, 'Arco Glacial')]
# Velocidad de las animaciones: la del original.
BASE_VEL = {'placas': a.CUERPOS[45], 'placas_b': a.CUERPOS[54], 'tunica': a.CUERPOS[130], 'tunica_b': a.CUERPOS[428],
            'escudo': ESCUDOS[29], 'baculo': ARMAS[23], 'arco': ARMAS[7]}


def main():
    os.makedirs(OUT + '/Graficos', exist_ok=True)
    g = [GRH0]; ar = [ARCH0]; lineas = []; res = {}

    def nuevo():
        n = g[0]; g[0] += 1; assert n <= GRH_FIN and n not in a.G, n; return n

    def archivo():
        n = ar[0]; ar[0] += 1; return n

    def registrar_hoja(frames_por_dir, nombre, base_dirs, caminar=True):
        img = hoja(frames_por_dir); W, H = celdas(frames_por_dir); n_ar = archivo()
        a_rgb(img)[0].save(f'{OUT}/Graficos/{n_ar}.bmp')
        anims = []
        for r, d in enumerate(frames_por_dir):
            ids = []
            for k, f in enumerate(d):
                n = nuevo(); ids.append(n); crgb, op = a_rgb(f)
                lineas.append(f'{n}={n_ar},{k * W},{r * H},{f.width},{f.height},{color_mm(crgb, op)} ; {nombre} {"NESO"[r]}{k + 1}')
            anims.append(ids)
        if not caminar:
            return [ids[0] for ids in anims], n_ar
        out = []
        for r, ids in enumerate(anims):
            n = nuevo(); out.append(n)
            vel = a.G[base_dirs[r]].get('speed', 1)
            lineas.append(f'{n}=anim,{vel},' + ','.join(map(str, ids)) + f' ; {nombre} {"caminar" if len(ids) > 1 else ""} {"NESO"[r]}'.replace('  ', ' '))
        return out, n_ar

    p = piezas()
    cuerpos_l, cascos_l, escudos_l, armas_l = [], [], [], []
    for k, num, nombre in CUERPOS:
        fr, c = p[k]
        cam, n_ar = registrar_hoja(fr, nombre, BASE_VEL[k])
        cuerpos_l.append(f'{num}={cam[0]},{cam[1]},{cam[2]},{cam[3]},{c[4]},{c[5]} ; {nombre}')
        res[k] = {'cuerpo': num, 'archivo': n_ar, 'caminar': cam}
    for k, num, nombre in CASCOS_N:
        ids, n_ar = registrar_hoja(p[k], nombre + ' (casco)', None, caminar=False)
        cascos_l.append(f'{num}={ids[0]},{ids[1]},{ids[2]},{ids[3]} ; {nombre}')
        res[k] = {'casco': num, 'archivo': n_ar, 'grh': ids}
    for k, num, nombre in ESCUDOS_N:
        cam, n_ar = registrar_hoja(p[k], nombre + ' (en la mano)', BASE_VEL[k])
        escudos_l.append(f'{num}={cam[0]},{cam[1]},{cam[2]},{cam[3]} ; {nombre}')
        res[k] = {'escudo': num, 'archivo': n_ar, 'anims': cam}
    for k, num, nombre in ARMAS_N:
        cam, n_ar = registrar_hoja(p[k], nombre + ' (en la mano)', BASE_VEL[k])
        armas_l.append(f'{num}={cam[0]},{cam[1]},{cam[2]},{cam[3]} ; {nombre}')
        res[k] = {'arma': num, 'archivo': n_ar, 'anims': cam}
    iconos = {}
    for k, (f, nombre) in ICONOS.items():
        im = limpiar_icono(Image.open(os.path.join(PL, f)))
        n_ar = archivo(); rgb, op = a_rgb(im); rgb.save(f'{OUT}/Graficos/{n_ar}.bmp')
        n = nuevo(); iconos[k] = n
        lineas.append(f'{n}={n_ar},0,0,32,32,{color_mm(rgb, op)} ; {nombre} (ícono, PixelLab)')
    im = icono_gorro_hechiceria(); n_ar = archivo(); rgb, op = a_rgb(im); rgb.save(f'{OUT}/Graficos/{n_ar}.bmp')
    n = nuevo(); iconos['ic_gorro_hechiceria'] = n
    lineas.append(f'{n}={n_ar},0,0,{im.width},{im.height},{color_mm(rgb, op)} ; Gorro de Hechicería (ícono, recoloreo del 19343)')
    res['iconos'] = iconos

    def reescribir(nombre, cab, nuevas, es_mio):
        p_ = os.path.join(OUT, nombre)
        viejas = open(p_, encoding='cp1252').read().splitlines() if os.path.exists(p_) else [cab]
        quedan = []
        for l in viejas:
            t = l.strip()
            try: num = int(t.split('=')[0]) if t and t[0] not in "';#[" and '=' in t else None
            except ValueError: num = None
            if num is None or not es_mio(num): quedan.append(l)
        open(p_, 'w', encoding='cp1252', newline='\r\n').write('\n'.join(quedan + nuevas) + '\n')
    reescribir('graficos-nuevos.txt', '', lineas, lambda n: GRH0 <= n <= GRH_FIN)
    reescribir('cuerpos-nuevos.txt', '', cuerpos_l, lambda n: 512 <= n <= 515)
    reescribir('cascos-nuevos.txt', '', cascos_l, lambda n: n in (44, 45))
    reescribir('escudos-nuevos.txt', "' Escudos nuevos (Init/escudos.dat, Anim de obj.dat de un escudo): escudo=norte,este,sur,oeste ; nombre", escudos_l, lambda n: n == 33)
    reescribir('armas-nuevas.txt', '', armas_l, lambda n: n in (34, 35))
    res['grh'] = [GRH0, g[0] - 1]; res['archivos'] = [ARCH0, ar[0] - 1]
    print(res)
    return res


if __name__ == '__main__':
    main()
    import rediseno  # D-447: vuelve a apuntar lo rediseñado (íconos y cuadros que eran recoloreos)
    rediseno.main()
