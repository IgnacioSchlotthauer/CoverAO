"""P-245 (D-590): aspectos de armas y escudos en tres niveles de detalle, cada uno más caro que el anterior.

* Viajero (simple): acero liso, madera clara y tela celeste.
* Capitán (trabajado): acero grabado, filos dorados y un rubí.
* Fénix (legendario): alas de oro y fuego, con un brillo que recorre el arma al caminar.

Cada familia tiene un aspecto para cada tipo de arma y un escudo. Correr con `python3 -I aspectos.py` desde esta carpeta. No llama a
PixelLab: usa las hojas de `pixellab/aspectos/` (los pedidos, en `aspectos_pl.py`). Escribe en cliente-editado/ y deja los
números en `aspectos.json`, de donde salen los productos de `Dat/Tienda.dat`. Volver a correrlo reemplaza lo suyo.
`python3 -I aspectos.py ver salida.png` hace una hoja para mirarlos puestos.

Se venden, así que están dibujados desde cero: del juego se toma sólo dónde está la mano en cada paso (ver `cuervo.py`).
"""
import json
import os
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
import numpy as np
from PIL import Image, ImageOps

import aoidx as a
import cuervo as C
import faccion as F
import rediseno as R
import set_glacial as S
from prueba_pixellab import a_rgb, color_mm

ED, MARCA = F.ED, '(D-590)'
ARCH0, ARMA0, ESCUDO0 = 19924, 68, 59
TIPOS = ('espada', 'hacha', 'maza', 'lanza', 'daga', 'baculo', 'arco', 'escudo')
PIEZA = {'espada': 'Espada', 'hacha': 'Hacha', 'maza': 'Maza', 'lanza': 'Lanza', 'daga': 'Daga', 'baculo': 'Báculo', 'arco': 'Arco', 'escudo': 'Escudo'}
DUENO = {'viajero': 'del Viajero', 'capitan': 'del Capitán', 'fenix': 'del Fénix'}
# El dibujo elegido de cada fila de la hoja (0 a 7).
ELEGIDOS = {
    'viajero': dict(espada=2, hacha=0, maza=5, lanza=3, daga=0, baculo=3, arco=6, escudo=1),
    'capitan': dict(espada=5, hacha=5, maza=0, lanza=0, daga=0, baculo=0, arco=5, escudo=1),
    'fenix': dict(espada=0, hacha=3, maza=1, lanza=1, daga=1, baculo=3, arco=2, escudo=0),
}
# Animación del juego que da la mano, el punto del ícono que va en la mano y la punta, la escala a lo ancho y el tope a cada lado.
MANO = {
    # Achicadas en D-638: medían de un 20 a un 50 % más que las armas del juego y casi el doble de puntos.
    'espada': (1, (5, 26), (30, 2), 0.60, 6), 'hacha': (1, (4, 27), (28, 3), 0.62, 9), 'maza': (1, (4, 27), (29, 2), 0.62, 8),
    'lanza': (23, (1, 30), (30, 1), 0.60, 7), 'daga': (8, (7, 24), (29, 2), 0.52, 5), 'baculo': (23, (1, 30), (29, 3), 0.62, 9),
    'arco': (7, (1, 29), (29, 1), 0.50, 8),
}


def icono(fam, t):
    k = TIPOS.index(t) * 8 + ELEGIDOS[fam][t]
    im = Image.open(os.path.join(AQUI, 'pixellab', 'aspectos', fam + '.png')).convert('RGBA')
    return F.limpiar(im.crop((k % 8 * 32, k // 8 * 32, k % 8 * 32 + 32, k // 8 * 32 + 32)))


def brillo(ico, a_, b_, k, n):
    """El destello del nivel 3: una franja clara que sube por el arma, un tramo por cuadro."""
    x = np.array(ico).astype(float); d = np.subtract(b_, a_).astype(float); ys, xs = np.mgrid[0:32, 0:32]
    t = ((xs - a_[0]) * d[0] + (ys - a_[1]) * d[1]) / (d @ d)
    m = (np.abs(t - (0.25 + 0.75 * k / max(1, n - 1))) < 0.1) & (x[:, :, 3] > 0) & (x[:, :, :3].max(2) > 70)
    x[m, :3] = x[m, :3] * 0.45 + np.array([255, 250, 215]) * 0.55
    return Image.fromarray(x.astype(np.uint8), 'RGBA')


def arma(fam, t):
    base, a_, b_, ancho, tope = MANO[t]; ico = icono(fam, t)
    return C.en_la_mano(lambda k, n: brillo(ico, a_, b_, k, n) if fam == 'fenix' and k else ico, base, a_, b_, ancho, tope)


def escudo(fam):
    ico = icono(fam, 'escudo'); ico = ico.crop(ico.getbbox()); h = 21 if fam == 'viajero' else 23
    frente = F.limpiar(ico.resize((round(ico.width * h / ico.height), h), Image.BOX)); costado = F.angosto(frente, round(frente.width * 0.72))
    dorso = ImageOps.mirror(R.a_rampa(frente, F.MADERA)); out = []
    for d, fila in enumerate(S.anim_frames(S.ESCUDOS[F.BASE_ESC])):
        nf = []
        for f in fila:
            o = Image.new('RGBA', (F.EW, F.EH)); b = f.getbbox() and (F.limpiar(f).getbbox() or f.getbbox())
            if b and d == 0:  # de espaldas asoma sólo el canto
                c = ImageOps.mirror(dorso).crop((0, 0, 5, dorso.height))
                o.alpha_composite(c, (max(0, b[2] - 4), max(0, min(F.EH - c.height, (b[1] + b[3] - c.height) // 2))))
            elif b:
                c = {1: dorso, 2: frente, 3: costado}[d]
                px = int(max(0, min(F.EW - c.width, round((b[0] + b[2]) / 2 + 3 - c.width / 2))))
                o.alpha_composite(c, (px, int(max(0, min(F.EH - c.height, round((b[1] + b[3] - c.height) / 2))))))
            nf.append(o)
        out.append(nf)
    return out


def ver(salida, z=2):
    """De frente, de costado y de espaldas, parado y a mitad del paso."""
    fams = list(DUENO); fr, c = a.body_frames(1); W, H = 46, 60
    w = Image.new('RGB', (W * 6 * 3 * z + 40, H * 8 * z), (90, 110, 80))
    for n, fam in enumerate(fams):
        for r, t in enumerate(TIPOS):
            q = escudo(fam) if t == 'escudo' else arma(fam, t)
            for k, (d, j) in enumerate(((2, 0), (2, 2), (1, 0), (1, 2), (3, 0), (0, 0))):
                im = Image.new('RGBA', (W, H)); b = fr[d][j]; p = q[d][min(j, len(q[d]) - 1)]
                capas = [(b, (W - b.width) // 2, H - 4 - b.height), (p, (W - p.width) // 2, H - 4 - p.height)]
                for g, x, y in capas if d != 0 else capas[::-1]:
                    im.alpha_composite(g, (max(0, x), max(0, y)))
                im = im.resize((W * z, H * z), 0); w.paste(im, ((n * 6 + k) * W * z + n * 20, r * H * z), im)
    w.save(salida)


def main():
    listas = {'graficos-nuevos.txt': [], 'armas-nuevas.txt': [], 'escudos-nuevos.txt': []}; lineas = listas['graficos-nuevos.txt']
    ajenos = {int(l.split('=')[0]) for l in open(f'{ED}/graficos-nuevos.txt', encoding='cp1252') if l[:1].isdigit() and MARCA not in l}
    reservados = {n for x, y in C.HUECOS for n in range(x, y + 1)} | a.nombrados()
    libres = iter([n for n in range(1, 32700) if n not in a.G and n not in ajenos and n not in reservados and n > 100])
    ar = [ARCH0]; res = {}

    def archivo(img):
        a_rgb(img)[0].save(f'{ED}/Graficos/{ar[0]}.bmp'); ar[0] += 1; return ar[0] - 1

    def hoja(fr, nombre, vel):
        """Una hoja por pieza; los cuadros repetidos comparten número."""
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
                    n = vistos[b] = next(libres)
                    lineas.append(f'{n}={n_ar},{k * w},{r * h},{w},{h},{color_mm(*a_rgb(f))} ; {nombre} {"NESO"[r]}{k + 1} {MARCA}')
                ids.append(vistos[b])
            n = next(libres); out.append(n)
            lineas.append(f'{n}=anim,{vel[r]},' + ','.join(map(str, ids)) + f' ; {nombre} caminar {"NESO"[r]} {MARCA}')
        return ','.join(map(str, out))

    vel = lambda anim: [a.G[g].get('speed', 1) for g in anim]
    n_arma, n_esc = ARMA0, ESCUDO0
    for fam in DUENO:
        ims = [icono(fam, t) for t in TIPOS]; h = Image.new('RGBA', (32 * len(ims), 32))
        for k, im in enumerate(ims):
            h.alpha_composite(im, (k * 32, 0))
        n_ar = archivo(h)
        for k, t in enumerate(TIPOS):
            nom = f'{PIEZA[t]} {DUENO[fam]}'; i = next(libres)
            lineas.append(f'{i}={n_ar},{k * 32},0,32,32,{color_mm(*a_rgb(ims[k]))} ; {nom} (ícono) {MARCA}')
            if t == 'escudo':
                listas['escudos-nuevos.txt'].append(f'{n_esc}={hoja(escudo(fam), nom + " (en el brazo)", vel(S.ESCUDOS[F.BASE_ESC][:4]))} ; {nom} {MARCA}')
                res[f'{fam}-{t}'] = [i, n_esc]; n_esc += 1
            else:
                listas['armas-nuevas.txt'].append(f'{n_arma}={hoja(arma(fam, t), nom + " (en la mano)", vel(S.ARMAS[MANO[t][0]][:4]))} ; {nom} {MARCA}')
                res[f'{fam}-{t}'] = [i, n_arma]; n_arma += 1
    for nom, l in listas.items():
        C.reescribir(nom, l, MARCA)
    json.dump(res, open(os.path.join(AQUI, 'aspectos.json'), 'w'), indent=0)
    print(len(lineas), 'gráficos, archivos hasta', ar[0] - 1)
    tienda()


# ------------------------------------------------------------------ Dat/Tienda.dat: productos 31 a 57
PRECIO = {'viajero': (100, 400), 'capitan': (200, 800), 'fenix': (400, 1600)}
TEXTO = {
    'viajero': {
        'espada': 'Acero liso y empuñadura de tela celeste.', 'hacha': 'Una hoja de acero y un mango de madera clara.',
        'maza': 'Cabeza de acero con aletas cortas.', 'lanza': 'Asta de madera clara y punta de acero.', 'daga': 'Corta, liviana y sin adornos.',
        'baculo': 'Una rama curvada con una venda celeste.', 'arco': 'Madera clara y empuñadura celeste.',
        'escudo': 'Redondo, de madera, con una franja celeste.'},
    'capitan': {
        'espada': 'Hoja grabada, guarda dorada y un rubí en el pomo.', 'hacha': 'Doble filo con bordes dorados y un rubí en el medio.',
        'maza': 'Aletas de acero con filos dorados y una corona en la punta.', 'lanza': 'Asta roja con anillos dorados y un rubí bajo la punta.',
        'daga': 'Hoja grabada y guarda dorada.', 'baculo': 'Madera roja y dos brazos dorados que sostienen un rubí.',
        'arco': 'Madera roja con puntas y empuñadura doradas.', 'escudo': 'Un león dorado sobre campo rojo.'},
    'fenix': {
        'espada': 'La hoja está al rojo blanco y la guarda son dos alas de oro. Brilla al caminar.',
        'hacha': 'El filo es un ala en llamas. Brilla al caminar.', 'maza': 'Una cabeza de fénix de oro envuelta en fuego. Brilla al caminar.',
        'lanza': 'Punta al rojo blanco entre dos alas de oro. Brilla al caminar.', 'daga': 'La hoja es una pluma en llamas. Brilla al caminar.',
        'baculo': 'Un fénix de oro abre las alas en la punta. Brilla al caminar.', 'arco': 'Las palas son dos alas en llamas. Brilla al caminar.',
        'escudo': 'Un fénix de oro con las alas abiertas y el borde en llamas.'},
}
INICIO = '; Aspectos por nivel (P-245, D-590). Los escribe tools/graficos_nuevos/aspectos.py. Del 58 en adelante quedan libres.'


def tienda():
    n = json.load(open(os.path.join(AQUI, 'aspectos.json'))); out = [INICIO]; pid = 31; conjuntos = []

    def producto(**k):
        out.append(f'[PRODUCTO{k.pop("id")}]'); out.extend(f'{x}={y}' for x, y in k.items()); out.append('')
    for fam, (uno, todo) in PRECIO.items():
        ids = []
        for t in TIPOS:
            ico, anim = n[f'{fam}-{t}']
            pieza = dict(Escudo=anim) if t == 'escudo' else dict(Arma=anim, TipoArma=t.capitalize())
            producto(id=pid, Nombre=f'{PIEZA[t]} {DUENO[fam]}', Tipo='Escudo' if t == 'escudo' else 'Arma', Precio=uno, Icono=ico, **pieza,
                     Descripcion=TEXTO[fam][t])
            ids.append(pid); pid += 1
        conjuntos.append((fam, todo, n[f'{fam}-escudo'][0], ids))
    for fam, todo, ico, ids in conjuntos:
        producto(id=pid, Nombre=f'Arsenal {DUENO[fam]}', Tipo='Conjunto', Precio=todo, Icono=ico, Incluye=','.join(map(str, ids)), Destacado=1,
                 Descripcion='Los siete tipos de arma y el escudo, a mitad de precio.')
        pid += 1
    p = os.path.join(ED, '..', 'datos-editados', 'Dat', 'Tienda.dat'); s = open(p, encoding='cp1252', newline='').read()
    s = s.split(INICIO)[0].rstrip('\n') + '\n\n' + '\n'.join(out).rstrip('\n') + '\n'
    import re
    s = re.sub(r'(?m)^NumProductos=\d+', f'NumProductos={pid - 1}', s)
    open(p, 'w', encoding='cp1252', newline='').write(s); print('productos hasta', pid - 1)


if __name__ == '__main__':
    ver(sys.argv[2]) if sys.argv[1:2] == ['ver'] else main()
