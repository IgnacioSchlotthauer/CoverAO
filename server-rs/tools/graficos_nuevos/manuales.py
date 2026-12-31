"""D-512 (P-121): íconos de los diez manuales de caza (OBJ2012–2021).
`python3 -I manuales.py pedir [semilla ...]`, `muestra SALIDA.png` y `armar`, como accesorios.py."""
import os, sys
AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
import accesorios as A

A.GRH0, A.ARCHIVO0 = 17719, 19793
L = 'libro'
# clave: (nombre del objeto, tipo, descripción, semilla elegida)
A.LISTA = {
    'man_rastreador': ('Manual del Rastreador', L, 'one closed old brown leather book with a white paw print on the cover', 42),
    'man_batidor': ('Manual del Batidor', L, 'one closed green leather book with a silver arrow on the cover', 42),
    'man_trampero': ('Manual del Trampero', L, 'one closed grey leather book with an iron bear trap on the cover', 42),
    'man_montero': ('Manual del Montero', L, 'one closed dark orange leather book with white deer antlers on the cover', 41),
    'man_acechador': ('Manual del Acechador', L, 'one closed dark blue leather book with a yellow eye on the cover', 41),
    'man_perseguidor': ('Manual del Perseguidor', L, 'one closed teal leather book with a silver wolf head on the cover', 41),
    'man_exterminador': ('Manual del Exterminador', L, 'one closed dark red leather book with a white skull on the cover', 41),
    'man_veterano': ('Manual del Veterano', L, 'one closed black leather book with two crossed silver swords on the cover', 41),
    'man_maestro': ('Manual del Maestro Cazador', L, 'one closed purple leather book with golden corners and a golden bow on the cover', 41),
    'man_leyenda': ('Manual de la Leyenda', L, 'one closed ornate golden book with a red dragon on the cover and gems', 42),
}

if __name__ == '__main__':
    A.principal(sys.argv[1:])
