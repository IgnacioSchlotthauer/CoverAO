"""D-523 (P-126): íconos de Enredar, Soltarse, Traba, Boleadoras y Boleadoras Reforzadas.
Los pergaminos son el original de Inmovilizar (GrhIndex 26048) con las puntas de otro color, como los
demás del juego; las boleadoras están dibujadas acá (PixelLab las hacía como espadas; D-525: rehechas con bolas de cuero y cuerdas).
`python3 -I control_bajos.py` escribe los BMP y las líneas de graficos-nuevos.txt (idempotente)."""
import colorsys, os, sys
AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI); sys.path.insert(0, os.path.join(AQUI, '..'))
import numpy as np
from PIL import Image

RAIZ = os.path.join(AQUI, '..', '..', '..', 'cliente-editado')


def pergamino(tono, sat, luz):
    """El pergamino de Inmovilizar con lo violeta (las puntas) en otro tono."""
    import iconos_unicos as U
    a = np.array(U.icono(26048).convert('RGBA')).copy()
    for y in range(32):
        for x in range(32):
            r, g, b = (a[y, x, :3] / 255.0).tolist()
            h, s, v = colorsys.rgb_to_hsv(r, g, b)
            if s > 0.15 and 0.55 < h < 0.95:
                a[y, x, :3] = [round(c * 255) for c in colorsys.hsv_to_rgb(tono / 360, min(1, s * sat), min(1, v * luz))]
    return a


def bezier(p0,p1,p2,n=60):
    return [((1-t)**2*p0[0]+2*t*(1-t)*p1[0]+t*t*p2[0],(1-t)**2*p0[1]+2*t*(1-t)*p1[1]+t*t*p2[1]) for t in (i/n for i in range(n+1))]

def boleadoras(cuero, luz, som, cuerda, costura, metal):
    """Tres bolas forradas (o de metal, con tachas) que cuelgan de un nudo por cuerdas trenzadas."""
    a=np.zeros((32,32,4),np.uint8)
    def px(x,y,c):
        if 0<=x<32 and 0<=y<32: a[y,x]=(*c,255)
    bolas=[(7,22),(17,26),(25,17)]
    nudo=(11,5)
    ctrl=[(2,12),(17,14),(24,3)]
    neg=(14,10,8)
    trazos=[bezier(nudo,c,b) for c,b in zip(ctrl,bolas)]
    for tr in trazos:                       # contorno
        for x,y in tr:
            for dx,dy in ((-1,0),(2,0),(0,-1),(0,2),(1,2),(1,-1),(-1,1),(2,1)): px(round(x)+dx,round(y)+dy,neg)
    osc=tuple(int(c*.6) for c in cuerda); cl=tuple(min(255,int(c*1.3)) for c in cuerda)
    for tr in trazos:                       # cuerda trenzada, 2 px
        for i,(x,y) in enumerate(tr):
            x,y=round(x),round(y); z=(x+y)%3
            px(x+1,y+1,osc); px(x+1,y,cuerda); px(x,y+1,cuerda); px(x,y,cl if z==0 else cuerda)
    nx,ny=nudo                              # el nudo de donde se agarra
    for dy in range(-3,4):
        for dx in range(-3,4):
            d=dx*dx+dy*dy
            if d<=10: px(nx+dx,ny+dy,neg if d>6 else (cl if dx+dy<-1 else cuerda if dx+dy<2 else osc))
    for bx,by in bolas:
        R=5.6
        for dy in range(-6,7):
            for dx in range(-6,7):
                d=(dx*dx+dy*dy)**.5
                if d<=R:
                    l=((dx+2)**2+(dy+2)**2)**.5
                    c=neg if d>4.7 else luz if l<1.6 else cuero if l<4.4 else som
                    px(bx+dx,by+dy,c)
        if metal:
            for dx,dy in ((-4,0),(-2,0),(0,0),(2,0),(4,0)): px(bx+dx,by+dy,metal if dx<2 else tuple(int(v*.6) for v in metal))
            for dy in (-4,-2,2,4): px(bx,by+dy,metal if dy<0 else tuple(int(v*.6) for v in metal))
        else:
            for t in range(-3,4): px(bx+t,by+round(t*t*.22)-1,costura)   # la costura del cuero
    return a


# archivo, GrhIndex, nombre, dibujo
QUE = [
    (19807, 17387, 'Enredar', lambda: pergamino(110, 1.1, 1.0)),
    (19808, 17388, 'Soltarse', lambda: pergamino(45, 1.3, 1.25)),
    (19809, 17389, 'Traba', lambda: pergamino(12, 1.3, 1.0)),
    (19810, 17390, 'Boleadoras', lambda: boleadoras((150, 92, 52), (214, 150, 96), (92, 52, 30), (196, 160, 104), (66, 36, 20), None)),
    (19811, 17391, 'Boleadoras Reforzadas', lambda: boleadoras((96, 102, 118), (206, 214, 228), (54, 58, 72), (170, 52, 40), (30, 32, 40), (222, 180, 84))),
]


def main():
    from rediseno import color_mm
    p = os.path.join(RAIZ, 'graficos-nuevos.txt')
    ls = [l for l in open(p, encoding='cp1252', newline='').read().split('\n') if l]
    for archivo, grh, nombre, dibujo in QUE:
        a = dibujo()
        op = a[..., 3] > 127
        rgb = a[..., :3].copy()
        rgb[op & (rgb.sum(axis=2) == 0)] = (1, 1, 1)  # el negro puro es transparente
        rgb[~op] = 0
        Image.fromarray(rgb, 'RGB').save(os.path.join(RAIZ, 'Graficos', f'{archivo}.bmp'))
        ls = [l for l in ls if not l.startswith(f'{grh}=')]
        ls.append(f'{grh}={archivo},0,0,32,32,{color_mm(rgb, op)} ; {nombre} (D-523)')
    open(p, 'w', encoding='cp1252', newline='').write('\n'.join(ls) + '\n')


if __name__ == '__main__':
    main()
