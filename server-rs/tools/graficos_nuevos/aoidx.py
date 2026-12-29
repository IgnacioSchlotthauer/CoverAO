import struct, os
from PIL import Image
import numpy as np
RAIZ=os.path.normpath(os.path.join(os.path.dirname(os.path.abspath(__file__)),'../../..'))
CLI=os.path.join(RAIZ,'Cliente')
def i16(b,p): return struct.unpack_from('<h',b,p)[0]
def leer_graficos(path=CLI+'/Init/graficos.ind'):
    b=open(path,'rb').read(); g={}; p=10; order=[]
    while p+4<=len(b):
        n=i16(b,p); p+=2
        if n<=0: break
        nf=i16(b,p); p+=2
        if nf<=0: break
        if nf>1:
            fr=[i16(b,p+2*k) for k in range(nf)]; p+=2*nf; sp=i16(b,p); p+=2
            g[n]={'frames':fr,'speed':sp}
        else:
            d=[i16(b,p+2*k) for k in range(5)]; p+=10
            g[n]={'archivo':d[0]&0xffff if d[0]<0 else d[0],'x':d[1],'y':d[2],'w':d[3],'h':d[4]}
        order.append(n)
    return g,order
def leer_ind(path,ancho):
    b=open(path,'rb').read(); n=i16(b,263); p=265; out=[None]
    for _ in range(n):
        out.append([i16(b,p+2*k) for k in range(ancho)]); p+=2*ancho
    return out
G,ORDER=leer_graficos()
CUERPOS=leer_ind(CLI+'/Init/personajes.ind',6)
_cache={}
def bmp(a):
    if a in _cache: return _cache[a]
    for ext in ('bmp','BMP','png'):
        p=f'{CLI}/Graficos/{a}.{ext}'
        if os.path.exists(p):
            im=Image.open(p).convert('RGB'); arr=np.array(im)
            alpha=np.where((arr==0).all(axis=2),0,255).astype(np.uint8)
            rgba=np.dstack([arr,alpha]); _cache[a]=rgba; return rgba
    raise FileNotFoundError(a)
def frame_img(n):
    d=G[n]; a=bmp(d['archivo'])
    return Image.fromarray(a[d['y']:d['y']+d['h'], d['x']:d['x']+d['w']].copy(),'RGBA')
def grh_frames(n):
    d=G[n]
    if 'frames' in d: return d['frames']
    return [n]
def body_frames(body):
    c=CUERPOS[body]  # norte, este, sur, oeste
    return [[frame_img(f) for f in grh_frames(c[d])] for d in range(4)], c


def nombrados():
    """Gráficos que alguna animación, cuerpo, cabeza, casco u objeto nombra aunque el índice no los tenga: no están libres
    (en ese lugar hoy no se ve nada y pasaría a verse el dibujo nuevo)."""
    import re
    v = {x for d in G.values() for x in d.get('frames', [])}
    for n, w in (('personajes', 6), ('cabezas', 4), ('Cascos', 4)):
        v |= {x for r in leer_ind(f'{CLI}/Init/{n}.ind', w) if r for x in r[:4]}
    raiz = os.path.join(CLI, '..')
    for f in ('Servidor/Dat/obj.dat', 'datos-editados/Dat/obj.dat'):
        v |= {int(x) for x in re.findall(r'(?im)^\s*(?:grh\w*|vgrande)\s*=\s*(\d+)', open(os.path.join(raiz, f), encoding='utf-16').read())}
    return v
