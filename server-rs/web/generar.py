#!/usr/bin/env python3
"""Arma la web y la wiki de LegionAO con los mismos datos que usa el servidor (P-191, P-192).

    python3 server-rs/web/generar.py --cliente <carpeta del cliente> --salida dist/web

`--cliente` es la carpeta como la recibe el jugador (`Init/coverao-datos.json`, `Graficos/` con los
gráficos nuevos y `Recursos/` con los mapas): la arma `.github/workflows/web.yml` igual que el
despliegue. Lo escrito a mano está en `guias/*.md`, `novedades.md`, `reglas.md` y, compartida con el
juego, `crates/ao-client/assets/guia/primeros-pasos.md`.

Si un enlace `[[Nombre]]` de una guía no existe, o una página apunta a algo que no se generó, falla:
así las guías no quedan viejas cuando cambian los datos.
"""
import argparse
import json
import multiprocessing
import os
import re
import shutil
import sys
import time

AQUI = os.path.dirname(os.path.abspath(__file__))
SRV = os.path.dirname(AQUI)
REPO = os.path.dirname(SRV)
sys.path[:0] = [AQUI, os.path.join(SRV, 'tools')]

import cofre  # noqa: E402
import csmio  # noqa: E402
import guia_datos as D  # noqa: E402
import md  # noqa: E402
import revisar_al_dia  # noqa: E402
from graficos import Graficos  # noqa: E402
from md import esc  # noqa: E402
from PIL import Image  # noqa: E402
from sitio import NOMBRE, Sitio, casilla, ficha, filtros, miles, sin_porcentajes, slug, tabla  # noqa: E402

FACCIONES = {'Real': ('Imperio', 'imperio'), 'Milicia': ('República', 'republica'), 'Caos': ('Caos', 'caos'),
             'Neutral': ('Neutral', 'neutral')}
RAZAS = ['Humano', 'Elfo', 'Drow', 'Gnomo', 'Enano', 'Orco']
BARCA, MONTURA = 31, 44  # `ObjType`
# La cabeza propia de cada clase, de distintas razas (`CABEZAS_CLASE` de ao-protocol/src/tienda.rs, C-277).
CABEZA = {1: 41, 2: 42, 3: 43, 4: 84, 5: 45, 6: 155, 7: 137, 8: 48, 9: 49, 10: 140, 17: 51, 18: 52,
          11: 53, 12: 333, 13: 143, 14: 93, 15: 433, 16: 162}
# Ropa que se consigue en el juego y distingue a cada clase en los dibujos.
ROPA_DE_CLASE = {2: 1769, 1: 1566, 6: 1980, 7: 1778, 18: 903, 9: 487, 4: 1506, 5: 1792, 3: 481, 8: 495, 10: 1776, 17: 485}
CON_CASCO = (9, 17)
LEMA = {
    1: 'Cura, protege y pega. El que todo grupo quiere tener.',
    2: 'El daño más alto con hechizos y la vida más corta.',
    3: 'Va adelante: la mejor armadura y lanzas que llegan a dos casillas.',
    4: 'Se acerca escondido y apuñala por la espalda.',
    5: 'Vive de lo ajeno: roba, se esconde y apuñala.',
    6: 'Mezcla magia y puños, y paraliza más que nadie a golpes.',
    7: 'Magia de la naturaleza y las criaturas de su lado.',
    8: 'Pelea a puño limpio y casi nadie le aguanta de cerca.',
    9: 'Espada y magia a la vez, con armadura pesada.',
    10: 'Arco y distancia: pega antes de que lleguen.',
    11: 'Pesca para comer, vender y vivir del mar.',
    12: 'Hace las armas, armaduras y cascos que no se venden.',
    13: 'Tala la madera que piden arcos, báculos y barcas.',
    14: 'Saca el hierro, la plata y el oro de todo lo demás.',
    15: 'Convierte la madera en arcos, flechas y barcas.',
    16: 'Cose túnicas, gorros y ropa de cuero con las pieles.',
    17: 'Aguanta, pega a dos casillas con lanzas y alabardas, y aprende a navegar antes.',
    18: 'La magia oscura: invoca, envenena y debilita.',
}
CATEGORIAS = [
    ('armas', 'Armas', lambda i: D.ranura(i) == 'Arma'),
    ('flechas', 'Flechas', lambda i: D.ranura(i) == 'Flechas'),
    ('nudillos', 'Nudillos', lambda i: D.ranura(i) == 'Nudillos'),
    ('ropa', 'Armaduras y ropa', lambda i: tipo(i) == 3 and D.g(i, 'SUBTIPO') == 0),
    ('cascos', 'Cascos y gorros', lambda i: tipo(i) == 3 and D.g(i, 'SUBTIPO') == 1),
    ('escudos', 'Escudos', lambda i: tipo(i) == 3 and D.g(i, 'SUBTIPO') == 2),
    ('anillos', 'Anillos, orbes y amuletos', lambda i: tipo(i) in (18, 47)),
    ('pociones', 'Pociones', lambda i: tipo(i) in (11, 49, 50) or tipo(i) == 53 and not D.OBJ[i].get('RELIQUIAS')),
    ('pergaminos', 'Pergaminos y manuales', lambda i: tipo(i) in (24, 12)),
    ('comida', 'Comida y bebida', lambda i: tipo(i) in (1, 13, 33, 34)),
    ('materiales', 'Materiales', lambda i: tipo(i) in (14, 23, 29, 30, 42) or i in MATERIAL_DE),
    ('viaje', 'Monturas, barcas y runas', lambda i: tipo(i) in (31, 38, 44)),
    ('otros', 'Otros', lambda i: True),
]
MATERIAL_DE = {}


def tipo(i):
    return D.ival(D.OBJ[i].get('OBJTYPE'))


class Wiki:
    def __init__(self, sitio, cliente, reusar=False):
        self.s = sitio
        self.cliente = cliente
        self.g = Graficos(cliente)
        self.reusar = reusar
        self.partes_clase = {}
        self.datos = json.load(open(os.path.join(cliente, 'Init', 'coverao-datos.json'), encoding='utf-8'))
        self.guia = D.guia_json()
        self.inv = json.load(open(os.path.join(REPO, 'docs-migracion', 'MUNDO-INVENTARIO.json'), encoding='utf-8'))
        self.cofre = cofre.leer()
        self.elegir()

    # ------------------------------------------------------------------ qué entra en la wiki
    def elegir(self):
        nm = self.inv['mapas']
        self.mapas = {}
        for k, m in nm.items():
            # Del mar, sólo donde hay criaturas: el Gran Dragón Azul y la Sirena no están en otra parte.
            if (m['alcanzable'] or m['alcanzable_barca']) and (m['tipo'] in ('ciudad', 'dungeon', 'campo', 'inframundo') or m['tipo'] == 'mar' and m['criaturas']):
                self.mapas[int(k)] = m
        for i, kv in D.OBJ.items():
            for clave, _nom in D.MATERIALES:
                if D.ival(kv.get(clave)):
                    MATERIAL_DE.setdefault(MAT_OBJ[clave], set()).add(i)
        self.objetos = {i for i in D.OBJ if (D.fuentes(i) or i in D.TIRAN or i in MATERIAL_DE or i in COFRES or i in D.RELIQUIAS or i in D.LEGION)
                        and tipo(i) not in (36, 20) and str(i) in self.datos['objetos']}
        for i in self.datos['objetos']:   # lo que recibe un personaje nuevo y las gemas
            o = self.datos['objetos'][i]
            if o['newbie'] or '(Newbies)' in o['nombre'] or re.match(r'Gema (?!ca)', o['nombre']):
                self.objetos.add(int(i))
        self.npcs = {}
        for k, n in self.datos['npcs'].items():
            donde = {m for m in D.NPC_MAPAS.get(int(k), ()) if m in self.mapas}
            if n['atacable'] and n['exp'] > 0 and donde and n['tipo'] not in (2, 8):
                self.npcs[int(k)] = n
        # Direcciones.
        self.url_obj = {i: f'wiki/objetos/{slug(D.nombre(i), i)}.html' for i in self.objetos}
        self.url_npc = {n: f'wiki/criaturas/{slug(k["nombre"], n)}.html' for n, k in self.npcs.items()}
        self.url_mapa = {m: f'wiki/mapas/{slug(self.nombre_mapa(m), m)}.html' for m in self.mapas}
        self.url_clase = {c: f'wiki/clases/{md.ancla(n)}.html' for c, n in D.CLASES.items()}
        hs = {int(h) for h in self.guia['hechizos']}
        self.url_hz = {h: f'wiki/hechizos/{slug(D.HZ[h].get("NOMBRE", ""), h)}.html' for h in hs}
        self.pergamino = {}
        for i, h in D.PERGAMINOS.items():
            if h in hs and i in self.objetos and (h not in self.pergamino or D.obtenible(i)):
                self.pergamino.setdefault(h, i)
        # Nombre -> página, para los enlaces de las guías. Lo que está en más lugares gana.
        self.por_nombre = {}
        for tabla_url, nombre in ((self.url_mapa, self.nombre_mapa), (self.url_npc, lambda n: self.npcs[n]['nombre']),
                                  (self.url_obj, D.nombre), (self.url_hz, lambda h: D.HZ[h].get('NOMBRE', '').strip()),
                                  (self.url_clase, D.CLASES.get)):
            for k, u in tabla_url.items():
                self.por_nombre[nombre(k).lower()] = u
        self.por_nombre[cofre.NOMBRE.lower()] = cofre.RUTA

    def nombre_mapa(self, m):
        n = self.mapas[m]['nombre'].strip()
        return n.capitalize() if n.isupper() else n

    def enlace(self, nombre, texto):
        u = self.por_nombre.get(nombre.lower())
        if not u:
            raise SystemExit(f'La guía enlaza a [[{nombre}]] y no hay nada con ese nombre en la wiki.')
        return f'<a href="@/{u}">{esc(texto)}</a>'

    def revisar_guias(self):
        """Antes de dibujar los mapas, que tarda: todos los [[Nombre]] de lo escrito a mano."""
        d = os.path.join(AQUI, 'guias')
        rutas = [os.path.join(AQUI, 'novedades.md'), os.path.join(SRV, 'crates', 'ao-client', 'assets', 'guia', 'primeros-pasos.md')]
        rutas += [os.path.join(d, f) for f in os.listdir(d) if f.endswith('.md')]
        nombres = {n.split('|')[0].strip() for r in rutas for n in re.findall(r'\[\[([^\]]+)\]\]', open(r, encoding='utf-8').read())}
        rotos = sorted(n for n in nombres if n.lower() not in self.por_nombre)
        if rotos:
            raise SystemExit('Enlaces a algo que no está en la wiki: ' + ', '.join(rotos))

    # ------------------------------------------------------------------ dibujos
    def _guardar(self, im, rel, **kw):
        if im is None:
            return ''
        p = os.path.join(self.s.salida, rel)
        if rel not in self.s.imagenes:
            os.makedirs(os.path.dirname(p), exist_ok=True)
            im.save(p, **kw)
            self.s.imagenes.add(rel)
        return rel

    def icono(self, grh):
        return self._guardar(self.g.imagen(grh), f'img/grh/{grh}.png', optimize=True) if grh else ''

    def icono_obj(self, i):
        return self.icono(self.datos['objetos'][str(i)]['grh'])

    def dibujo_npc(self, n):
        k = self.npcs[n]
        return self._guardar(self.g.figura(k['cuerpo'], k['cabeza']), f'img/npc/{k["cuerpo"]}-{k["cabeza"]}.png', optimize=True)

    def dibujo_puesto(self, i):
        """Cómo se ve el objeto puesto en un personaje."""
        r, a = D.ranura(i), D.g(i, 'ANIM')
        if tipo(i) == 3 and D.g(i, 'SUBTIPO') == 0:
            cuerpo = D.g(i, 'NUMROPAJE')
            im = self.g.figura(cuerpo, 301 if D.es_bajos(i) else 4) if cuerpo else None
        elif a and tipo(i) == 3 and D.g(i, 'SUBTIPO') == 1:
            im = self.g.figura(1, 4, casco=a)
        elif a and tipo(i) == 3 and D.g(i, 'SUBTIPO') == 2:
            im = self.g.figura(1, 4, escudo=a)
        elif a and r == 'Arma':
            im = self.g.figura(1, 4, arma=a)
        else:
            return ''
        return self._guardar(im, f'img/puesto/{i}.png', optimize=True)

    def dibujo_clase(self, c):
        """La clase con una ropa que la distingue (`ROPA_DE_CLASE`) o, si no tiene, la de nivel 50."""
        e = {s: D.fabricada_en(c, s, 50) or D.principal_en(c, s, 50) for s in D.slots_de(c)}
        if c in ROPA_DE_CLASE:
            e['Cuerpo'] = ROPA_DE_CLASE[c]
            assert D.clase_puede(e['Cuerpo'], c) and e['Cuerpo'] in self.objetos, (c, D.nombre(e['Cuerpo']))
            if c not in CON_CASCO:
                e['Cabeza'] = None

        def v(s, k):
            return D.g(e[s], k) if e.get(s) else 0
        self.partes_clase[c] = dict(cuerpo=v('Cuerpo', 'NUMROPAJE'), cabeza=CABEZA.get(c, 4 + c), casco=v('Cabeza', 'ANIM'),
                                    arma=v('Nudillos' if D.usa_nudillos(c) else 'Arma', 'ANIM'), escudo=v('Escudo', 'ANIM'))
        im = self.g.figura(**self.partes_clase[c])
        return self._guardar(im, f'img/clases/{md.ancla(D.CLASES[c])}.png', optimize=True), e['Cuerpo']

    # ------------------------------------------------------------------ pedacitos
    def a_obj(self, i, icono=True, texto=None):
        n = texto or D.nombre(i)
        ic = casilla(self.icono_obj(i), '', True) if icono and str(i) in self.datos['objetos'] else ''
        if i in self.url_obj:
            return f'<a class="cosa" href="@/{self.url_obj[i]}">{ic}<span>{esc(n)}</span></a>'
        return f'<span class="cosa">{ic}<span>{esc(n)}</span></span>'

    def a_npc(self, n, dibujo=False):
        if n not in self.url_npc:
            return esc(D.nombre_npc(n))
        im = f'<span class="bicho"><img src="@/{self.dibujo_npc(n)}" alt="" loading="lazy"></span>' if dibujo else ''
        return f'<a class="cosa" href="@/{self.url_npc[n]}">{im}<span>{esc(self.npcs[n]["nombre"])}</span></a>'

    def a_mapa(self, m, texto=None):
        t = esc(texto or (self.nombre_mapa(m) if m in self.mapas else D.MAPA_NOMBRE.get(m, f'Mapa {m}')))
        return f'<a href="@/{self.url_mapa[m]}">{t}</a>' if m in self.url_mapa else t

    def a_clases(self, cs):
        return ', '.join(f'<a href="@/{self.url_clase[c]}">{D.CLASES[c]}</a>' for c in cs)

    def nivel_npc(self, n):
        k = self.npcs[n]
        return NIVEL_NPC(k['vida'], k['max_hit'])

    # ------------------------------------------------------------------ objetos
    def categoria(self, i):
        return next(c for c in CATEGORIAS if c[2](i))

    def dano(self, i):
        r = D.ranura(i)
        if r in ('Arma', 'Nudillos', 'Flechas') and D.g(i, 'MAXHIT'):
            return f"{D.g(i, 'MINHIT')}–{D.g(i, 'MAXHIT')}", D.g(i, 'MAXHIT')
        return '', -1

    def defensa(self, i):
        a, b = D.g(i, 'MINDEF'), D.g(i, 'MAXDEF')
        if tipo(i) in (3, BARCA, MONTURA) and b:
            return f'{a}–{b}' if a != b else str(b), b
        return '', -1

    def donde(self, i):
        """Bloques "dónde se consigue" de un objeto."""
        out = []
        vend = {}
        for f in D.fuentes(i):
            if f['tipo'] in ('tienda', 'faccion'):
                for m in D.NPC_MAPAS.get(f['npc'], ()):
                    vend.setdefault((D.nombre_vendedor(f['npc']), f['tipo']), set()).add(m)
        for (nom, tp), ms in sorted(vend.items()):
            ms = sorted((m for m in ms if m in self.mapas), key=lambda m: (D.ciudad_de_mapa(m), m))
            if ms:
                lug = ', '.join(self.a_mapa(m, D.ciudad_de_mapa(m)) for m in ms)
                que = f"Se compra a: {esc(nom)}" if tp == 'tienda' else f"Lo da el ejército ({esc(D.ejercito(i))}): {esc(nom)}"
                out.append(f'<li><strong>{que}</strong><br>{lug}</li>')
        if i in D.CRAFT:
            t, sk = D.CRAFT[i]
            mats = [f"{miles(D.g(i, k))} × {self.a_obj(MAT_OBJ[k])}" for k, _ in D.MATERIALES if D.g(i, k) > 0]
            out.append(f'<li><strong>Se fabrica con {esc(t)} (habilidad {sk})</strong><br>{" ".join(mats) or "Sin materiales"}</li>')
        tiran = {}
        for n, p in D.TIRAN.get(i, []):
            if n in self.npcs:
                tiran.setdefault(self.npcs[n]['nombre'], (n, p))
        if tiran:
            out.append('<li><strong>Lo sueltan</strong><br>' + ' · '.join(
                self.a_npc(n) + (f' ({p} %)' if self.muestra_chance(n, i) else '') for n, p in tiran.values()) + '</li>')
        if i in GLOBALES:
            out.append('<li><strong>Muy de vez en cuando</strong><br>Lo puede soltar cualquier criatura desde el nivel 10.</li>')
        if i in COFRES:
            n = COFRES[i]
            cuanto = f'salen unos {n:g} por hora de caza' if n >= 1 else f'sale uno cada {round(1 / n)} horas de caza, más o menos'
            suma = (f' Además, tu cuenta suma {self.cofre.fragmentos["CofreDeReliquias"]} fragmentos para el {cofre.enlace("fragmentos")}.'
                    if D.OBJ[i].get('RELIQUIAS') else '')
            out.append(f'<li><strong>Cazando</strong><br>Lo puede dejar cualquier criatura, más seguido cuanta más experiencia te da: {cuanto}. '
                       f'Va derecho al inventario, y en grupo cada uno tiene su propia suerte.{suma}</li>')
        if i in D.RELIQUIAS:
            out.append(f'<li><strong>En un cofre</strong><br>Sólo sale del {self.a_obj(D.RELIQUIAS[i])}, si lo abre alguien que la puede usar.</li>')
        out.append(cofre.donde(self.cofre, i))
        for _q, qn, lv in D.QUEST_DA.get(i, []):
            out.append(f'<li><strong>Misión</strong><br>{esc(qn)}{f" (desde el nivel {lv})" if lv else ""}</li>')
        if '(Newbies)' in D.nombre(i) or self.datos['objetos'].get(str(i), {}).get('newbie'):
            out.append('<li><strong>De nacimiento</strong><br>Lo trae un personaje recién creado.</li>')
        return f'<ul class="fuentes">{"".join(out)}</ul>' if any(out) else '<p>Hoy no se consigue en el juego.</p>'

    def muestra_chance(self, n, i):
        """W3 del plan: el porcentaje de las criaturas comunes; de los jefes y las gemas, sólo quién lo suelta."""
        return not self.npcs[n].get('jefe') and i not in GEMAS

    def pagina_objeto(self, i):
        o = self.datos['objetos'][str(i)]
        cat = self.categoria(i)
        perm = D.clases_permitidas(i)
        equipa = tipo(i) in (2, 3, 18, 24, 32, 46, 47, MONTURA) or D.ranura(i)
        if D.g(i, 'NIVELMAXIMO'):
            nivel = f"hasta el {D.g(i, 'NIVELMAXIMO')}"
        else:
            nivel = str(o['nivel']) if o['nivel'] else ''
        h = D.PERGAMINOS.get(i)
        datos = [
            ('Tipo', f'<a href="@/wiki/objetos/index.html?tipo={cat[0]}">{cat[1]}</a>'),
            ('Golpe', self.dano(i)[0]),
            ('Daño mágico', f'+{D.dano_magico(i)}' if D.dano_magico(i) else ''),
            ('Defensa', self.defensa(i)[0]),
            ('Resistencia mágica', f"+{D.g(i, 'RESISTENCIAMAGICA')}" if D.g(i, 'RESISTENCIAMAGICA') else ''),
            ('Nivel', nivel),
            ('Enseña', f'<a href="@/{self.url_hz[h]}">{esc(D.HZ[h].get("NOMBRE", ""))}</a>' if h in self.url_hz else ''),
            ('Clases', '' if not equipa else 'Todas' if len(perm) == 18 else self.a_clases(perm)),
            ('Razas', RAZAS_DE.get(o.get('razas'), '')),
            ('Precio de tienda', f"{miles(o['valor'])} de oro" if D.en_tienda(i) else ''),
        ]
        # El golpe y la defensa van en la ficha; acá, lo que hace además.
        efecto = re.sub(r'^(Golpe|Defensa) \d+(-\d+)?([,.] )?', '', o['efecto'])
        efecto = efecto[:1].upper() + efecto[1:]
        puesto = self.dibujo_puesto(i)
        usan = []
        for c in self.guia['clases']:
            ns = [n['nivel'] for n in c['niveles'] if i in n['equipo'].values() or i in n['fabricado'].values()]
            if ns:
                usan.append(f"<li><a href=\"@/{self.url_clase[c['numero']]}\">{c['nombre']}</a>: "
                            + (f'nivel {ns[0]}' if ns[0] == ns[-1] else f'del {ns[0]} al {ns[-1]}') + '</li>')
        hacen = sorted(MATERIAL_DE.get(i, set()) & set(D.CRAFT) & self.objetos, key=D.nombre)
        cuerpo = (f'<article><header class="titulo">{casilla(self.icono_obj(i), D.nombre(i))}<h1>{esc(D.nombre(i))}</h1></header>'
                  + '<div class="dos"><div>'
                  + ''.join(f'<p>{esc(t)}</p>' for t in dict.fromkeys((o['descripcion'], efecto)) if t)
                  + ficha(datos) + '</div>'
                  + (f'<figure class="puesto"><img src="@/{puesto}" alt="Cómo se ve puesto"><figcaption>Puesto</figcaption></figure>' if puesto else '')
                  + '</div><h2>Dónde se consigue</h2>' + self.donde(i)
                  + (f'<h2>En qué niveles conviene</h2><ul class="columnas">{"".join(usan)}</ul>' if usan else '')
                  + (f'<h2>Con esto se fabrica</h2><div class="cosas">{"".join(self.a_obj(j) for j in hacen)}</div>' if hacen else '')
                  + '</article>')
        self.s.pagina(self.url_obj[i], D.nombre(i), cuerpo, f'{D.nombre(i)} en {NOMBRE}: {o["efecto"] or cat[1]}. Dónde se consigue.',
                      'wiki', (('Wiki', 'wiki/index.html'), ('Objetos', 'wiki/objetos/index.html')))
        self.s.indexar(D.nombre(i), cat[1], self.url_obj[i], self.icono_obj(i))

    def da(self, i):
        """Qué estadísticas mejora un objeto, para el filtro."""
        o = self.datos['objetos'][str(i)]
        e = (o['efecto'] or '').lower()
        return [k for k, v in (('golpe', self.dano(i)[0]), ('dm', D.dano_magico(i)), ('defensa', self.defensa(i)[0]), ('rm', D.g(i, 'RESISTENCIAMAGICA')),
                               ('vida', re.search(r'\bvida\b', e)), ('mana', 'maná' in e), ('atributos', re.search('fuerza|agilidad|inteligencia', e)),
                               ('invisible', 'invisib' in e)) if v]

    def de_donde(self, i):
        fs = D.fuentes(i)
        tiran = [n for n, _ in D.TIRAN.get(i, []) if n in self.npcs]
        return [k for k, v in (('tienda', any(f['tipo'] == 'tienda' for f in fs)), ('fabricado', i in D.CRAFT), ('ejercito', D.ejercito(i)),
                               ('mision', D.QUEST_DA.get(i)), ('jefes', any(self.npcs[n].get('jefe') for n in tiran)),
                               ('cofre', i in D.RELIQUIAS), ('legion', i in D.LEGION), ('criaturas', i in GLOBALES or i in COFRES or any(not self.npcs[n].get('jefe') for n in tiran)),
                               ('inicio', '(Newbies)' in D.nombre(i) or self.datos['objetos'][str(i)]['newbie'])) if v]

    def indice_objetos(self):
        filas = []
        for i in sorted(self.objetos, key=lambda i: (D.nivel_min(i), D.nombre(i))):
            cat = self.categoria(i)
            de = self.de_donde(i)
            razas = self.datos['objetos'][str(i)].get('razas')
            dm, rm = D.dano_magico(i), D.g(i, 'RESISTENCIAMAGICA')
            filas.append({'datos': {'tipo': cat[0], 'clase': ' '.join(str(c) for c in D.clases_permitidas(i)), 'nivel': D.nivel_min(i),
                                    'raza': {'bajas': 'baja', 'altas': 'alta', 'orcos': 'alta'}.get(razas, 'alta baja'), 'da': ' '.join(self.da(i)), 'de': ' '.join(de)},
                          'celdas': [(self.a_obj(i), D.nombre(i)), (cat[1], cat[1]), self.dano(i), self.defensa(i),
                                     (f'+{dm} daño' if dm else f'+{rm} resistencia' if rm else '', dm or rm or -1),
                                     (str(D.nivel_min(i) or ''), D.nivel_min(i)), (', '.join(DE_DONDE[k] for k in de), ' '.join(de))]})
        cuerpo = (f'<h1>Objetos</h1><p>Los {len(filas)} objetos que se consiguen hoy: qué hacen, quién los vende, quién los suelta y cómo se fabrican.</p>'
                  + filtros(('tipo', 'Tipo', [(k, t) for k, t, _ in CATEGORIAS]), ('clase', 'Clase', OP_CLASES), ('raza', 'Raza', OP_RAZAS), 'nivel',
                            ('da', 'Mejora', [('golpe', 'Golpe'), ('dm', 'Daño mágico'), ('defensa', 'Defensa'), ('rm', 'Resistencia mágica'), ('vida', 'Vida'),
                                              ('mana', 'Maná'), ('atributos', 'Fuerza o agilidad'), ('invisible', 'Invisibilidad')]),
                            ('de', 'De dónde sale', list(DE_DONDE.items())), donde='objeto')
                  + tabla(['Objeto', 'Tipo', 'Golpe', 'Defensa', 'Mágico', 'Nivel', 'De dónde sale'], filas, 'grande', True))
        self.s.pagina('wiki/objetos/index.html', 'Objetos', cuerpo, 'Todos los objetos de LegionAO, por clase, raza, nivel y estadística.', 'wiki', (('Wiki', 'wiki/index.html'),))

    # ------------------------------------------------------------------ criaturas
    def pagina_npc(self, n):
        k = self.npcs[n]
        im = self.dibujo_npc(n)
        nivel = self.nivel_npc(n)
        ms = sorted((m for m in D.NPC_MAPAS.get(n, ()) if m in self.mapas), key=lambda m: -self.cuantos(m, n))
        kv = D.NPC[n]
        hz = []
        for j in range(1, D.ival(kv.get('LANZASPELLS')) + 1):
            h = D.ival(kv.get(f'SP{j}'))
            if h in D.HZ and h not in hz:
                hz.append(h)
        drops = []
        for d in sorted(k['drops'], key=lambda d: -d['probabilidad']):
            p = d['probabilidad'] * 100
            ch = (f'{p:.0f} %' if p >= 1 else f'{p:.2f} %'.replace('.', ','), p) if self.muestra_chance(n, d['obj']) else ('?', 0)
            drops.append([self.a_obj(d['obj']) if d['obj'] in D.OBJ else esc(d['nombre']), str(d['cantidad']), ch])
        ocultos = any(c[2][0] == '?' for c in drops)
        cuerpo = (f'<article><header class="titulo"><h1>{esc(k["nombre"])}</h1>{"<span class=sello>Jefe</span>" if k.get("jefe") else ""}</header>'
                  f'<div class="dos"><div>' + ficha([
                      ('Con quién', esc(GRUPOS[n])) if n in GRUPOS else ('Nivel para cazarla', f'cerca del {nivel}'), ('Vida', miles(k['vida'])),
                      ('Golpe', f"{k['min_hit']}–{k['max_hit']}"), ('Defensa', str(k['defensa'] or '')),
                      ('Experiencia', miles(k['exp'])), ('Oro', miles(k['oro']) if k['oro'] else ''),
                      ('Fragmentos', f"{self.cofre.jefes[n]} a cada uno de los que pelean, para el {cofre.enlace('fragmentos')}" if n in self.cofre.jefes else ''),
                      ('Tira hechizos', ', '.join(f'<a href="@/{self.url_hz[h]}">{esc(D.HZ[h]["NOMBRE"])}</a>' if h in self.url_hz
                                                  else esc(D.HZ[h].get('NOMBRE', '')) for h in hz)),
                      ('Ataca sola', 'sí' if k['hostil'] else 'no, hasta que le pegás')]) + '</div>'
                  + (f'<figure class="puesto grande"><img src="@/{im}" alt="{esc(k["nombre"])}"></figure>' if im else '') + '</div>'
                  + (f'<h2>Cómo pelea</h2><p>{esc(k["pelea"])}</p>' if k.get('pelea') else '')
                  + ('<h2>Qué suelta</h2>' + tabla(['Objeto', 'Cantidad', 'Chance'], drops) if drops else '')
                  + ('<p class="nota">Las chances de los jefes y las gemas no se muestran: hay que descubrirlas.</p>' if ocultos else '')
                  + '<h2>Dónde está</h2><ul class="columnas">'
                  + ''.join(f'<li>{self.a_mapa(m)} <small>× {self.cuantos(m, n)}</small></li>' for m in ms[:30]) + '</ul>'
                  + (f'<p>Y en {len(ms) - 30} mapas más.</p>' if len(ms) > 30 else '') + '</article>')
        self.s.pagina(self.url_npc[n], k['nombre'], cuerpo, f'{k["nombre"]}: vida, golpe, experiencia, qué suelta y dónde está.', 'wiki',
                      (('Wiki', 'wiki/index.html'), ('Criaturas', 'wiki/criaturas/index.html')))
        self.s.indexar(k['nombre'], 'Jefe' if k.get('jefe') else 'Criatura', self.url_npc[n], im)

    def cuantos(self, m, n):
        return next((c['cantidad'] for c in self.datos['mapas'][str(m)]['npcs'] if c['npc'] == n), 0)

    def indice_npcs(self):
        filas, lugares = [], {}
        for n in sorted(self.npcs, key=lambda n: (self.nivel_npc(n), self.npcs[n]['vida'])):
            k = self.npcs[n]
            ms = [m for m in D.NPC_MAPAS.get(n, ()) if m in self.mapas]
            for m in ms:
                if self.mapas[m]['tipo'] in ('dungeon', 'inframundo'):
                    lugares.setdefault(self.mapas[m]['tipo'], {}).setdefault(re.sub(r' *\(.*|[ -]+(Nivel|Piso) .*', '', self.nombre_mapa(m)), set()).add(m)
            suelta = {self.categoria(d['obj'])[0] for d in k['drops'] if d['obj'] in self.objetos}
            suelta |= {'gemas' for d in k['drops'] if d['obj'] in GEMAS}
            hz = {D.ival(D.NPC[n].get(f'SP{j}')) for j in range(1, D.ival(D.NPC[n].get('LANZASPELLS')) + 1)}
            filas.append({'datos': {'que': 'jefe' if k.get('jefe') else 'comun', 'nivel': self.nivel_npc(n), 'suelta': ' '.join(sorted(suelta)),
                                    'ataca': ' '.join(sorted({e for h in hz if h in D.HZ for e in efectos(h)} & set(ATACA)) or ['golpe']),
                                    'lugar': ' '.join(sorted({self.mapas[m]['tipo'] for m in ms} | {f'm{m}' for m in ms}))},
                          'celdas': [(self.a_npc(n, True) + (' <span class="sello">Jefe</span>' if k.get('jefe') else ''), k['nombre']), (str(self.nivel_npc(n)), self.nivel_npc(n)),
                                     (miles(k['vida']), k['vida']), (f"{k['min_hit']}–{k['max_hit']}", k['max_hit']),
                                     (miles(k['exp']), k['exp']), (miles(k['oro']), k['oro'])]})
        op = [(t, t2) for t, t2 in (('dungeon', 'Cualquier dungeon'), ('campo', 'Al aire libre'), ('mar', 'En el mar'), ('inframundo', 'Inframundo'))]
        op += [(TIPOS[tp][1] + 's' if tp == 'dungeon' else 'Partes del inframundo', [('|'.join(f'm{m}' for m in sorted(ms)), nom) for nom, ms in sorted(ls.items())])
               for tp, ls in sorted(lugares.items())]
        cuerpo = ('<h1>Criaturas</h1><p>El nivel es una estimación de con cuánto conviene ir solo. A los jefes casi siempre se va en grupo: '
                  'mirá <a href="@/wiki/guias/jefes.html">cómo se pelean</a>. Tocá el título de una columna para ordenar.</p>'
                  + filtros(('que', 'Qué', [('jefe', 'Jefes'), ('comun', 'Criaturas comunes')]), 'nivel', ('lugar', 'Dónde', op),
                            ('suelta', 'Suelta', [('gemas', 'Gemas')] + [(k, t) for k, t, _ in CATEGORIAS if any(k in f['datos']['suelta'].split() for f in filas)]),
                            ('ataca', 'Ataca con', list(ATACA.items())), donde='criatura')
                  + tabla(['Criatura', 'Nivel', 'Vida', 'Golpe', 'Experiencia', 'Oro'], filas, 'grande', True))
        self.s.pagina('wiki/criaturas/index.html', 'Criaturas', cuerpo, 'Criaturas y jefes de LegionAO, por nivel, lugar y lo que sueltan.', 'wiki', (('Wiki', 'wiki/index.html'),))

    # ------------------------------------------------------------------ hechizos
    def clases_hechizo(self):
        out = {}
        for c in self.guia['clases']:
            for n in c['niveles']:
                for h in n['hechizos']:
                    out.setdefault(h['hechizo'], []).append((c['numero'], n['nivel']))
        return out

    def paginas_hechizos(self):
        por = self.clases_hechizo()
        filas = []
        for h in sorted(self.url_hz, key=lambda h: (min((L for _, L in por.get(h, [])), default=99), D.hz(h, 'MANAREQUERIDO'))):
            d = D.HZ[h]
            nom, ef = d.get('NOMBRE', '').strip(), texto_efecto(h)
            perg = self.pergamino.get(h)
            ic = self.icono_obj(perg) if perg else ''
            cl = por.get(h, [])
            nivel = min((L for _, L in cl), default=0)
            desc = (d.get('DESC') or '').strip()
            cuerpo = (f'<article><header class="titulo">{casilla(ic, nom)}<h1>{esc(nom)}</h1></header>'
                      + (f'<p>{esc(desc)}</p>' if desc else '')
                      + ficha([('Efecto', esc(ef[:1].upper() + ef[1:])), ('Maná', '' if D.es_habilidad(h) else texto_mana(h)),
                               ('Habilidad de Magia', str(D.hz(h, 'MINSKILL')) if D.hz(h, 'MINSKILL') else ''),
                               ('Gasta', D.costo_habilidad(h)), ('Espera', texto_espera(h))])
                      + '<h2>Quién lo aprende</h2>' + ('<ul class="columnas">' + ''.join(
                          f'<li><a href="@/{self.url_clase[c]}">{D.CLASES[c]}</a>: nivel {L}</li>' for c, L in sorted(cl, key=lambda x: x[1])) + '</ul>'
                          if cl else '<p>Ninguna clase lo aprende hoy.</p>')
                      + ('<h2>Dónde se compra</h2>' + self.donde(perg) if perg else '') + '</article>')
            self.s.pagina(self.url_hz[h], nom, cuerpo, f'{nom}: {ef}.', 'wiki', (('Wiki', 'wiki/index.html'), ('Hechizos', 'wiki/hechizos/index.html')))
            self.s.indexar(nom, 'Hechizo', self.url_hz[h], ic)
            precio = D.g(perg, 'VALOR') if perg and D.en_tienda(perg) else 0
            filas.append({'datos': {'clase': ' '.join(str(c) for c, _ in cl), 'nivel': nivel, 'hace': ' '.join(efectos(h))},
                          'celdas': [(f'<a class="cosa" href="@/{self.url_hz[h]}">{casilla(ic, "", True)}<span>{esc(nom)}</span></a>', nom),
                                     (esc(ef), ef), (D.costo_habilidad(h) or f"{miles(D.hz(h, 'MANAREQUERIDO'))} de maná", D.hz(h, 'MANAREQUERIDO')),
                                     (str(nivel or ''), nivel), (miles(precio) if precio else '', precio)]})
        cuerpo = ('<h1>Hechizos</h1><p>Se aprenden usando el pergamino. El nivel es el primero en que alguna clase lo puede tirar. '
                  'Las clases guerreras aprenden habilidades: no gastan maná, cuestan vida o energía y cada una tiene su espera.</p>'
                  + filtros(('clase', 'Clase', [(c, D.CLASES[c]) for c in D.ORDEN if D.hechizos_de_clase(c)]), 'nivel',
                            ('hace', 'Qué hace', list(HACE.items())), donde='hechizo')
                  + tabla(['Hechizo', 'Efecto', 'Gasta', 'Nivel', 'Precio'], filas, 'grande', True))
        self.s.pagina('wiki/hechizos/index.html', 'Hechizos', cuerpo, 'Todos los hechizos de LegionAO.', 'wiki', (('Wiki', 'wiki/index.html'),))

    # ------------------------------------------------------------------ clases
    def paginas_clases(self):
        rec = recomendadas()
        porc = {c['numero']: c for c in self.guia['clases']}
        tarj = {True: '', False: ''}
        for c in D.ORDEN:
            k, nom = porc[c], D.CLASES[c]
            im, ropa = self.dibujo_clase(c)
            pelea = c not in D.TRABAJADORAS
            tarj[pelea] += (f'<a class="tarjeta" href="@/{self.url_clase[c]}"><img src="@/{im}" alt="" loading="lazy">'
                            f'<strong>{nom}</strong><span>{esc(LEMA[c])}</span></a>')
            niv = k['niveles']
            tab = [[str(L), miles(niv[L - 1]['vida']), miles(niv[L - 1]['mana']) if niv[49]['mana'] else '–', str(niv[L - 1]['skill'])]
                   for L in (1, 5, 10, 15, 20, 25, 30, 35, 40, 45, 50)]
            pasos = []
            for n in niv:
                eq = [(s, n['equipo'][s]) for s in n['nuevos'] if s != 'Cuerpo (bajos)']
                fa = [(s, n['fabricado'][s]) for s in n['fabricados_nuevos'] if s != 'Cuerpo (bajos)']
                hi = [t for t in n['hitos'] if not re.match(r'Nuevos? hechizos? de caza', t)]
                if not (eq or fa or n['hechizos'] or hi):
                    continue
                b = ''
                if eq:
                    b += '<p class="fila"><b>Comprar</b>' + ''.join(self.a_obj(i) for _, i in eq) + '</p>'
                if fa:
                    b += '<p class="fila"><b>Fabricar</b>' + ''.join(self.a_obj(i) for _, i in fa) + '</p>'
                if n['hechizos']:
                    b += '<p class="fila"><b>Aprender</b>' + ''.join(
                        f'<a class="cosa" href="@/{self.url_hz[h["hechizo"]]}">{casilla(self.icono_obj(h["obj"]), "", True)}'
                        f'<span>{esc(D.HZ[h["hechizo"]]["NOMBRE"].strip())}</span></a>' for h in n['hechizos']) + '</p>'
                b += ''.join(f'<p>{esc(sin_porcentajes(t))}</p>' for t in hi)
                pasos.append(f'<li><span class="nivel">{n["nivel"]}</span><div>{b}</div></li>')
            sk, atr = rec['skills'].get(c, []), rec['atributos'].get(c, [])
            bajos = any(s == 'Cuerpo (bajos)' for s in k['ranuras'])
            cuerpo = (f'<article><header class="titulo"><h1>{nom}</h1></header><div class="dos"><div><p class="lema">{esc(LEMA[c])}</p>'
                      + ficha([('Pelea con', esc(k['arma'] + (' y nudillos' if k['nudillos'] else ''))),
                               ('Vida por nivel', str(k['vida_por_nivel']).replace('.', ',')),
                               ('Maná por nivel', str(k['mana_por_nivel']) if k['mana_por_nivel'] else 'no usa'),
                               ('Habilidades para subir', ', '.join(sk)), ('Atributos que más rinden', ', '.join(atr)),
                               ('Mascotas', esc(', '.join(k['familiares'])))])
                      + f'</div><figure class="puesto grande"><img src="@/{im}" alt="{nom}"><figcaption>Con {self.a_obj(ropa, False)}</figcaption></figure></div>'
                      '<h2>Nivel a nivel</h2><p>Qué conviene comprar, fabricar y aprender en cada nivel.'
                      + (' Enanos y gnomos usan la versión (Bajos) de la misma ropa.' if bajos else '') + '</p>'
                      f'<ol class="pasos">{"".join(pasos)}</ol>'
                      '<h2>Vida, maná y habilidades</h2><p>Con un personaje típico: humano, 18 de constitución y 18 de inteligencia.</p>'
                      + tabla(['Nivel', 'Vida', 'Maná', 'Tope de habilidad'], tab) + '</article>')
            self.s.pagina(self.url_clase[c], nom, cuerpo, f'{nom} en {NOMBRE}: {LEMA[c]} Equipo y hechizos nivel a nivel.', 'wiki',
                          (('Wiki', 'wiki/index.html'), ('Clases', 'wiki/clases/index.html')))
            self.s.indexar(nom, 'Clase', self.url_clase[c], im)
        self.tarjetas = tarj
        at = ['Fuerza', 'Agilidad', 'Inteligencia', 'Carisma', 'Constitución']
        filas = [[esc(r['nombre'])] + [f'{v:+d}' if v else '0' for v in r['modificadores']] for r in self.datos['razas']]
        cuerpo = ('<h1>Clases y razas</h1><h2 id="combate">Clases de combate</h2>'
                  f'<div class="tarjetas">{tarj[True]}</div><h2 id="trabajo">Clases trabajadoras</h2>'
                  f'<p>Pelean poco, pero son las que sacan los materiales y fabrican el mejor equipo.</p><div class="tarjetas">{tarj[False]}</div>'
                  '<h2 id="razas">Razas</h2><p>Lo que cada raza suma o resta a los atributos que elegís al crear el personaje.</p>'
                  + tabla(['Raza'] + at, filas)
                  + '<ul><li>La <strong>constitución</strong> da vida en cada nivel.</li><li>La <strong>inteligencia</strong> da maná.</li>'
                  '<li>La <strong>agilidad</strong> acierta y esquiva; la <strong>fuerza</strong> pega más.</li></ul>')
        self.s.pagina('wiki/clases/index.html', 'Clases y razas', cuerpo, 'Las 18 clases y las 6 razas de LegionAO.', 'wiki', (('Wiki', 'wiki/index.html'),))

    # ------------------------------------------------------------------ mapas
    def pagina_mapa(self, m):
        inv, info = self.mapas[m], self.datos['mapas'][str(m)]
        nom = self.nombre_mapa(m)
        bich = sorted((c for c in info['npcs'] if c['npc'] in self.npcs), key=lambda c: (self.nivel_npc(c['npc']), c['npc']))
        filas = [[(self.a_npc(c['npc'], True), ''), (str(self.nivel_npc(c['npc'])), self.nivel_npc(c['npc'])),
                  (str(c['cantidad']), c['cantidad'])] for c in bich]
        com = ''
        for n in sorted((n for n, ms in D.NPC_MAPAS.items() if m in ms and n in D.VENDEDORES), key=D.nombre_vendedor):
            it = [i for i in D.inventario(n) if i in self.objetos]
            if it:
                com += (f'<details><summary>{esc(D.nombre_vendedor(n))} <small>{len(it)} objetos</small></summary>'
                        f'<div class="cosas">{"".join(self.a_obj(i) for i in it)}</div></details>')
        otros = sorted({SERVICIOS[t] for n, ms in D.NPC_MAPAS.items() if m in ms
                        for t in [D.ival(D.NPC[n].get('NPCTYPE'))] if t in SERVICIOS})
        sal = [x for x in dict.fromkeys(inv['salidas_a']) if x != m]
        fac = FACCIONES.get(info['faccion'])
        nv = [self.nivel_npc(c['npc']) for c in bich if not self.npcs[c['npc']].get('jefe')]
        x = [('Zona', f'<span class="{fac[1]}">{fac[0]}</span>' if fac and inv['tipo'] == 'ciudad' else TIPOS[inv['tipo']][1]),
             ('Nivel de las criaturas', (f'{min(nv)} a {max(nv)}' if min(nv) != max(nv) else str(nv[0])) if nv and inv['tipo'] != 'ciudad' else ''),
             ('Quién entra', 'Hasta el nivel 12' if inv['restringir'] == 'NEWBIE' else ''),
             ('Cómo se llega', '' if inv['alcanzable'] else 'En barca'),
             ('Se va a', ', '.join(self.a_mapa(s) for s in sal[:14])), ('Hay', ', '.join(otros))]
        cuerpo = (f'<article><header class="titulo"><h1>{esc(nom)}</h1></header>' + ficha(x)
                  + f'<figure class="mapa"><a href="@/img/mapa/{m}.webp"><img src="@/img/mapa/{m}.webp" width="1000" height="1000" loading="lazy" alt="Mapa de {esc(nom)}"></a></figure>'
                  + ('<h2>Criaturas</h2>' + tabla(['Criatura', 'Nivel', 'Cuántas'], filas) if filas else '')
                  + (f'<h2>Comerciantes</h2>{com}' if com else '') + '</article>')
        t = TIPOS[inv['tipo']]
        self.s.pagina(self.url_mapa[m], nom, cuerpo, f'Mapa de {nom}: criaturas, comerciantes y salidas.', 'wiki',
                      (('Wiki', 'wiki/index.html'), ('Mapas', 'wiki/mapas/index.html')))
        self.s.indexar(nom, t[1], self.url_mapa[m])

    def indice_mapas(self):
        ciud = {}
        for m, i in self.mapas.items():
            if i['tipo'] == 'ciudad':
                f = self.datos['mapas'][str(m)]['faccion']
                ciud.setdefault(f if f in FACCIONES else 'Neutral', {}).setdefault(D.ciudad_de_mapa(m), []).append(m)
        bl = ''
        for f, (t, cl) in FACCIONES.items():
            bl += f'<div><h3 class="{cl}">{t}</h3><ul>' + ''.join(
                f'<li>{self.a_mapa(ms[0], c)}' + (' <small>' + ' · '.join(self.a_mapa(x) for x in ms[1:]) + '</small>' if len(ms) > 1 else '') + '</li>'
                for c, ms in sorted((c, sorted(ms, key=lambda x: (self.nombre_mapa(x) != c, x))) for c, ms in ciud.get(f, {}).items())) + '</ul></div>'

        filas_m, comer = [], {'sacerdote': 'Sacerdote', 'banquero': 'Banco', 'comerciante': 'Comerciantes', 'veterinaria': 'Veterinaria'}
        for m, i in sorted(self.mapas.items(), key=lambda x: (x[1]['nivel_tipico'] or 0, self.nombre_mapa(x[0]))):
            if i['tipo'] == 'ciudad' or not i['hostiles']:
                continue
            serv = {k.split(':')[0] for k in i['servicios']} & set(comer)
            jefe = any(self.npcs[n].get('jefe') for n in self.npcs if m in D.NPC_MAPAS.get(n, ()))
            filas_m.append({'datos': {'tipo': i['tipo'], 'nivel': i['nivel_tipico'], 'llega': 'pie' if i['alcanzable'] else 'barca', 'hay': ' '.join(sorted(serv) + (['jefe'] if jefe else []))},
                            'celdas': [(self.a_mapa(m) + (' <span class="sello">Jefe</span>' if jefe else ''), self.nombre_mapa(m)), (TIPOS[i['tipo']][1], i['tipo']),
                                       (str(i['nivel_tipico']), i['nivel_tipico']), (str(i['hostiles']), i['hostiles']),
                                       ('a pie' if i['alcanzable'] else 'en barca',) * 2]})
        celdas = ''
        cols, filas = self.inv['grilla']['cols'], self.inv['grilla']['filas']
        for m, i in self.mapas.items():
            g = re.match(r'S(\d+),(\d+)', i['grilla'] or '')
            if g:
                x, y = int(g.group(1)), int(g.group(2))
                celdas += (f'<a href="@/{self.url_mapa[m]}" title="{esc(self.nombre_mapa(m))}" aria-label="{esc(self.nombre_mapa(m))}" '
                           f'style="left:{x / cols * 100:.3f}%;top:{y / filas * 100:.3f}%"></a>')
        cuerpo = ('<h1>Mapas</h1><p>Tocá un lugar para ver qué hay. En el juego, el botón Mapa muestra dónde estás parado.</p>'
                  f'<div class="mundo" style="--cols:{cols};--filas:{filas}"><img src="@/img/mundo.webp" alt="Mapa del mundo">{celdas}</div>'
                  f'<h2 id="ciudades">Ciudades</h2><div class="facciones">{bl}</div>'
                  '<h2 id="cazar">Dónde ir a cazar</h2><p>El nivel es el de la mayoría de sus criaturas.</p>'
                  + filtros(('tipo', 'Lugar', [('dungeon', 'Dungeons'), ('campo', 'Campos y caminos'), ('mar', 'Mar'), ('inframundo', 'Inframundo')]), 'nivel',
                            ('llega', 'Se llega', [('pie', 'A pie'), ('barca', 'En barca')]), ('hay', 'Hay', [('jefe', 'Jefe')] + list(comer.items())), donde='lugar')
                  + tabla(['Lugar', 'Tipo', 'Nivel', 'Criaturas', 'Se llega'], filas_m, 'grande', True))
        self.s.pagina('wiki/mapas/index.html', 'Mapas', cuerpo, 'El mundo de LegionAO: ciudades, dungeons y campos.', 'wiki', (('Wiki', 'wiki/index.html'),))

    def dibujar_mapas(self):
        """Todos los mapas en paralelo: 1000×1000 los que tienen página y una miniatura de la superficie."""
        gr = {}
        for k, i in self.inv['mapas'].items():
            g = re.match(r'S(\d+),(\d+)', i['grilla'] or '')
            if g:
                gr[int(k)] = (int(g.group(1)), int(g.group(2)))
        todos = sorted(set(gr) | set(self.mapas))
        dst = os.path.join(self.s.salida, 'img', 'mapa')
        os.makedirs(dst, exist_ok=True)
        if self.reusar and os.path.exists(os.path.join(self.s.salida, 'img', 'mundo.webp')) \
                and all(os.path.exists(os.path.join(dst, f'{m}.webp')) for m in self.mapas):
            return
        tareas = [(m, os.path.join(dst, f'{m}.webp') if m in self.mapas else '', m in gr) for m in todos]
        mundo = Image.new('RGB', (self.inv['grilla']['cols'] * MINI, self.inv['grilla']['filas'] * MINI), (0, 0, 0))
        with multiprocessing.Pool(initializer=_abrir, initargs=(self.cliente, {int(k): o['grh'] for k, o in self.datos['objetos'].items()})) as p:
            for m, mini in p.imap_unordered(_dibujar_mapa, tareas, chunksize=4):
                if mini:
                    mundo.paste(Image.frombytes('RGB', (MINI, MINI), mini), (gr[m][0] * MINI, gr[m][1] * MINI))
                if m in self.mapas:
                    self.s.imagenes.add(f'img/mapa/{m}.webp')
        mundo.save(os.path.join(self.s.salida, 'img', 'mundo.webp'), quality=82)

    # ------------------------------------------------------------------ oficios
    def pagina_oficios(self):
        out = '<h1>Profesiones</h1><p>Todo lo que se fabrica, con sus materiales. Cómo se trabaja está en <a href="@/wiki/guias/trabajo.html">la guía de trabajo</a>.</p>'
        for t in ('Herrería', 'Carpintería', 'Sastrería'):
            fs = []
            for i, (tt, sk) in sorted(D.CRAFT.items(), key=lambda e: (e[1][1], D.nombre(e[0]))):
                if tt == t and i in self.objetos:
                    mats = ' '.join(f'<span class="mat">{miles(D.g(i, k))} {self.a_obj(MAT_OBJ[k])}</span>' for k, _ in D.MATERIALES if D.g(i, k) > 0)
                    fs.append([(self.a_obj(i), D.nombre(i)), (str(sk), sk), (str(D.nivel_min(i) or ''), D.nivel_min(i)), mats])
            out += f'<h2 id="{md.ancla(t)}">{t}</h2>' + tabla(['Objeto', 'Habilidad', 'Nivel', 'Materiales'], fs, 'grande', True)
        self.s.pagina('wiki/profesiones.html', 'Profesiones', out, 'Recetas de herrería, carpintería y sastrería.', 'wiki', (('Wiki', 'wiki/index.html'),))
        self.s.indexar('Profesiones', 'Wiki', 'wiki/profesiones.html')

    # ------------------------------------------------------------------ lo escrito a mano
    def guias(self):
        rutas = [os.path.join(SRV, 'crates', 'ao-client', 'assets', 'guia', 'primeros-pasos.md')]
        d = os.path.join(AQUI, 'guias')
        rutas += [os.path.join(d, f) for f in ORDEN_GUIAS]
        assert set(ORDEN_GUIAS) == {f for f in os.listdir(d) if f.endswith('.md')}, 'falta poner una guía en ORDEN_GUIAS'
        lista = ''
        for r in rutas:
            texto = open(r, encoding='utf-8').read()
            t, h = md.a_html(texto, self.enlace)
            u = f'wiki/guias/{os.path.basename(r)[:-3]}.html'
            sub = re.findall(r'^## (.+)$', texto, re.M)
            ind = ('<nav class="indice" aria-label="En esta guía">' + ''.join(f'<a href="#{md.ancla(s)}">{esc(s)}</a>' for s in sub) + '</nav>') if len(sub) > 2 else ''
            self.s.pagina(u, t, f'<article class="guia"><h1>{esc(t)}</h1>{ind}{h}</article>', t, 'guias', (('Guías', 'wiki/guias/index.html'),))
            self.s.indexar(t, 'Guía', u)
            pr = re.search(r'\n\n([^#\n|>-].+?)\n\n', texto, re.S)
            res = md.en_linea(re.sub(r'\s+', ' ', re.sub(r'\[\[(?:[^\]|]*\|)?([^\]]+)\]\]', r'\1', pr.group(1)))) if pr else ''
            lista += f'<li><a href="@/{u}">{esc(t)}</a><p>{res}</p></li>'
        self.lista_guias = lista
        self.s.pagina('wiki/guias/index.html', 'Guías', f'<h1>Guías</h1><ul class="guias">{lista}</ul>', 'Guías para jugar a LegionAO.', 'guias')
        for f, sec in (('novedades', 'novedades'), ('reglas', '')):
            t, h = md.a_html(open(os.path.join(AQUI, f + '.md'), encoding='utf-8').read(), self.enlace)
            self.s.pagina(f + '.html', t, f'<article class="guia"><h1>{esc(t)}</h1>{h}</article>', f'{t} de {NOMBRE}.', sec)

    def portada_wiki(self):
        sec = [('Objetos', 'wiki/objetos/index.html', f'{len(self.objetos)} objetos: qué hacen y dónde se consiguen'),
               ('Criaturas y jefes', 'wiki/criaturas/index.html', f'{len(self.npcs)} criaturas: vida, golpe y qué sueltan'),
               ('Clases y razas', 'wiki/clases/index.html', 'Equipo y hechizos nivel a nivel de las 18 clases'),
               ('Hechizos', 'wiki/hechizos/index.html', f'{len(self.url_hz)} hechizos y habilidades: qué hacen, qué gastan y quién los aprende'),
               ('Mapas y dungeons', 'wiki/mapas/index.html', f'{len(self.mapas)} lugares dibujados, con sus criaturas y comerciantes'),
               ('Profesiones', 'wiki/profesiones.html', 'Todas las recetas con sus materiales'),
               (cofre.NOMBRE, cofre.RUTA, f'Qué puede salir, con los porcentajes, y sus {len(D.LEGION)} armas')]
        cuerpo = ('<h1>Wiki</h1><p>Sale de los mismos datos que usa el servidor: cuando cambia el juego, cambia sola.</p>'
                  '<ul class="secciones">' + ''.join(f'<li><a href="@/{u}"><strong>{t}</strong><span>{d}</span></a></li>' for t, u, d in sec) + '</ul>'
                  f'<h2>Guías</h2><ul class="guias">{self.lista_guias}</ul>')
        self.s.pagina('wiki/index.html', 'Wiki', cuerpo, 'La wiki de LegionAO: objetos, criaturas, clases, hechizos y mapas.', 'wiki', clase='wiki')


# ---------------------------------------------------------------------- mapas en otros procesos
MINI = 48
_G = None


def _abrir(cliente, grh_obj):
    global _G
    rec = os.path.join(cliente, 'Recursos')
    _G = (Graficos(cliente), grh_obj, {f.lower(): os.path.join(rec, f) for f in os.listdir(rec)})


def _dibujar_mapa(t):
    m, ruta, mini = t
    g, grh_obj, rec = _G
    # El aspecto es el del mapa del cliente; los objetos (puertas, carteles, yunques) son del servidor.
    srv = csmio.leer(D.efectivo(f'Maps/mapa{m}.csm'))
    cli = csmio.leer(rec[f'mapa{m}.csm']) if f'mapa{m}.csm' in rec else srv
    cli.objetos = srv.objetos
    im = g.mapa(cli, lambda o: grh_obj.get(o, 0))
    if ruta:
        im.resize((1000, 1000), Image.LANCZOS).save(ruta, quality=76, method=4)
    return m, im.resize((MINI, MINI), Image.BOX).tobytes() if mini else None


# ---------------------------------------------------------------------- constantes que salen de los datos
def recomendadas():
    """Habilidades y atributos que el cliente recomienda al crear el personaje (`recomendadas.rs` y `atributos.rs`)."""
    src = open(os.path.join(SRV, 'crates', 'ao-client', 'src', 'recomendadas.rs'), encoding='utf-8').read()
    app = open(os.path.join(SRV, 'crates', 'ao-client', 'src', 'app.rs'), encoding='utf-8').read()
    nombres = re.findall(r'"([^"]+)"', re.search(r'pub const SKILLS[^=]+= \[(.*?)\];', app, re.S).group(1))
    num = {k: int(v) for k, v in re.findall(r'const ([A-Z_]+): u8 = (\d+);', src)}
    out = {'skills': {}, 'atributos': {}}
    cuerpo = re.search(r'fn de_clase.*?\{(.*?)\n\}', src, re.S).group(1)
    for cs, ks in re.findall(r'([\d |]+) => &\[([A-Z_, ]+)\]', cuerpo):
        for c in cs.split('|'):
            out['skills'][int(c) + 1] = [nombres[num[k.strip()] - 1] for k in ks.split(',')]
    at = {'FUERZA': 'Fuerza', 'AGILIDAD': 'Agilidad', 'INTELIGENCIA': 'Inteligencia', 'CONSTITUCION': 'Constitución'}
    src = open(os.path.join(SRV, 'crates', 'ao-protocol', 'src', 'atributos.rs'), encoding='utf-8').read()
    cuerpo = re.search(r'pub fn recomendados.*?\{(.*?)\n\}', src, re.S).group(1)
    for cs, ks in re.findall(r'([\d |]+|_) => \[([A-Z, ]+)\]', cuerpo):
        v = [at[k.strip()] for k in ks.split(',')]
        for c in (range(1, 19) if cs.strip() == '_' else map(int, cs.split('|'))):
            out['atributos'].setdefault(c, v)
    assert len(out['skills']) == 18 and len(out['atributos']) == 18
    return out


def NIVEL_NPC(vida, golpe):
    """`nivel_npc` de `crates/ao-client/src/mapa_dungeons.rs`, redondeado."""
    import math
    A = [(5, 1), (1320, 6), (3000, 10), (58500, 20), (319000, 28), (1350000, 38), (4000000, 45), (8400000, 50)]
    x = math.log(max(vida, 1) * max(golpe, 1))
    if x <= math.log(5):
        return 1
    i = next((j for j, a in enumerate(A[1:]) if x <= math.log(a[0])), len(A) - 2)
    (x0, y0), (x1, y1) = A[i], A[i + 1]
    return min(round(y0 + (y1 - y0) * (x - math.log(x0)) / (math.log(x1) - math.log(x0))), 60)


def _por_nombre(n):
    return next(i for i in sorted(D.OBJ) if D.nombre(i).lower() == n.lower())


MAT_OBJ = {'LINGH': _por_nombre('Lingote de Hierro'), 'LINGP': _por_nombre('Lingote de Plata'), 'LINGO': _por_nombre('Lingote de Oro'),
           'MADERA': 58, 'MADERAELFICA': 58,
           'PIELLOBO': 414, 'PIELOSOPARDO': 415, 'PIELOSOPOLAR': 1145}


def _grupos():
    """Grupo mínimo de cada jefe, de la tabla de docs-migracion/JEFES.md (lo que se probó con bots)."""
    with open(os.path.join(SRV, '..', 'docs-migracion', 'JEFES.md'), encoding='utf-8') as f:
        filas = re.findall(r'^\|[^|]*\((\d+)\) \|[^|]*\|[^|]*\|[^|]*\|([^|]*)\|[^|]*\|[^|]*\|[^|]*\|$', f.read(), re.M)
    return {int(n): g.strip()[0].upper() + g.strip()[1:] for n, g in filas}


GRUPOS = _grupos()
GEMAS = {i for i in D.OBJ if D.nombre(i).lower().startswith('gema ')}
# D-641 y D-644: los cofres y cuántos salen por hora de caza.
COFRES = {D.ival(kv['OBJETO']): float(kv['PORHORA']) for kv in D.ini(D.efectivo('Dat/DropGlobal.dat')).values() if 'PORHORA' in kv}
GLOBALES = {int(x) for kv in D.ini(D.efectivo('Dat/DropGlobal.dat')).values() for x in re.findall(r'\d+', kv.get('OBJETOS', ''))}
SERVICIOS = {1: 'sacerdote', 4: 'banquero', 7: 'viajes en barco', 11: 'veterinaria', 12: 'timbero', 13: 'misiones', 16: 'subastas', 17: 'clanes'}
TIPOS = {'ciudad': ('ciudades', 'Ciudad'), 'dungeon': ('dungeons', 'Dungeon'), 'campo': ('campos', 'Campo'), 'mar': ('mar', 'Mar'), 'inframundo': ('inframundo', 'Inframundo')}
OP_CLASES = [(c, D.CLASES[c]) for c in D.ORDEN]
RAZAS_DE = {'altas': 'Humano, Elfo, Drow y Orco', 'bajas': 'Enano y Gnomo', 'orcos': 'Orco'}
OP_RAZAS = [('alta', 'Humano, Elfo, Drow u Orco'), ('baja', 'Enano o Gnomo')]
DE_DONDE = {'tienda': 'Tienda', 'fabricado': 'Fabricado', 'criaturas': 'Criaturas', 'jefes': 'Jefes', 'cofre': 'Cofre de Reliquias', 'legion': cofre.NOMBRE, 'mision': 'Misión', 'ejercito': 'Ejército', 'inicio': 'De nacimiento'}
HACE = {'dano': 'Daño', 'cura': 'Curación', 'frena': 'Paraliza o inmoviliza', 'suelta': 'Quita la parálisis', 'veneno': 'Veneno', 'ciega': 'Ciega o atonta',
        'invoca': 'Invoca', 'invisible': 'Invisibilidad', 'revive': 'Revive', 'mejora': 'Suma fuerza, agilidad o defensa', 'debilita': 'Debilita',
        'forma': 'Cambia de forma', 'area': 'Pega en área', 'habilidad': 'Habilidades sin maná', 'otro': 'Otros'}
ATACA = {'golpe': 'Sólo golpes', 'dano': 'Hechizos de daño', 'frena': 'Parálisis', 'veneno': 'Veneno', 'ciega': 'Ceguera', 'invoca': 'Invocaciones'}


def efectos(h):
    """En qué grupos de `HACE` cae un hechizo."""
    v = lambda *ks: any(D.hz(h, k) for k in ks)  # noqa: E731
    out = [k for k, si in (('dano', D.hz(h, 'SUBEHP') == 2), ('cura', D.hz(h, 'SUBEHP') == 1 or v('CURAVENENO', 'CURAPCT', 'ROBOVIDAPCT')), ('frena', v('PARALIZA', 'INMOVILIZA')),
                           ('suelta', v('REMOVERPARALISIS')), ('veneno', v('ENVENENA', 'CURAVENENO')), ('ciega', v('CEGUERA', 'ESTUPIDEZ')), ('invoca', v('INVOCA')),
                           ('invisible', v('INVISIBILIDAD')), ('revive', v('REVIVIR')),
                           ('mejora', 1 in (D.hz(h, 'SUBEAG'), D.hz(h, 'SUBEFU')) or v('SUBETIPO') and D.hz(h, 'MINDEF') > 0 or D.hz(h, 'DEFENSAPCT') > 0), ('debilita', 2 in (D.hz(h, 'SUBEAG'), D.hz(h, 'SUBEFU')) or D.hz(h, 'MINDEF') < 0),
                           ('forma', v('METAMORFOSIS', 'MIMETIZA')), ('area', v('HECHIZODEAREA')), ('habilidad', D.es_habilidad(h))) if si]
    return out or ['otro']


def texto_mana(h):
    """El maná que gasta, o el de cada clase (D-615), de más a menos."""
    por = {}
    for c, m in D.mana_por_clase(h).items():
        por.setdefault(m, []).append(D.CLASES[c])
    if not por:
        return miles(D.hz(h, 'MANAREQUERIDO'))
    return ', '.join(f"{' y '.join(cs)} {miles(m)}" for m, cs in sorted(por.items(), reverse=True))


def texto_espera(h):
    """Cada cuánto se puede usar una habilidad (D-627)."""
    if not D.es_habilidad(h):
        return ''
    otras = 'no la frena la espera de las otras' if D.hz(h, 'REMOVERPARALISIS') else f'{D.ESPERA_COMUN_MS // 1000} después de cualquier otra habilidad'
    return f"{D.hz(h, 'ESPERAMS') // 1000} segundos para volver a usarla; {otras}"


def texto_efecto(h):
    """El efecto en palabras; completa lo que `D.efecto_hechizo` resume como "utilidad"."""
    out = [t for t in D.efecto_hechizo(h).split(', ') if t != 'utilidad']
    for k, t in (('SUBEFU', 'fuerza'), ('SUBEAG', 'agilidad')):
        if D.hz(h, k):
            a, b = D.hz(h, 'MIN' + k[4:]), D.hz(h, 'MAX' + k[4:])
            out.append(f"{'+' if D.hz(h, k) == 1 else '−'}{a if a == b else f'{a}–{b}'} de {t}")
    if D.hz(h, 'MINDEF'):
        out.append(f"{'+' if D.hz(h, 'MINDEF') > 0 else '−'}{abs(D.hz(h, 'MINDEF'))} de defensa")
    if D.hz(h, 'RESISTENCIAMAGICA'):
        out.append(f"+{D.hz(h, 'RESISTENCIAMAGICA')} de resistencia mágica")
    for k, t in (('ENVENENA', 'envenena'), ('DESENCANTAR', 'saca los efectos mágicos'), ('TELEPORTMAP', 'abre un portal'), ('INDICEDEITEM', 'hace aparecer comida o bebida'),
                 ('REMUEVEINVISIBILIDADPARCIAL', 'muestra a los invisibles'), ('RESUCITAFAMILIAR', 'revive a la mascota')):
        if D.hz(h, k):
            out.append(t)
    return ', '.join(out) or 'utilidad'


ORDEN_GUIAS = ['cuenta.md', 'controles.md', 'comandos.md', 'facciones.md', 'trabajo.md', 'monturas.md', 'jefes.md', 'clanes.md']


def revisar_enlaces(s):
    """Cada enlace o imagen interna tiene que existir."""
    mal = set()
    for ruta, doc in s.paginas.items():
        base = os.path.dirname(ruta)
        ids = set(re.findall(r' id="([^"]+)"', doc))
        for u in re.findall(r'(?:href|src)="([^"]+)"', doc):
            if re.match(r'(https?:|mailto:|data:)', u):
                continue
            camino, _, frag = u.split('?')[0].partition('#')
            if not camino:
                if frag not in ids:
                    mal.add((ruta, u))
                continue
            d = os.path.normpath(os.path.join(base, camino))
            if d not in s.paginas and not os.path.exists(os.path.join(s.salida, d)):
                mal.add((ruta, u))
            elif frag and d in s.paginas and f' id="{frag}"' not in s.paginas[d]:
                mal.add((ruta, u))
    return sorted(mal)


def main():
    ap = argparse.ArgumentParser(description='Arma la web y la wiki de LegionAO.')
    ap.add_argument('--cliente', required=True)
    ap.add_argument('--salida', required=True)
    ap.add_argument('--descarga', help='JSON {"url","peso","version"} con el ZIP del cliente; sin esto el botón avisa que falta')
    ap.add_argument('--discord', default='')
    ap.add_argument('--base', default='', help='dirección pública de la web, terminada en /')
    ap.add_argument('--reusar', action='store_true', help='para probar cambios de texto o estilo: no vuelve a dibujar los mapas si ya están')
    a = ap.parse_args()
    t0 = time.time()
    viejo = revisar_al_dia.textos()
    if viejo:
        raise SystemExit('Las guías dicen algo que ya no es así:\n' + '\n'.join(viejo))
    if os.path.isdir(a.salida) and not a.reusar:
        if os.listdir(a.salida) and not os.path.exists(os.path.join(a.salida, 'sitio.js')):
            raise SystemExit(f'{a.salida} no está vacía y no es una web generada: no la piso.')
        shutil.rmtree(a.salida)
    os.makedirs(a.salida, exist_ok=True)
    s = Sitio(a.salida, json.loads(a.descarga) if a.descarga else None, a.discord or None, a.base)
    for f in os.listdir(os.path.join(AQUI, 'estatico')):
        p = os.path.join(AQUI, 'estatico', f)
        if os.path.isdir(p):
            shutil.copytree(p, os.path.join(a.salida, f), dirs_exist_ok=True)
        else:
            shutil.copy(p, a.salida)
    letra = os.path.join(SRV, 'crates', 'ao-client', 'assets', 'clasica', 'logo')
    os.makedirs(os.path.join(a.salida, 'letras'), exist_ok=True)
    for f in ('AlmendraSC-Regular.ttf', 'OFL-AlmendraSC.txt'):
        shutil.copy(os.path.join(letra, f), os.path.join(a.salida, 'letras'))
    Image.open(os.path.join(os.path.dirname(letra), 'panel-madera.jpg')).save(os.path.join(a.salida, 'img', 'madera.webp'), quality=82)
    w = Wiki(s, a.cliente, a.reusar)
    w.revisar_guias()
    w.dibujar_mapas()
    print(f'mapas {time.time() - t0:.0f} s')
    for i in sorted(w.objetos):
        w.pagina_objeto(i)
    w.indice_objetos()
    for n in sorted(w.npcs):
        w.pagina_npc(n)
    w.indice_npcs()
    w.paginas_hechizos()
    w.paginas_clases()
    for m in sorted(w.mapas):
        w.pagina_mapa(m)
    w.indice_mapas()
    w.pagina_oficios()
    cofre.pagina(w)
    w.guias()
    w.portada_wiki()
    import portada
    portada.armar(w, LEMA)
    s.escribir()
    with open(os.path.join(a.salida, 'buscar.json'), 'w', encoding='utf-8') as f:
        json.dump(sorted(s.buscar), f, ensure_ascii=False, separators=(',', ':'))
    open(os.path.join(a.salida, '.nojekyll'), 'w').close()
    mal = revisar_enlaces(s)
    for m in mal[:40]:
        print('enlace roto:', *m)
    print(f'{len(s.paginas)} páginas, {len(s.imagenes)} imágenes, {len(s.buscar)} entradas del buscador, {time.time() - t0:.0f} s')
    return 1 if mal else 0


if __name__ == '__main__':
    sys.exit(main())
