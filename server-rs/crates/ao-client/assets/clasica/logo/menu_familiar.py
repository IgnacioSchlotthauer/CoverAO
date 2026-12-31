#!/usr/bin/env python3
"""Rehace `Menu.jpg` y `estisticas.jpg` para los botones del familiar (C-197), de la guía (C-199) y de
la tienda (C-248).

    python3 -I menu_familiar.py CARPETA_INTERFACES [--battle]

CARPETA_INTERFACES es `Cliente/Interfaces` (no se toca). Escribe en `assets/clasica/`:

- `menu.jpg`: los seis botones dibujados de `Menu.jpg` (Grupo, Estadísticas, Clanes, Quests,
  Torneos, Opciones) más juntos y tres nuevos: "Familiar" (C-197) y "Guía de clase" (C-199, la guía de
  progresión de la clase) entre Estadísticas y Clanes, y "Tienda" (C-248) antes de Opciones.
  Los botones viejos se recortan tal cual (con su letra) y se pegan en las filas nuevas; lo que
  queda entre medio se rellena con `cv2.inpaint`. El nuevo es el recuadro de "Grupo" con el
  interior interpolado fila por fila (sin la letra) y "Familiar" o "Guía de clase" escrito con Almendra SC (la de `rehacer_logo.py`) en el estilo de
  la imagen: letra oscura con halo claro.
- `menu-battle.jpg`: el mismo menú para el battle (C-224): Grupo, Estadísticas y Opciones son los de
  siempre y los otros cinco (`BATTLE_NUEVOS`), los atajos del battle. Con `--battle` al final sólo
  se hace éste.
- `estisticas.jpg`: sin la caja "Familiar o Mascota / No Disponible" (el panel del familiar
  ahora se abre desde el menú): la caja de Estadísticas se ensancha hasta el borde derecho
  (se borra el marco del medio y se completa el de arriba y el de abajo) y sus textos se
  centran en la caja nueva (se pasan como diferencia con el fondo, así llevan su halo).

Las filas y el centro nuevos tienen que coincidir con `botones_menu` de `src/clasica.rs` y con
`v_estadisticas_clasica` de `src/clasica_ventanas.rs`.

Requiere Pillow, numpy y opencv-python-headless.
"""
import os, sys
import cv2, numpy as np
from PIL import Image, ImageDraw, ImageFont, ImageFilter

AQUI = os.path.dirname(os.path.abspath(__file__))
FUENTE = os.path.join(AQUI, 'AlmendraSC-Regular.ttf')
SALIDA = os.path.dirname(AQUI)

# Menu.jpg (216×285): recuadros de los botones viejos (arriba de cada uno), x y alto.
MENU_Y_VIEJAS = [53, 92, 131, 170, 209, 248]
MENU_X0, MENU_X1, MENU_ALTO = 45, 173, 28
# Filas nuevas: cuántas, el paso de una a otra y el alto de los botones (los viejos tenían 39 de paso).
# Con nueve no entran de 28: se achican a 25.
MENU_Y0 = 46
FILAS = (9, 26, 25)
FILAS_BATTLE = (8, 29, 28)
# Dónde va cada botón viejo y los nuevos (fila, texto).
MENU_DESTINO = [0, 1, 4, 5, 6, 8]
MENU_NUEVOS = [(2, 'Familiar'), (3, 'Guía de clase'), (7, 'Tienda')]
# El menú del battle: qué botón viejo va en cada fila y los nuevos.
BATTLE_VIEJOS = {0: 0, 1: 1, 5: 7}
BATTLE_NUEVOS = [(2, 'Ranking'), (3, 'Guía'), (4, 'Coliseo'), (5, 'Partidas'), (6, 'Base')]

# estisticas.jpg (434×453).
EST_DIVISOR = (263, 279)          # x del marco entre las dos cajas de abajo (con el brillo)
EST_INTERIOR = (304, 444)         # y del interior de las cajas de abajo
EST_MARCO_ARRIBA = (290, 304)
EST_MARCO_ABAJO = (444, 452)
EST_CENTRO_VIEJO = 205.5          # centro de la caja de Estadísticas
EST_CENTRO_NUEVO = 287.0          # centro de la caja ensanchada (146..428)
# Textos de la caja de Estadísticas (se mueven) y de la del familiar (se borran).
EST_TEXTOS = [(148, 305, 262, 336), (156, 344, 256, 374), (148, 381, 262, 411)]
# Justo las letras de esos textos (para la máscara).
EST_LETRAS = [(157, 310, 253, 329), (166, 353, 245, 366), (156, 390, 253, 403)]
EST_FAMILIAR = [(279, 305, 426, 338), (298, 367, 408, 400)]
# De dónde sale el paisaje que tapa cada texto (corrimiento dx, dy), en el mismo orden.
EST_PARCHES = [(0, 106), (0, 69), (0, 31), (0, 104), (0, -30)]


def bgr(img):
    return cv2.cvtColor(np.array(img.convert('RGB')), cv2.COLOR_RGB2BGR)


def rgb(b):
    return Image.fromarray(cv2.cvtColor(np.clip(b, 0, 255).astype(np.uint8), cv2.COLOR_BGR2RGB))


def inpaint(b, cajas, radio=6):
    m = np.zeros(b.shape[:2], np.uint8)
    for x0, y0, x1, y1 in cajas:
        m[y0:y1, x0:x1] = 255
    return cv2.inpaint(b.astype(np.uint8), m, radio, cv2.INPAINT_TELEA).astype(np.float32)


def texto_halo(img, txt, cx, cy, tam, ss=4):
    """Letra oscura con halo claro (la de los botones de `Menu.jpg`), centrada en (cx, cy).
    Se dibuja `ss` veces más grande, un poco engordada (la Morpheus es más gruesa) y se achica."""
    W, H = img.size
    F = ImageFont.truetype(FUENTE, tam * ss)
    m = Image.new('L', (W * ss, H * ss), 0)
    d = ImageDraw.Draw(m)
    bb = d.textbbox((0, 0), txt, font=F, anchor='ls')
    cap = d.textbbox((0, 0), 'L', font=F, anchor='ls')
    x = cx * ss - (bb[2] - bb[0]) / 2 - bb[0]
    y = cy * ss - cap[1] / 2
    d.text((x, y), txt, font=F, fill=255, anchor='ls')
    m = m.filter(ImageFilter.MaxFilter(3)).resize((W, H), Image.LANCZOS)
    base = img.convert('RGBA')
    halo = m.filter(ImageFilter.MaxFilter(5)).filter(ImageFilter.GaussianBlur(2.6))
    capa = Image.new("RGBA", (W, H), (155, 145, 120, 0))
    capa.putalpha(halo.point(lambda v: min(255, int(v * 0.9))))
    base = Image.alpha_composite(base, capa)
    capa = Image.new('RGBA', (W, H), (22, 20, 17, 0))
    capa.putalpha(m)
    return Image.alpha_composite(base, capa).convert('RGB')


def menu(interfaces, destino, nuevos, filas, salida):
    cuantas, paso, alto = filas
    ys = [MENU_Y0 + paso * i for i in range(cuantas)]
    def al_alto(t):
        return t if alto == MENU_ALTO else cv2.resize(t, (t.shape[1], alto + 2), interpolation=cv2.INTER_AREA)
    im = Image.open(os.path.join(interfaces, 'Menu.jpg')).convert('RGB')
    b = bgr(im).astype(np.float32)
    viejos = [b[y - 1:y + MENU_ALTO + 1, MENU_X0:MENU_X1].copy() for y in MENU_Y_VIEJAS]
    # El fondo sin botones: se rellenan los recuadros viejos (los nuevos tapan casi todo).
    cajas = [(MENU_X0 - 2, y - 3, MENU_X1 + 2, y + MENU_ALTO + 3) for y in MENU_Y_VIEJAS]
    fondo = inpaint(b, cajas, 4)
    for k, i in destino.items():
        y = ys[i]
        fondo[y - 1:y + alto + 1, MENU_X0:MENU_X1] = al_alto(viejos[k])
    # Los nuevos: el recuadro de Grupo sin la letra.
    t = viejos[0].copy()
    xa, xb = 6, MENU_X1 - MENU_X0 - 6
    u = np.linspace(0, 1, xb - xa)[None, :, None]
    t[4:MENU_ALTO - 2, xa:xb] = t[4:MENU_ALTO - 2, xa - 3:xa].mean(axis=1)[:, None, :] * (1 - u) \
        + t[4:MENU_ALTO - 2, xb:xb + 3].mean(axis=1)[:, None, :] * u
    for fila, _ in nuevos:
        y = ys[fila]
        fondo[y - 1:y + alto + 1, MENU_X0:MENU_X1] = al_alto(t)
    out = rgb(fondo)
    for fila, txt in nuevos:
        y = ys[fila]
        # La letra más grande que entra en el recuadro (21 como los viejos).
        tam = 21 if alto == MENU_ALTO else 19
        while tam > 12 and ImageFont.truetype(FUENTE, tam).getlength(txt) > MENU_X1 - MENU_X0 - 18:
            tam -= 1
        out = texto_halo(out, txt, (MENU_X0 + MENU_X1) / 2 - 1, y + alto / 2 + 0.5, tam)
    out.save(os.path.join(SALIDA, salida), quality=94)


def parche(f, caja, d):
    """Tapa `caja` con la de al lado corrida `d` (dx, dy), con clonado de Poisson para que
    los bordes empalmen con el fondo."""
    x0, y0, x1, y1 = caja
    dx, dy = d
    src = f.astype(np.uint8)
    m = np.zeros(src.shape[:2], np.uint8)
    m[y0 + dy:y1 + dy, x0 + dx:x1 + dx] = 255
    centro = ((x0 + x1) // 2, (y0 + y1) // 2)
    return cv2.seamlessClone(src, src, m, centro, cv2.NORMAL_CLONE).astype(np.float32)


def estadisticas(interfaces):
    im = Image.open(os.path.join(interfaces, 'estisticas.jpg')).convert('RGB')
    b = bgr(im).astype(np.float32)
    # Los textos de la caja de Estadísticas (letra + halo) y una máscara suave de dónde están:
    # los trazos (lo que se aparta del fondo difuminado) engordados hasta cubrir el halo.
    gris = cv2.cvtColor(b.astype(np.uint8), cv2.COLOR_BGR2GRAY).astype(np.float32)
    trazo = np.abs(gris - cv2.GaussianBlur(gris, (0, 0), 3.0)) > 22
    masc = np.zeros(gris.shape, np.float32)
    for x0, y0, x1, y1 in EST_LETRAS:
        masc[y0:y1, x0:x1] = trazo[y0:y1, x0:x1]
    masc = cv2.GaussianBlur(cv2.dilate(masc, np.ones((7, 7), np.uint8)), (0, 0), 1.8)
    masc = np.clip(masc * 1.4, 0, 1)
    capas = [(c, b[c[1]:c[3], c[0]:c[2]].copy(), masc[c[1]:c[3], c[0]:c[2], None].copy()) for c in EST_TEXTOS]
    # Fondo: cada texto (de las dos cajas) tapado con un pedazo de paisaje de la misma caja.
    f = b.copy()
    for caja, d in zip(EST_TEXTOS + EST_FAMILIAR, EST_PARCHES):
        f = parche(f, caja, d)
    # El marco del medio: columnas de la caja de la derecha, fundidas con la de la izquierda.
    x0, x1 = EST_DIVISOR
    y0, y1 = EST_INTERIOR
    w = x1 - x0
    fun = 6
    i = np.arange(w + 2 * fun) + 0.5
    alfa = np.clip(np.minimum(i, w + 2 * fun - i) / fun, 0, 1)[None, :, None]
    copia = f[y0:y1, x1 + 2:x1 + 2 + w + 2 * fun]
    f[y0:y1, x0 - fun:x1 + fun] = f[y0:y1, x0 - fun:x1 + fun] * (1 - alfa) + copia * alfa
    # Marcos de arriba y de abajo: el tramo del medio (donde salía el del medio) interpolado
    # fila por fila entre los costados, que son lisos.
    xa, xb = x0 - 3, x1 + 3
    t = np.linspace(0, 1, xb - xa)[None, :, None]
    for (ya, yb) in (EST_MARCO_ARRIBA, EST_MARCO_ABAJO):
        izq = b[ya:yb, xa - 4:xa].mean(axis=1)[:, None, :]
        der = b[ya:yb, xb:xb + 4].mean(axis=1)[:, None, :]
        f[ya:yb, xa:xb] = izq * (1 - t) + der * t
    # Textos centrados en la caja nueva.
    dx = int(round(EST_CENTRO_NUEVO - EST_CENTRO_VIEJO))
    for (cx0, cy0, cx1, cy1), capa, a in capas:
        zona = f[cy0:cy1, cx0 + dx:cx1 + dx]
        f[cy0:cy1, cx0 + dx:cx1 + dx] = zona * (1 - a) + capa * a
    rgb(f).save(os.path.join(SALIDA, 'estisticas.jpg'), quality=94)


def main():
    interfaces = sys.argv[1]
    menu(interfaces, BATTLE_VIEJOS, BATTLE_NUEVOS, FILAS_BATTLE, 'menu-battle.jpg')
    if '--battle' in sys.argv:
        return
    menu(interfaces, dict(enumerate(MENU_DESTINO)), MENU_NUEVOS, FILAS, 'menu.jpg')
    estadisticas(interfaces)


if __name__ == '__main__':
    main()
