"""Entrada del Caos al Umbral Negro (D-527).

El Umbral Negro (746) tenía dos portales: el centro de la Avanzada Imperial (770) y el de la Republicana
(815). El Caos sólo podía llegar cruzando una ciudad enemiga con sus guardias, y ahí vive el Señor de la
Oscuridad, el único que tira el Anillo de Invisibilidad. Se suma un portal en el fuerte de las Ruinas
Caóticas (793) y su campamento adentro, iguales a los otros dos.

    python3 server-rs/tools/umbral_caos.py            # muestra qué cambiaría
    python3 server-rs/tools/umbral_caos.py --aplicar

Se puede correr de nuevo: primero saca lo que puso.
"""
import os
import sys

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import csmio  # noqa: E402
from carteles_entradas import ruta  # noqa: E402

RUINAS, UMBRAL = 793, 746
PORTAL = 34  # la partícula de los portales de 770 y 815
ESTANDARTE = 1492  # de las Hordas del Caos
LUZ = 16777215
BOCA = (50, 27)
VUELTA = (50, 31)
LLEGADA = (16, 66)
SALIDAS = ((15, 72), (18, 72))
SACERDOTE = (16, 69, 101)  # los otros dos campamentos también tienen uno
ESTANDARTES = ((12, 69), (21, 69), (12, 75), (21, 75))


def main():
    a = csmio.leer(ruta(RUINAS))
    u = csmio.leer(ruta(UMBRAL))
    for m, puestos in ((a, {BOCA}), (u, set(SALIDAS))):
        for k in ('salidas', 'particulas', 'luces'):
            setattr(m, k, [t for t in getattr(m, k) if (t[0], t[1]) not in puestos])
    u.objetos = [o for o in u.objetos if (o[0], o[1]) not in ESTANDARTES]
    u.npcs = [n for n in u.npcs if tuple(n) != SACERDOTE]
    for m, casillas in ((a, (BOCA, VUELTA)), (u, SALIDAS + ESTANDARTES + (LLEGADA, SACERDOTE[:2]))):
        tapadas = {(b[0], b[1]) for b in m.bloqueos} | {(n[0], n[1]) for n in m.npcs}
        malas = [c for c in casillas if c in tapadas]
        if malas:
            sys.exit(f'casillas ocupadas: {malas}')
    a.salidas.append((*BOCA, UMBRAL, *LLEGADA))
    a.particulas.append((*BOCA, PORTAL))
    a.luces.append((*BOCA, LUZ, 2))
    for c in SALIDAS:
        u.salidas.append((*c, RUINAS, *VUELTA))
        u.particulas.append((*c, PORTAL))
        u.luces.append((*c, LUZ, 2))
    u.objetos += [(*c, ESTANDARTE, 1) for c in ESTANDARTES]
    u.npcs.append(SACERDOTE)
    print(f'{RUINAS} {BOCA} -> {UMBRAL} {LLEGADA}; {UMBRAL} {SALIDAS} -> {RUINAS} {VUELTA}')
    if '--aplicar' in sys.argv:
        csmio.escribir(a, ruta(RUINAS))
        csmio.escribir(u, ruta(UMBRAL))


if __name__ == '__main__':
    main()
