"""Los pedidos a PixelLab de los aspectos de armas por nivel de detalle (P-245, D-590). Los arma `aspectos.py`.

    python3 aspectos_pl.py [viajero capitan fenix]

Cada familia es una hoja de 64 íconos, ocho por fila: un tipo de arma por fila (10 generaciones).
"""
import os
import sys

AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
import rediseno as R
from cuervo_pl import con_estilo
from faccion_pl import grilla

SAL = os.path.join(AQUI, 'pixellab', 'aspectos')
CAB = ('Set of medieval fantasy RPG inventory icons, all weapons of the {0}. One single item per icon, big, centered, filling the icon, easy to '
       'recognize at a glance. Every weapon goes diagonally: handle at the bottom left, point or head at the top right.\n')
FAMILIAS = {
    # Nivel 1: líneas simples y dos colores.
    'viajero': ('TRAVELER set: simple, clean and humble. Plain polished steel, light brown wood and a sky blue cloth wrap on the handle. No gems, no '
                'engravings, no glow, very few details', [
                    'simple straight arming sword, plain steel blade, short straight steel crossguard, handle wrapped in sky blue cloth',
                    'simple one handed axe, plain steel blade on one side, light wood handle with a sky blue cloth wrap',
                    'simple mace, plain round steel head with a few short flanges, light wood handle with a sky blue cloth wrap',
                    'simple long spear, light wood shaft, plain steel leaf point, sky blue ribbon tied under the point',
                    'simple short dagger, plain steel blade, handle wrapped in sky blue cloth',
                    'simple long wooden walking staff, curved top, sky blue cloth wrap near the top',
                    'simple wooden hunting bow with its string, light wood, sky blue cloth grip in the middle',
                    'simple round wooden shield with a steel rim and a sky blue painted stripe, front view']),
    # Nivel 2: grabados, dorados y una piedra.
    'capitan': ('ROYAL CAPTAIN set: finely crafted. Bright engraved steel, polished gold trims, dark red leather and a small red ruby on each weapon', [
        'elegant long sword, bright engraved blade with a central gold line, curved golden crossguard, dark red leather grip, ruby pommel',
        'elegant battle axe, wide curved bright steel blade with gold engraved edge, dark red handle with golden rings, small ruby in the middle',
        'elegant flanged mace, bright steel flanges with golden edges, golden crown on top, dark red leather handle',
        'elegant long spear, dark red shaft with golden rings, bright winged steel point with a gold base and a ruby',
        'elegant dagger, bright engraved blade, golden curved crossguard, dark red grip, ruby pommel',
        'elegant long staff, dark red wood with golden rings, golden head with two curved arms holding a round ruby',
        'elegant recurve bow with its string, dark red wood with golden tips and golden grip, small ruby in the middle',
        'elegant kite shield, bright steel with golden border, dark red field and a golden lion, front view']),
    # Nivel 3: siluetas propias y brillo.
    'fenix': ('PHOENIX set: legendary, very detailed and spectacular. Golden and white hot metal, orange and red flame shaped edges, long phoenix feathers, '
              'glowing amber crystals, burning light', [
                  'legendary great sword, white hot blade with flame shaped orange edges, crossguard made of two spread golden phoenix wings, glowing '
                  'amber crystal',
                  'legendary great axe, blade shaped like a burning phoenix wing, golden shaft, glowing amber crystal, flames',
                  'legendary war hammer, golden phoenix head with a glowing amber core and flames around it, golden handle with red feathers',
                  'legendary long spear, golden shaft, flame shaped white hot point, phoenix wings under the point, red feathers',
                  'legendary dagger, blade shaped like a burning phoenix feather, golden wing crossguard, glowing amber crystal',
                  'legendary long wizard staff, golden shaft, a golden phoenix with spread burning wings on top holding a glowing amber crystal',
                  'legendary bow with a glowing string, limbs shaped like two burning phoenix wings, golden grip with an amber crystal',
                  'legendary shield, golden phoenix with spread wings in the center, flame shaped border, glowing amber crystal, front view']),
}


def main():
    os.makedirs(SAL, exist_ok=True)
    for f in sys.argv[1:] or FAMILIAS:
        tema, filas = FAMILIAS[f]
        d = CAB.format(tema) + '\n'.join(f'Row {k + 1}: {x}.' for k, x in enumerate(filas))
        grilla(con_estilo([R.img(g) for g in (24545, 24481, 24631, 24090)], d, '32x32 pixel art RPG inventory icons, dark one pixel outline, crisp '
                          'shading, limited palette, no background', 21)[:64]).save(os.path.join(SAL, f + '.png'))
        print(f, 'listo', flush=True)


if __name__ == '__main__':
    main()
