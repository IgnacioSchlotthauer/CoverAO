"""La página del Cofre de la Legión (D-663) y lo que se dice de él en las de sus armas y sus jefes.

Los premios, los porcentajes, los topes y los fragmentos salen de `Dat/Cofres.dat`, que es lo mismo con que sortea el servidor y lo que
muestra la ventana del juego. Acá no se escribe ninguno: dos listas terminarían diciendo cosas distintas de algo que se paga.
"""
import os
import re
import time
from types import SimpleNamespace

import guia_datos as D
from md import esc
from sitio import REPO_DATOS, casilla, ficha, miles, tabla

NOMBRE = 'Cofre de la Legión'
RUTA = 'wiki/cofre-de-la-legion.html'
MESES = ['enero', 'febrero', 'marzo', 'abril', 'mayo', 'junio', 'julio', 'agosto', 'septiembre', 'octubre', 'noviembre', 'diciembre']


def leer():
    """`Dat/Cofres.dat`. Si no suma 100 no hay página: el juego tampoco abre cofres así."""
    d = D.ini(D.efectivo('Dat/Cofres.dat'))

    def t(s, k):
        return d.get(s, {}).get(k.upper(), '').split(';')[0].strip()

    def n(s, k):
        v = D.ival(t(s, k))
        if v <= 0:
            raise SystemExit(f'Cofres.dat: falta {k} en [{s}]')
        return v
    premios = []
    while t(f'PREMIO{len(premios) + 1}', 'Tipo'):
        s = f'PREMIO{len(premios) + 1}'
        premios.append(SimpleNamespace(tipo=t(s, 'Tipo').lower(), por=D.fval(t(s, 'Por')), cuanto=D.ival(t(s, 'Cuanto')), objeto=D.ival(t(s, 'Objeto'))))
    if abs(sum(p.por for p in premios) - 100) > 1e-6:
        raise SystemExit(f'Cofres.dat: los premios suman {sum(p.por for p in premios):g} y no 100')
    lista = lambda s, k: [int(x) for x in re.findall(r'\d+', t(s, k))]
    f = {k: n('FRAGMENTOS', k) for k in ('Arma', 'Legendaria', 'SinColor', 'SinColgante', 'SinSkin', 'CofreDeReliquias', 'PorDia')}
    return SimpleNamespace(
        premios=premios, por={p.tipo: p.por for p in premios}, precio=n('INIT', 'Precio'), por_dia=n('INIT', 'PorDia'), por_mes=n('INIT', 'PorMes'),
        garantia_colgante=n('INIT', 'GarantiaColgante'), garantia_arma=n('INIT', 'GarantiaArma'),
        colgantes=lista('INIT', 'Colgantes'), armas=lista('INIT', 'Armas'), legendarias=lista('INIT', 'Legendarias'), fragmentos=f,
        jefes=dict(tuple(map(int, x.split('-'))) for x in re.findall(r'\d+-\d+', t('FRAGMENTOS', 'Jefes'))),
        nivel_companero=int(_del_codigo(r'const NIVEL_DE_COMPANERO: u8 = (\d+)', 'ao-game', 'src', 'cofre_legion.rs')),
        solo_regalo=_del_codigo(r'cofres_solo_regalo: (true|false)', 'ao-server', 'src', 'config.rs') == 'true')


def _del_codigo(patron, *ruta):
    """Las dos reglas que no están en `Cofres.dat`: si cambian de nombre, que falle acá y no quede una vieja en la wiki."""
    with open(os.path.join(REPO_DATOS, 'server-rs', 'crates', *ruta), encoding='utf-8') as f:
        m = re.search(patron, f.read())
    if not m:
        raise SystemExit(f'La página del Cofre de la Legión no encuentra `{patron}` en {"/".join(ruta)}')
    return m.group(1)


def pct(x):
    return f'{round(x, 2):g}\u00a0%'.replace('.', ',')


# ---------------------------------------------------------------------- en las páginas de los objetos y las criaturas
def enlace(frag='', texto=NOMBRE):
    return f'<a href="@/{RUTA}{"#" + frag if frag else ""}">{esc(texto)}</a>'


def donde(c, i):
    """El renglón de "Dónde se consigue" de un arma del cofre, o de otra cosa que también trae."""
    if i in D.LEGION:
        if i in c.armas:
            sale, cuesta = f'Sale el {pct(c.por["arma"])} de las veces, si elegís su clase.', c.fragmentos['Arma']
        else:
            sale, cuesta = f'El {pct(c.por["legendaria"])} de las veces sale una legendaria de la clase que elegís.', c.fragmentos['Legendaria']
        return f'<li><strong>{enlace()}</strong><br>{sale} También se cambia por {cuesta} {enlace("fragmentos", "fragmentos")}, que se juntan jugando.</li>'
    for p in c.premios:
        if p.tipo == 'objeto' and p.objeto == i:
            return f'<li><strong>{enlace()}</strong><br>{f"Salen {p.cuanto} juntos" if p.cuanto > 1 else "Sale"} el {pct(p.por)} de las veces.</li>'
    return ''


# ---------------------------------------------------------------------- la página
def fila_premio(w, c, p):
    """Las filas de un premio: qué es, cuánto sale y una línea."""
    dibujo = lambda grh, texto: f'<span class="cosa">{casilla(w.icono(grh), "", True) if grh else ""}<span>{esc(texto)}</span></span>'
    f = c.fragmentos
    if p.tipo == 'colgante':
        t = D.ini(D.efectivo('Dat/Tienda.dat'))
        ks = [t[f'PRODUCTO{i}'] for i in c.colgantes]
        # De la descripción de la tienda, la primera frase: lo demás son los ejemplos.
        return [[dibujo(D.ival(k['ICONO']), k['NOMBRE']), (pct(p.por / len(ks)), p.por / len(ks)), esc(re.split(r'(?<=\.) ', k['DESCRIPCION'])[0])] for k in ks]
    if p.tipo == 'arma':
        n, d = '<a href="#armas">El arma de tu clase</a>', 'La de la clase que elegís antes de abrir'
    elif p.tipo == 'legendaria':
        n, d = '<a href="#legendarias">Un arma legendaria</a>', 'De las que usa esa clase. Si son dos, cualquiera de ellas'
    elif p.tipo == 'fragmentos':
        n, d = f'<a href="#fragmentos">{p.cuanto} fragmentos</a>', 'Se juntan y se cambian por un arma'
    elif p.tipo == 'objeto':
        n = w.a_obj(p.objeto, texto=(f'{p.cuanto} × ' if p.cuanto > 1 else '') + D.nombre(p.objeto))
        d = esc(w.datos['objetos'][str(p.objeto)]['efecto'].split(':')[0])
    elif p.tipo == 'color':
        n, d = 'Un color para una skin', f'Para una skin que ya tenés. Si no hay ninguna para teñir, son {f["SinColor"]} fragmentos'
    elif p.tipo == 'oro':
        n, d = f'{miles(p.cuanto)} de oro', ''
    elif p.tipo == 'skin':
        n, d = 'Una skin de arma', f'Una que no tengas, de hasta {p.cuanto} créditos, para esa clase mientras quede alguna. Si ya las tenés todas, son {f["SinSkin"]} fragmentos'
    else:
        raise SystemExit(f'Cofres.dat: la wiki no sabe explicar un premio de Tipo={p.tipo}')
    return [[n, (pct(p.por), p.por), d]]


def golpe(w, i):
    """El golpe, el daño mágico y, si tiene, el potenciador: lo último que dice el objeto antes de "No se cae al morir."."""
    t = [w.dano(i)[0]]
    if D.dano_magico(i):
        t.append(f'+{D.dano_magico(i)} de daño mágico')
    if D.OBJ[i].get('POTENCIADOR'):
        t.append(esc(w.datos['objetos'][str(i)]['efecto'].split('. ')[0].split(', ')[-1]))
    return ', '.join(t).replace(' %', '\u00a0%')


def colgantes_sueltos(c):
    """Mientras se vendan también en la tienda, hasta cuándo."""
    hasta = max((D.ini(D.efectivo('Dat/Tienda.dat'))[f'PRODUCTO{i}'].get('HASTA', '') for i in c.colgantes), default='')
    if not hasta or hasta < time.strftime('%Y-%m-%d'):
        return ''
    a, m, d = map(int, hasta.split('-'))
    return f'<li>Los colgantes también se venden sueltos en la Tienda Legión hasta el {d} de {MESES[m - 1]} de {a}. El que ya tiene uno lo conserva.</li>'


def pagina(w):
    c = w.cofre
    f = c.fragmentos
    pelean = [k for k in D.ORDEN if k not in D.TRABAJADORAS]
    clases = lambda i: [k for k in pelean if D.clase_puede(i, k)]
    nivel = min(D.nivel_min(i) for i in c.armas + c.legendarias)
    premios = [x for p in c.premios for x in fila_premio(w, c, p)]
    armas = [[w.a_clases(clases(i)), w.a_obj(i), golpe(w, i)] for i in sorted(c.armas, key=lambda i: D.CLASES[clases(i)[0]])]
    legendarias = [[w.a_obj(i), w.a_clases(clases(i)), golpe(w, i)] for i in c.legendarias]
    jefes = []
    for n, k in sorted(c.jefes.items(), key=lambda x: (x[1], w.npcs[x[0]]['vida'])):
        ms = sorted(m for m in D.NPC_MAPAS.get(n, ()) if m in w.mapas)
        jefes.append([w.a_npc(n, True), (str(k), k), ', '.join(w.a_mapa(m) for m in ms)])
    reliquias = next(iter(D.RELIQUIAS.values()))
    dias = lambda n: -(-n // f['PorDia'])
    otras = [w.a_obj(p.objeto, False) for p in c.premios if p.tipo == 'objeto']
    cuerpo = f'''<article class="guia"><h1>{NOMBRE}</h1>
<p>Se paga con créditos y trae un premio al azar. Se abre en la Tienda Legión, solapa Cofre: elegís para qué clase son las armas y ahí mismo ves los porcentajes.</p>
<p><strong>También se puede sin pagar.</strong> Las mismas armas se cambian por <a href="#fragmentos">fragmentos</a>, que se juntan jugando.</p>
''' + ficha([('Cuánto sale', f'{miles(c.precio)} créditos'),
             ('Con qué se paga', 'Por ahora, sólo con créditos de regalo. Los comprados con plata no sirven' if c.solo_regalo else 'Créditos'),
             ('Cuántos se abren', f'Hasta {c.por_dia} por día y {c.por_mes} por mes, por cuenta'),
             ('Se devuelve', 'No, ni el cofre ni lo que trajo')]) + f'''
<nav class="indice" aria-label="En esta página"><a href="#premios">Qué puede salir</a><a href="#garantias">Garantías</a><a href="#armas">Las {len(c.armas)} armas de clase</a>
<a href="#legendarias">Las {len(c.legendarias)} legendarias</a><a href="#fragmentos">Fragmentos</a><a href="#comerciar">Qué se comercia</a></nav>
<h2 id="premios">Qué puede salir</h2>
{tabla(['Premio', 'Sale', 'Qué es'], premios)}
<ul><li>Un colgante que ya tenés no vuelve a salir: ese {pct(c.por['colgante'])} se reparte entre los que te faltan. Cuando tenés los {len(c.colgantes)}, da {f['SinColgante']} fragmentos.</li>
<li>Los colgantes, las skins, los colores y los fragmentos quedan en tu cuenta. Lo demás va al personaje que lo abre, y si no hay lugar te espera en la solapa Cofre.</li>
{colgantes_sueltos(c)}</ul>
<h2 id="garantias">Garantías</h2>
<ul><li><strong>Colgante seguro:</strong> si en {c.garantia_colgante - 1} cofres seguidos no te salió ninguno, el siguiente trae uno que te falta.</li>
<li><strong>Arma segura:</strong> si en {c.garantia_arma - 1} seguidos no te salió un arma, el siguiente trae la de la clase que elijas.</li></ul>
<p>Son por cuenta. Cuántos te faltan se ve al lado del botón de abrir.</p>
<h2 id="armas">Las armas de clase</h2>
<p>Una para cada clase que pelea, desde el nivel {nivel}. Salen el {pct(c.por['arma'])} de las veces o cuestan {f['Arma']} fragmentos.</p>
{tabla(['Clase', 'Arma', 'Golpe'], armas)}
<h2 id="legendarias">Las legendarias</h2>
<p>También desde el nivel {nivel}. Salen el {pct(c.por['legendaria'])} de las veces o cuestan {f['Legendaria']} fragmentos.</p>
{tabla(['Arma', 'Clases', 'Golpe'], legendarias)}
<h2 id="fragmentos">Fragmentos: las mismas armas, jugando</h2>
<p>Con {f['Arma']} te llevás el arma de clase que quieras y con {f['Legendaria']}, la legendaria que quieras. Se cambian en la solapa Cofre. Son un número de tu cuenta: no se caen, no ocupan lugar y no se pasan a otro.</p>
<ul><li><strong>Los jefes de la tabla:</strong> a cada uno de los que pelean y cobran su oro. El que cobra por estar en el grupo, sin pegarle casi, los recibe desde el nivel {c.nivel_companero}. Hasta {f['PorDia']} por día por cuenta, entre todos. <a href="@/wiki/guias/jefes.html">Cómo se pelean</a>.</li>
<li><strong>Un {w.a_obj(reliquias, False)}</strong> da {f['CofreDeReliquias']} al que lo encuentra cazando. Uno comprado a otro no da.</li>
<li>Sólo con los {f['PorDia']} de cada día, un arma de clase lleva {dias(f['Arma'])} días y una legendaria, {dias(f['Legendaria'])}.</li></ul>
{tabla(['Jefe', 'Da', 'Dónde'], jefes)}
<h2 id="comerciar">Qué se puede comerciar</h2>
<p>Por oro, con otro jugador en el juego. Por plata, en el Mercado de la web.</p>
{tabla(['', 'Por oro', 'Por plata'], [
        [f'Las {len(c.armas) + len(c.legendarias)} armas', 'sí', 'no'],
        [' y '.join(otras), 'sí', 'sí'],
        ['Colgantes, skins, colores y fragmentos', 'no, son de tu cuenta', 'no']])}
<ul><li>Las armas no se caen al morir ni te las pueden robar.</li><li>Un personaje que tenga una, encima o en la bóveda, no se puede vender en la web.</li>
<li>Las cuentas del staff no abren cofres ni juntan fragmentos.</li></ul>
</article>'''
    n = len(c.armas) + len(c.legendarias)
    w.s.pagina(RUTA, NOMBRE, cuerpo, f'{NOMBRE}: qué puede salir, con los porcentajes, sus {n} armas y cómo conseguirlas jugando.', 'wiki', (('Wiki', 'wiki/index.html'),))
    w.s.indexar(NOMBRE, 'Wiki', RUTA)
    w.s.indexar('Fragmentos', NOMBRE, RUTA + '#fragmentos')
