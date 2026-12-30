"""D-656 (P-332): íconos de los tres manuales de experiencia de la Tienda Legión (productos 776 a 778).
`python3 -I manuales_exp.py pedir [semilla ...]`, `muestra SALIDA.png` y `armar`, como accesorios.py."""
import os, sys
AQUI = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, AQUI)
import accesorios as A

A.GRH0, A.ARCHIVO0 = 17473, 20013
L = 'libro'
# clave: (nombre del producto, tipo, descripción, semilla elegida)
A.LISTA = {
    'exp_1': ('Manual de Experiencia I', L, 'one open book with yellowed pages, dark green leather cover and a small green glow above the pages', 63),
    'exp_2': ('Manual de Experiencia II', L, 'one open book with yellowed pages, dark blue leather cover, silver corners and a bright blue star glowing above the pages', 63),
    'exp_3': ('Manual de Experiencia III', L, 'one open ornate book with yellowed pages, dark red leather cover, golden corners and a bright golden sun glowing above the pages', 61),
}

if __name__ == '__main__':
    A.principal(sys.argv[1:])
