"""La página de entrada de la web: qué es el juego, cómo se baja y cómo se empieza."""
import os

import csmio
import guia_datos as D
from md import esc
from PIL import Image
from sitio import NOMBRE

CAPTURAS = [('ciudad', 'Ullathorpe, una de las trece ciudades donde podés vivir'),
            ('jefe', 'Un jefe: hay que ir en grupo y no quedarse quieto'),
            ('dungeon', 'Los dungeons, con criaturas para cada nivel'),
            ('clase', 'La guía de clase, adentro del juego')]


def paisaje(w):
    """Una franja de Ullathorpe a tamaño real, con gente de varias clases caminando."""
    p = D.efectivo('Maps/mapa1.csm')
    rec = os.path.join(w.cliente, 'Recursos')
    f = next((f for f in os.listdir(rec) if f.lower() == 'mapa1.csm'), None)
    m = csmio.leer(os.path.join(rec, f) if f else p)
    m.objetos = csmio.leer(p).objetos
    grh = {int(k): o['grh'] for k, o in w.datos['objetos'].items()}
    libres = {(x, y) for x in range(1, 101) for y in range(1, 101)} - {(b[0], b[1]) for b in m.bloqueos}
    gente = []
    for (x, y), c in zip(GENTE, (3, 2, 1, 10, 9, 4, 7, 17, 6, 8, 18)):
        if (x, y) in libres:
            im = Image.open(os.path.join(w.s.salida, w.dibujo_clase(c)[0]))
            gente.append((x, y, im.convert('RGBA')))
    im = w.g.mapa(m, lambda o: grh.get(o, 0), CAJA, True, gente)
    return w._guardar(im, 'img/portada.webp', quality=80, method=5)


CAJA = (22, 34, 88, 56)
GENTE = [(56, 46), (58, 47), (60, 46), (44, 47), (47, 46), (70, 47), (73, 46), (35, 46), (38, 47), (80, 46), (64, 48)]


def armar(w):
    s = w.s
    paisaje(w)
    d = s.descarga
    if d:
        boton = f'<a class="boton fuego" href="{esc(d["url"])}">Descargar para Windows</a>'
        nota = f'ZIP de {esc(d["peso"])}. Gratis, sin instalar nada. Después se actualiza solo.'
    else:
        boton = '<span class="boton">Descarga: muy pronto</span>'
        nota = 'Para Windows, gratis y sin instalar nada.'
    caps = ''.join(f'<figure><img src="@/img/capturas/{n}.webp" width="800" height="600" loading="lazy" alt="{esc(t)}"><figcaption>{esc(t)}</figcaption></figure>'
                   for n, t in CAPTURAS if os.path.exists(os.path.join(s.salida, 'img', 'capturas', n + '.webp')))
    disc = f' <a class="boton" href="{esc(s.discord)}">Entrar al Discord</a>' if s.discord else ''
    cuerpo = f'''<section class="cielo"><div class="paisaje" role="img" aria-label="La ciudad de Ullathorpe"></div>
<div class="dicho"><h1>Legion AO</h1>
<p>El Argentum de siempre, con la interfaz de siempre, funcionando bien. Subir cuesta, morir duele y tu bando importa.</p>
<div class="botones">{boton}<a class="boton" href="@/wiki/guias/primeros-pasos.html">Cómo empezar</a></div><p><small>{nota}</small></p></div></section>
<section><h2>Así se ve</h2><div class="capturas">{caps}</div></section>
<section><h2 id="clases">Elegí con qué pelear</h2><p>Doce clases de combate y seis que viven de su oficio. Cada una tiene su camino, nivel a nivel.</p>
<div class="tarjetas">{w.tarjetas[True]}</div><p style="margin-top:1rem"><a href="@/wiki/clases/index.html">Ver también las trabajadoras y las razas</a></p></section>
<section><h2 id="bandos">Elegí de qué lado estás</h2><div class="bandos">
<div><h3 class="imperio">Imperio</h3><p>Nix, Ullathorpe, Banderbill y Arghâl. Lo defiende la Sagrada Orden.</p></div>
<div><h3 class="republica">República</h3><p>Illiandor, Suramei y Lindos. La cuida la Milicia Republicana.</p></div>
<div><h3 class="caos">Renegados y Caos</h3><p>Sin ley ni rey. Desde el nivel 40, las Fuerzas del Caos te esperan en Orac.</p></div></div>
<p>En una ciudad enemiga los guardias te corren y nadie te vende nada. <a href="@/wiki/guias/facciones.html">Cómo funcionan las facciones</a></p></section>
<section><h2 id="descargar">Empezar a jugar</h2><ol class="tres">
<li><h3>Bajalo</h3><p>Descomprimí el ZIP en una carpeta y abrí <strong>CoverAO.exe</strong>. Si Windows avisa que no lo conoce: Más información, Ejecutar de todas formas.</p></li>
<li><h3>Creá tu cuenta</h3><p>Adentro del juego, con el botón Nueva cuenta. Después elegí clase, raza y la ciudad donde vas a vivir.</p></li>
<li><h3>Andá al Newbie Dungeon</h3><p>Hay un portal en casi todas las ciudades. <a href="@/wiki/guias/primeros-pasos.html">La guía</a> te lleva del nivel 1 al 12.</p></li></ol>
<div class="botones">{boton}{disc}</div></section>
'''
    s.pagina('index.html', NOMBRE, cuerpo, 'LegionAO: Argentum Online clásico, gratis para Windows. Descarga, guías y wiki.', 'jugar', clase='portada')
