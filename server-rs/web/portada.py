"""La página de entrada de la web: un personaje que camina por el juego y te lo va mostrando.

Las secciones son texto común, en orden, y se leen igual sin JavaScript; `mundo.py` arma los mapas
por los que se camina y `estatico/mundo.js` los dibuja detrás.
"""
import json
import os
import shutil

import csmio
import guia_datos as D
import mundo
from md import esc
from PIL import Image
from sitio import NOMBRE, REPO_DATOS, miles

CAPTURAS = [('ciudad', 'Ullathorpe, una de las trece ciudades donde podés vivir'),
            ('jefe', 'Un jefe: hay que ir en grupo y no quedarse quieto'),
            ('dungeon', 'Los dungeons, con criaturas para cada nivel'),
            ('clase', 'La guía de clase, adentro del juego')]
BANDOS = [('imperio', 'Imperio', 'Nix, Ullathorpe, Banderbill y Arghâl. Lo defiende la Sagrada Orden.', 'La Sagrada Orden te da la bienvenida.'),
          ('republica', 'República', 'Illiandor, Suramei y Lindos. La cuida la Milicia Republicana.', 'La Milicia Republicana cuenta con vos.'),
          ('neutral', 'Renegado', 'Sin ley ni rey. Tu casa es Rinkel, ciudad neutral.', 'Sos renegado: no le debés nada a nadie.'),
          ('caos', 'Caos', 'Para renegados desde el nivel 40. Las Fuerzas del Caos esperan en Orac.', 'Las Fuerzas del Caos te estaban esperando.')]
ENTRAR = {
    'hola': '¡Bienvenido a Legion AO! Bajá con la ruedita o caminá con W y S.',
    'ullathorpe': 'Entraste a Ullathorpe.',
    'newbie': 'Entraste al Newbie Dungeon. Acá las criaturas pegan poco: hacé clic en una.',
    'salon': 'Entraste al Salón Principal. Draco te está mirando.',
    'rinkel': 'Entraste a Rinkel, la ciudad del desierto. Es neutral: entra cualquiera.',
    'puerto': 'Llegaste al puerto de Rinkel. Acá se sube a la barca.',
}


def paisaje(w, nombre, caja, gente=()):
    """Un pedazo de Ullathorpe a tamaño real, con personajes de varias clases."""
    p = D.efectivo('Maps/mapa1.csm')
    rec = os.path.join(w.cliente, 'Recursos')
    f = next((f for f in os.listdir(rec) if f.lower() == 'mapa1.csm'), None)
    m = csmio.leer(os.path.join(rec, f) if f else p)
    m.objetos = csmio.leer(p).objetos
    grh = {int(k): o['grh'] for k, o in w.datos['objetos'].items()}
    figuras = [(x, y, Image.open(os.path.join(w.s.salida, w.dibujo_clase(c)[0])).convert('RGBA')) for x, y, c in gente]
    return w._guardar(w.g.mapa(m, lambda o: grh.get(o, 0), caja, True, figuras), f'img/{nombre}.webp', quality=80, method=5)


GENTE = [(56, 46, 3), (58, 47, 2), (60, 46, 1), (44, 47, 10), (47, 46, 9), (70, 47, 4), (73, 46, 7), (35, 46, 17), (38, 47, 6), (80, 46, 8), (64, 48, 18)]


def armar(w, lema):
    s = w.s
    paisaje(w, 'portada', (22, 34, 88, 56), GENTE)      # sin JavaScript, y mientras carga
    paisaje(w, 'camino', (22, 43, 88, 47))              # la franja de arriba de las demás páginas
    clases = [c for c in D.ORDEN if c not in D.TRABAJADORAS]
    datos = mundo.Mundo(w).armar({c: w.partes_clase[c] for c in clases})
    os.makedirs(os.path.join(s.salida, 'musica'), exist_ok=True)
    datos.update(raiz='./', entrar=ENTRAR, musica={})
    for z in mundo.ZONAS:
        shutil.copy(os.path.join(REPO_DATOS, 'cliente-editado', 'Musica', z['musica'] + '.ogg'), os.path.join(s.salida, 'musica'))
        datos['musica'][z['id']] = f'musica/{z["musica"]}.ogg'

    d = s.descarga
    if d:
        boton = f'<a class="boton fuego" href="{esc(d["url"])}">Descargar para Windows</a>'
        nota = f'ZIP de {esc(d["peso"])}. Gratis, sin instalar nada. Después se actualiza solo.'
    else:
        boton = '<span class="boton apagado">Descarga: muy pronto</span>'
        nota = 'Va a ser para Windows, gratis y sin instalar nada.'
    disc = f'<a class="boton" href="{esc(s.discord)}">Entrar al Discord</a>' if s.discord else ''

    def cara(c):
        return (f'<label class="elige"><input type="radio" name="clase" value="{c}" data-n="{D.CLASES[c]}"{" checked" if c == 3 else ""}>'
                f'<span class="casilla"><img src="@/{w.dibujo_clase(c)[0]}" alt=""></span><span>{D.CLASES[c]}</span></label>')
    dichos = ''.join(f'<p data-clase="{c}"{"" if c == 3 else " hidden"}><strong>{D.CLASES[c]}.</strong> {esc(lema[c])} '
                     f'<a href="@/{w.url_clase[c]}">Su camino, nivel a nivel</a></p>' for c in clases)
    bandos = ''.join(f'<label class="elige ancho {b}"><input type="radio" name="bando" value="{b}" data-d="{esc(dd)}"{" checked" if b == "neutral" else ""}>'
                     f'<span><strong>{n}</strong> {esc(t)}</span></label>' for b, n, t, dd in BANDOS)
    jefes = sorted((n for n, k in w.npcs.items() if k.get('jefe')), key=lambda n: w.npcs[n]['vida'])
    distintos = list({(w.npcs[n]['cuerpo'], w.npcs[n]['nombre'].split()[-1]): n for n in {w.npcs[n]['nombre']: n for n in jefes}.values()}.values())
    muestra = [distintos[round(i * (len(distintos) - 1) / 5)] for i in range(6)]
    lista = ''.join(f'<li><a class="cosa" href="@/{w.url_npc[n]}"><span class="casilla"><img src="@/{w.dibujo_npc(n)}" alt="" loading="lazy"></span><span>{esc(w.npcs[n]["nombre"])}'
                    f'<small>{miles(w.npcs[n]["vida"])} de vida</small></span></a></li>' for n in muestra)
    ramas = [('Objetos', 'objetos/index.html', len(w.objetos)), ('Criaturas', 'criaturas/index.html', len(w.npcs)), ('Hechizos', 'hechizos/index.html', len(w.url_hz)),
             ('Mapas', 'mapas/index.html', len(w.mapas)), ('Clases', 'clases/index.html', len(D.CLASES)), ('Profesiones', 'profesiones.html', '')]
    wiki = ''.join(f'<a class="boton" href="@/wiki/{u}">{t}{f" <small>{miles(n)}</small>" if n else ""}</a>' for t, u, n in ramas)
    caps = ''.join(f'<a href="@/img/capturas/{n}.webp"><img src="@/img/capturas/{n}.webp" width="800" height="600" loading="lazy" alt="{esc(t)}"></a>'
                   for n, t in CAPTURAS if os.path.exists(os.path.join(s.salida, 'img', 'capturas', n + '.webp')))
    paradas = [('inicio', 'Entrada'), ('clases', 'Tu clase'), ('bandos', 'Tu bando'), ('empezar', 'Primeros pasos'), ('jefes', 'Jefes'), ('wiki', 'Wiki'), ('jugar', 'Jugar')]
    cuerpo = f'''<canvas id="mundo" aria-hidden="true"></canvas><canvas id="letras" aria-hidden="true"></canvas>
<div class="alba" aria-hidden="true"></div>
<nav class="recorrido" aria-label="Recorrido">{''.join(f'<a href="#{i}"><span>{t}</span></a>' for i, t in paradas)}</nav>
<div id="consola" aria-hidden="true"></div>
<button id="sonido" type="button" aria-pressed="false">Música</button>

<section id="inicio" class="cartel" data-parada="inicio" data-lado="izq"><h1>Legion AO</h1>
<p>El Argentum de siempre, con la interfaz de siempre, funcionando bien. Subir cuesta, morir duele y tu bando importa.</p>
<div class="botones">{boton}<a class="boton" href="#clases">Recorrer el mundo</a></div><p><small>{nota}</small></p></section>

<section id="clases" class="marco" data-parada="clases" data-lado="der"><h2>¿Con quién caminás?</h2>
<p>Doce clases de combate y seis que viven de su oficio. Elegí una y seguí con ella.</p>
<fieldset class="caras"><legend class="oculto">Clase</legend>{''.join(cara(c) for c in clases)}</fieldset>
<div class="dicho" aria-live="polite">{dichos}</div>
<form class="nombre"><label for="tu-nombre">Tu nombre</label><input id="tu-nombre" type="text" maxlength="15" autocomplete="off" spellcheck="false" placeholder="Vos"></form>
<p><a href="@/wiki/clases/index.html">Ver también las trabajadoras y las razas</a></p></section>

<section id="bandos" class="marco" data-parada="bandos" data-lado="izq"><h2>¿De qué lado estás?</h2>
<p>Tu bando pinta tu nombre y decide en qué ciudades sos bienvenido. En una enemiga los guardias te corren y nadie te vende nada.</p>
<fieldset class="lados"><legend class="oculto">Bando</legend>{bandos}</fieldset>
<p><a href="@/wiki/guias/facciones.html">Cómo funcionan las facciones</a></p></section>

<section id="empezar" class="marco" data-parada="empezar" data-lado="der"><h2>Todos empiezan acá</h2>
<p>El Newbie Dungeon es para los niveles 1 a 12. Se entra por un portal que hay en casi todas las ciudades.</p>
<ol><li><strong>Comprá algo para pegar</strong> en la ciudad donde aparecés.</li><li><strong>Cruzá el portal</strong> y empezá por lo más chico.</li>
<li><strong>Volvé a vender</strong> lo que juntaste y equipate mejor.</li></ol>
<div class="botones viva-solo"><button class="boton fuego" type="button" data-pegar>Pegarle a una criatura</button></div>
<p data-logro hidden>Así se sube de nivel: de a una. En el juego, además, sueltan oro y objetos.</p>
<p><a href="@/wiki/guias/primeros-pasos.html">La guía de primeros pasos</a></p></section>

<section id="jefes" class="marco" data-parada="jefes" data-lado="izq" data-alto=".8"><h2>No vengas solo</h2>
<p>Hay {len(jefes)} jefes. Llaman ayuda, marcan el piso antes de pegar y sueltan lo que no se vende. Casi todos piden un grupo, con alguien que cure.</p>
<ul class="retratos">{lista}</ul>
<p><a href="@/wiki/guias/jefes.html">Cómo se pelea cada uno</a></p></section>

<section id="wiki" class="marco" data-parada="wiki" data-lado="der"><h2>Todo está escrito</h2>
<p>Qué suelta cada criatura, dónde se compra cada objeto y qué hay en cada mapa. Sale de los datos del servidor, así que siempre está al día.</p>
<div class="ramas">{wiki}</div>
<p><a href="@/novedades.html">Qué cambió en el juego</a></p></section>

<section id="jugar" class="marco" data-parada="jugar" data-lado="izq"><h2>Salir a jugar</h2>
<ol><li><strong>Bajalo.</strong> Descomprimí el ZIP en una carpeta y abrí LegionAO.exe. Si Windows avisa que no lo conoce: Más información, Ejecutar de todas formas.</li>
<li><strong>Creá tu cuenta.</strong> Cuando termina de actualizarse, tocá Crear cuenta, arriba a la derecha.</li>
<li><strong>Creá tu personaje.</strong> Elegí clase, raza y la ciudad donde vas a vivir.</li></ol>
<div class="botones">{boton}{disc}</div><p><small>{nota}</small></p>
<div class="fotos">{caps}</div></section>
<script type="application/json" id="mundo-datos">{json.dumps(datos, ensure_ascii=False, separators=(',', ':')).replace('</', '<\\/')}</script>
<script src="@/mundo.js" defer></script>
'''
    s.pagina('index.html', NOMBRE, cuerpo, 'LegionAO: Argentum Online clásico, gratis para Windows. Descarga, guías y wiki.', 'jugar', clase='portada')
