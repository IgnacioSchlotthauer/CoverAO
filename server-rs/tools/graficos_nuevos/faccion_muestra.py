"""Hoja de muestra de los objetos de facción: `python3 -I faccion_muestra.py SALIDA.png`. Lee lo ya
registrado (obj.dat, cliente-editado/) y lo dibuja como el cliente (`mundo.rs`, `dibujar_partes`)."""
import os, re, sys
AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI); sys.path.insert(0, os.path.join(AQUI, '..'))
from PIL import Image, ImageDraw, ImageFont
import aoidx as a, rediseno as R, set_glacial as S
import guia_datos as G
from faccion import EJERCITOS
from faccion_objetos import PIEZAS, VIEJOS, PRIMERO

CAB = a.leer_ind(a.CLI + '/Init/cabezas.ind', 4)
FONDO, CAJA, TINTA = (74, 92, 66, 255), (16, 16, 18, 255), (240, 236, 220, 255)
TIT = {'armada': 'ARMADA REAL', 'caos': 'FUERZAS DEL CAOS', 'milicia': 'MILICIA REPUBLICANA'}
CUERPO = {'armada': (1566, 1568), 'caos': (1526, 1524), 'milicia': (1588, 1592)}


def fuente(n):
    for p in ('/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf', '/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf'):
        if os.path.exists(p):
            return ImageFont.truetype(p, n)
    return ImageFont.load_default(n)


def ids():
    out = dict(VIEJOS); n = PRIMERO
    for ej in EJERCITOS:
        for p in PIEZAS:
            if (ej, p) not in out:
                out[(ej, p)] = n; n += 1
    return out


LISTAS = {'casco': R.lista_ind('cascos-nuevos.txt'), 'escudo': R.lista_ind('escudos-nuevos.txt'), 'arma': R.lista_ind('armas-nuevas.txt')}


def cuerpo(n):
    m = {}
    for l in R.leer_lineas('cuerpos-nuevos.txt'):
        q = re.match(r'\s*(\d+)=([-\d,]+)', l)
        if q:
            m[int(q.group(1))] = [int(x) for x in q.group(2).split(',') if x]
    return m.get(n) or a.CUERPOS[n]


def pj(d, paso, obj_cuerpo, **eq):
    im = Image.new('RGBA', (64, 84)); x, y = 16, 50
    c = cuerpo(int(G.OBJ[obj_cuerpo]['NUMROPAJE'])); hx, hy = c[4], c[5]

    def pone(g, px, py):
        im.alpha_composite(g, (max(0, px - g.width // 2 + 16), max(0, py - g.height + 32)))

    def cua(tipo, o):
        fr = R.cuadros(LISTAS[tipo][int(G.OBJ[o]['ANIM'])][d]); return R.img(fr[paso % len(fr)])
    fb = R.cuadros(c[d]); e = eq.get('escudo')
    if d == 1 and e: pone(cua('escudo', e), x, y)
    pone(R.img(fb[paso % len(fb)]), x, y)
    pone(R.img(CAB[1][d]), x + hx, y + hy)
    if eq.get('arma'): pone(cua('arma', eq['arma']), x + hx, y + hy + 36)
    if d != 1 and e: pone(cua('escudo', e), x, y + 3)
    if eq.get('casco'): pone(cua('casco', eq['casco']), x + hx, y + hy)
    return im


def main(salida):
    I = ids(); ancho = 1680; alto_ej = 1010; H = Image.new('RGBA', (ancho, alto_ej * 3 + 10), FONDO); dr = ImageDraw.Draw(H)
    f1, f2, f3 = fuente(26), fuente(15), fuente(13)
    for k, ej in enumerate(EJERCITOS):
        y = k * alto_ej + 10
        dr.text((16, y), TIT[ej], font=f1, fill=TINTA)
        for i, p in enumerate(PIEZAS):  # íconos x4, con el de 1x al lado
            o = I[(ej, p)]; x = 16 + i * 207; g = R.img(int(G.OBJ[o]['GRHINDEX']))
            dr.rectangle((x, y + 40, x + 136, y + 176), fill=CAJA); H.alpha_composite(g.resize((128, 128), 0), (x + 4, y + 44))
            dr.rectangle((x + 142, y + 40, x + 177, y + 75), fill=CAJA); H.alpha_composite(g, (x + 144, y + 42))
            pal = G.OBJ[o]['NAME'].split(); l1 = ''
            while pal and len(l1) + len(pal[0]) < 21: l1 += pal.pop(0) + ' '
            dr.text((x, y + 180), l1.strip(), font=f2, fill=TINTA); dr.text((x, y + 198), ' '.join(pal), font=f2, fill=TINTA)
            r = G.OBJ[o]; v = f"golpe {r['MINHIT']}-{r['MAXHIT']}" if 'MINHIT' in r else f"defensa {r['MINDEF']}-{r['MAXDEF']}"
            dr.text((x, y + 218), f"rango {r['RANGOFACCION'].strip()} · nivel {r['MINELV'].strip()}", font=f3, fill=TINTA); dr.text((x, y + 234), v, font=f3, fill=TINTA)
        pesado, tela = CUERPO[ej]
        filas = [('Yelmo, escudo y espada', pesado, dict(casco='casco', escudo='escudo', arma='espada')),
                 ('Gorro, escudo liviano y báculo', tela, dict(casco='gorro', escudo='liviano', arma='baculo')),
                 ('Yelmo y arco', pesado, dict(casco='casco', arma='arco')),
                 ('Gorro, escudo liviano y daga', tela, dict(casco='gorro', escudo='liviano', arma='daga'))]
        for i, (t, c, eq) in enumerate(filas):
            x0, y0 = 16 + (i % 2) * 830, y + 262 + (i // 2) * 370
            dr.text((x0, y0), t + ' (frente, derecha, espalda, izquierda)', font=f2, fill=TINTA)
            for j, d in enumerate((2, 1, 0, 3)):
                g = pj(d, 0, c, **{t2: I[(ej, p)] for t2, p in eq.items()}).crop((6, 0, 57, 84))
                H.alpha_composite(g.resize((g.width * 4, g.height * 4), 0), (x0 + j * 204, y0 + 20))
    H.convert('RGB').save(salida); print(salida, H.size)


if __name__ == '__main__':
    main(sys.argv[1])
