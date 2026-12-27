"""Lo común a todas las páginas de la web: la plantilla, los enlaces y los recuadros de objetos."""
import os
import re

from md import ancla, esc

NOMBRE = 'LegionAO'
REPO_DATOS = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
REPO = 'https://github.com/IgnacioSchlotthauer/CoverAO'


def miles(n):
    return f'{int(n):,}'.replace(',', '.')


class Sitio:
    def __init__(self, salida, descarga=None, discord=None, base=''):
        self.salida = salida
        self.base = base              # dirección pública, para la imagen que muestran Discord y WhatsApp
        self.descarga = descarga      # {'url', 'peso', 'version'} o None: todavía no hay nada para bajar
        self.discord = discord
        self.paginas = {}             # ruta -> html
        self.buscar = []              # [nombre, sección, ruta, imagen]
        self.imagenes = set()

    # ------------------------------------------------------------------ páginas
    def pagina(self, ruta, titulo, cuerpo, descripcion='', seccion='', migas=(), clase=''):
        """Guarda `ruta` (relativa a la raíz). En el cuerpo, `@/` es la raíz del sitio."""
        raiz = '../' * ruta.count('/')
        if migas:
            cuerpo = ('<nav class="migas" aria-label="Dónde estás">'
                      + ' › '.join(f'<a href="@/{r}">{esc(t)}</a>' for t, r in migas) + '</nav>' + cuerpo)
        menu = ''
        for t, r, s in (('Jugar', 'index.html#jugar', 'jugar'), ('Guías', 'wiki/guias/index.html', 'guias'),
                        ('Wiki', 'wiki/index.html', 'wiki'), ('Novedades', 'novedades.html', 'novedades')):
            act = ' aria-current="page"' if s == seccion else ''
            menu += f'<a href="@/{r}"{act}>{t}</a>'
        if self.discord:
            menu += f'<a href="{esc(self.discord)}">Discord</a>'
        titulo_t = f'{titulo} · {NOMBRE}' if titulo != NOMBRE else f'{NOMBRE}: Argentum Online clásico'
        doc = f'''<!DOCTYPE html>
<html lang="es-AR">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>{esc(titulo_t)}</title>
<meta name="description" content="{esc(descripcion or titulo_t)}">
<meta property="og:title" content="{esc(titulo_t)}">
<meta property="og:description" content="{esc(descripcion or titulo_t)}">
{f'<meta property="og:image" content="{esc(self.base)}img/capturas/ciudad.webp">' if self.base else ''}
<meta name="theme-color" content="#17110c">
<link rel="icon" href="@/img/icono.png">
<link rel="stylesheet" href="@/estilo.css">
<script src="@/sitio.js" data-raiz="{raiz or './'}" defer></script>
</head>
<body class="{clase}">
<a class="saltar" href="#contenido">Ir al contenido</a>
<header class="barra">
<a class="marca" href="@/index.html">Legion AO</a>
<nav aria-label="Principal">{menu}</nav>
<form class="buscador" role="search" action="@/wiki/index.html">
<label class="oculto" for="q">Buscar en la wiki</label>
<input id="q" name="q" type="search" placeholder="Buscar objeto, criatura, mapa…" autocomplete="off"
 role="combobox" aria-expanded="false" aria-controls="resultados" aria-autocomplete="list">
<div id="resultados" role="listbox" aria-label="Resultados" hidden></div>
</form>
</header>
{'' if clase == 'portada' else '<div class="tierra" aria-hidden="true"></div>'}
<main id="contenido">
{cuerpo}
</main>
<footer>
<p>{NOMBRE} es gratis y lo hace su comunidad. Está basado en CoverAO y en
<a href="https://github.com/ao-org">Argentum Online</a>, de código abierto; no es un sitio oficial de ninguno de los dos.</p>
<p><a href="@/reglas.html">Reglas</a> · <a href="@/wiki/index.html">Wiki</a> · <a href="{REPO}">Código</a></p>
</footer>
</body>
</html>
'''
        assert ruta not in self.paginas, ruta
        self.paginas[ruta] = doc.replace('@/', raiz or './')

    def escribir(self):
        for ruta, doc in self.paginas.items():
            p = os.path.join(self.salida, ruta)
            os.makedirs(os.path.dirname(p), exist_ok=True)
            with open(p, 'w', encoding='utf-8') as f:
                f.write(doc)

    def indexar(self, nombre, seccion, ruta, imagen=''):
        self.buscar.append([nombre, seccion, ruta, imagen])


def slug(nombre, n):
    return f'{ancla(nombre)[:60] or "x"}-{n}'


def casilla(img, texto='', chico=False):
    """El cuadrado negro del inventario con un dibujo adentro."""
    c = 'casilla chica' if chico else 'casilla'
    return f'<span class="{c}"><img src="@/{img}" alt="{esc(texto)}" loading="lazy"></span>' if img else f'<span class="{c}"></span>'


def tabla(cabecera, filas, clase='', filtro=False):
    """`filas`: listas de celdas ya en html; una celda `(html, orden)` ordena por `orden`."""
    if not filas:
        return ''
    celdas = [f['celdas'] if isinstance(f, dict) else f for f in filas]
    numericas = [all(isinstance(f[k], tuple) and isinstance(f[k][1], (int, float)) for f in celdas)
                 for k in range(len(cabecera))]
    out = [f'<div class="tabla {clase}"><table{" data-ordenar" if filtro else ""}><thead><tr>']
    for k, c in enumerate(cabecera):
        out.append(f'<th{" class=n" if numericas[k] else ""} scope="col">{c}</th>')
    out.append('</tr></thead><tbody>')
    for f in filas:
        datos = ''
        if isinstance(f, dict):
            datos, f = ''.join(f' data-{k}="{esc(v)}"' for k, v in f['datos'].items()), f['celdas']
        out.append(f'<tr{datos}>')
        for k, c in enumerate(f):
            t, o = c if isinstance(c, tuple) else (c, None)
            at = ' class=n' if numericas[k] else ''
            if filtro and o is not None:
                at += f' data-o="{esc(o)}"'
            out.append(f'<td{at}>{t}</td>')
        out.append('</tr>')
    out.append('</tbody></table></div>')
    return ''.join(out)


def filtros(*campos, donde='nombre'):
    """Los controles de una tabla que se filtra (`sitio.js`). Cada campo filtra por el `data-` de la fila con su nombre:

    - `(nombre, etiqueta, [(valor, texto), …])`: una lista; la fila puede tener varios valores separados por espacios.
      Un texto con lista adentro, `(grupo, [(valor, texto), …])`, arma un grupo.
    - `'nivel'`: dos números, desde y hasta.

    Siempre hay un cuadro para escribir y un botón para limpiar. Lo elegido queda en la dirección, para compartirla.
    """
    def opcion(v, t):
        if isinstance(t, list):
            return f'<optgroup label="{esc(v)}">' + ''.join(opcion(*o) for o in t) + '</optgroup>'
        return f'<option value="{esc(v)}">{esc(t)}</option>'
    out = ''
    for c in campos:
        if c == 'nivel':
            out += ('<fieldset class="rango"><legend>Nivel</legend><input name="desde" type="number" min="1" max="70" inputmode="numeric" aria-label="Desde el nivel" placeholder="1">'
                    '<span>a</span><input name="hasta" type="number" min="1" max="70" inputmode="numeric" aria-label="Hasta el nivel" placeholder="60"></fieldset>')
        else:
            out += f'<label>{esc(c[1])} <select name="{c[0]}"><option value="">Todo</option>{"".join(opcion(*o) for o in c[2])}</select></label>'
    mio = any(c[0] == 'clase' for c in campos if c != 'nivel')
    return ('<form class="filtros" data-filtros>' + out + f'<label class="escribir">Buscar {esc(donde)} <input name="texto" type="search" autocomplete="off"></label>'
            + ('<button type="button" class="boton chico" data-mio hidden></button>' if mio else '')
            + '<button type="reset" class="boton chico" hidden>Limpiar</button><output aria-live="polite"></output></form>')


def ficha(pares):
    """Lista de datos: `[(nombre, html)]`; saltea los vacíos."""
    f = ''.join(f'<div><dt>{esc(k)}</dt><dd>{v}</dd></div>' for k, v in pares if v not in ('', None))
    return f'<dl class="ficha">{f}</dl>' if f else ''


def sin_porcentajes(t):
    return re.sub(r' \((?:\d+) %\)', '', t)
