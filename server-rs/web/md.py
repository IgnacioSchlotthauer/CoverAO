"""Markdown mínimo para las guías y las novedades: títulos, párrafos, listas, tablas, citas, **negrita**,
`tecla`, [enlaces](x) y `[[Nombre]]`, que enlaza a la página de la wiki con ese nombre (o `[[Nombre|texto]]`).
"""
import html
import re


def esc(s):
    return html.escape(str(s), quote=True)


def en_linea(s, enlace=None):
    s = esc(s)
    s = re.sub(r'`([^`]+)`', r'<kbd>\1</kbd>', s)
    s = re.sub(r'\*\*(.+?)\*\*', r'<strong>\1</strong>', s)

    def wiki(m):
        nom, _, txt = m.group(1).partition('|')
        return enlace(html.unescape(nom).strip(), html.unescape(txt or nom).strip())
    if enlace:
        s = re.sub(r'\[\[([^\]]+)\]\]', wiki, s)
    return re.sub(r'\[([^\]]+)\]\(([^)\s]+)\)', r'<a href="\2">\1</a>', s)


def ancla(s):
    import unicodedata
    s = unicodedata.normalize('NFKD', s).encode('ascii', 'ignore').decode().lower()
    return re.sub(r'[^a-z0-9]+', '-', s).strip('-')


def a_html(texto, enlace=None):
    """(título, html). El primer `# ` es el título y no sale en el html."""
    titulo, out = '', []
    lineas = texto.replace('\r', '').split('\n')
    i = 0
    while i < len(lineas):
        ln = lineas[i]
        if not ln.strip():
            i += 1
        elif ln.startswith('# '):
            titulo = ln[2:].strip()
            i += 1
        elif re.match(r'#{2,4} ', ln):
            n = len(ln) - len(ln.lstrip('#'))
            t = ln[n:].strip()
            out.append(f'<h{n} id="{ancla(t)}">{en_linea(t, enlace)}</h{n}>')
            i += 1
        elif re.match(r'(-|\d+\.) ', ln):
            tag = 'ul' if ln[0] == '-' else 'ol'
            items = []
            while i < len(lineas) and lineas[i].strip():
                m = re.match(r'(?:-|\d+\.) (.*)', lineas[i])
                if m:
                    items.append(m.group(1))
                else:
                    items[-1] += ' ' + lineas[i].strip()
                i += 1
            out.append(f'<{tag}>' + ''.join(f'<li>{en_linea(t, enlace)}</li>' for t in items) + f'</{tag}>')
        elif ln.startswith('|'):
            filas = []
            while i < len(lineas) and lineas[i].startswith('|'):
                filas.append([c.strip() for c in lineas[i].strip().strip('|').split('|')])
                i += 1
            cab, resto = filas[0], [f for f in filas[1:] if not all(re.fullmatch(r':?-+:?', c) for c in f)]
            out.append('<div class="tabla"><table><thead><tr>' + ''.join(f'<th>{en_linea(c, enlace)}</th>' for c in cab)
                       + '</tr></thead><tbody>' + ''.join('<tr>' + ''.join(f'<td>{en_linea(c, enlace)}</td>' for c in f)
                                                          + '</tr>' for f in resto) + '</tbody></table></div>')
        elif ln.startswith('> '):
            p = []
            while i < len(lineas) and lineas[i].startswith('>'):
                p.append(lineas[i][1:].strip())
                i += 1
            out.append(f'<p class="aviso">{en_linea(" ".join(p), enlace)}</p>')
        else:
            p = []
            while i < len(lineas) and lineas[i].strip() and not re.match(r'(#{1,4} |- |\d+\. |\||> )', lineas[i]):
                p.append(lineas[i].strip())
                i += 1
            out.append(f'<p>{en_linea(" ".join(p), enlace)}</p>')
    return titulo, '\n'.join(out)
