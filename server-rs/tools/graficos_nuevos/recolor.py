import numpy as np, colorsys
from PIL import Image
def hx(s): s=s.lstrip('#'); return tuple(int(s[i:i+2],16) for i in (0,2,4))
def ramp(*cs): return [hx(c) for c in cs]
# Clases de color de la imagen original (por píxel)
def clase(r,g,b):
    h,s,v=colorsys.rgb_to_hsv(r/255,g/255,b/255); h*=360
    if s<0.20 or v<0.12: return 'gris'
    if (h<14 or h>=335): return 'rojo'
    if h<38: return 'piel' if (s<0.62 and v>0.62) else 'marron'
    if h<75: return 'amarillo'
    if h<170: return 'verde'
    if h<265: return 'azul'
    return 'violeta'
def lum(r,g,b): return (0.299*r+0.587*g+0.114*b)/255
def recolor_frames(frames, reglas):
    """frames: lista de imágenes RGBA. reglas: {clase: ramp | None (dejar)}.
    El brillo de cada clase se normaliza con los percentiles de TODOS los cuadros, así los
    cuadros y direcciones quedan coherentes."""
    arrs=[np.array(f.convert('RGBA')) for f in frames]
    cls=[]; L={}
    for a in arrs:
        c=np.empty(a.shape[:2],dtype=object)
        for y in range(a.shape[0]):
            for x in range(a.shape[1]):
                p=a[y,x]
                if p[3]==0: c[y,x]=None; continue
                k=clase(*p[:3]); c[y,x]=k; L.setdefault(k,[]).append(lum(*p[:3]))
        cls.append(c)
    rng={k:(np.percentile(v,2),np.percentile(v,98)) for k,v in L.items()}
    out=[]
    for a,c in zip(arrs,cls):
        b=a.copy()
        for y in range(a.shape[0]):
            for x in range(a.shape[1]):
                k=c[y,x]
                if k is None: continue
                r=reglas.get(k, reglas.get('*'))
                if r is None: continue
                gam=1.0
                if isinstance(r,tuple): r,gam=r
                lo,hi=rng[k]; t=(lum(*a[y,x,:3])-lo)/max(hi-lo,1e-3); t=min(max(t,0),1)**gam
                i=int(round(t*(len(r)-1))); b[y,x,:3]=r[i]
        out.append(Image.fromarray(b,'RGBA'))
    return out
