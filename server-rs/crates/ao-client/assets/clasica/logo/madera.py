# Textura del "panel oscuro" (C-195): tablas de madera oscura, repetible en los dos sentidos
# (512x256). Se genera con ruido periódico; el color sale del muro del castillo de Main.jpg
# (tablas grises y tibias), oscurecido para que el texto claro se lea encima.
import numpy as np, sys
from PIL import Image
out=sys.argv[1]
W,H=512,258
rng=np.random.default_rng(20261217)
def ruido_periodico(w,h,fx,fy,oct=4):
    acc=np.zeros((h,w)); amp=1.0; tot=0
    for o in range(oct):
        nx,ny=fx*2**o,fy*2**o
        g=rng.normal(0,1,(ny,nx))
        # interpolacion bicubica periodica via FFT (suave y repetible)
        F=np.fft.fft2(g); big=np.zeros((h,w),complex)
        hy,hx=ny//2,nx//2
        big[:hy,:hx]=F[:hy,:hx]; big[:hy,-hx:]=F[:hy,-hx:]; big[-hy:,:hx]=F[-hy:,:hx]; big[-hy:,-hx:]=F[-hy:,-hx:]
        n=np.real(np.fft.ifft2(big)); n/=n.std()+1e-9
        acc+=amp*n; tot+=amp; amp*=0.55
    return acc/tot
# vetas: ruido muy estirado en x
veta=ruido_periodico(W,H,3,24,4)
nudos=ruido_periodico(W,H,8,4,3)
tablas=np.zeros((H,W))
alto=43
y=np.arange(H)[:,None]
fila=(y//alto)
# cada tabla con su tono y sus vetas corridas
tono=rng.normal(0,0.10,H//alto)[fila[:,0]][:,None]
pos=(y%alto)/alto
borde=np.exp(-((pos-0.0)/0.06)**2)+np.exp(-((pos-1.0)/0.06)**2)
v=0.5+0.30*veta+0.10*nudos+tono
v=v-0.55*borde  # junta oscura entre tablas
# juntas verticales (tablas de 256 de largo, corridas por fila)
x=np.arange(W)[None,:]
corr=((fila*173)%512)
jx=((x+corr)%512)
junta=np.exp(-(np.minimum(jx,512-jx)/2.0)**2)
v=v-0.40*junta
v=np.clip(v,0.0,1.2)
base=np.array([0.150,0.112,0.080])
t=base[None,None,:]*(0.45+0.9*v[...,None])
Image.fromarray((np.clip(t,0,1)*255).astype(np.uint8)).save(out,quality=90)
print(t.mean(axis=(0,1)))
