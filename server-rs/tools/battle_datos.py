#!/usr/bin/env python3
"""Generador de las tablas del modo Battlemap (`datos-editados/Dat/Battle.dat`).

    python3 server-rs/tools/battle_datos.py            # reescribe los bloques generados
    python3 server-rs/tools/battle_datos.py --revisar  # no escribe: avisa si quedaron viejos (sale con 1)
    python3 server-rs/tools/battle_datos.py --md       # además imprime las tablas en Markdown

`Battle.dat` se edita a mano salvo lo que está entre `' <generado: X>` y `' </generado: X>`, que
sale de `obj.dat`, `NPCs.dat`, `Hechizos.dat` y las recetas de los oficios con las mismas reglas
del juego (`guia_datos.py`: clase con `clases_prohibidas_v09`, raza, bajos). Volver a correrlo
después de agregar o cambiar equipo. Bloques:

- KIT: equipo inicial de cada clase, altos y bajos: lo mejor de la tienda del mundo hasta el
  nivel 40 en cada lugar (PLAN-BATTLEMAP 2.2).
- HECHIZOS: los que aprende cada clase al crearse, en el orden del libro. El libro tiene 35
  lugares y algunas clases pueden aprender más de 60: quedan afuera las invocaciones (menos la de
  `DE_EQUIPOS`), los
  viajes, materializar, los escalones viejos de la escalera de caza y, si hace falta, las
  metamorfosis, resucitar y los de daño más flojos. Las clases sin maná llevan sólo sus
  habilidades (D-627); el Paladín y el Asesino, las suyas además de los hechizos.
- PRECIOS: monedas de batalla de cada pieza fabricada de nivel 30 o más (4.5):
  Base x 2^((nivel - 30) / 6,2) redondeado a 50; cabeza y escudo, la mitad.
- TIENDA n: lo que vende cada intendente (hasta 50 objetos, D-441).

También arma la "Guía del Battle" del cliente (`guia`, D-497), que `guia_datos.py --json` suma a la suya.
"""
import os
import re
import sys

import guia_datos as G

RUTA = os.path.join(G.ED, 'Dat', 'Battle.dat')
COMBATE = [2, 1, 6, 7, 18, 4, 5, 3, 9, 8, 10, 17]
MAX_HECHIZOS = 35      # MAXUSERHECHIZOS
# Para las batallas por equipos (D-510): resucitar y una criatura por clase, aunque haya que dejar
# afuera algún hechizo de daño flojo.
DE_EQUIPOS = {1: [54, 28], 2: [26], 6: [11, 80], 7: [11, 27], 18: [11, 96]}
MAX_TIENDA = 50        # MAX_NPC_INVENTORY_SLOTS (D-441)
PRECIO_BASE, NIVEL_BASE, DUPLICA, REDONDEO = 300, 30, 6.2, 50


def clave(c):
    return G._sin_tildes(G.CLAVE_BAL[c])


# ------------------------------------------------------------------ kit
def kit(c, bajo):
    """[cuerpo, cabeza, escudo, arma] de tienda; `None` en lo que esa clase no usa."""
    arma = de_tienda(c, 'Arma', bajo)
    # Con un arma de dos manos (arcos) van los escudos livianos para dos manos (`DosManos=1`).
    escudo = de_tienda(c, 'Escudo', bajo, dos_manos=bool(arma and G.g(arma, 'DOSMANOS')))
    return [de_tienda(c, 'Cuerpo', bajo), de_tienda(c, 'Cabeza', bajo), escudo, arma]


def de_tienda(c, slot, bajo, dos_manos=False):
    cand = [i for i in G.OBJ
            if G.candidato(i, c, slot, bajo) and G.en_tienda(i) and i not in G.CRAFT
            and G.nivel_min(i) <= 40]
    if slot == 'Arma' and G.ROL_ARMA.get(c) == 'baculo':
        cand = [i for i in cand if G.tipo_arma(i) == 'baculo']
    if dos_manos:
        cand = [i for i in cand if G.g(i, 'DOSMANOS')]
    if not cand:
        return None
    return max(cand, key=lambda i: (G.puntaje(i, slot, c), -i))


# ------------------------------------------------------------------ hechizos
def _quita_en_cadena(h, vistos=()):
    out = set()
    for r in re.findall(r'\d+', G.HZ.get(h, {}).get('REEMPLAZA', '')):
        r = int(r)
        if r not in vistos and r != h:
            out |= {r} | _quita_en_cadena(r, vistos + (h,))
    return out


def _tipo(h):
    """Orden en el libro: control, movilidad, curas, daño, mejoras, el resto."""
    hz = G.hz
    if hz(h, 'INVOCA'):
        return 6
    if hz(h, 'PARALIZA') or hz(h, 'INMOVILIZA') or hz(h, 'REMOVERPARALISIS'):
        return 0
    if hz(h, 'INVISIBILIDAD') or 'invisib' in G.HZ[h].get('NOMBRE', '').lower():
        return 1
    if hz(h, 'SUBEHP') == 1 or hz(h, 'CURAVENENO') or hz(h, 'CURAPCT'):
        return 2
    if G.es_habilidad(h):
        return 4
    if hz(h, 'SUBEHP') == 2:
        return 3
    if hz(h, 'SUBEAGILIDAD') == 1 or hz(h, 'SUBEFUERZA') == 1:
        return 4
    if hz(h, 'REVIVIR'):
        return 6
    return 5


def _afuera(h):
    n = G._sin_tildes(G.HZ[h].get('NOMBRE', ''))
    control = G.hz(h, 'PARALIZA') or G.hz(h, 'INMOVILIZA')
    # D-523: los de niveles bajos (Enredar, Traba, Soltarse) y Paralizar, que es sólo para criaturas.
    # En el Battle no hay familiares; Palabra sagrada y Aura sagrada no entraron nunca al libro del Clérigo.
    if G.hz(h, 'RESUCITAFAMILIAR') or h in (68, 70):
        return True
    if G.hz(h, 'NIVELMAXIMO') or (control and (G.hz(h, 'DURACIONMS') or G.hz(h, 'TARGET') == 2)):
        return True
    return bool(G.hz(h, 'INVOCA') or 'INVOCAR' in n or 'MATERIALIZAR' in n or 'PORTAL' in n
                or 'LLAMADO' in n or 'IMPLORAR' in n or 'MOSQUITOS' in n or 'MASCOTA' in n)


def hechizos(c):
    sin_mana = G.mana(c, 60) <= 0
    todos = {h for i, h in G.PERGAMINOS.items()
             if G.clase_puede(i, c) and G.en_tienda(i) and h in G.HZ
             and (h in DE_EQUIPOS.get(c, []) or not _afuera(h))
             and (G.es_habilidad(h) or not sin_mana)}
    assert set(DE_EQUIPOS.get(c, [])) <= todos, f'clase {c}: un hechizo de equipos que no puede aprender'
    viejos = set()
    for h in todos:
        viejos |= _quita_en_cadena(h)
    todos -= viejos
    fuerza = lambda h: G.hz(h, 'MAXHP') if G.hz(h, 'SUBEHP') else 0
    orden = sorted(todos, key=lambda h: (_tipo(h), -fuerza(h), h))
    while len(orden) > MAX_HECHIZOS:
        libres = [h for h in orden if h not in DE_EQUIPOS.get(c, [])]
        if any(G.es_habilidad(h) for h in orden):  # D-627: el Paladín no pierde el Resucitar ni una habilidad
            libres = [h for h in orden if _tipo(h) == 3]
        sobra = ([h for h in libres if 'METAMORFOSIS' in G._sin_tildes(G.HZ[h]['NOMBRE'])]
                 or [h for h in libres if _tipo(h) == 6] or [h for h in libres if _tipo(h) == 3])
        orden.remove(sobra[-1])
    return orden


# ------------------------------------------------------------------ precios y tiendas
def vendibles():
    return sorted(i for i in G.CRAFT
                  if G.nivel_min(i) >= NIVEL_BASE and not G.en_tienda(i)
                  and G.ranura(i) in ('Cuerpo', 'Cabeza', 'Escudo', 'Arma', 'Nudillos')
                  and not G.ejercito(i) and not G.g(i, 'NEWBIE')
                  and not G.OBJ[i].get('MATAFAMILIA', '').strip())


def _red(x):
    return int(x / REDONDEO + 0.5) * REDONDEO


def precio(i):
    entero = _red(PRECIO_BASE * 2 ** ((G.nivel_min(i) - NIVEL_BASE) / DUPLICA))
    return entero if G.ranura(i) in ('Cuerpo', 'Arma', 'Nudillos') else _red(entero / 2)


def tienda_de(i):
    """1 armas, 2 armaduras de placas, 3 túnicas y cueros, 4 cascos, gorros y escudos."""
    r = G.ranura(i)
    if r in ('Arma', 'Nudillos'):
        return 1
    if r != 'Cuerpo':
        return 4
    liviana = G.clase_puede(i, 2) or G.clase_puede(i, 4) or not G.clase_puede(i, 3)
    return 3 if liviana else 2


def tiendas():
    t = {1: [], 2: [], 3: [], 4: []}
    for i in vendibles():
        t[tienda_de(i)].append(i)
    orden = {'Cuerpo': 0, 'Cabeza': 1, 'Escudo': 2, 'Arma': 0, 'Nudillos': 1}
    for v in t.values():
        v.sort(key=lambda i: (orden[G.ranura(i)], G.nivel_min(i), i))
        assert len(v) <= MAX_TIENDA, f'tienda con {len(v)} objetos'
    return t


# ------------------------------------------------------------------ bloques
def bloques():
    b = {}
    b['KIT'] = [f'{clave(c)}{suf}=' + ','.join(str(i) for i in kit(c, bajo) if i)
                for c in COMBATE for bajo, suf in ((False, ''), (True, '_BAJOS'))]
    b['HECHIZOS'] = [f'{clave(c)}=' + ','.join(map(str, hechizos(c))) for c in COMBATE if hechizos(c)]
    b['PRECIOS'] = [f'{i}={precio(i)}' for i in vendibles()]
    for n, objs in tiendas().items():
        b[f'TIENDA {n}'] = [f'NROITEMS={len(objs)}'] + [f'Obj{k}={i}-1' for k, i in enumerate(objs, 1)]
    return b


def aplicar(t):
    nl = '\r\n' if '\r\n' in t else '\n'
    for nombre, lineas in bloques().items():
        ini, fin = f"' <generado: {nombre}>", f"' </generado: {nombre}>"
        a, z = t.find(ini), t.find(fin)
        assert 0 <= a < z, f'falta el bloque {nombre} en Battle.dat'
        t = t[:a + len(ini)] + nl + ''.join(x + nl for x in lineas) + t[z:]
    return t


# ------------------------------------------------------------------ guía del cliente
RANURAS = ('Cuerpo', 'Cuerpo (bajos)', 'Cabeza', 'Escudo', 'Arma')


DIAS = ['Los lunes', 'Los martes', 'Los miércoles', 'Los jueves', 'Los viernes', 'Los sábados', 'Los domingos']


def _miles(n):
    return f'{n:,}'.replace(',', '.')


def _parte(pct):
    return {100: 'todo', 50: 'la mitad', 25: 'un cuarto', 0: 'nada'}.get(pct, f'el {pct} %')


def paginas(b):
    """Los textos de la guía, con los números de `Battle.dat` (`b`: sección -> {CLAVE: valor})."""
    def n(sec, k):
        return int(b[sec][k.upper()])
    m = lambda k: n('MONEDAS', k)
    a = lambda k: n('ABUSO', k)
    tope = n('NOVATOS', 'PoderMaximo')
    rachas = [x.split(':') for x in b['MONEDAS']['RACHAS'].split(',')]
    victima = [int(x) for x in b['ABUSO']['MISMAVICTIMAPCT'].split(',')]
    lista = lambda v: ' y '.join([', '.join(v[:-1]), v[-1]]) if len(v) > 1 else v[0]
    pelear = [
        'En la base no hay peleas. El Guía de Batalla (doble clic) te lleva al Coliseo, todos contra todos; el Guía '
        f'de Novatos, a uno para los que tienen {tope // 100},{tope % 100:02} o menos de poder de equipo.',
        f"Al aparecer tenés {n('COLISEO', 'ProteccionSeg')} segundos en los que no te pueden dañar. Se cortan si atacás.",
        f"Al morir no perdés nada: a los {n('COLISEO', 'FantasmaSeg')} segundos volvés a la base, entero y con las "
        'pociones y las flechas repuestas.',
        f"Con {a('AusenteSeg') // 60} minutos sin hacer nada en una pelea volvés solo a la base.",
        'El poder de equipo es el promedio de lo que llevás puesto: 0 con lo de tienda, 4 con todo Sacro IV.',
    ]
    ganar = [
        ('Matar a alguien', str(m('Base'))),
        (f"Si tiene mejor equipo, por cada punto de poder de diferencia (hasta +{m('EquipoMasTope')} %)", f"+{m('EquipoMasPct')} %"),
        (f"Si tiene peor equipo, por cada punto (hasta -{m('EquipoMenosTope')} %)", f"-{m('EquipoMenosPct')} %"),
        ('Ayudar en una muerte: daño, curar o sacar la parálisis', str(m('Asistencia'))),
        ('La primera muerte del día en todo el Battle', f"+{m('PrimeraSangre')}"),
        (f'{lista([r[0] for r in rachas])} muertes seguidas sin morir', lista([f'+{r[1]}' for r in rachas])),
        (f"Cortar una racha de {m('CortarRachaDesde')} o más: por cada muerte de esa racha (hasta {m('CortarRachaTope')})",
         f"+{m('CortarRachaPorMuerte')}"),
        (f"Matar al último que te mató, antes de {m('VenganzaMin')} minutos", f"+{m('Venganza')}"),
    ]
    menos = [
        (f"Matar otra vez a la misma persona en {a('MismaVictimaMin')} minutos",
         lista([_parte(x) for x in victima[1:]])),
        (f"Matar a alguien que apareció hace menos de {m('RecienAparecidoSeg')} segundos", _parte(m('RecienAparecidoPct'))),
        (f"Matar a un personaje con menos de {a('NuevoMin') // 60} horas de juego", _parte(a('NuevoPct'))),
        (f"Pasadas las {_miles(a('TopeDiario'))} monedas del día (empieza a las {a('HoraReinicio')} de la mañana)",
         _parte(a('TopeDiarioPct'))),
        ('Matar a alguien que está quieto o que no peleó', 'nada'),
        ('Matarse por turnos entre dos, o entre personajes de la misma cuenta o conexión', 'nada'),
    ]
    c, e = (lambda k: n('COLAS', k)), (lambda k: n('EQUIPOS', k))
    r = lambda k: n('ARENAS', k)
    f, k = (lambda x: n('BANDERA', x)), (lambda x: n('COLINA', x))
    o, g = (lambda x: n('TORNEO', x)), (lambda x: n('BANDOS', x))
    q = lambda x: n('CLANES', x)
    duracion = lambda s: 'un minuto' if s == 60 else f'{s} segundos'
    horas = b['EVENTOS']['HORAS'].split(',')
    partidas = [
        ('Arenas de 1 contra 1 y de 2 contra 2', [
            'Con el botón Partidas, /COLA o el Maestro de Arenas de la base te anotás y seguís con lo tuyo. Cuando hay '
            'rivales parejos vas directo a la arena.',
            f"Gana el que se lleva {r('RondasParaGanar')} rondas. En cada una arrancan enteros, después de "
            f"{c('CuentaSeg')} segundos de cuenta. Si pasan {r('RondaSeg') // 60} minutos, la ronda es del que tiene más vida.",
            'Al 2 contra 2 podés ir con tu grupo de dos, o solo y te toca un compañero.',
            f"El Elo mide qué tan bien jugás las arenas: empieza en {_miles(r('EloInicial'))} cada temporada, sube al ganar y "
            f"baja al perder. Con {r('MinimoRanking')} partidas entrás en el ranking.",
            f"Ganar da {r('Ganar')} monedas y perder, {r('Perder')}. Contra el mismo rival cuentan {r('MismoRivalDia')} partidas "
            'por día.']),
        ('Batallas por equipos', [
            f"De {e('Minimo') // 2} contra {e('Minimo') // 2} a {e('Maximo') // 2} contra {e('Maximo') // 2}. Gana el equipo que "
            f"llega a {e('Meta')} muertes, o el que tiene más a los {e('DuracionSeg') // 60} minutos.",
            f"Al morir volvés a los {e('FantasmaSeg')} segundos en la base de tu equipo, o antes si un compañero te resucita. "
            'Es el único lugar del Battle, junto con los eventos, donde se puede resucitar e invocar criaturas.',
            f"Las muertes pagan como en el Coliseo. Además, ganar da {e('Ganar')} monedas, empatar {e('Empatar')} y perder "
            f"{e('Perder')}, si estuviste al menos la mitad del tiempo.",
            f"El que abandona no puede anotarse en ninguna cola por {c('PenaMin')} minutos."]),
        (f"Eventos: todos los días a las {lista([str(h) for h in horas])}", [
            f"Se turnan la batalla por la bandera y la batalla por la colina. {n('EVENTOS', 'AnotarseMin')} minutos antes se "
            'avisa y se abre la inscripción en Partidas o con /COLA BANDERA y /COLA COLINA.',
            f"Bandera: de {f('Minimo') // 2} contra {f('Minimo') // 2} a {f('Maximo') // 2} contra {f('Maximo') // 2}. Pasá al "
            f"lado de la del rival y llevala al lado de la tuya, que tiene que estar en su lugar. Gana el que junta {f('Meta')}.",
            'El que la lleva no puede hacerse invisible ni ocultarse, y si muere se le cae. Tocá la tuya para devolverla: '
            f"si no, vuelve sola a los {f('VuelveSeg')} segundos.",
            f"Colina: de {k('Minimo') // 2} contra {k('Minimo') // 2} a {k('Maximo') // 2} contra {k('Maximo') // 2}. Un punto "
            f"cada {k('PuntoSeg')} segundos si tu equipo está en la zona marcada sin enemigos adentro. Gana el que llega a "
            f"{k('Meta')}. Los invisibles y los ocultos no cuentan.",
            f"Duran hasta {f('DuracionSeg') // 60} minutos. Bandera: ganar da {f('Ganar')} monedas y perder {f('Perder')}, más "
            f"{f('Capturar')} por cada una que llevás y {f('Devolver')} por recuperar la tuya. Colina: {k('Ganar')} y "
            f"{k('Perder')}, más una cada {k('MonedaSeg')} segundos adentro."]),
        (f"Torneo: todos los días a las {lista(b['TORNEO']['HORAS'].split(','))}", [
            f"De 1 contra 1, por eliminación y al mejor de tres rondas. {o('AnotarseMin')} minutos antes se abre la inscripción "
            f"en Partidas o con /TORNEO: sale {_miles(o('Inscripcion'))} monedas y entran {o('Cupos')}.",
            f"El campeón se lleva lo que pagaron todos menos el {o('CasaPct')} %. No mueve el Elo.",
            f"Si no se juntan {o('Minimo')}, o si te borrás o te desconectás antes de que empiece, se te devuelve.",
            f"Entre pelea y pelea andá donde quieras. Cuando te toca tenés que estar en la base o en el Coliseo, vivo y sin "
            f"pelear: se te espera {duracion(o('EsperaSeg'))} y después pasa el rival."]),
        ('Guerra de bandos', [
            'Con /BANDO elegís el Alba o el Ocaso por toda la temporada. La primera vez no sale nada; cambiarse sale '
            f"{_miles(g('Cambio'))} monedas y se pierde lo que aportaste. Al que ya tiene {g('Ventaja')} más que el otro no se puede entrar.",
            f"Suman para tu bando: cada muerte que paga de uno del otro, {g('Muerte')}; ganarle a uno del otro una arena, "
            f"{g('Arenas')}; una batalla por equipos, {g('Equipos')}; un evento, {g('Evento')}; y ganar el torneo, {g('Torneo')}. "
            f"Hasta {g('TopeDiario')} por día cada uno.",
            f"{DIAS[g('Dia') - 1]} a las {g('Hora')} hay batalla de bandos: por equipos, todos los del Alba contra los del Ocaso. "
            f"El que gana suma {g('Batalla')} de una vez.",
            f"El lunes a las 6 se cierra la semana. En el que ganó, los que aportaron {g('Minimo')} o más cobran "
            f"{_miles(g('Premio'))} monedas; si empatan, {_miles(g('Empate'))} para los dos.",
            f"El que gana más semanas en la temporada les da un título a los que aportaron {g('MinimoTemporada')} o más."]),
        ('Clanes', [
            f"Con /CLAN fundás uno por {_miles(q('Precio'))} monedas o pedís entrar al que quieras. Entran {q('Miembros')}, con un "
            f"líder y hasta {q('Oficiales')} oficiales, que invitan, aceptan y desafían. No tienen nada que ver con los del Mundo.",
            f"Suman para tu clan: cada muerte que paga de uno de afuera, {g('Muerte')}; ganar una arena, {g('Arenas')}; una batalla "
            f"por equipos, {g('Equipos')}; un evento o un desafío, {g('Evento')}; y el torneo, {g('Torneo')}. Hasta "
            f"{g('TopeDiario')} por día cada uno.",
            f"Desafíos de clan contra clan, de {q('LadoMinimo')} contra {q('LadoMinimo')} a {q('LadoMaximo')} contra "
            f"{q('LadoMaximo')}: gana el que llega a {q('MuertesPorJugador')} muertes por cada uno que pelea de un lado. Mueven el "
            f"Elo de los clanes, {['', 'una vez', 'dos veces', 'tres veces'][q('VecesPorDia')]} por día contra el mismo.",
            f"El que más suma en la temporada les da un título a los que aportaron {q('MinimoTemporada')} o más. Los puntos quedan "
            'en el clan aunque te vayas.']),
        ('En todas', [
            f"La primera victoria del día en cada modo da {c('PrimeraVictoria')} monedas más.",
            'Tus compañeros tienen el nombre en verde y los rivales en rojo. Con Tab ves el marcador completo.',
            '/ABANDONAR te saca de la partida, y la perdés.']),
    ]
    titulos = [int(v.rsplit(',', 1)[1]) for k, v in b['TITULOS'].items() if k[1:].isdigit()]
    colores = {int(v.rsplit(',', 1)[1]) for k, v in b['COLORES'].items() if k[1:].isdigit()}
    temporadas = [
        f"Cada temporada dura {n('TEMPORADA', 'Semanas')} semanas y termina un lunes a las 6. Con /TEMPORADA ves cuándo.",
        f"Se llevan un título los tres primeros en muertes (con {n('TEMPORADA', 'MinimoMuertes')} o más) y en cada arena, y "
        'el mejor de cada clase. También, el nombre dorado durante la temporada siguiente.',
        'Auras: esos tres primeros llevan además una de oro, plata o bronce toda la temporada siguiente. Los lunes, los '
        f"tres que más mataron en la semana (con {n('AURAS', 'MinimoSemana')} o más) se ponen la violeta hasta el otro lunes.",
        'Al terminar, las tablas arrancan de cero y tu Elo queda a mitad de camino. El personaje, el equipo y las monedas '
        'no se tocan.',
        f"Con /TITULOS o el Heraldo de la base elegís qué llevás. También se compran: títulos de {_miles(min(titulos))} a "
        f"{_miles(max(titulos))} monedas y colores a {_miles(min(colores))}.",
        f"Ahí mismo te cambiás el nombre por {_miles(n('COLORES', 'CambioNombre'))} monedas. Se van con vos los números, los "
        'amigos y los títulos.',
    ]
    ayuda = [v.lstrip('* ') for k, v in b['AYUDA'].items()]
    return [
        {'titulo': 'Cómo se juega', 'secciones': [
            {'titulo': 'Pelear', 'lineas': [[x] for x in pelear]},
            {'titulo': 'Comandos y servicios', 'lineas': [[x] for x in ayuda if not x.startswith('/GUIA')]}]},
        {'titulo': 'Partidas', 'secciones': [{'titulo': t, 'lineas': [[x] for x in v]} for t, v in partidas]
         + [{'titulo': 'Temporadas, títulos y nombre', 'lineas': [[x] for x in temporadas]}]},
        {'titulo': 'Monedas', 'secciones': [
            {'titulo': 'Cuánto se gana', 'lineas': [list(x) for x in ganar]},
            {'titulo': 'Cuándo se cobra menos', 'lineas': [list(x) for x in menos]},
            {'titulo': 'Cabeza con precio', 'lineas': [[
                f"Con {m('CabezaDesde')} muertes seguidas se avisa a todos y se ve una bolsa sobre el personaje: es lo "
                'que cobra, además de la muerte, el que lo mate.']]}]},
    ]


def guia_de_clase(c, cortes):
    """Con qué nace la clase y lo mejor que le venden en cada escalón, si mejora lo del anterior."""
    kits = {bajo: dict(zip(('Cuerpo', 'Cabeza', 'Escudo', 'Arma'), kit(c, bajo))) for bajo in (False, True)}
    actual = {s: kits[s == 'Cuerpo (bajos)'][s.split(' ')[0]] for s in RANURAS}
    d = {'numero': c, 'kit': {s: i for s, i in actual.items() if i}, 'escalones': []}
    ventas = vendibles()
    for desde, hasta in zip(cortes, cortes[1:] + [100]):
        equipo = {}
        for s in RANURAS:
            slot = s.split(' ')[0]
            cand = [i for i in ventas if desde <= G.nivel_min(i) < hasta and G.candidato(i, c, slot, s == 'Cuerpo (bajos)')]
            if not cand:
                continue
            i = max(cand, key=lambda i: (G.puntaje(i, slot, c), -i))
            if not actual[s] or G.puntaje(i, slot, c)[:3] > G.puntaje(actual[s], slot, c)[:3]:
                equipo[s] = actual[s] = i
        d['escalones'].append(equipo)
    return d


def guia():
    """La parte del battle de `Init/coverao-guia.json` (la escribe `guia_datos.py --json`) y los objetos
    que nombra."""
    b = G.ini(RUTA)
    clases = [guia_de_clase(c, [int(b['ESCALONES'][f'ESCALON{k}']) for k in range(1, 5)]) for c in sorted(COMBATE)]
    ventas = sorted({i for c in clases for e in c['escalones'] for i in e.values()})
    vende = {i: b[f'NPC{9000 + n}']['NAME'] for n, v in tiendas().items() for i in v}
    objetos = sorted(set(ventas) | {i for c in clases for i in c['kit'].values()})
    return {'paginas': paginas(b), 'clases': clases,
            'ventas': {str(i): {'monedas': precio(i), 'npc': vende[i]} for i in ventas}}, objetos


def md():
    print('| clase | cuerpo | cabeza | escudo | arma |\n|---|---|---|---|---|')
    for c in COMBATE:
        for bajo in (False, True):
            p = kit(c, bajo)
            print(f"| {G.CLASES[c]}{' (bajos)' if bajo else ''} | "
                  + ' | '.join(f'{G.nombre(i)} ({i})' if i else '—' for i in p) + ' |')
    print()
    for c in COMBATE:
        h = hechizos(c)
        print(f"- {G.CLASES[c]} ({len(h)}): " + ', '.join(G.HZ[x]['NOMBRE'].strip() for x in h))
    print()
    print('| nivel | cuerpo / arma | cabeza / escudo | piezas |\n|---|---|---|---|')
    v = vendibles()
    for n in sorted({G.nivel_min(i) for i in v}):
        e = _red(PRECIO_BASE * 2 ** ((n - NIVEL_BASE) / DUPLICA))
        print(f'| {n} | {e} | {_red(e / 2)} | ' + ', '.join(G.nombre(i) for i in v if G.nivel_min(i) == n) + ' |')


def main():
    t = open(RUTA, encoding='cp1252', newline='').read()
    nuevo = aplicar(t)
    if '--md' in sys.argv:
        md()
    if '--revisar' in sys.argv:
        if nuevo != t:
            print('Battle.dat quedó viejo: corré server-rs/tools/battle_datos.py', file=sys.stderr)
            sys.exit(1)
        print('Battle.dat al día')
        return
    if nuevo != t:
        open(RUTA, 'w', encoding='cp1252', newline='').write(nuevo)
    b = bloques()
    print(f"Battle.dat: {len(b['KIT'])} kits, {len(b['PRECIOS'])} precios, tiendas de "
          + ', '.join(str(len(v)) for v in tiendas().values()) + ' objetos')


if __name__ == '__main__':
    main()
