"""Sets temáticos fabricados (D-442): Silvestre (nivel 31), Volcánico (38), Celestial (40-41) y
Abisal (46), los hermanos del Set Glacial (D-434/D-437, `set_glacial.py`).

Correr con `python3 -I sets_tematicos.py [set ...]` desde esta carpeta (necesita Cliente/,
Pillow y numpy). No llama a PixelLab: usa las salidas ya generadas en `pixellab/<set>/` (bitforge;
los pedidos, semillas y costos están en `pixellab/<set>/costos_pixellab.log` y en
docs-migracion/GRAFICOS-NUEVOS.md, sección «Sets temáticos»), las limpia y las registra en
cliente-editado/. Si falta una salida de PixelLab usa el recoloreo solo (sirve para probar).

Por set, con el mismo método que el Glacial:

* cuerpos altos: PixelLab (bitforge) sobre el recoloreo del cuerpo base, pegado dentro de la
  silueta original (cada cuadro queda donde estaba) con la piel del original;
* cuerpos para bajos: recoloreo de la versión corta del cuerpo base (`RazaEnana=1`);
* casco, gorro, escudo y armas en la mano: recoloreo de un gráfico del cliente;
* íconos 32x32: PixelLab sobre el recoloreo del ícono del objeto base.

Cada set tiene sus huecos de números de gráfico (debajo del 24500 salvo el Abisal, en el hueco 27794-28099 del cliente) y de archivos; volver a correrlo reemplaza lo suyo y
deja lo demás.
"""
import sys, os; sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import aoidx as a
from recolor import ramp
from prueba_pixellab import a_rgb, color_mm, limpiar_icono, OUT
from set_glacial import tono, dentro, hoja, cortar, recolorear, anim_frames, celdas, CASCOS, ARMAS, ESCUDOS
from PIL import Image

AQUI = os.path.dirname(os.path.abspath(__file__))

# ------------------------------------------------------------------------------------- paletas
HOJA = ramp('0e1a0a', '1e3414', '2e5020', '46702e', '68923e', '94b85a', 'c8e08a')
CORTEZA = ramp('1a0e06', '2e1a0c', '4a2c16', '6a4424', '8e6236', 'b48a52')
MUSGO = ramp('101a0c', '223418', '3a5228', '587438', '7a9a4a')
ORO_VIEJO = ramp('2a200a', '5a4616', '8a7028', 'b89c44', 'e0cc78')

OBSIDIANA = ramp('08060a', '16121a', '261e2a', '3a2e3c', '524458', '6e6074')
LAVA = ramp('3a0a04', '7a1a06', 'b83a0a', 'e8680e', 'ffa020', 'ffe070')
CARBON = ramp('08060a', '16121a', '261e2a', '3a2e3c')
BRASA = ramp('1e0604', '3e0c06', '62160a', '8a2410', 'b03a14')

MARFIL = ramp('2a2a34', '5a5c6c', '9094a4', 'c0c4d0', 'e4e8f0', 'ffffff')
ORO = ramp('3a2606', '6e4a0e', 'a87a16', 'd8aa2a', 'f6d860', 'fff4b0')
CIELO = ramp('0e2a5a', '1e4a8e', '3a74c0', '6ca4e4', 'a8d4fa')

ABISMO = ramp('0a0614', '1a0e2e', '2e1a4e', '48287a', '6a3ea6', '9462d0')
MAREA = ramp('06201e', '0c3a38', '14605a', '22907e', '46c2a6', '8ae8d0')
HUESO = ramp('2a2630', '56505e', '8a8494', 'c0bccc')

# ----------------------------------------------------------------------------------- los sets
# Por pieza: (tipo, número de cuerpo/casco/escudo/arma, gráfico base, reglas de recoloreo,
# ajuste de tono). Tipos: 'alto' (cuerpo con PixelLab), 'bajo' (cuerpo corto recoloreado),
# 'casco', 'escudo', 'arma'. Los íconos: (gráfico base, reglas).
SETS = {
    'silvestre': dict(
        nombre='Silvestre', grh=[(20380, 20699)], arch=(19165, 19199),
        tono=dict(hue=100, sat=1.15, mezcla=0.0),
        piezas=[
            ('pesada', 'alto', 516, 107, {'gris': HOJA, 'rojo': CORTEZA, 'amarillo': ORO_VIEJO, 'marron': CORTEZA, 'azul': MUSGO}, 'Armadura de Placas Silvestres'),
            ('pesada_b', 'bajo', 517, 54, {'gris': HOJA, 'rojo': CORTEZA, 'amarillo': ORO_VIEJO, 'marron': CORTEZA, 'azul': MUSGO}, 'Armadura de Placas Silvestres (Bajos)'),
            ('tunica', 'alto', 518, 56, {'marron': MUSGO, 'verde': CORTEZA, 'gris': CORTEZA, 'amarillo': ORO_VIEJO}, 'Túnica Silvestre'),
            ('tunica_b', 'bajo', 519, 331, {'marron': MUSGO, 'verde': CORTEZA, 'gris': CORTEZA, 'amarillo': ORO_VIEJO}, 'Túnica Silvestre (Bajos)'),
            ('ligera', 'alto', 520, 243, {'marron': CORTEZA, 'rojo': HOJA, 'amarillo': HOJA, 'gris': MUSGO}, 'Armadura de Cuero Silvestre'),
            ('ligera_b', 'bajo', 521, 431, {'marron': CORTEZA, 'rojo': HOJA, 'amarillo': HOJA, 'gris': MUSGO}, 'Armadura de Cuero Silvestre (Bajos)'),
            ('casco', 'casco', 46, 22, {'gris': CORTEZA, 'amarillo': HOJA, 'marron': CORTEZA, 'piel': CORTEZA}, 'Yelmo Silvestre'),
            ('gorro', 'casco', 47, 16, {'gris': HOJA, 'violeta': HOJA, 'azul': HOJA, 'amarillo': ORO_VIEJO, 'marron': CORTEZA}, 'Gorro Silvestre'),
            ('escudo', 'escudo', 34, 15, {'marron': CORTEZA, 'rojo': HOJA, 'amarillo': HOJA, 'gris': MUSGO, 'piel': CORTEZA}, 'Escudo Silvestre'),
            ('espada', 'arma', 36, 4, {'gris': HOJA, 'amarillo': ORO_VIEJO, 'marron': CORTEZA, 'azul': HOJA}, 'Espada Silvestre'),
            ('baculo', 'arma', 37, 16, {'marron': CORTEZA, 'rojo': HOJA, 'amarillo': HOJA, 'gris': MUSGO, 'piel': CORTEZA}, 'Báculo Silvestre'),
            ('arco', 'arma', 38, 7, {'marron': CORTEZA, 'amarillo': HOJA, 'verde': HOJA, 'gris': MUSGO, 'piel': CORTEZA, 'rojo': HOJA}, 'Arco Silvestre'),
        ],
        iconos={
            'pesada': (773, {'gris': HOJA, 'rojo': CORTEZA, 'amarillo': ORO_VIEJO, 'marron': CORTEZA, 'azul': MUSGO, 'piel': ORO_VIEJO}),
            'tunica': (681, {'marron': MUSGO, 'verde': CORTEZA, 'gris': CORTEZA, 'amarillo': ORO_VIEJO}),
            'ligera': (933, {'marron': CORTEZA, 'rojo': HOJA, 'amarillo': HOJA, 'gris': MUSGO, 'piel': HOJA}),
            'casco': (990, {'gris': CORTEZA, 'amarillo': HOJA, 'marron': CORTEZA}),
            'gorro': (19340, {'gris': HOJA, 'violeta': HOJA, 'azul': HOJA, 'amarillo': ORO_VIEJO}),
            'escudo': (985, {'marron': CORTEZA, 'rojo': HOJA, 'amarillo': HOJA, 'gris': MUSGO, 'piel': CORTEZA}),
            'espada': (713, {'gris': HOJA, 'amarillo': ORO_VIEJO, 'marron': CORTEZA, 'azul': HOJA}),
            'baculo': (873, {'marron': CORTEZA, 'rojo': HOJA, 'amarillo': HOJA, 'gris': MUSGO, 'piel': CORTEZA}),
            'arco': (989, {'marron': CORTEZA, 'amarillo': HOJA, 'verde': HOJA, 'gris': MUSGO, 'piel': CORTEZA, 'rojo': HOJA}),
        },
        prompts={
            'pesada': 'headless knight body in heavy druidic plate armor made of dark green enameled plates and polished bark, leaf shaped pauldrons, vines and old gold trim, brown leather belts, mossy green chainmail skirt',
            'tunica': 'headless druid mage body in a long moss green robe with embroidered golden leaves, brown bark colored mantle, braided vine belt',
            'ligera': 'headless ranger body in light leather armor of brown bark leather with green leaf scale plates, fur trim, vine straps',
            'casco': 'helmet of dark wood bark with antler horns and green leaves',
            'gorro': 'pointed wizard hat of moss green felt with a band of golden leaves',
            'escudo': 'round wooden shield of dark bark with a green leaf emblem and brown leather rim',
            'espada': 'sword with a jade green leaf shaped blade, old gold crossguard and wooden grip wrapped in vines',
            'baculo': 'druid staff of twisted dark wood with a glowing green leaf crystal on top, diagonal',
            'arco': 'longbow of dark living wood with small green leaves growing on the limbs, vine wrapped grip',
        },
    ),
    'volcanico': dict(
        nombre='Volcánico', grh=[(24091, 24380)], arch=(19200, 19234),
        tono=dict(hue=12, sat=1.35, mezcla=0.7),
        piezas=[
            ('pesada', 'alto', 522, 338, {'gris': OBSIDIANA, 'azul': LAVA, 'verde': LAVA, 'violeta': LAVA, 'amarillo': LAVA, 'rojo': LAVA}, 'Armadura de Placas Volcánicas'),
            ('pesada_b', 'bajo', 523, 339, {'gris': OBSIDIANA, 'azul': LAVA, 'verde': LAVA, 'violeta': LAVA, 'amarillo': LAVA, 'rojo': LAVA}, 'Armadura de Placas Volcánicas (Bajos)'),
            ('tunica', 'alto', 524, 268, {'gris': OBSIDIANA, 'amarillo': LAVA, 'marron': BRASA, 'rojo': LAVA}, 'Túnica Volcánica'),
            ('tunica_b', 'bajo', 525, 135, {'rojo': OBSIDIANA, 'verde': LAVA, 'amarillo': LAVA, 'gris': OBSIDIANA}, 'Túnica Volcánica (Bajos)'),
            ('ligera', 'alto', 526, 281, {'gris': CARBON, 'marron': LAVA, 'amarillo': LAVA, 'rojo': LAVA, 'azul': LAVA}, 'Armadura de Cuero Volcánico'),
            ('ligera_b', 'bajo', 527, 254, {'marron': OBSIDIANA, 'gris': LAVA, 'amarillo': LAVA, 'rojo': LAVA}, 'Armadura de Cuero Volcánico (Bajos)'),
            ('casco', 'casco', 48, 29, {'gris': OBSIDIANA, 'azul': LAVA, 'violeta': LAVA, 'rojo': LAVA, 'amarillo': LAVA, 'marron': LAVA}, 'Yelmo Volcánico'),
            ('gorro', 'casco', 49, 14, {'rojo': LAVA, 'marron': OBSIDIANA, 'amarillo': LAVA, 'gris': OBSIDIANA}, 'Gorro Volcánico'),
            ('escudo', 'escudo', 35, 7, {'gris': OBSIDIANA, 'rojo': LAVA, 'amarillo': LAVA, 'marron': LAVA, 'azul': LAVA, 'verde': LAVA}, 'Escudo Volcánico'),
            ('baculo', 'arma', 39, 24, {'marron': OBSIDIANA, 'rojo': LAVA, 'amarillo': LAVA, 'gris': OBSIDIANA, 'piel': OBSIDIANA}, 'Báculo Volcánico'),
            ('arco', 'arma', 40, 7, {'marron': OBSIDIANA, 'rojo': LAVA, 'amarillo': LAVA, 'gris': LAVA, 'piel': OBSIDIANA, 'verde': LAVA}, 'Arco Volcánico'),
        ],
        iconos={
            'pesada': (6879, {'gris': OBSIDIANA, 'azul': LAVA, 'verde': LAVA, 'violeta': LAVA, 'amarillo': LAVA}),
            'tunica': (1048, {'gris': OBSIDIANA, 'amarillo': LAVA, 'marron': BRASA, 'rojo': LAVA}),
            'ligera': (17509, {'gris': CARBON, 'marron': LAVA, 'amarillo': LAVA, 'rojo': LAVA, 'piel': LAVA}),
            'casco': (21710, {'gris': OBSIDIANA, 'azul': LAVA, 'violeta': LAVA, 'rojo': LAVA, 'amarillo': LAVA}),
            'gorro': (17514, {'rojo': LAVA, 'marron': OBSIDIANA, 'amarillo': LAVA, 'gris': OBSIDIANA}),
            'escudo': (996, {'gris': OBSIDIANA, 'rojo': LAVA, 'amarillo': LAVA, 'marron': LAVA, 'verde': LAVA}),
            'baculo': (19592, {'marron': OBSIDIANA, 'rojo': LAVA, 'amarillo': LAVA, 'gris': OBSIDIANA, 'piel': OBSIDIANA}),
            'arco': (989, {'marron': OBSIDIANA, 'rojo': LAVA, 'amarillo': LAVA, 'gris': LAVA, 'piel': OBSIDIANA, 'verde': LAVA}),
        },
        prompts={
            'pesada': 'headless knight body in heavy volcanic plate armor of black obsidian plates with glowing orange lava cracks, spiked pauldrons, ember red glow between the plates, charcoal chainmail skirt',
            'tunica': 'headless fire mage body in a long black robe with glowing orange lava runes and ember red trim, smoldering hem',
            'ligera': 'headless body in light armor of charred black leather with glowing orange lava seams and ember red buckles',
            'casco': 'spiked helmet of black obsidian with glowing orange lava cracks',
            'gorro': 'pointed wizard hat of black cloth with glowing orange lava stripes and ember tip',
            'escudo': 'spiked shield of black obsidian with glowing orange lava cracks and a burning emblem',
            'baculo': 'fire mage staff of black obsidian with a glowing orange lava orb on top, diagonal',
            'arco': 'recurve bow of black obsidian with glowing orange lava veins on the limbs',
        },
    ),
    'celestial': dict(
        nombre='Celestial', grh=[(20700, 20899), (24381, 24499)], arch=(19235, 19269),
        tono=dict(hue=45, sat=1.1, mezcla=0.0),
        piezas=[
            ('pesada', 'alto', 528, 354, {'gris': MARFIL, 'amarillo': ORO, 'marron': ORO, 'rojo': CIELO, 'azul': CIELO}, 'Armadura de Placas Celestiales'),
            ('pesada_b', 'bajo', 529, 426, {'gris': MARFIL, 'amarillo': MARFIL, 'marron': ORO, 'rojo': CIELO, 'azul': CIELO}, 'Armadura de Placas Celestiales (Bajos)'),
            ('tunica', 'alto', 530, 269, {'gris': MARFIL, 'rojo': ORO, 'marron': ORO, 'amarillo': ORO, 'azul': CIELO}, 'Túnica Celestial Sagrada'),
            ('tunica_b', 'bajo', 531, 305, {'gris': MARFIL, 'rojo': ORO, 'marron': ORO, 'amarillo': ORO, 'azul': MARFIL, 'violeta': MARFIL}, 'Túnica Celestial Sagrada (Bajos)'),
            ('ligera', 'alto', 532, 281, {'gris': MARFIL, 'marron': ORO, 'amarillo': ORO, 'rojo': CIELO, 'azul': CIELO}, 'Armadura de Cuero Celestial'),
            ('ligera_b', 'bajo', 533, 254, {'marron': MARFIL, 'gris': ORO, 'amarillo': ORO, 'rojo': CIELO}, 'Armadura de Cuero Celestial (Bajos)'),
            ('casco', 'casco', 50, 25, {'gris': MARFIL, 'amarillo': ORO, 'marron': ORO, 'rojo': ORO}, 'Yelmo Celestial'),
            ('gorro', 'casco', 51, 33, {'azul': MARFIL, 'violeta': MARFIL, 'amarillo': ORO, 'gris': MARFIL}, 'Gorro Celestial'),
            ('escudo', 'escudo', 36, 23, {'gris': MARFIL, 'rojo': ORO, 'azul': CIELO, 'amarillo': ORO}, 'Escudo Celestial'),
            ('espada', 'arma', 41, 4, {'gris': MARFIL, 'amarillo': ORO, 'marron': ORO, 'azul': CIELO}, 'Espada Celestial'),
            ('baculo', 'arma', 42, 18, {'amarillo': ORO, 'marron': MARFIL, 'gris': MARFIL, 'rojo': CIELO, 'verde': CIELO}, 'Báculo Celestial'),
            ('arco', 'arma', 43, 7, {'marron': MARFIL, 'amarillo': ORO, 'verde': ORO, 'gris': ORO, 'piel': MARFIL, 'rojo': CIELO}, 'Arco Celestial'),
            ('daga', 'arma', 44, 8, {'gris': MARFIL, 'amarillo': ORO, 'marron': ORO, 'rojo': CIELO}, 'Daga Celestial'),
        ],
        iconos={
            'pesada': (22226, {'gris': MARFIL, 'amarillo': ORO, 'marron': ORO, 'rojo': CIELO, 'azul': CIELO}),
            'tunica': (1011, {'gris': MARFIL, 'rojo': ORO, 'marron': ORO, 'amarillo': ORO}),
            'ligera': (17509, {'gris': MARFIL, 'marron': ORO, 'amarillo': ORO, 'rojo': CIELO, 'piel': ORO}),
            'casco': (21690, {'gris': MARFIL, 'amarillo': ORO, 'marron': ORO, 'rojo': ORO}),
            'gorro': (26235, {'azul': MARFIL, 'violeta': MARFIL, 'amarillo': ORO, 'gris': MARFIL}),
            'escudo': (5202, {'gris': MARFIL, 'rojo': ORO, 'azul': CIELO, 'amarillo': ORO}),
            'espada': (713, {'gris': MARFIL, 'amarillo': ORO, 'marron': ORO, 'azul': CIELO}),
            'baculo': (19592, {'amarillo': ORO, 'marron': MARFIL, 'gris': MARFIL, 'rojo': CIELO, 'piel': MARFIL}),
            'arco': (17525, {'marron': MARFIL, 'amarillo': ORO, 'verde': ORO, 'gris': ORO, 'piel': MARFIL}),
            'daga': (510, {'gris': MARFIL, 'amarillo': ORO, 'marron': ORO, 'rojo': CIELO}),
        },
        prompts={
            'pesada': 'headless paladin body in heavy holy plate armor of polished white ivory plates with ornate gold trim, golden winged pauldrons, sky blue gems, white tabard with a gold sun',
            'tunica': 'headless priest mage body in a long pure white robe with ornate gold embroidery and a golden sun on the chest, sky blue sash',
            'ligera': 'headless body in light white leather armor with gold buckles and gold trim, sky blue gem on the belt',
            'casco': 'white great helm with a golden cross and gold wings',
            'gorro': 'pointed wizard hat of white silk with golden stars and a gold band',
            'escudo': 'white kite shield with a golden cross and gold rim and sky blue gems',
            'espada': 'holy longsword with a shining white silver blade, golden winged crossguard and a sky blue gem',
            'baculo': 'holy staff of white ivory with a golden sun on top and a sky blue gem, diagonal',
            'arco': 'longbow of white ivory with golden tips and gold engravings',
            'daga': 'dagger with a shining white silver blade and a gold hilt with a sky blue gem',
        },
    ),
    'abisal': dict(
        nombre='Abisal', grh=[(27794, 28099)], arch=(19270, 19304),
        tono=dict(hue=275, sat=1.2, mezcla=0.0),
        piezas=[
            ('pesada', 'alto', 534, 355, {'gris': ABISMO, 'marron': MAREA, 'rojo': MAREA, 'amarillo': MAREA, 'azul': MAREA}, 'Armadura de Placas Abisales'),
            ('pesada_b', 'bajo', 535, 110, {'gris': ABISMO, 'marron': MAREA, 'rojo': MAREA, 'amarillo': MAREA, 'azul': ABISMO, 'verde': ABISMO}, 'Armadura de Placas Abisales (Bajos)'),
            ('ligera', 'alto', 536, 48, {'gris': ABISMO, 'amarillo': MAREA, 'verde': MAREA, 'marron': HUESO, 'rojo': MAREA}, 'Armadura de Escamas Abisales'),
            ('ligera_b', 'bajo', 537, 430, {'gris': ABISMO, 'amarillo': MAREA, 'verde': MAREA, 'marron': HUESO, 'rojo': MAREA}, 'Armadura de Escamas Abisales (Bajos)'),
            ('casco', 'casco', 52, 9, {'gris': ABISMO, 'amarillo': MAREA, 'marron': HUESO, 'rojo': MAREA, 'azul': MAREA}, 'Yelmo Abisal'),
            ('gorro', 'casco', 53, 31, {'azul': ABISMO, 'violeta': ABISMO, 'amarillo': MAREA, 'gris': MAREA}, 'Gorro Abisal'),
            ('espada', 'arma', 45, 4, {'azul': MAREA, 'verde': MAREA, 'gris': MAREA, 'amarillo': HUESO, 'marron': ABISMO}, 'Espada Abisal'),
            ('baculo', 'arma', 46, 23, {'marron': ABISMO, 'rojo': MAREA, 'amarillo': MAREA, 'gris': ABISMO, 'piel': ABISMO}, 'Báculo Abisal'),
            ('arco', 'arma', 47, 7, {'marron': ABISMO, 'rojo': MAREA, 'amarillo': MAREA, 'gris': MAREA, 'piel': ABISMO, 'verde': MAREA}, 'Arco Abisal'),
            ('daga', 'arma', 48, 25, {'gris': ABISMO, 'rojo': MAREA, 'amarillo': HUESO, 'marron': ABISMO, 'azul': MAREA}, 'Daga Abisal'),
        ],
        iconos={
            'pesada': (22253, {'gris': ABISMO, 'marron': MAREA, 'rojo': MAREA, 'amarillo': MAREA, 'azul': MAREA}),
            'ligera': (680, {'gris': ABISMO, 'amarillo': MAREA, 'verde': MAREA, 'marron': HUESO, 'rojo': MAREA}),
            'casco': (990, {'gris': ABISMO, 'amarillo': MAREA, 'marron': HUESO, 'rojo': MAREA}),
            'gorro': (25186, {'azul': ABISMO, 'violeta': ABISMO, 'amarillo': MAREA, 'gris': MAREA}),
            'espada': (713, {'gris': ABISMO, 'amarillo': MAREA, 'marron': ABISMO, 'azul': MAREA}),
            'baculo': (19592, {'marron': ABISMO, 'rojo': MAREA, 'amarillo': MAREA, 'gris': ABISMO, 'piel': ABISMO}),
            'arco': (989, {'marron': ABISMO, 'rojo': MAREA, 'amarillo': MAREA, 'gris': MAREA, 'piel': ABISMO, 'verde': MAREA}),
            'daga': (900, {'gris': ABISMO, 'rojo': MAREA, 'amarillo': HUESO, 'marron': ABISMO, 'azul': MAREA}),
        },
        prompts={
            'pesada': 'headless knight body in heavy abyssal plate armor of deep violet plates with glowing teal sea runes, coral spikes on the pauldrons, tattered dark violet cape',
            'ligera': 'headless assassin body in light armor of dark violet fish scale leather with glowing teal trims and bone buckles',
            'casco': 'horned helmet of deep violet metal with glowing teal eye slits',
            'gorro': 'pointed wizard hat of deep violet cloth with glowing teal runes',
            'espada': 'curved sword with a glowing teal blade like sea water and a deep violet hilt with coral',
            'baculo': 'abyssal staff of dark violet driftwood with a glowing teal pearl on top, diagonal',
            'arco': 'recurve bow of dark violet coral with glowing teal string',
            'daga': 'wavy dagger with a glowing teal blade and a deep violet hilt',
        },
    ),
}
NOMBRES_EXTRA = {}  # íconos sin dibujo puesto (los nudillos de `set_astral.py`)
ORDEN = ['silvestre', 'volcanico', 'celestial', 'abisal']


def frames_base(tipo, base):
    if tipo in ('alto', 'bajo'):
        return a.body_frames(base)
    dirs = {'casco': lambda b: CASCOS[b], 'escudo': lambda b: ESCUDOS[b], 'arma': lambda b: ARMAS[b]}[tipo](base)
    return anim_frames(dirs), dirs


def init_cuerpo(clave, pieza):
    """Hoja recoloreada del cuerpo base (la imagen inicial de PixelLab)."""
    s = SETS[clave]
    _, tipo, _, base, reglas, _ = next(p for p in s['piezas'] if p[0] == pieza)
    fr, _ = frames_base(tipo, base)
    return hoja(recolorear(fr, reglas))


def init_icono(clave, pieza):
    import recolor
    g, reglas = SETS[clave]['iconos'][pieza]
    o = a.frame_img(g).convert('RGBA')
    return o, recolor.recolor_frames([o], reglas)[0]


def pl(clave, nombre):
    p = os.path.join(AQUI, 'pixellab', clave, nombre)
    return Image.open(p) if os.path.exists(p) else None


def piezas(clave):
    s = SETS[clave]; out = {}
    for k, tipo, num, base, reglas, nombre in s['piezas']:
        fr, extra = frames_base(tipo, base)
        init = hoja(recolorear(fr, reglas))
        if tipo == 'alto':
            ai = pl(clave, k + '.png')
            final = tono(dentro(ai, init), init, **s['tono']) if ai else init
        elif tipo == 'bajo':
            final = tono(init, init, **dict(s['tono'], sat=1.0))
        else:
            final = init
        out[k] = (cortar(final, fr), extra)
    return out


def iconos(clave):
    out = {}
    for k in SETS[clave]['iconos']:
        ai = pl(clave, 'ic_' + k + '.png')
        out[k] = limpiar_icono(ai) if ai else init_icono(clave, k)[1]
    return out


def reescribir(nombre, nuevas, es_mio, cab=''):
    p_ = os.path.join(OUT, nombre)
    viejas = open(p_, encoding='cp1252').read().splitlines() if os.path.exists(p_) else ([cab] if cab else [])
    quedan = []
    for l in viejas:
        t = l.strip()
        try: num = int(t.split('=')[0]) if t and t[0] not in "';#[" and '=' in t else None
        except ValueError: num = None
        if num is None or not es_mio(num): quedan.append(l)
    open(p_, 'w', encoding='cp1252', newline='\r\n').write('\n'.join(quedan + nuevas) + '\n')


def registrar(clave):
    s = SETS[clave]; ARCH0, ARCH_FIN = s['arch']
    os.makedirs(OUT + '/Graficos', exist_ok=True)
    libres = [n for x, y in s['grh'] for n in range(x, y + 1)]
    g = [0]; ar = [ARCH0]; lineas = []; res = {'set': clave}
    mio = lambda n: any(x <= n <= y for x, y in s['grh'])

    def nuevo():
        n = libres[g[0]]; g[0] += 1; assert n not in a.G, n; return n

    def archivo():
        n = ar[0]; ar[0] += 1; assert n <= ARCH_FIN, n; return n

    def registrar_hoja(frames_por_dir, nombre, base_dirs, caminar=True):
        img = hoja(frames_por_dir); W, H = celdas(frames_por_dir); n_ar = archivo()
        a_rgb(img)[0].save(f'{OUT}/Graficos/{n_ar}.bmp')
        anims = []
        for r, d in enumerate(frames_por_dir):
            ids = []
            for k, f in enumerate(d):
                n = nuevo(); ids.append(n); crgb, op = a_rgb(f)
                lineas.append(f'{n}={n_ar},{k * W},{r * H},{f.width},{f.height},{color_mm(crgb, op)} ; {nombre} {"NESO"[r]}{k + 1}')
            anims.append(ids)
        if not caminar:
            return [ids[0] for ids in anims], n_ar
        out = []
        for r, ids in enumerate(anims):
            n = nuevo(); out.append(n)
            vel = a.G[base_dirs[r]].get('speed', 1)
            lineas.append(f'{n}=anim,{vel},' + ','.join(map(str, ids)) + f' ; {nombre} {"caminar" if len(ids) > 1 else ""} {"NESO"[r]}'.replace('  ', ' '))
        return out, n_ar

    p = piezas(clave)
    listas = {'cuerpos-nuevos.txt': [], 'cascos-nuevos.txt': [], 'escudos-nuevos.txt': [], 'armas-nuevas.txt': []}
    nums = {k: set() for k in listas}
    for k, tipo, num, base, reglas, nombre in s['piezas']:
        fr, extra = p[k]
        if tipo in ('alto', 'bajo'):
            c = extra
            cam, n_ar = registrar_hoja(fr, nombre, c[:4])
            listas['cuerpos-nuevos.txt'].append(f'{num}={cam[0]},{cam[1]},{cam[2]},{cam[3]},{c[4]},{c[5]} ; {nombre}')
            nums['cuerpos-nuevos.txt'].add(num)
            res[k] = {'cuerpo': num, 'archivo': n_ar}
        elif tipo == 'casco':
            ids, n_ar = registrar_hoja(fr, nombre + ' (casco)', None, caminar=False)
            listas['cascos-nuevos.txt'].append(f'{num}={ids[0]},{ids[1]},{ids[2]},{ids[3]} ; {nombre}')
            nums['cascos-nuevos.txt'].add(num)
            res[k] = {'casco': num, 'archivo': n_ar}
        else:
            cam, n_ar = registrar_hoja(fr, nombre + ' (en la mano)', extra)
            f = 'escudos-nuevos.txt' if tipo == 'escudo' else 'armas-nuevas.txt'
            listas[f].append(f'{num}={cam[0]},{cam[1]},{cam[2]},{cam[3]} ; {nombre}')
            nums[f].add(num)
            res[k] = {tipo: num, 'archivo': n_ar}
    nombres = dict(NOMBRES_EXTRA, **{k: n for k, _, _, _, _, n in s['piezas']})
    res['iconos'] = {}
    for k, im in iconos(clave).items():
        n_ar = archivo(); rgb, op = a_rgb(im); rgb.save(f'{OUT}/Graficos/{n_ar}.bmp')
        n = nuevo(); res['iconos'][k] = n
        lineas.append(f'{n}={n_ar},0,0,{im.width},{im.height},{color_mm(rgb, op)} ; {nombres[k]} (ícono, PixelLab)')
    reescribir('graficos-nuevos.txt', lineas, mio)
    for f, l in listas.items():
        if l:
            reescribir(f, l, lambda n, f=f: n in nums[f])
    res['grh'] = [libres[0], libres[g[0] - 1]]; res['archivos'] = [ARCH0, ar[0] - 1]
    print(res)
    return res


if __name__ == '__main__':
    for clave in (sys.argv[1:] or ORDEN):
        registrar(clave)
    import rediseno  # D-447: vuelve a apuntar lo rediseñado (íconos y cuadros que eran recoloreos)
    rediseno.main()
