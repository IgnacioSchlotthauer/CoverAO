# Ventanas más simples (P-237)

Pedido: "Los modals son poco intuitivos y muy complejos [...] eran muy simples en el argentum y tenían todo a mano, la letra más chica y prolijo".

## Reglas

1. Lo que se usa siempre, a la vista. Lo que se usa a veces, detrás de un botón o un desplegable.
2. Una sola fila de solapas, y no más de seis. Todas con la misma letra.
3. Letra de 12 para los datos y de 11 para las aclaraciones. Los títulos, en 13.
4. Sin párrafos. Una aclaración entra en un renglón o va en el cartelito que sale al pasar el mouse.
5. Un solo marco: el de madera con borde dorado. Ninguna ventana mezcla dos.
6. El tamaño es el que pide el contenido.

## Estado

| Ventana | Qué le sobraba | Cómo quedó | Estado |
|---|---|---|---|
| Ranking | Diez solapas y abajo otras cuatro | Tres desplegables: tabla, período y clase | ✅ C-276 |
| Subasta | Cuatro solapas, diez tipos, tres casillas y el orden, todo junto | Buscar, tipo y orden. Lo demás, en "Filtros" | ✅ C-276 |
| Guía de clase | Los 50 niveles a la vez, con letra cortada | Lo de tu nivel y los tres que siguen. "Ver todos los niveles" abre la lista | ✅ C-276 |
| Herrero, Carpintero y demás oficios | Otro marco, y la cantidad en otra fila | El de Comercio. "Máx" cuenta los materiales | ✅ C-276 |
| Opciones | Otro marco y ocho solapas apretadas | Secciones en una columna. El servidor, en Cuenta | ✅ C-276 |
| Partidas, Bandos, Clanes y Títulos del Battle | Reglas en párrafos | En el cartelito de cada modo o en "¿Cómo funciona?" | ✅ C-276 |
| Tienda Legión, Clanes, Guía del Battle | Letra distinta en cada solapa | La misma en toda la fila | ✅ C-276 |
| Comercio | Espacio vacío en el medio | El alto que piden las casillas | ✅ C-276 |
| Estadísticas, Grupo, Bóveda, Lista de compras | Nada | | ✅ |

La clásica exacta (la imagen del juego viejo, con ventanas grises) no cambia.

## Para una ventana nueva

- `App::ventana_oscura` y `fin_oscuro`: el marco. Adentro, `ui.marco`, `ui.pestana`, `ui.boton` y `ui.campo` salen con el mismo estilo.
- `App::fila_solapas`: las solapas, con la misma letra en todas.
- `Ui::desplegable`: elegir una entre varias.
- `App::como_funciona`: las reglas, al pasar el mouse.
- `App::cantidad_madera`: la cantidad con − y +, los botones rápidos y "Máx".
