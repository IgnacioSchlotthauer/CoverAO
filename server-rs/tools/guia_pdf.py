#!/usr/bin/env python3
"""Guía de progresión por clase en PDF, para el dueño del juego.

    python3 server-rs/tools/guia_pdf.py [--salida RUTA.pdf] [--sin-imagenes] [--puerto N]

Escribe `docs-migracion/GUIA-PROGRESION.pdf`: portada, índice, cómo leer la guía, un capítulo por
clase (vida y maná, equipo nivel a nivel con íconos y dónde se consigue cada cosa, hechizos,
armaduras de facción, accesorios, familiar), los familiares, el anexo de comerciantes por ciudad
y "Problemas encontrados" (objetos de la progresión que no se consiguen, huecos de más de 6
niveles entre 1 y 40, etc.).

Todo sale de los datos (`guia_datos.py`: `Servidor/` con `datos-editados/` encima): si cambian
`obj.dat`, `NPCs.dat`, las recetas o los hechizos, se vuelve a correr y la guía se actualiza.

Imágenes: arranca un rato el editor de datos (`server-rs/target/release/ao-dateditor`, se arma
con `cd server-rs && cargo build --release -p ao-dateditor`) y le pide los íconos (`/api/grh`) y
el cuerpo equipado mirando al sur (`/api/equipado?tipo=ropaje`). El editor no escribe nada: se le
da una carpeta de salida temporal. Sin el editor (o con `--sin-imagenes`) la guía sale sin
imágenes.

Necesita `reportlab` (no es dependencia del repo: instalalo en un entorno aparte, por ejemplo
`python3 -m venv /tmp/pdfenv && /tmp/pdfenv/bin/pip install reportlab`).
"""
import argparse
import atexit
import hashlib
import os
import re
import shutil
import subprocess
import sys
import tempfile
import time
import urllib.request
from datetime import date

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import guia_datos as D  # noqa: E402

from reportlab.lib import colors  # noqa: E402
from reportlab.lib.enums import TA_CENTER  # noqa: E402
from reportlab.lib.pagesizes import A4  # noqa: E402
from reportlab.lib.styles import ParagraphStyle  # noqa: E402
from reportlab.lib.units import cm  # noqa: E402
from reportlab.pdfbase import pdfmetrics  # noqa: E402
from reportlab.pdfbase.ttfonts import TTFont  # noqa: E402
from reportlab.platypus import (BaseDocTemplate, CondPageBreak, Frame, Image, KeepTogether,  # noqa: E402
                                NextPageTemplate, PageBreak, PageTemplate, Paragraph, Spacer, Table,
                                TableStyle)
from reportlab.platypus.tableofcontents import TableOfContents  # noqa: E402

REPO = D.REPO
JUEGO = re.search(r'(?mi)^NombreJuego=(.+?)\s*$', open(os.path.join(REPO, 'datos-editados', 'Server.ini'),
                  encoding='cp1252').read()).group(1)
SALIDA = os.path.join(REPO, 'docs-migracion', 'GUIA-PROGRESION.pdf')

# ------------------------------------------------------------------ fuentes y colores
FUENTE_TITULO = os.path.join(REPO, 'server-rs', 'crates', 'ao-client', 'assets', 'clasica', 'logo',
                             'AlmendraSC-Regular.ttf')
F_TIT, F_TXT, F_NEG = 'Helvetica-Bold', 'Helvetica', 'Helvetica-Bold'
try:
    pdfmetrics.registerFont(TTFont('Almendra', FUENTE_TITULO))
    F_TIT = 'Almendra'
except Exception:  # noqa: BLE001
    pass
for base in ('/usr/share/fonts/truetype/dejavu/', '/usr/share/fonts/dejavu/', '/Library/Fonts/',
             'C:/Windows/Fonts/'):
    try:
        pdfmetrics.registerFont(TTFont('Texto', base + 'DejaVuSans.ttf'))
        pdfmetrics.registerFont(TTFont('TextoN', base + 'DejaVuSans-Bold.ttf'))
        pdfmetrics.registerFontFamily('Texto', normal='Texto', bold='TextoN', italic='Texto', boldItalic='TextoN')
        F_TXT, F_NEG = 'Texto', 'TextoN'
        break
    except Exception:  # noqa: BLE001
        continue

PERGAMINO = colors.HexColor('#f7f0dd')
PERG_OSC = colors.HexColor('#ece0c0')
ORO = colors.HexColor('#9a7420')
ORO_CLARO = colors.HexColor('#d9c48c')
MARRON = colors.HexColor('#3a2810')
TINTA = colors.HexColor('#24190b')
ROJO = colors.HexColor('#8b1e14')
TIER_COLOR = {'Criaturas': '#7a4a10', 'Tienda': '#3d6b35', 'Fabricado': '#6b5a2d', 'Sacro I': '#2f5d8a', 'Sacro II': '#4a3f99',
              'Sacro III': '#7a2f86', 'Sacro IV': '#9a1f2a', 'Facción': '#8a5a10', 'Misión': '#2f7a7a',
              'Sin fuente': '#b00000'}

ST = {
    'cuerpo': ParagraphStyle('cuerpo', fontName=F_TXT, fontSize=8.6, leading=11.4, textColor=TINTA,
                             spaceAfter=4),
    'chico': ParagraphStyle('chico', fontName=F_TXT, fontSize=7, leading=8.6, textColor=TINTA),
    'celda': ParagraphStyle('celda', fontName=F_TXT, fontSize=7.1, leading=8.7, textColor=TINTA),
    'celdac': ParagraphStyle('celdac', fontName=F_TXT, fontSize=7.1, leading=8.7, textColor=TINTA,
                             alignment=TA_CENTER),
    'cab': ParagraphStyle('cab', fontName=F_NEG, fontSize=7.2, leading=8.8, textColor=colors.white),
    'h1': ParagraphStyle('h1', fontName=F_TIT, fontSize=25, leading=30, textColor=MARRON, spaceAfter=6),
    'h2': ParagraphStyle('h2', fontName=F_TIT, fontSize=14.5, leading=18, textColor=ORO, spaceBefore=8,
                         spaceAfter=4),
    'h3': ParagraphStyle('h3', fontName=F_NEG, fontSize=9.5, leading=12, textColor=MARRON, spaceBefore=6,
                         spaceAfter=3),
    'lista': ParagraphStyle('lista', fontName=F_TXT, fontSize=8.6, leading=11.4, textColor=TINTA,
                            leftIndent=12, bulletIndent=2, spaceAfter=2),
    'toc1': ParagraphStyle('toc1', fontName=F_TIT, fontSize=10.5, leading=12.6, textColor=MARRON),
    'toc2': ParagraphStyle('toc2', fontName=F_TXT, fontSize=7.6, leading=9.2, leftIndent=16, textColor=TINTA),
}


def esc(s):
    return str(s).replace('&', '&amp;').replace('<', '&lt;').replace('>', '&gt;')


def fmt(n):
    return f'{n:,}'.replace(',', '.')


def P(t, st='celda'):
    return Paragraph(t, ST[st])


# ------------------------------------------------------------------ imágenes (ao-dateditor)
class Graficos:
    def __init__(self, puerto, activo=True):
        self.dir = tempfile.mkdtemp(prefix='guia-graficos-')
        atexit.register(shutil.rmtree, self.dir, True)
        self.base = None
        self.proc = None
        if not activo:
            return
        # El que se compiló último: uno viejo puede no entender los gráficos nuevos.
        hay = [p for cand in ('release', 'debug') for nom in ('ao-dateditor', 'ao-dateditor.exe')
               if os.path.exists(p := os.path.join(REPO, 'server-rs', 'target', cand, nom))]
        exe = max(hay, key=os.path.getmtime, default=None)
        if not exe:
            print('Aviso: no está el editor de datos (cd server-rs && cargo build --release -p '
                  'ao-dateditor); la guía sale sin imágenes.', file=sys.stderr)
            return
        # Primero con los gráficos agregados en cliente-editado/; si el editor no los entiende,
        # sin ellos (sólo los de Cliente/).
        for intento, sal_cli in enumerate((None, os.path.join(self.dir, 'cliente-vacio'))):
            if self._arrancar(exe, puerto + intento, sal_cli):
                if sal_cli:
                    print('Aviso: el editor no pudo leer cliente-editado/ (gráficos nuevos); la guía usa '
                          'sólo los gráficos de Cliente/.', file=sys.stderr)
                return
            self.cerrar()
        print('Aviso: el editor de datos no muestra los gráficos; la guía sale sin imágenes.', file=sys.stderr)

    def _arrancar(self, exe, puerto, sal_cli):
        sal = tempfile.mkdtemp(prefix='salida-editor-', dir=self.dir)
        args = [exe, '--no-abrir', '--puerto', str(puerto), '--salida', sal,
                '--servidor', os.path.join(REPO, 'Servidor'), '--cliente', os.path.join(REPO, 'Cliente')]
        if sal_cli:
            os.makedirs(sal_cli, exist_ok=True)
            args += ['--salida-cliente', sal_cli]
        self.proc = subprocess.Popen(args, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL, cwd=REPO)
        atexit.register(self.cerrar)
        base = f'http://127.0.0.1:{puerto}'
        prueba = next((D.g(i, 'GRHINDEX') for i in sorted(D.OBJ) if D.g(i, 'GRHINDEX') > 0), 1)
        for _ in range(100):  # hasta 20 s: arranca y después carga los gráficos del cliente
            if self.proc.poll() is not None:
                return False
            try:
                urllib.request.urlopen(f'{base}/api/grh?n={prueba}', timeout=5).read()
                self.base = base
                return True
            except Exception:  # noqa: BLE001
                time.sleep(0.2)
        return False

    def cerrar(self):
        if self.proc and self.proc.poll() is None:
            self.proc.terminate()
            try:
                self.proc.wait(5)
            except Exception:  # noqa: BLE001
                self.proc.kill()

    def _bajar(self, ruta):
        if not self.base:
            return None
        f = os.path.join(self.dir, hashlib.md5(ruta.encode()).hexdigest() + '.png')
        if os.path.exists(f):
            return f if os.path.getsize(f) > 0 else None
        try:
            data = urllib.request.urlopen(self.base + ruta, timeout=10).read()
        except Exception:  # noqa: BLE001
            data = b''
        open(f, 'wb').write(data)
        return f if data else None

    def icono(self, i):
        grh = D.g(i, 'GRHINDEX')
        return self._bajar(f'/api/grh?n={grh}') if grh > 0 else None

    def cuerpo(self, i):
        n = D.g(i, 'NUMROPAJE')
        return self._bajar(f'/api/equipado?tipo=ropaje&n={n}') if n > 0 else None


GR = None


def img(path, alto):
    if not path:
        return ''
    try:
        from reportlab.lib.utils import ImageReader
        w, h = ImageReader(path).getSize()
    except Exception:  # noqa: BLE001
        return ''
    if w == 0 or h == 0:
        return ''
    esc_ = alto / h
    if w * esc_ > alto * 1.4:
        esc_ = alto * 1.4 / w
    return Image(path, width=w * esc_, height=h * esc_, mask='auto')


def icono(i, alto=0.62 * cm):
    return img(GR.icono(i), alto) if GR else ''


def vista_cuerpo(i, alto=1.15 * cm):
    return img(GR.cuerpo(i), alto) if GR and D.es_ropa(i) else ''


# ------------------------------------------------------------------ textos de objetos
ABREV = {1: 'Clé', 2: 'Mag', 3: 'Gue', 4: 'Ase', 5: 'Lad', 6: 'Bar', 7: 'Dru', 8: 'Gla', 9: 'Pal', 10: 'Caz',
         11: 'Pes', 12: 'Her', 13: 'Leñ', 14: 'Min', 15: 'Car', 16: 'Sas', 17: 'Mer', 18: 'Nig'}
# Compartidos con la guía del cliente (`guia_datos.guia_json`).
version_bajos = D.version_bajos
nombre_vendedor = D.nombre_vendedor


def texto_clases(i):
    ok = D.clases_permitidas(i)
    if len(ok) == 18:
        return 'todas las clases'
    if len(ok) >= 12:
        no = [ABREV[c] for c in range(1, 19) if c not in ok]
        return 'todas menos ' + ', '.join(no)
    return ', '.join(ABREV[c] for c in ok)


def stats(i):
    s = []
    r = D.ranura(i)
    if r in ('Arma', 'Nudillos', 'Flechas'):
        s.append(f"golpe <b>{D.g(i, 'MINHIT')}–{D.g(i, 'MAXHIT')}</b>")
        if D.dano_magico(i):
            s.append(f'daño mágico <b>+{D.dano_magico(i)}</b>')
        if D.g(i, 'DOSMANOS'):
            s.append('dos manos')
    elif r in ('Cuerpo', 'Cabeza', 'Escudo'):
        s.append(f"defensa <b>{D.g(i, 'MINDEF')}–{D.g(i, 'MAXDEF')}</b>")
    if D.g(i, 'RESISTENCIAMAGICA'):
        s.append(f"RM <b>+{D.g(i, 'RESISTENCIAMAGICA')}</b>")
    s.append(f"nivel <b>{D.nivel_min(i)}</b>" if D.nivel_min(i) else 'sin nivel')
    return ' · '.join(s)


def req_texto(i):
    t = texto_clases(i)
    if D.ranura(i) == 'Cuerpo':
        if D.es_bajos(i):
            t += ' · sólo Enano y Gnomo'
        else:
            vb = version_bajos(i)
            t += ' · altos' + (' (hay versión Bajos)' if vb else ' (sin versión Bajos)')
    return t


def ciudades_txt(ciudades):
    prin = [c for c in ciudades if c in D.CIUDADES_PRINCIPALES]
    otras = [c for c in ciudades if c not in D.CIUDADES_PRINCIPALES]
    if len(prin) == len(D.CIUDADES_PRINCIPALES):
        s = 'todas las ciudades'
    else:
        s = ', '.join(prin) if prin else ''
    if otras:
        s += (' · ' if s else '') + '<font size="6">también ' + ', '.join(otras) + '</font>'
    return s


def donde(i, corto=False):
    """Fuentes de un objeto en una celda."""
    fs = D.fuentes(i)
    if not fs and i in D.RELIQUIAS:
        return 'Cofre de Reliquias'
    if not fs and i in D.LEGION:
        return 'Cofre de la Legión o fragmentos'
    if not fs and i in D.TIRAN:
        return f'<b>Criaturas</b>: {esc(D.tiran_txt(i))}'
    if not fs:
        return f'<font color="#b00000"><b>No se consigue</b> (no se vende, no se fabrica, no lo da una facción ni una misión)</font>'
    partes = []
    vend, cs = set(), set()
    for f in fs:
        if f['tipo'] == 'tienda':
            vend.add(nombre_vendedor(f['npc']))
            cs.update(f['ciudades'])
    if vend:
        partes.append(f'<b>{esc(" / ".join(sorted(vend)))}</b>: {ciudades_txt(sorted(cs))}')
    for f in fs:
        if f['tipo'] == 'oficio':
            mats = ' + '.join(f'{fmt(n)} {m}' for n, m in f['mats']) or 'sin materiales'
            partes.append(f"<b>{f['taller']}</b> (skill {f['skill']}): {mats}")
        elif f['tipo'] == 'faccion':
            rango = f"rango {f['rango']}" if f['rango'] > 1 else 'enlistado'
            partes.append(f"<b>{esc(D.nombre_npc(f['npc']))}</b> ({', '.join(f['ciudades'])}; {f['ejercito']}, {rango})")
        elif f['tipo'] == 'mision':
            partes.append(f"<b>Misión</b> «{esc(f['nombre'])}»")
    return '<br/>'.join(partes)


def precio(i):
    if D.en_tienda(i) or any(f['tipo'] == 'faccion' for f in D.fuentes(i)):
        return f"${fmt(D.g(i, 'VALOR'))}"
    return '—'


def tier_tag(i):
    t = D.tramo(i)
    return f'<font color="{TIER_COLOR.get(t, "#000")}"><b>{t}</b></font>'


# ------------------------------------------------------------------ tablas
def tabla(filas, anchos, cab=True, zebra=True, extra=None):
    t = Table(filas, colWidths=anchos, repeatRows=1 if cab else 0)
    est = [('VALIGN', (0, 0), (-1, -1), 'MIDDLE'),
           ('GRID', (0, 0), (-1, -1), 0.35, ORO_CLARO),
           ('BOX', (0, 0), (-1, -1), 0.8, ORO),
           ('LEFTPADDING', (0, 0), (-1, -1), 3), ('RIGHTPADDING', (0, 0), (-1, -1), 3),
           ('TOPPADDING', (0, 0), (-1, -1), 2), ('BOTTOMPADDING', (0, 0), (-1, -1), 2),
           ('BACKGROUND', (0, 1), (-1, -1), colors.HexColor('#fbf7ea'))]
    if cab:
        est += [('BACKGROUND', (0, 0), (-1, 0), MARRON), ('LINEBELOW', (0, 0), (-1, 0), 1, ORO)]
    if zebra:
        for r in range(1 if cab else 0, len(filas)):
            if r % 2 == 0:
                est.append(('BACKGROUND', (0, r), (-1, r), PERG_OSC))
    if extra:
        est += extra
    t.setStyle(TableStyle(est))
    return t


def cabs(*xs):
    return [P(x, 'cab') for x in xs]


# ------------------------------------------------------------------ documento
class Doc(BaseDocTemplate):
    def __init__(self, path):
        super().__init__(path, pagesize=A4, leftMargin=1.5 * cm, rightMargin=1.5 * cm, topMargin=1.7 * cm,
                         bottomMargin=1.6 * cm, title='Guía de progresión por clase',
                         author=JUEGO, subject='Equipo, hechizos y familiares de cada clase, nivel a nivel')
        fr = Frame(self.leftMargin, self.bottomMargin, self.width, self.height, id='f')
        self.addPageTemplates([PageTemplate('portada', [fr], onPage=self.fondo_portada),
                               PageTemplate('normal', [fr], onPage=self.fondo, onPageEnd=self.cabecera)])
        self.capitulo = ''

    def afterFlowable(self, f):
        if isinstance(f, Paragraph):
            st = f.style.name
            if st in ('h1', 'h2'):
                txt = f.getPlainText()
                if st == 'h1':
                    self.capitulo = txt
                key = 'k%d' % id(f)
                self.canv.bookmarkPage(key)
                self.canv.addOutlineEntry(txt, key, level=0 if st == 'h1' else 1, closed=st == 'h1')
                if (st == 'h1' or getattr(f, '_toc', False)) and txt != 'Índice':
                    self.notify('TOCEntry', (0 if st == 'h1' else 1, txt, self.page, key))

    def marco(self, c):
        w, h = A4
        c.setFillColor(PERGAMINO)
        c.rect(0, 0, w, h, stroke=0, fill=1)
        c.setStrokeColor(ORO)
        c.setLineWidth(1.6)
        c.rect(0.7 * cm, 0.7 * cm, w - 1.4 * cm, h - 1.4 * cm)
        c.setLineWidth(0.5)
        c.rect(0.85 * cm, 0.85 * cm, w - 1.7 * cm, h - 1.7 * cm)
        for x, y in ((0.7, 0.7), (0.7, h / cm - 0.7), (w / cm - 0.7, 0.7), (w / cm - 0.7, h / cm - 0.7)):
            c.setFillColor(ORO)
            c.circle(x * cm, y * cm, 0.13 * cm, stroke=0, fill=1)

    def beforeDocument(self):
        self.capitulo = ''

    def fondo(self, c, doc):
        c.saveState()
        self.marco(c)
        c.restoreState()

    def cabecera(self, c, doc):
        c.saveState()
        w, h = A4
        c.setFont(F_TIT, 9)
        c.setFillColor(ORO)
        c.drawString(1.5 * cm, h - 1.25 * cm, 'Guía de progresión por clase')
        c.drawRightString(w - 1.5 * cm, h - 1.25 * cm, self.capitulo)
        c.setFont(F_TXT, 8)
        c.setFillColor(MARRON)
        c.drawCentredString(w / 2, 1.05 * cm, f'— {doc.page} —')
        c.restoreState()

    def fondo_portada(self, c, doc):
        c.saveState()
        self.marco(c)
        c.restoreState()


def h1(t):
    return Paragraph(esc(t), ST['h1'])


def h2(t, toc=True):
    p = Paragraph(esc(t), ST['h2'])
    p._toc = toc
    return p


def portada():
    w, h = A4
    out = [Spacer(1, 5 * cm),
           Paragraph(JUEGO, ParagraphStyle('p0', fontName=F_TIT, fontSize=22, leading=26,
                                           alignment=TA_CENTER, textColor=ORO)),
           Spacer(1, 0.4 * cm),
           Paragraph('Guía de progresión<br/>por clase', ParagraphStyle('p1', fontName=F_TIT, fontSize=40,
                                                                      leading=46, alignment=TA_CENTER,
                                                                      textColor=MARRON)),
           Spacer(1, 0.8 * cm),
           Paragraph('Cómo se equipa y progresa cada clase del nivel 1 al 50: armaduras, cascos, escudos, '
                     'armas, accesorios y hechizos; dónde se compra o se fabrica cada cosa, cuánto sale, '
                     'y qué le falta al juego.',
                     ParagraphStyle('p2', fontName=F_TXT, fontSize=11, leading=15, alignment=TA_CENTER,
                                    textColor=TINTA)),
           Spacer(1, 1.2 * cm)]
    # Una fila de cuerpos de ejemplo (lo máximo de algunas clases a nivel 50).
    fila = []
    for c in (3, 2, 4, 9, 7, 10):
        ev = D.progresion(c).get('Cuerpo', [])
        if ev:
            x = vista_cuerpo(ev[-1][1], alto=2.4 * cm)
            if x:
                fila.append(x)
    if fila:
        t = Table([fila], colWidths=[2.4 * cm] * len(fila))
        t.setStyle(TableStyle([('ALIGN', (0, 0), (-1, -1), 'CENTER')]))
        out.append(t)
    out += [Spacer(1, 2.5 * cm),
            Paragraph(f'Generada el {date.today().strftime("%d/%m/%Y")} desde los datos del servidor '
                      '(<i>datos-editados/</i> sobre <i>Servidor/</i>) con <i>server-rs/tools/guia_pdf.py</i>.',
                      ParagraphStyle('p3', fontName=F_TXT, fontSize=8, leading=11, alignment=TA_CENTER,
                                     textColor=MARRON))]
    return out


def como_leer():
    L = []
    L.append(h1('Cómo leer esta guía'))
    pr = lambda t: L.append(Paragraph(t, ST['cuerpo']))  # noqa: E731
    li = lambda t: L.append(Paragraph(t, ST['lista'], bulletText='•'))  # noqa: E731
    pr('Esta guía se arma sola a partir de los datos del juego (no es un texto escrito a mano): cada nombre, '
       'defensa, golpe, nivel, precio, vendedor, ciudad, receta y hechizo sale de los archivos que usa el '
       'servidor. Si se cambian los datos, se vuelve a generar y queda al día.')
    L.append(Paragraph('Cada clase tiene', ST['h3']))
    li('<b>Vida y maná</b>: cuánto suben por nivel y cuánto se tiene a los niveles 1, 10, 20, 30, 40 y 50. '
       f'Personaje tipo: humano con Constitución {D.CON_TIPO} e Inteligencia {D.INT_TIPO}. La vida por nivel es '
       'un promedio (el juego tira un número al azar).')
    li('<b>Equipo nivel a nivel</b>: una fila cada vez que algo mejora. Es <b>lo mejor que la clase puede usar '
       'a ese nivel entre lo que se compra</b> (tienda, facción o misión). Desde el nivel 30, si un objeto '
       'fabricado con un oficio (Sacro) es mejor, va en otra fila como <b>"o fabricado"</b>: lo arma un '
       'artesano (herrería, sastrería, carpintería) o se le compra a uno. Todo con las '
       'mismas reglas que usa el juego para dejar equiparlo: clase, nivel mínimo y raza. Se compara por defensa '
       'promedio (cuerpo, cabeza, escudo) o golpe promedio (armas); en los báculos primero el daño mágico. '
       'No cuentan la ropa de facción (va aparte), la de newbie ni la de un solo sexo.')
    li('<b>Cuerpo (bajos)</b>: la línea de Enanos y Gnomos, que sólo visten ropa "(Bajos)".')
    li('<b>Ícono</b>: el dibujo del objeto en el inventario. En el cuerpo, además, cómo se ve puesto '
       '(mirando de frente, sin cabeza).')
    li('<b>Requisitos</b>: las clases que lo pueden usar (abreviadas: Clé, Mag, Gue, Ase, Lad, Bar, Dru, Gla, Pal, '
       'Caz, Pes, Her, Leñ, Min, Car, Sas, Mer, Nig) y, en el cuerpo, si es para altos o para bajos y si existe '
       'la versión "(Bajos)".')
    li('<b>Dónde se consigue</b>: el comerciante y las ciudades donde está; o el oficio (Herrería, Carpintería o '
       'Sastrería), la skill que pide y los materiales; o el intendente de la facción y el rango; o la misión '
       'que lo da. "También ..." son lugares fuera de las ciudades principales (por ejemplo Fuerte Arandae o '
       'la Arena).')
    li('<b>Precio</b>: el valor de <i>obj.dat</i>, lo máximo que cobra el comerciante (con skill de Comercio '
       'sale menos). Lo fabricado no tiene precio: cuesta los materiales.')
    li('<b>Hechizos</b>: todos los que la clase puede aprender, en el <b>primer nivel en que se pueden usar</b>: '
       'el pergamino ya no pide más nivel, la skill de Magia ya llega (tope de skill por nivel) y alcanza el '
       'maná para lanzarlo una vez. Para cazar conviene esperar a poder lanzarlo varias veces.')
    li('<b>Armaduras de facción</b>: las de la Armada Real, el Caos y la Milicia que la clase puede vestir, con el '
       'nivel, el rango y el intendente que las vende. No se caen al morir.')
    li('<b>Familiar</b>: qué criaturas puede elegir la clase. Las mejoras por nivel de cada criatura están en el '
       'capítulo <i>Familiares</i>.')
    L.append(Paragraph('Tramos de equipo', ST['h3']))
    filas = [cabs('Tramo', 'Qué es')]
    for t, d in (('Tienda', 'Se compra a un comerciante de ciudad. Va de 1 a 40; lo mejor de la tienda se '
                            'desbloquea a nivel 40.'),
                 ('Fabricado', 'Se fabrica con un oficio y pide menos de nivel 30.'),
                 ('Sacro I', 'Fabricado, nivel 30 a 36: apenas mejor que lo mejor de la tienda.'),
                 ('Sacro II', 'Fabricado, nivel 37 a 42.'),
                 ('Sacro III', 'Fabricado, nivel 43 a 49.'),
                 ('Sacro IV', 'Fabricado, nivel 50: lo máximo de cada clase.'),
                 ('Facción', 'Lo vende el intendente de la Armada Real, el Caos o la Milicia a los enlistados '
                             '(1.ª jerarquía desde nivel 40, 2.ª desde 43 y con rango).'),
                 ('Misión', 'Lo da una misión de Quests.dat.'),
                 ('Sin fuente', 'Existe en obj.dat pero no se consigue: ver "Problemas encontrados".')):
        filas.append([P(f'<font color="{TIER_COLOR[t]}"><b>{t}</b></font>'), P(d)])
    L.append(tabla(filas, [2.6 * cm, 15.3 * cm]))
    L.append(Paragraph('Ciudades principales', ST['h3']))
    pr(', '.join(D.CIUDADES_PRINCIPALES) + '. "Todas las ciudades" quiere decir estas '
       f'{len(D.CIUDADES_PRINCIPALES)}.')
    return L


def nombre_cell(i, extra=''):
    return P(f'<b>{esc(D.nombre(i))}</b> {tier_tag(i)}<br/>{stats(i)}{extra}')


def capitulo_clase(c):
    L = [PageBreak(), h1(D.CLASES[c])]
    prog = D.progresion(c)
    # Lo fabricado (Sacro) va como alternativa de lo que se compra (C-199, pedido del dueño).
    fab = D.progresion_fabricada(c)
    vpn = D.vida_por_nivel(c)
    mpn = D.mana_por_nivel(c)
    rol = {'baculo': 'báculos (antes del primer báculo, cualquier arma barata)', 'daga': 'dagas (para apuñalar)',
           'arco': 'arcos y flechas', 'melee': 'armas cuerpo a cuerpo'}[D.ROL_ARMA.get(c, 'melee')]
    txt = (f'Vida: unos <b>{str(round(vpn, 1)).replace(".", ",")}</b> por nivel '
           f'({D.vida(c, 1)} al empezar, <b>{D.vida(c, 50)}</b> a nivel 50). ')
    if mpn:
        txt += f'Maná: <b>{mpn}</b> por nivel ({D.mana(c, 1)} al empezar, <b>{D.mana(c, 50)}</b> a nivel 50). '
    else:
        txt += ('No tiene maná: aprende habilidades, que gastan vida o energía. ' if D.hechizos_de_clase(c)
                else 'No tiene maná ni hechizos. ')
    txt += f'Pelea con {rol}'
    if D.usa_nudillos(c):
        txt += ('; además pega más fuerte sin arma que con arma (Balance.dat), así que su arma natural son '
                'los <b>nudillos</b>')
    txt += '. '
    if c in D.ALCANCE:
        txt += ('Con una <b>lanza o una alabarda</b> pega también al que está a dos casillas, si adelante no hay nadie. '
                'Son armas de dos manos y pegan algo menos que las demás de su nivel. ')
    if not prog.get('Escudo'):
        txt += 'No puede usar escudo. '
    if not prog.get('Cabeza'):
        txt += 'No puede usar casco ni gorro. '
    fam = D.FAM_POR_CLASE.get(c, [])
    txt += ('<b>Familiar</b>: elige uno entre ' + ', '.join(D.nombre_familiar(k) for k in fam) +
            ' (ver capítulo Familiares).') if fam else '<b>Familiar</b>: no tiene.'
    L.append(Paragraph(txt, ST['cuerpo']))

    niveles = [1, 10, 20, 30, 40, 50]
    filas = [cabs('Nivel', *[str(n) for n in niveles])]
    filas.append([P('<b>Vida</b>')] + [P(str(D.vida(c, n)), 'celdac') for n in niveles])
    if mpn:
        filas.append([P('<b>Maná</b>')] + [P(str(D.mana(c, n)), 'celdac') for n in niveles])
    filas.append([P('<b>Tope de skill</b>')] + [P(str(D.skill_tope(n)), 'celdac') for n in niveles])
    L.append(tabla(filas, [3 * cm] + [2.48 * cm] * 6))

    # Resumen por tramo
    L.append(h2('Resumen por tramos', toc=False))
    tramos = ['Tienda', 'Fabricado', 'Sacro I', 'Sacro II', 'Sacro III', 'Sacro IV']
    slots = [s for s in D.slots_de(c) if prog.get(s)]
    filas = [cabs('Tramo', *slots)]
    for t in tramos:
        fila = [P(f'<font color="{TIER_COLOR[t]}"><b>{t}</b></font>')]
        hay = False
        for s in slots:
            items = [(L_, i) for L_, i in prog[s] + fab.get(s, []) if D.tramo(i) == t]
            if items:
                hay = True
            fila.append(P(' → '.join(f'{esc(D.nombre(i))} <font size="6">({L_})</font>' for L_, i in items) or '—'))
        if hay:
            filas.append(fila)
    ropa = sorted((i for i in D.ropa_de_faccion(c) if i in D.OBJ), key=lambda i: (D.nivel_min(i), i))
    if ropa and 'Cuerpo' in slots:
        fila = [P(f'<font color="{TIER_COLOR["Facción"]}"><b>Facción</b></font>')]
        for s in slots:
            if s == 'Cuerpo':
                partes = []
                for seg in (False, True):
                    xs = [i for i in ropa if D.es_segunda(i) == seg]
                    if xs:
                        lo = min(D.g(i, 'MINDEF') for i in xs)
                        hi = max(D.g(i, 'MAXDEF') for i in xs)
                        partes.append(f"{'2.ª' if seg else '1.ª'} jerarquía: defensa {lo}–{hi} "
                                      f"<font size=\"6\">({min(D.nivel_min(i) for i in xs)})</font>")
                fila.append(P(' → '.join(partes) + '<br/><font size="6">ver Armaduras de facción</font>'))
            else:
                fila.append(P('—'))
        filas.append(fila)
    ancho = (18 * cm - 2 * cm) / max(1, len(slots))
    L.append(tabla(filas, [2 * cm] + [ancho] * len(slots)))

    # Nivel a nivel
    L.append(h2('Equipo nivel a nivel', toc=False))
    eventos = []
    orden_slot = {s: k for k, s in enumerate(D.slots_de(c))}
    for s, ev in prog.items():
        for L_, i in ev:
            eventos.append((L_, orden_slot[s], 0, s, i))
    for s, ev in fab.items():
        for L_, i in ev:
            eventos.append((L_, orden_slot[s], 1, s + ' · o fabricado', i))
    eventos.sort()
    filas = [cabs('Nivel', 'Lugar', 'Ícono', 'Objeto y datos', 'Requisitos', 'Dónde se consigue', 'Precio')]
    estilos = []
    prev = None
    for L_, _, _, s, i in eventos:
        ic = icono(i)
        vc = vista_cuerpo(i, alto=1.0 * cm) if s.startswith('Cuerpo') else ''
        celda_ic = Table([[ic, vc]], colWidths=[0.75 * cm, 0.75 * cm]) if vc else ic
        if vc:
            celda_ic.setStyle(TableStyle([('LEFTPADDING', (0, 0), (-1, -1), 0), ('RIGHTPADDING', (0, 0), (-1, -1), 0),
                                          ('VALIGN', (0, 0), (-1, -1), 'MIDDLE')]))
        filas.append([P(f'<b>{L_}</b>' if L_ != prev else '', 'celdac'), P(s), celda_ic, nombre_cell(i),
                      P(req_texto(i), 'chico'), P(donde(i), 'chico'), P(precio(i), 'celdac')])
        if L_ != prev and prev is not None:
            estilos.append(('LINEABOVE', (0, len(filas) - 1), (-1, len(filas) - 1), 0.9, ORO))
        prev = L_
    L.append(tabla(filas, [1.0 * cm, 1.5 * cm, 1.6 * cm, 4.5 * cm, 3.0 * cm, 4.5 * cm, 1.9 * cm], zebra=False,
                   extra=estilos))

    # Huecos de la clase
    hs = D.huecos(c, prog)
    if hs:
        L.append(Paragraph('<font color="#8b1e14"><b>Huecos</b></font> (más de 6 niveles sin mejora entre 1 y 40): ' +
                           '; '.join(f'{s} de {a} a {b}' for s, a, b in hs) + '.', ST['chico']))

    # Hechizos
    hz = D.hechizos_de_clase(c)
    if hz:
        L.append(CondPageBreak(4 * cm))
        L.append(h2('Hechizos' if mpn else 'Habilidades', toc=False))
        filas = [cabs('Nivel', 'Ícono', 'Hechizo' if mpn else 'Habilidad', 'Efecto', 'Maná · skill' if mpn else 'Gasta', 'Dónde se compra', 'Precio')]
        for L0, i, h in hz:
            nom = D.HZ[h].get('NOMBRE', D.nombre(i))
            filas.append([P(f'<b>{L0}</b>' if L0 else '<font color="#b00000">no llega</font>', 'celdac'), icono(i, 0.55 * cm),
                          P(f'<b>{esc(nom)}</b>' + (f' <font size="6">(pide nivel {D.nivel_min(i)})</font>' if D.nivel_min(i) else '')),
                          P(esc(D.efecto_hechizo(h)), 'chico'),
                          P(f"{D.costo_habilidad(h)}, cada {D.hz(h, 'ESPERAMS') // 1000} s" if D.es_habilidad(h)
                            else f"{D.mana_hechizo(h, c)} · {D.hz(h, 'MINSKILL')}", 'celdac'),
                          P(donde(i), 'chico'), P(precio(i), 'celdac')])
        L.append(tabla(filas, [1.0 * cm, 1.0 * cm, 3.6 * cm, 3.2 * cm, 1.8 * cm, 5.4 * cm, 2.0 * cm]))

    # Facción
    fac = D.faccion_de_clase(c)
    if fac:
        L.append(CondPageBreak(4 * cm))
        L.append(h2('Armaduras de facción', toc=False))
        ropa = D.ropa_de_faccion(c)
        otras = sum(1 for ej in fac for i in fac[ej] if not D.es_bajos(i) and i not in ropa)
        L.append(Paragraph(f'Se entra a los tres ejércitos a nivel {D.ENLISTAR} (con enemigos muertos). Abajo, la ropa que el noble le da a esta clase con /RECOMPENSA (cada una tiene '
                           'su versión Bajos)' + (f'; el intendente le vende además otras {otras} del mismo tipo '
                           '(las de otras clases que esta clase también puede vestir).' if otras else '.'),
                           ST['chico']))
        filas = [cabs('Ejército', 'Ícono', 'Objeto y datos', 'Requisitos', 'Dónde (rango)', 'Precio')]
        for ej in ('Armada Real', 'Caos', 'Milicia'):
            for i in fac.get(ej, []):
                if D.es_bajos(i) or i not in ropa:
                    continue
                ic = icono(i)
                vc = vista_cuerpo(i, alto=1.0 * cm)
                celda_ic = Table([[ic, vc]], colWidths=[0.75 * cm, 0.75 * cm])
                celda_ic.setStyle(TableStyle([('LEFTPADDING', (0, 0), (-1, -1), 0), ('RIGHTPADDING', (0, 0), (-1, -1), 0),
                                              ('VALIGN', (0, 0), (-1, -1), 'MIDDLE')]))
                marca = ''
                filas.append([P(f'<b>{ej}</b>{marca}'), celda_ic, nombre_cell(i), P(req_texto(i), 'chico'),
                              P(donde(i), 'chico'), P(precio(i), 'celdac')])
        L.append(tabla(filas, [2.0 * cm, 1.6 * cm, 5.0 * cm, 3.4 * cm, 4.4 * cm, 1.6 * cm]))

    # Lo que sólo dan las criaturas (D-507)
    tro = D.trofeos(c)
    if tro:
        L.append(CondPageBreak(3 * cm))
        L.append(h2('Equipo que sólo tiran las criaturas', toc=False))
        filas = [cabs('Nivel', 'Ícono', 'Objeto', 'Qué da', 'Quién lo tira')]
        for i in tro:
            filas.append([P(str(D.nivel_min(i)), 'celdac'), icono(i, 0.55 * cm), P(f'<b>{esc(D.nombre(i))}</b>'),
                          P(stats(i), 'chico'), P(donde(i), 'chico')])
        L.append(tabla(filas, [1.0 * cm, 1.0 * cm, 5.0 * cm, 4.6 * cm, 6.4 * cm]))

    # Accesorios
    acc = [i for i in D.accesorios(c) if D.obtenible(i) or i in D.TIRAN]
    if acc:
        L.append(CondPageBreak(3 * cm))
        L.append(h2('Accesorios (anillo, amuleto, instrumento)', toc=False))
        filas = [cabs('Nivel', 'Ícono', 'Objeto', 'Efecto', 'Dónde se consigue', 'Precio')]
        for i in acc:
            filas.append([P(str(D.nivel_min(i) or '—'), 'celdac'), icono(i, 0.55 * cm), P(f'<b>{esc(D.nombre(i))}</b> {tier_tag(i)}'),
                          P(esc(efecto_acc(i)), 'chico'), P(donde(i), 'chico'), P(precio(i), 'celdac')])
        L.append(tabla(filas, [1.0 * cm, 1.0 * cm, 4.4 * cm, 4.4 * cm, 5.6 * cm, 1.6 * cm]))
    return L


def efectos_magicos():
    p = os.path.join(REPO, 'server-rs', 'crates', 'ao-dateditor', 'src', 'campos.rs')
    try:
        s = open(p, encoding='utf-8').read().split('EFECTOS_MAGICOS')[1].split('];')[0]
        return {int(a): b for a, b in re.findall(r'\("(\d+)",\s*"(.*?)"\)', s)}
    except Exception:  # noqa: BLE001
        return {}


EFECTOS = efectos_magicos()
def nombres_skills():
    """`SKILLS_NAMES` del servidor (la numeración de `QueSkill`)."""
    t = open(os.path.join(REPO, 'server-rs', 'crates', 'ao-data', 'src', 'consts.rs'), encoding='utf-8').read()
    return re.findall(r'"(.*?)"', t.split('pub const SKILLS_NAMES')[1].split('];')[0])


SKILLS = nombres_skills()
ATRIB = {1: 'Fuerza', 2: 'Agilidad', 3: 'Inteligencia', 4: 'Carisma', 5: 'Constitución'}


def efecto_acc(i):
    e = D.g(i, 'EFECTOMAGICO')
    n = D.g(i, 'CUANTOAUMENTO')
    if e == 3:
        sk = D.g(i, 'QUESKILL')
        return f'+{n} a la skill {SKILLS[sk - 1] if 0 < sk <= len(SKILLS) else sk}'
    if e == 2:
        return f"+{n} a {ATRIB.get(D.g(i, 'QUEATRIBUTO'), 'un atributo')}"
    if e:
        return EFECTOS.get(e, f'efecto {e}').replace('CuantoAumento', str(n))
    if D.ranura(i) == 'Accesorio' and ival_type(i) == 26:
        return 'instrumento (va en el lugar del anillo)'
    return '—'


def ival_type(i):
    return D.ival(D.OBJ[i].get('OBJTYPE'))


def capitulo_familiares():
    L = [PageBreak(), h1('Familiares')]
    L.append(Paragraph('El familiar se elige una sola vez y se llama con el hechizo <i>Llamado al familiar</i>, que '
                       'el juego da solo. Sube de nivel con su propia experiencia (no con la del dueño) y mejora '
                       'algo concreto cada 3 niveles. Las mejoras salen de <i>familiares.rs</i> del servidor.',
                       ST['cuerpo']))
    clases_de = {}
    for c, ks in D.FAM_POR_CLASE.items():
        for k in ks:
            clases_de.setdefault(k, []).append(D.CLASES[c])
    vistos = set()
    for k in sorted(clases_de, key=lambda k: D.nombre_familiar(k)):
        tabla_k = D.FAM_TIPO_TABLA.get(k)
        L.append(CondPageBreak(4 * cm))
        L.append(h2(D.nombre_familiar(k)))
        L.append(Paragraph(f'<b>Clases</b>: {", ".join(clases_de[k])}. ' + esc(D.FAM_DESC.get(k, '')), ST['cuerpo']))
        if tabla_k in vistos and tabla_k == 'BESTIA':
            L.append(Paragraph('Mismas mejoras que las otras bestias (lobo, tigre, oso pardo, ent).', ST['chico']))
            continue
        vistos.add(tabla_k)
        filas = [cabs('Nivel', 'Mejora')]
        for lv, t in D.mejoras_familiar(k):
            filas.append([P(f'<b>{lv}</b>', 'celdac'), P(esc(t))])
        L.append(tabla(filas, [1.4 * cm, 16.5 * cm]))
    return L


def anexo_vendedores():
    L = [PageBreak(), h1('Anexo: comerciantes')]
    L.append(Paragraph('Primero, qué comerciantes hay en cada ciudad; después, qué vende cada uno (con su ícono y '
                       'precio). Un mismo comerciante puede estar en varias ciudades. Sale de los NPC parados en los '
                       'mapas y de su lista en NPCs.dat.', ST['cuerpo']))
    por_ciudad = {}
    for n in D.VENDEDORES:
        for ci in D.ciudades_de_npc(n):
            por_ciudad.setdefault(ci, set()).add(n)
    L.append(h2('Comerciantes por ciudad'))
    filas = [cabs('Ciudad', 'Comerciantes')]
    claves = [c for c in D.CIUDADES_PRINCIPALES if c in por_ciudad] + \
        sorted(c for c in por_ciudad if c not in D.CIUDADES_PRINCIPALES)
    for ci in claves:
        ns = sorted(por_ciudad[ci], key=lambda n: nombre_vendedor(n))
        filas.append([P(f'<b>{esc(ci)}</b>' if ci in D.CIUDADES_PRINCIPALES else esc(ci)),
                      P(', '.join(f'{esc(nombre_vendedor(n))} <font size="5.5" color="#8a6a1e">#{n}</font>' for n in ns))])
    L.append(tabla(filas, [3.6 * cm, 14.3 * cm]))
    L.append(PageBreak())
    L.append(h2('Qué vende cada comerciante'))
    for n in sorted(D.VENDEDORES, key=lambda n: (nombre_vendedor(n), n)):
        inv = D.inventario(n)
        if not inv:
            continue
        cab = Paragraph(f'<b>{esc(nombre_vendedor(n))}</b> <font size="6.5" color="#8a6a1e">(NPC {n}, '
                        f'{esc(D.nombre_npc(n))})</font> — {ciudades_txt(D.ciudades_de_npc(n))}', ST['h3'])
        cols = 3
        celdas = []
        for i in inv:
            info = stats(i) if D.ranura(i) else ''
            celdas.append(Table([[icono(i, 0.55 * cm),
                                  P(f'<b>{esc(D.nombre(i))}</b><br/><font size="6">{info}</font>'
                                    f'{"<br/>" if info else " · "}<font size="6.5">${fmt(D.g(i, "VALOR"))}</font>', 'chico')]],
                                colWidths=[0.75 * cm, 5.0 * cm],
                                style=TableStyle([('VALIGN', (0, 0), (-1, -1), 'MIDDLE'),
                                                  ('LEFTPADDING', (0, 0), (-1, -1), 1),
                                                  ('RIGHTPADDING', (0, 0), (-1, -1), 1),
                                                  ('TOPPADDING', (0, 0), (-1, -1), 1),
                                                  ('BOTTOMPADDING', (0, 0), (-1, -1), 1)])))
        filas = [celdas[k:k + cols] + [''] * (cols - len(celdas[k:k + cols])) for k in range(0, len(celdas), cols)]
        t = tabla(filas, [5.97 * cm] * cols, cab=False)
        L.append(KeepTogether([cab, t]) if len(filas) < 6 else cab)
        if len(filas) >= 6:
            L.append(t)
    return L


def capitulo_problemas(PR):
    L = [PageBreak(), h1('Problemas encontrados')]
    L.append(Paragraph('Lo que la guía encontró al armarse. Se recalcula cada vez que se genera.', ST['cuerpo']))

    def obj_row(i, extra=''):
        return [icono(i, 0.55 * cm), P(f'<b>{esc(D.nombre(i))}</b> <font size="6">#{i}</font><br/>{stats(i)}'),
                P(req_texto(i), 'chico'), P(extra or donde(i), 'chico')]

    L.append(h2('Objetos del plan que no se consiguen'))
    if PR['sin_fuente_plan']:
        L.append(Paragraph('Aparecen en la progresión de una clase en PLAN-EQUIPAMIENTO.md ("Progresión nivel a nivel") '
                           'pero no se venden, no se fabrican, no los da una facción ni una misión.', ST['chico']))
        filas = [cabs('Ícono', 'Objeto', 'Requisitos', 'Clase')]
        for c, i in PR['sin_fuente_plan']:
            filas.append(obj_row(i, D.CLASES[c]))
        L.append(tabla(filas, [1 * cm, 6.5 * cm, 5 * cm, 5.4 * cm]))
    else:
        L.append(Paragraph('Ninguno: todo lo que el plan le da a cada clase se compra, se fabrica o lo da una facción.',
                           ST['cuerpo']))

    L.append(h2('Objetos con precio que serían lo mejor y no se consiguen'))
    if PR['sin_fuente_mejor']:
        L.append(Paragraph('Tienen precio en obj.dat y para esa clase y nivel le ganan a lo que se puede conseguir, '
                           'pero ningún comerciante los vende ni hay receta.', ST['chico']))
        filas = [cabs('Ícono', 'Objeto', 'Clase y nivel', 'Lo que se usa en cambio')]
        agrup = {}
        for c, t, lv, r in PR['sin_fuente_mejor']:
            agrup.setdefault(t, []).append((c, lv, r))
        for t, xs in agrup.items():
            quien = ', '.join(f'{D.CLASES[c]} ({lv})' for c, lv, _ in xs)
            r = xs[0][2]
            filas.append([icono(t, 0.55 * cm), P(f'<b>{esc(D.nombre(t))}</b> <font size="6">#{t}</font><br/>{stats(t)}'),
                          P(quien, 'chico'), P(f'{esc(D.nombre(r))} ({stats(r)})' if r else '—', 'chico')])
        L.append(tabla(filas, [1 * cm, 6.2 * cm, 5.4 * cm, 5.3 * cm]))
    else:
        L.append(Paragraph('Ninguno.', ST['cuerpo']))

    L.append(h2('Equipo con nivel y precio que no se consigue'))
    if PR['creados_sin_fuente']:
        L.append(Paragraph('Cuerpo, cabeza, escudo o arma con nivel mínimo y precio, pero sin vendedor, receta, facción, '
                           'misión ni criatura que lo tire: existen en obj.dat y nadie los puede conseguir.', ST['chico']))
        filas = [cabs('Ícono', 'Objeto', 'Requisitos', 'Precio')]
        for i in PR['creados_sin_fuente']:
            filas.append(obj_row(i, f"${fmt(D.g(i, 'VALOR'))}"))
        L.append(tabla(filas, [1 * cm, 7 * cm, 7 * cm, 2.9 * cm]))
    else:
        L.append(Paragraph('Ninguno.', ST['cuerpo']))

    L.append(h2('Huecos de más de 6 niveles (1 a 40)'))
    L.append(Paragraph('Ranuras que no mejoran durante más de 6 niveles seguidos entre el 1 y el 40 (con lo que se '
                       'consigue). "de 30 a 40" = la última mejora es la del 30 y la siguiente llega a 40 o después.',
                       ST['chico']))
    filas = [cabs('Clase', 'Cuerpo', 'Cuerpo (bajos)', 'Cabeza', 'Escudo', 'Arma')]
    for c in D.ORDEN:
        hs = [h for h in PR['huecos'] if h[0] == c]
        if not hs:
            continue
        fila = [P(f'<b>{D.CLASES[c]}</b>')]
        for s in ('Cuerpo', 'Cuerpo (bajos)', 'Cabeza', 'Escudo', 'Arma'):
            fila.append(P(', '.join(f'{a}→{b}' for _, ss, a, b in hs if ss == s) or '—', 'chico'))
        filas.append(fila)
    L.append(tabla(filas, [2.4 * cm] + [3.1 * cm] * 5))

    if PR['sin_datos']:
        L.append(h2('Datos incompletos'))
        filas = [cabs('Ícono', 'Objeto', 'Requisitos', 'Qué falta')]
        for c, i, q in PR['sin_datos']:
            filas.append(obj_row(i, f'{q} ({D.CLASES[c]})'))
        L.append(tabla(filas, [1 * cm, 7 * cm, 5 * cm, 4.9 * cm]))

    if PR['hechizos_sin_venta']:
        L.append(h2('Hechizos que nadie vende'))
        filas = [cabs('Ícono', 'Pergamino', 'Clase')]
        for c, i, h in PR['hechizos_sin_venta']:
            filas.append([icono(i, 0.55 * cm), P(f'<b>{esc(D.nombre(i))}</b> <font size="6">#{i}, hechizo {h}</font>'),
                          P(D.CLASES[c])])
        L.append(tabla(filas, [1 * cm, 10 * cm, 6.9 * cm]))

    if PR['accesorios_sin_fuente']:
        L.append(h2('Anillos y accesorios que no se consiguen'))
        L.append(Paragraph('Tienen nivel mínimo pero no se venden, no se fabrican ni los da una misión '
                           'ni los tira ninguna criatura (sólo podrían salir de un GM).', ST['chico']))
        filas = [cabs('Ícono', 'Objeto', 'Efecto', 'Nivel · clases')]
        for i in PR['accesorios_sin_fuente']:
            filas.append([icono(i, 0.55 * cm), P(f'<b>{esc(D.nombre(i))}</b> <font size="6">#{i}</font>'),
                          P(esc(efecto_acc(i)), 'chico'), P(f'{D.nivel_min(i)} · {texto_clases(i)}', 'chico')])
        L.append(tabla(filas, [1 * cm, 6 * cm, 6 * cm, 4.9 * cm]))

    if PR['faccion_sin_venta']:
        L.append(h2('Ropa de facción que ningún intendente vende'))
        filas = [cabs('Ícono', 'Objeto', 'Requisitos', 'Ejército')]
        for i in PR['faccion_sin_venta']:
            filas.append(obj_row(i, D.ejercito(i)))
        L.append(tabla(filas, [1 * cm, 7 * cm, 6 * cm, 3.9 * cm]))

    if PR['receta_sin_skill']:
        L.append(h2('Recetas que no se pueden fabricar'))
        filas = [cabs('Ícono', 'Objeto', 'Requisitos', 'Taller')]
        for i, t in PR['receta_sin_skill']:
            filas.append(obj_row(i, f'{t}: en la lista pero sin skill de fabricación'))
        L.append(tabla(filas, [1 * cm, 7 * cm, 5 * cm, 4.9 * cm]))
    return L


def indice():
    toc = TableOfContents()
    toc.levelStyles = [ST['toc1'], ST['toc2']]
    toc.dotsMinLevel = 0
    return [PageBreak(), h1('Índice'), toc]


def main():
    global GR
    ap = argparse.ArgumentParser(description=__doc__.split('\n')[0])
    ap.add_argument('--salida', default=SALIDA)
    ap.add_argument('--sin-imagenes', action='store_true')
    ap.add_argument('--puerto', type=int, default=8797)
    a = ap.parse_args()
    GR = Graficos(a.puerto, not a.sin_imagenes)
    try:
        PR = D.problemas()
        story = [NextPageTemplate('portada')] + portada() + [NextPageTemplate('normal')]
        story += indice()
        story += [PageBreak()] + como_leer()
        for c in D.ORDEN:
            story += capitulo_clase(c)
        story += capitulo_familiares()
        story += anexo_vendedores()
        story += capitulo_problemas(PR)
        doc = Doc(a.salida)
        doc.multiBuild(story)
    finally:
        GR.cerrar()
    n = doc.page
    print(f'{a.salida}: {n} páginas')
    print(f"Problemas: {len(PR['sin_fuente_plan'])} objetos del plan sin fuente, "
          f"{len(PR['sin_fuente_mejor'])} mejores sin fuente, {len(PR['creados_sin_fuente'])} equipos sin fuente, "
          f"{len(PR['huecos'])} huecos, {len(PR['hechizos_sin_venta'])} hechizos sin venta, "
          f"{len(PR['accesorios_sin_fuente'])} accesorios sin fuente.")


if __name__ == '__main__':
    main()
