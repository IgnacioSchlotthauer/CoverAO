"""C-277 (P-240): una cara propia por clase, para cada raza y género (156).

`python3 -I caras.py pedir` las dibuja con PixelLab, de a cuatro (10 generaciones cada tanda); las que ya están en
`pixellab/caras/` no se piden de nuevo. Con nombres (`pedir elfo-m-mago orco-h-bardo`) pide sólo esas otra vez.
`python3 -I caras.py armar` arma `Graficos/1992x.bmp` y las líneas de `graficos-nuevos.txt` y `cabezas-nuevas.txt`.
`python3 -I caras.py ver salida.png` hace una hoja para mirarlas.

Cada una parte de una cabeza del juego en sus cuatro direcciones (`fotos/bases.png`), que da el tamaño, el lugar y
las orejas. Los números de cabeza salen de `CABEZAS_CLASE` de `ao-protocol/src/tienda.rs`.
"""
import os
import re
import sys
import time

AQUI = os.path.dirname(os.path.abspath(__file__))
RAIZ = os.path.join(AQUI, '..', '..', '..')
sys.path[:0] = [AQUI, os.path.join(RAIZ, 'server-rs', 'fotos')]
import numpy as np
from PIL import Image

import dibujar as D

SAL = os.path.join(AQUI, 'pixellab', 'caras')
L, A = D.LADO, D.AMPLIA
# En el orden de `cabeza_de_clase`: las clases 1 a 10, mercenario, nigromante y los trabajadores.
CLASES = ('clerigo', 'mago', 'guerrero', 'asesino', 'ladron', 'bardo', 'druida', 'gladiador', 'paladin', 'cazador', 'mercenario', 'nigromante',
          'trabajador')
HOMBRE = {
    'clerigo': 'a kind priest: short neat grey hair with a bald crown (tonsure), clean shaven, thin gold headband',
    'mago': 'an old wizard: long white hair, long white beard and moustache, blue headband with a bright gem on the forehead',
    'guerrero': 'a veteran warrior: short dark brown hair, strong jaw with short beard, a red scar across one eye',
    'asesino': 'a rogue: black hair, a black cloth mask covering nose and mouth, narrow sharp eyes',
    'ladron': 'a thief: red bandana tied on the head, stubble, sly eyes, small gold earring',
    'bardo': 'a bard: wavy blond hair to the jaw, thin curled moustache and small goatee, green beret with a feather',
    'druida': 'a druid: long brown hair and full brown beard, crown of green leaves around the head',
    'gladiador': 'a gladiator: shaved sides with a red mohawk, red face paint stripe over the eyes, no beard',
    'paladin': 'a noble paladin: golden hair to the neck, clean shaven, gold circlet with a white gem',
    'cazador': 'a hunter: dark green hood over the head, light brown short beard, green eyes',
    'mercenario': 'a mercenary: black eyepatch with strap, messy black hair, thick black moustache and beard',
    'nigromante': 'a necromancer: dark purple hood, very pale sunken face, glowing violet eyes, black lips',
    'trabajador': 'a worker: brown flat cap, ginger hair and big ginger moustache, rosy cheeks',
}
MUJER = {
    'clerigo': 'a priestess: white coif with gold trim covering the hair, calm face',
    'mago': 'a sorceress: long silver hair with a violet lock, gold circlet with a blue gem',
    'guerrero': 'a warrior woman: red hair in two thick braids, a scar on the cheek, determined eyes',
    'asesino': 'a rogue woman: black hair in a high ponytail, a dark red cloth mask covering nose and mouth',
    'ladron': 'a thief girl: short messy brown hair, green bandana, gold earring',
    'bardo': 'a bard woman: long curly auburn hair with a big pink flower at the side, red lips',
    'druida': 'a druid woman: long moss green hair, crown of leaves and small white flowers',
    'gladiador': 'a gladiator woman: black cornrow braids, blue face paint under the eyes, leather headband',
    'paladin': 'a noble paladin woman: long golden hair, winged gold tiara',
    'cazador': 'a huntress: brown hair in a side braid, leather headband with a white feather, green eyes',
    'mercenario': 'a mercenary woman: black eyepatch, short white-blond hair, a scar on the lips',
    'nigromante': 'a necromancer woman: long black hair with a white streak, very pale skin, violet eyes, purple lips, black hood',
    'trabajador': 'a working woman: white headscarf with blue dots, light brown hair at the front, rosy cheeks',
}
OJOS = {'mago': 'blue', 'bardo': 'blue', 'paladin': 'blue', 'asesino': 'green', 'druida': 'green', 'cazador': 'green', 'mercenario': 'grey',
        'nigromante': 'violet'}
RAZAS = {'humano': 'human', 'elfo': 'elf with long pointed ears', 'drow': 'dark elf with dark grey skin and long pointed ears',
         'gnomo': 'gnome with a small round face', 'enano': 'dwarf with a big nose', 'orco': 'orc with green skin, pointed ears and small tusks'}
# El orden de los números de raza del juego.
ORDEN = ('humano', 'elfo', 'drow', 'gnomo', 'enano', 'orco')
TODAS = [f'{r}-{g}-{c}' for r in RAZAS for g in 'hm' for c in CLASES]
ARCHIVO = 19912


def forma(g, c):
    return 'largo' if g == 'm' else 'pelado' if c in ('gladiador', 'clerigo') else 'corto'


def pedir(nombres):
    lado = L * A
    os.makedirs(SAL, exist_ok=True)
    for k in range(0, len(nombres), 4):
        partida, filas = [], []
        for j, n in enumerate(nombres[k:k + 4]):
            r, g, c = n.split('-')
            partida += D.bases(r, forma(g, c))
            filas.append(f'The {("first", "second", "third", "fourth")[j]} row (4 images: back, right side, front, left side) is a '
                         f'{"male" if g == "h" else "female"} {RAZAS[r]}, {(HOMBRE if g == "h" else MUJER)[c]}; {OJOS.get(c, "brown")} eyes.')
        d = D.pedir('/edit-images-v2', {
            'method': 'edit_with_text', 'image_size': {'width': lado, 'height': lado}, 'no_background': True,
            'edit_images': [{'image': D.b64(i.resize((lado, lado), 0)), 'width': lado, 'height': lado} for i in partida],
            'description': 'Tiny fantasy RPG character heads. ' + ' '.join(filas) + ' Same person along each row, every row clearly different. '
                           'Eyes clearly visible: each eye is one white pixel and one coloured pixel, at the same place as the original. Keep a '
                           'tiny floating head without neck, shoulders or clothes, same size, same position and same viewing direction in every '
                           'image. Large square pixels like the original, flat colours.'})
        trabajo = d['background_job_id']
        while d.get('status') not in ('completed', 'failed'):
            time.sleep(5)
            d = D.pedir('/background-jobs/' + trabajo)
        if d['status'] == 'failed':
            print('falló', nombres[k:k + 4], str(d.get('last_response'))[:200])
            continue
        for j, n in enumerate(nombres[k:k + 4]):
            hoja = Image.new('RGBA', (L * 4, L))
            for q, x in enumerate(d['last_response']['images'][j * 4:j * 4 + 4]):
                hoja.paste(D.sin_hombros(D.achicar(D.imagen(x)), partida[j * 4 + q]), (q * L, 0))
            hoja.save(os.path.join(SAL, n + '.png'))
        print('listas', nombres[k:k + 4], flush=True)
    print('quedan', D.saldo())


def leer(n):
    """La hoja de una cara, con lo que hubo que retocar."""
    r, g, c = n.split('-')
    a = np.array(Image.open(os.path.join(SAL, n + '.png')).convert('RGBA')).astype(int)
    rgb, visto = a[..., :3], a[..., 3] > 127
    # El cuello blanco de una remera, que no es parte de la cabeza.
    if g == 'm' and c in ('guerrero', 'druida', 'paladin', 'cazador', 'mago', 'bardo', 'gladiador', 'ladron'):
        fila = np.arange(L)[:, None] >= 11
        a[visto & fila & (rgb.min(2) > 240)] = 0
    if n == 'enano-m-nigromante':
        a[visto & (np.arange(L)[:, None] >= 13) & (rgb.min(2) > 240)] = 0
    # Dos vistas de espaldas que salieron mal: una vacía y una con el pañuelo solo.
    if n == 'humano-m-bardo':
        a[:, :L] = np.roll(np.array(Image.open(os.path.join(SAL, 'elfo-m-bardo.png')).convert('RGBA'))[:, :L], -1, axis=0)
    if n == 'enano-h-ladron':
        falta = visto[:, 2 * L:3 * L] & ~visto[:, :L] & (np.arange(L)[:, None] >= 6)
        a[:, :L][falta] = (112, 90, 80, 255)
    if r == 'orco':
        # La pelada, del color de la piel; y el verde de siempre en las dos que salieron más claras.
        if n == 'orco-h-clerigo':
            rgb[visto & (rgb[..., 0] > 200) & (rgb[..., 1] > 150) & (rgb[..., 2] > 120) & (rgb[..., 2] < 190)] = (12, 165, 5)
        verde = visto & (rgb[..., 1] > 1.8 * rgb[..., 0]) & (rgb[..., 1] > 140) & (rgb[..., 2] < 60)
        rgb[verde] = rgb[verde] * 0.76 + (28, 0, 24)
    return Image.fromarray(np.clip(a, 0, 255).astype(np.uint8), 'RGBA')


def primeras():
    """`CABEZAS_CLASE` de ao-protocol: por raza, la primera de hombre y la primera de mujer."""
    t = open(os.path.join(RAIZ, 'server-rs/crates/ao-protocol/src/tienda.rs'), encoding='utf-8').read()
    t = re.search(r'CABEZAS_CLASE[^=]*= \[(.*)\];', t).group(1)
    return dict(zip(ORDEN, ((int(a), int(b)) for a, b in re.findall(r'\((\d+), (\d+)\)', t))))


def armar():
    import aoidx
    from rediseno import color_mm
    ed = os.path.join(RAIZ, 'cliente-editado')
    p = os.path.join(ed, 'graficos-nuevos.txt')
    marca = '(C-277)'
    ls = [x for x in open(p, encoding='cp1252', newline='').read().split('\r\n') if x and marca not in x]
    usados = set(aoidx.G) | aoidx.nombrados() | {int(m.group(1)) for m in (re.match(r'(\d+)=', x) for x in ls) if m}
    # Los más altos sin usar.
    libres = iter([g for g in range(32700, 0, -1) if g not in usados][:len(TODAS) * 4][::-1])
    cab = ["' Cabezas nuevas (Init/cabezas.ind), C-277: cabeza=norte,este,sur,oeste ; nombre. Las arma tools/graficos_nuevos/caras.py"]
    for k, (r, g) in enumerate((r, g) for r in ORDEN for g in 'hm'):
        hoja = np.zeros((L * len(CLASES), L * 4, 3), np.uint8)
        for j, c in enumerate(CLASES):
            n = f'{r}-{g}-{c}'
            a = np.array(leer(n))
            op = a[..., 3] > 127
            hoja[j * L:(j + 1) * L][op] = np.where(a[op][:, :3].max(1, keepdims=True) < 8, 8, a[op][:, :3])
            gs = []
            for q in range(4):
                v = slice(q * L, (q + 1) * L)
                gs.append(next(libres))
                ls.append(f'{gs[-1]}={ARCHIVO + k},{q * L},{j * L},{L},{L},{color_mm(a[:, v, :3], op[:, v])} ; Cabeza {n} {"NESO"[q]} {marca}')
            cab.append(f'{primeras()[r][g == "m"] + j}={",".join(map(str, gs))} ; {n}')
        Image.fromarray(hoja, 'RGB').save(os.path.join(ed, 'Graficos', f'{ARCHIVO + k}.bmp'))
    open(p, 'w', encoding='cp1252', newline='').write('\r\n'.join(ls) + '\r\n')
    open(os.path.join(ed, 'cabezas-nuevas.txt'), 'w', encoding='cp1252', newline='').write('\r\n'.join(cab) + '\r\n')
    print(len(cab) - 1, 'cabezas')


def ver(salida, z=4):
    """Cada fila, una raza y un género; cada casilla, de frente y de costado."""
    from PIL import ImageDraw
    paso = (2 * L * z + 10, L * z + 14)
    w = Image.new('RGB', (paso[0] * len(CLASES), paso[1] * 12), (90, 110, 80))
    d = ImageDraw.Draw(w)
    for k, n in enumerate(TODAS):
        x, y = k % len(CLASES) * paso[0], k // len(CLASES) * paso[1]
        d.text((x + 2, y), n, fill='white')
        if os.path.exists(os.path.join(SAL, n + '.png')):
            h = leer(n)
            for q, v in enumerate((2, 1)):
                i = h.crop((v * L, 0, (v + 1) * L, L)).resize((L * z, L * z), 0)
                w.paste(i, (x + q * L * z, y + 12), i)
    w.save(salida)


if __name__ == '__main__':
    if sys.argv[1] == 'pedir':
        pedir(sys.argv[2:] or [n for n in TODAS if not os.path.exists(os.path.join(SAL, n + '.png'))])
    elif sys.argv[1] == 'armar':
        armar()
    else:
        ver(sys.argv[2])
