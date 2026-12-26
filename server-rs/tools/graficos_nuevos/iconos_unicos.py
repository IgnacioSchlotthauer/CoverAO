"""D-440 (P-44): un ícono propio para cada objeto que se consigue (se compra, se fabrica, se cae
o se gana en una misión). Busca los objetos del mismo tipo (arma, cuerpo, casco, escudo, flecha)
que comparten GrhIndex en datos-editados/Dat/obj.dat (sobre Servidor/Dat/obj.dat) y le deja el
ícono al primero (el de número más bajo, o al del set temático 1764-1899 si hay uno); a los demás
les da un recoloreo del mismo ícono (otro tono, sin PixelLab). Excepciones: los gemelos "X" /
"X (Bajos)" comparten ícono a propósito y las armaduras de facción de distintas clases del mismo
rango usan la misma armadura (datos del VB6). Además recolorea los íconos de los trofeos de las
armas cazadoras (1903-1906) y de los escudos livianos (1909-1918).

Correr con python3 -I iconos_unicos.py desde esta carpeta (Cliente/ del repo, Pillow, numpy).
Escribe cliente-editado/Graficos/<n>.bmp (hojas de 8x8 íconos de 32x32, desde el 19500),
agrega las líneas a cliente-editado/graficos-nuevos.txt (GrhIndex desde 24500) y cambia
GrhIndex en obj.dat. Deja el detalle en iconos_unicos.json. Es idempotente: si no queda nada
repetido no hace nada."""
import sys, os, re, json, colorsys
AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI); sys.path.insert(0, os.path.join(AQUI, '..'))
import numpy as np
from PIL import Image
import aoidx as a
import guia_datos as G

RAIZ = a.RAIZ
ED = os.path.join(RAIZ, 'cliente-editado')
NUEVOS = os.path.join(ED, 'graficos-nuevos.txt')
OBJDAT = os.path.join(RAIZ, 'datos-editados', 'Dat', 'obj.dat')
GRH_DESDE, GRH_HASTA, ARCH_DESDE = 24500, 27793, 19500
SET_TEMATICO = range(1764, 1900)  # del agente de gráficos: no se tocan

# ---------------------------------------------------------------- gráficos (Cliente + nuevos)
def _nuevos():
    g = {}
    for ln in open(NUEVOS, 'rb').read().decode('cp1252').splitlines():
        m = re.match(r'\s*(\d+)=(\d+),(-?\d+),(-?\d+),(\d+),(\d+)', ln)
        if m:
            n, ar, x, y, w, h = map(int, m.groups())
            g[n] = {'archivo': ar, 'x': x, 'y': y, 'w': w, 'h': h}
    return g
NUE = _nuevos()

def bmp(ar):
    p = os.path.join(ED, 'Graficos', f'{ar}.bmp')
    if os.path.exists(p):
        arr = np.array(Image.open(p).convert('RGB'))
        alpha = np.where((arr == 0).all(axis=2), 0, 255).astype(np.uint8)
        return np.dstack([arr, alpha])
    return a.bmp(ar)

def icono(grh):
    d = NUE.get(grh) or a.G[grh]
    if 'frames' in d:
        d = a.G[d['frames'][0]]
    x = bmp(d['archivo'])
    return Image.fromarray(x[d['y']:d['y'] + d['h'], d['x']:d['x'] + d['w']].copy(), 'RGBA')

# ---------------------------------------------------------------- recoloreo
VARIANTES = [('bronce', 30, 1.0, 1.0), ('zafiro', 220, 1.1, 1.0), ('oro', 48, 1.2, 1.1),
             ('ébano', 260, 0.4, 0.62), ('carmesí', 355, 1.1, 0.95), ('cobre', 18, 1.2, 0.95),
             ('amatista', 280, 1.0, 1.0), ('esmeralda', 140, 1.1, 1.0), ('turquesa', 180, 1.0, 1.05),
             ('jade', 160, 0.7, 0.9), ('rosa', 320, 0.9, 1.05), ('oliva', 75, 0.9, 0.85),
             ('plata', 210, 0.15, 1.2), ('ámbar', 38, 1.3, 1.0)]

def tono_dominante(im):
    x = np.array(im.convert('RGBA')).reshape(-1, 4)
    hs, ws = [], []
    for r, g, b, al in x:
        if al == 0:
            continue
        h, s, v = colorsys.rgb_to_hsv(r / 255, g / 255, b / 255)
        if s >= 0.2 and v >= 0.15:
            hs.append(h * 360); ws.append(s * v)
    if sum(ws) < 3:
        return None
    ang = np.radians(hs)
    c, s = np.average(np.cos(ang), weights=ws), np.average(np.sin(ang), weights=ws)
    return float(np.degrees(np.arctan2(s, c)) % 360)

def recolorear(im, H, smul, vmul, hd=None):
    x = np.array(im.convert('RGBA')); out = x.copy()
    if hd is None:
        hd = tono_dominante(im)
    for yy in range(x.shape[0]):
        for xx in range(x.shape[1]):
            r, g, b, al = x[yy, xx]
            if al == 0:
                continue
            h, s, v = colorsys.rgb_to_hsv(r / 255, g / 255, b / 255)
            if s >= 0.2 and hd is not None:
                h2 = ((h * 360 + (H - hd)) % 360) / 360; s2 = min(1, s * smul)
            else:
                h2 = H / 360; s2 = min(1, max(s, 0.08) + 0.30 * smul)
            v2 = min(1, v * vmul)
            rr, gg, bb = colorsys.hsv_to_rgb(h2, s2, v2)
            px = [int(round(rr * 255)), int(round(gg * 255)), int(round(bb * 255))]
            if px == [0, 0, 0]:
                px = [8, 8, 8]
            out[yy, xx, :3] = px
    return Image.fromarray(out, 'RGBA')

def lejos(h1, h2, d=35):
    if h1 is None:
        return True
    return min(abs(h1 - h2), 360 - abs(h1 - h2)) >= d

# ---------------------------------------------------------------- qué se consigue
def caidas():
    out = {}
    for n, kv in G.NPC.items():
        if G.ival(kv.get('COMERCIA')) == 1:
            continue
        for k, v in kv.items():
            if re.fullmatch(r'OBJ\d+', k):
                i = G.ival(v.split('-')[0])
                if i in G.OBJ:
                    out.setdefault(i, []).append(n)
    return out
CAE = caidas()

def obtenible(i):
    return G.obtenible(i) or i in CAE

def tipo(i):
    t = G.ival(G.OBJ[i].get('OBJTYPE'))
    st = G.g(i, 'SUBTIPO')
    if t == 2: return 'arma'
    if t == 3: return {0: 'cuerpo', 1: 'casco', 2: 'escudo'}.get(st)
    if t == 16: return 'escudo'
    if t == 17: return 'casco'
    if t == 32: return 'flecha'
    return None

def unidad(i):
    return re.sub(r'\s*\(bajos\)\s*$', '', G.nombre(i), flags=re.I).strip().lower()

def plan():
    grupos = {}
    for i in sorted(G.OBJ):
        k = tipo(i)
        if not k or not obtenible(i) or G.ejercito(i) or not G.nombre(i):
            continue
        grupos.setdefault((k, G.g(i, 'GRHINDEX')), []).append(i)
    cambios = []  # (objetos, grh base, variante)
    for (k, grh), objs in sorted(grupos.items()):
        us = {}
        for i in objs:
            us.setdefault(unidad(i), []).append(i)
        if len(us) < 2:
            continue
        orden = sorted(us.values(), key=lambda l: (not any(i in SET_TEMATICO for i in l), min(l)))
        hd = tono_dominante(icono(grh))
        libres = [v for v in VARIANTES if lejos(hd, v[1])] + [v for v in VARIANTES if not lejos(hd, v[1])]
        for n, u in enumerate(orden[1:]):
            assert not any(i in SET_TEMATICO for i in u), u
            cambios.append((u, grh, libres[n % len(libres)], k))
    return cambios

FIJOS = [([1903], 702, ('escama roja', 0, 1.2, 0.95)), ([1904], 701, ('cuerno negro violáceo', 285, 0.9, 0.6)),
         ([1905], 700, ('hueso', 45, 0.6, 1.0)), ([1906], 707, ('piedra viva', 25, 0.5, 0.8))]
ESCUDOS_LIVIANOS = [1909, 1910, 1911, 1912, 1913, 1914, 1915, 1916, 1917, 1918]

def main():
    cambios = plan()
    hechos = {i for u, _, _, _ in cambios for i in u}
    for u, grh, v in FIJOS:
        if u[0] in G.OBJ and G.g(u[0], 'GRHINDEX') == grh:
            cambios.append((u, grh, v, 'trofeo'))
    # escudos livianos: todos nacen con el del Escudo de Tortuga (712); cada uno su tono
    liv = [i for i in ESCUDOS_LIVIANOS if i in G.OBJ and G.g(i, 'GRHINDEX') == 712 and i not in hechos]
    hd = tono_dominante(icono(712))
    vs = [v for v in VARIANTES if lejos(hd, v[1])]
    for n, i in enumerate(liv):
        cambios.append(([i], 712, vs[n % len(vs)], 'escudo'))
    if not cambios:
        print('nada que cambiar'); return
    # numeración libre
    txt = open(NUEVOS, 'rb').read().decode('cp1252')
    usados = {int(m) for m in re.findall(r'(?m)^(\d+)=', txt)}
    archs = {int(f.split('.')[0]) for f in os.listdir(os.path.join(ED, 'Graficos')) if f.split('.')[0].isdigit()}
    sig_g = max([g for g in usados if GRH_DESDE <= g <= GRH_HASTA] + [GRH_DESDE - 1]) + 1
    sig_a = max([x for x in archs if x >= ARCH_DESDE] + [ARCH_DESDE - 1]) + 1
    lineas, mapa, nuevos_grh = [], [], {}
    hojas = [cambios[n:n + 64] for n in range(0, len(cambios), 64)]
    for hoja in hojas:
        ar = sig_a; sig_a += 1
        lienzo = Image.new('RGBA', (256, 32 * ((len(hoja) + 7) // 8)), (0, 0, 0, 0))
        for n, (u, grh, v, k) in enumerate(hoja):
            base = icono(grh)
            assert base.width <= 32 and base.height <= 32, (grh, base.size)
            im = recolorear(base, v[1], v[2], v[3])
            x, y = (n % 8) * 32, (n // 8) * 32
            lienzo.alpha_composite(im, (x, y))
            g = sig_g; sig_g += 1
            assert g <= GRH_HASTA
            arr = np.array(im); op = arr[:, :, 3] > 0
            col = arr[op][:, :3].mean(axis=0).astype(int) if op.any() else [0, 0, 0]
            nombre = G.nombre(u[0]).replace(' (Bajos)', '')
            lineas.append(f'{g}={ar},{x},{y},{base.width},{base.height},{int(col[0]) + int(col[1]) * 256 + int(col[2]) * 65536} ; {nombre} (ícono {v[0]}, D-440)')
            for i in u:
                nuevos_grh[i] = g
            mapa.append({'objetos': u, 'nombres': [G.nombre(i) for i in u], 'tipo': k, 'grh_antes': grh, 'grh': g, 'archivo': ar, 'tono': v[0]})
        rgb = np.array(lienzo)[:, :, :3].copy(); rgb[np.array(lienzo)[:, :, 3] == 0] = 0
        Image.fromarray(rgb, 'RGB').save(os.path.join(ED, 'Graficos', f'{ar}.bmp'))
    # graficos-nuevos.txt (releído justo antes de escribir)
    txt = open(NUEVOS, 'rb').read().decode('cp1252')
    if not txt.endswith('\r\n'):
        txt += '\r\n'
    txt += "' D-440 (P-44): íconos propios (recoloreos) para objetos que compartían ícono\r\n" + '\r\n'.join(lineas) + '\r\n'
    open(NUEVOS, 'wb').write(txt.encode('cp1252'))
    # obj.dat (releído justo antes de escribir)
    b = open(OBJDAT, 'rb').read(); t = b[2:].decode('utf-16-le')
    for i, g in nuevos_grh.items():
        m = re.search(r'(?im)^\[OBJ%d\][^\r\n]*\r\n' % i, t)
        if not m:
            raise SystemExit(f'objeto {i} no está en datos-editados/obj.dat')
        fin = re.search(r'\r\n(?=\r\n|\[|\')', t[m.end() - 2:])
        e = m.end() - 2 + fin.start() + 2 if fin else len(t)
        sec = t[m.start():e]
        sec2, k = re.subn(r'(?im)^GrhIndex=[^\r\n]*', f'GrhIndex={g}', sec, count=1)
        assert k == 1, i
        t = t[:m.start()] + sec2 + t[e:]
    open(OBJDAT, 'wb').write(b'\xff\xfe' + t.encode('utf-16-le'))
    p = os.path.join(AQUI, 'iconos_unicos.json')
    viejo = json.load(open(p, encoding='utf-8')) if os.path.exists(p) else []
    json.dump(viejo + mapa, open(p, 'w', encoding='utf-8'), ensure_ascii=False, indent=1)
    W = Image.new('RGBA', (len(mapa) * 34, 70), (90, 110, 90, 255))
    for n, e in enumerate(mapa):
        W.alpha_composite(icono(e['grh_antes']), (n * 34 + 1, 1))
    prev = os.environ.get('PREVIA')
    if prev:
        for n, (u, grh, v, k) in enumerate(cambios):
            W.alpha_composite(recolorear(icono(grh), v[1], v[2], v[3]), (n * 34 + 1, 36))
        W.save(prev)
    print(len(mapa), 'íconos nuevos en', len(hojas), 'hojas')

if __name__ == '__main__':
    if os.environ.get('SOLO_PLAN'):
        for u, grh, v, k in plan():
            print(k, grh, u, [G.nombre(i) for i in u], v[0])
    else:
        main()
