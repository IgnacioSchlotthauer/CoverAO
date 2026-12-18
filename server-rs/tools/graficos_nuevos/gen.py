"""D-415: genera cliente-editado/ (cuerpos recoloreados, casco e íconos). Correr con python3 -I gen.py
desde esta carpeta; necesita Cliente/ del repo, Pillow y numpy. Ver docs-migracion/GRAFICOS-NUEVOS.md."""
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import aoidx as a, recetas as R, recolor, iconos, json, os, shutil
import numpy as np
from PIL import Image
from recetas import ORO
AQUI=os.path.dirname(os.path.abspath(__file__))
OUT=os.path.join(a.RAIZ,'cliente-editado')
GRH0, ARCH0 = 32013, 19101
CUERPO0 = len(a.CUERPOS)          # 483
CASCOS = a.leer_ind(a.CLI+'/Init/Cascos.ind',4); CASCO0=len(CASCOS)  # 43
PL={k:os.path.join(AQUI,'pixellab',f) for k,f in {'ic_sacro_liv2':'ic_sacro_liv2_11.png','ic_sacro_liv4':'ic_sacro_liv4_23.png','ic_sacro_tun3':'ic_sacro_tun3_23.png'}.items()}
grh=[GRH0]; arch=[ARCH0]
def nuevo_grh(): g=grh[0]; grh[0]+=1; return g
def nuevo_arch(): x=arch[0]; arch[0]+=1; return x
def a_rgb(im):
    """RGBA -> RGB de Cliente/Graficos: transparente = negro puro, negro opaco = (8,8,8)."""
    x=np.array(im.convert('RGBA')); rgb=x[:,:,:3].copy(); op=x[:,:,3]>=128
    neg=op&(rgb==0).all(axis=2); rgb[neg]=8; rgb[~op]=0
    return Image.fromarray(rgb,'RGB'), op
def color_mm(rgb,op):
    x=np.array(rgb)[op]
    if len(x)==0: return 0
    m=x.mean(axis=0).astype(int); return int(m[0]+m[1]*256+m[2]*65536)
def limpiar(im):
    """Ícono de PixelLab: 32x32, alfa binario, sin píxeles sueltos."""
    im=im.convert('RGBA')
    if im.size!=(32,32): im=im.resize((32,32),Image.NEAREST)
    x=np.array(im); x[:,:,3]=np.where(x[:,:,3]>=128,255,0)
    op=x[:,:,3]>0; keep=op.copy()
    for y in range(32):
        for xx in range(32):
            if op[y,xx]:
                n=op[max(0,y-1):y+2,max(0,xx-1):xx+2].sum()-1
                if n==0: keep[y,xx]=False
    x[~keep]=0
    return Image.fromarray(x,'RGBA')
os.makedirs(OUT+'/Graficos',exist_ok=True)
lineas=[]; cuerpos=[]; cascos=[]; mapa={'cuerpos':[],'cascos':[],'iconos':[]}
prev={}
for (k,nombre,base,reglas,objs,ic,ap) in R.CUERPOS:
    fr,c=a.body_frames(base)
    todos=[f for d in fr for f in d]
    rec=recolor.recolor_frames(todos,reglas)
    # Hoja: una fila por dirección, los cuadros uno al lado del otro con su tamaño original.
    filas=[]; i=0
    for d in range(4):
        filas.append(rec[i:i+len(fr[d])]); i+=len(fr[d])
    Wd=max(sum(f.width for f in fl) for fl in filas); H=sum(max(f.height for f in fl) for fl in filas)
    hoja=Image.new('RGBA',(Wd,H),(0,0,0,0)); y=0
    ar=nuevo_arch(); anims=[]
    rgb_cache=[]
    for d,fl in enumerate(filas):
        x=0; ids=[]
        for f in fl:
            hoja.alpha_composite(f,(x,y)); g=nuevo_grh(); ids.append(g)
            rgb,op=a_rgb(f)
            lineas.append(f'{g}={ar},{x},{y},{f.width},{f.height},{color_mm(rgb,op)} ; {nombre} {"NESO"[d]}{len(ids)}')
            x+=f.width
        anims.append(ids); y+=max(f.height for f in fl)
    rgb,_=a_rgb(hoja); rgb.save(f'{OUT}/Graficos/{ar}.bmp')
    caminar=[]
    vel=a.G[c[0]].get('speed',1)
    for d,ids in enumerate(anims):
        g=nuevo_grh(); caminar.append(g)
        lineas.append(f'{g}=anim,{vel},'+','.join(map(str,ids))+f' ; {nombre} caminar {"NESO"[d]}')
    num=CUERPO0+len(cuerpos)
    cuerpos.append(f'{num}={caminar[0]},{caminar[1]},{caminar[2]},{caminar[3]},{c[4]},{c[5]} ; {nombre}')
    mapa['cuerpos'].append({'clave':k,'nombre':nombre,'NumRopaje':num,'cuerpo_original':base,'apendice':ap,
        'objetos':objs,'archivo':ar,'caminar':caminar})
    prev[k]=(fr,filas)
# Casco C5: Gorro Arcano (casco 35) en dorado
base_casco=35; cc=CASCOS[base_casco]
imgs=[a.frame_img(g) for g in cc]
rec=recolor.recolor_frames(imgs,{'*':ORO})
ar=nuevo_arch(); Wd=sum(f.width for f in rec); H=max(f.height for f in rec)
hoja=Image.new('RGBA',(Wd,H)); x=0; ids=[]
for d,f in enumerate(rec):
    hoja.alpha_composite(f,(x,0)); g=nuevo_grh(); ids.append(g); rgb,op=a_rgb(f)
    lineas.append(f'{g}={ar},{x},0,{f.width},{f.height},{color_mm(rgb,op)} ; Gorro Sacro IV (casco) {"NESO"[d]}'); x+=f.width
a_rgb(hoja)[0].save(f'{OUT}/Graficos/{ar}.bmp')
cascos.append(f'{CASCO0}={ids[0]},{ids[1]},{ids[2]},{ids[3]} ; Gorro Sacro IV (dorado)')
mapa['cascos'].append({'clave':'sacro_gorro4','nombre':'Gorro Sacro IV (dorado)','Anim':CASCO0,'casco_original':base_casco,'apendice':'C5','objetos':[],'archivo':ar,'grh':ids})
prev['casco']=(imgs,rec)
# Íconos
for (k,nombre,gb,reglas,objs,ap,desc) in iconos.ICONOS:
    if k in PL: im=limpiar(Image.open(PL[k])); metodo='PixelLab (bitforge, ícono original como estilo y recoloreo como base)'
    else: im=iconos.recolor_icon(k); metodo='recoloreo del ícono original'
    ar=nuevo_arch(); g=nuevo_grh(); rgb,op=a_rgb(im); rgb.save(f'{OUT}/Graficos/{ar}.bmp')
    lineas.append(f'{g}={ar},0,0,{im.width},{im.height},{color_mm(rgb,op)} ; {nombre} (ícono)')
    mapa['iconos'].append({'clave':k,'nombre':nombre,'GrhIndex':g,'icono_original':gb,'apendice':ap,'objetos':objs,'archivo':ar,'metodo':metodo})
def ajenas(nombre, desde, hasta):
    # Lo que agregó otro (el editor de datos) en la misma lista se conserva al final.
    p=os.path.join(OUT,nombre)
    if not os.path.exists(p): return []
    out=[]
    for l in open(p,encoding='cp1252').read().splitlines():
        t=l.strip()
        if not t or t[0] in "';#[" or '=' not in t: continue
        try: n=int(t.split('=')[0])
        except ValueError: continue
        if not (desde<=n<=hasta): out.append(t)
    return out
otras=ajenas('graficos-nuevos.txt',GRH0,grh[0]-1)
lineas+=otras
cuerpos+=ajenas('cuerpos-nuevos.txt',CUERPO0,CUERPO0+len(cuerpos)-1)
cascos+=ajenas('cascos-nuevos.txt',CASCO0,CASCO0)
cab="' Gráficos agregados fuera del juego original (D-133, D-415). Los suma el parche del cliente nuevo\n' (ao-publicar graficos-nuevos). Simple: grh=archivo,x,y,ancho,alto,colorMinimapa ; nombre\n' Animación: grh=anim,velocidad,cuadro1,cuadro2,... ; nombre\n"
open(OUT+'/graficos-nuevos.txt','w',encoding='cp1252',newline='\r\n').write(cab+'\n'.join(lineas)+'\n')
open(OUT+'/cuerpos-nuevos.txt','w',encoding='cp1252',newline='\r\n').write("' Cuerpos nuevos (Init/personajes.ind), D-415: cuerpo=norte,este,sur,oeste,cabezaX,cabezaY ; nombre\n"+'\n'.join(cuerpos)+'\n')
open(OUT+'/cascos-nuevos.txt','w',encoding='cp1252',newline='\r\n').write("' Cascos nuevos (Init/Cascos.ind), D-415: casco=norte,este,sur,oeste ; nombre\n"+'\n'.join(cascos)+'\n')
mapa['rango']={'grh':[GRH0,grh[0]-1],'archivo':[ARCH0,arch[0]-1],'cuerpos':[CUERPO0,CUERPO0+len(cuerpos)-1],'cascos':[CASCO0,CASCO0]}
json.dump(mapa,open(os.path.join(AQUI,'mapa.json'),'w'),ensure_ascii=False,indent=1)
print(mapa['rango'], len(lineas))
# D-447: vuelve a apuntar lo rediseñado (íconos y cuerpos que eran recoloreos)
import rediseno; rediseno.main()
