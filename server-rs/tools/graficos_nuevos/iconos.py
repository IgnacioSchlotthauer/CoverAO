import aoidx as a, recetas as R, recolor
from recetas import *
import os
RC={k:r for (k,n,b,r,o,ic,ap) in R.CUERPOS}
# clave, nombre, grh base, reglas, objetos, apéndice, pixellab(descr|None)
ICONOS=[
 ('ic_armada_liv1','Armadura de Asesino Imperial 1ª',680,RC['armada_liv1'],[1550,1551],'C14',None),
 ('ic_armada_liv2','Armadura de Asesino Imperial 2ª',680,RC['armada_liv2'],[1572,1573],'C14',None),
 ('ic_caos_liv1','Armadura de Asesino del Caos 1ª',680,RC['caos_liv1'],[1506,1507],'C14',None),
 ('ic_caos_liv2','Armadura de Asesino del Caos 2ª',680,RC['caos_liv2'],[1528,1529],'C14',None),
 ('ic_milicia_liv1','Armadura de Asesino Miliciano 1ª',680,RC['milicia_liv1'],[1599,1600],'C14',None),
 ('ic_milicia_liv2','Armadura de Asesino Miliciano 2ª',680,RC['milicia_liv2'],[1601,1602],'C14',None),
 ('ic_milicia_pes1','Vestimentas de Miliciano 1ª (placas)',690,RC['milicia_pes1'],[1588,1589],'C12',None),
 ('ic_milicia_pes2','Armadura de Guerrero Miliciano 2ª',870,RC['milicia_pes2'],[1590,1591],'C12/C13',None),
 ('ic_milicia_tun2','Túnica de Hechicero Miliciano 2ª',31201,RC['milicia_tun2'],[1592,1593],'C13',None),
 ('ic_sacro_liv2','Armadura de Cuero Sacra (Sacro II)',17509,RC['sacro_liv2'],[],'C2',
   'inventory icon of a black hardened leather armor vest with steel shoulder plates and rivets, medieval fantasy RPG item, front view'),
 ('ic_sacro_liv4','Armadura de Cuero de Dragón Sacra (Sacro IV)',17509,RC['sacro_liv4'],[],'C3',
   'inventory icon of a purple dragon scale leather armor with gold trim, medieval fantasy RPG item, front view'),
 ('ic_sacro_tun3','Túnica Sacra III (rúnica)',1011,{'gris':INDIGO_T,'verde':INDIGO_T,'azul':INDIGO_T,'amarillo':ORO,'rojo':ORO},[],'C4',
   'inventory icon of a long deep blue wizard robe with hood and glowing gold runes embroidered, medieval fantasy RPG item, front view'),
 ('ic_sacro_gorro4','Gorro Sacro IV (dorado)',26237,{'*':ORO},[],'C5',
   'inventory icon of a tall pointed golden wizard hat with ornaments, medieval fantasy RPG item'),
]
def base_icon(g): return a.frame_img(g)
def recolor_icon(k):
    e=[x for x in ICONOS if x[0]==k][0]
    return recolor.recolor_frames([base_icon(e[2])],e[3])[0]
if __name__=='__main__':  # vista previa en ./iconos/
    os.makedirs('iconos',exist_ok=True)
    for e in ICONOS:
        im=recolor_icon(e[0]); im.save(f'iconos/{e[0]}_rec.png'); base_icon(e[2]).save(f'iconos/{e[0]}_orig.png')
    from PIL import Image
    W=Image.new('RGBA',(len(ICONOS)*34,70),(90,110,90,255))
    for i,e in enumerate(ICONOS):
        W.alpha_composite(Image.open(f'iconos/{e[0]}_orig.png'),(i*34+1,1)); W.alpha_composite(Image.open(f'iconos/{e[0]}_rec.png'),(i*34+1,36))
    W.resize((W.width*4,W.height*4),Image.NEAREST).save('iconos_prev.png')
