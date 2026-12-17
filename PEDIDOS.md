# Pedidos del dueño

Registro de **cada pedido**, partido en tareas, con su estado. Se actualiza con cada mensaje,
antes de empezar a trabajar, para que nada se pierda ni haya que repetirlo.

Estados: ⬜ pendiente · 🔄 en curso · ✅ hecho y desplegado · ⏸️ esperando decisión del dueño.

## Interfaz e inventario

| # | Pedido | Tareas | Estado |
|---|---|---|---|
| P-01 | Inventario más grande, 6×6 | Servidor: 36 casillas para el cliente nuevo (el `.exe` viejo sigue viendo 25), guardado compatible; cliente: grilla 6×6 (D-439) | 🔄 hecho (D-439), sale con la próxima tanda |
| P-02 | Casillas de equipo que no ocupen inventario | 4 de equipo (arma, armadura, casco, escudo), 1 barca, 1 montura, 1 runa; al equipar algo, lo anterior vuelve al inventario (D-439) | 🔄 hecho (D-439), sale con la próxima tanda |
| P-03 | Botón "1000" de cantidad rápida muestra "000" | El campo de cantidad tiene que mostrar el número entero (ancho o desplazamiento del texto) (D-439) | 🔄 hecho (D-439), sale con la próxima tanda |
| P-04 | Flechas ↑/↓ y Enter en mercaderes, cantidades 10/100/1000, arrastrar objetos, bóveda como inventario grande | — | ✅ |
| P-05 | Familiar como botón del desplegable MENÚ | — | ✅ |
| P-12 | Pirata del puerto: comprar pasaje o viajar directo | En la ventana del pirata, "Comprar pasaje" (como hoy) y "Viajar ya" (paga y viaja en el momento, sin ocupar inventario); el servidor valida igual que al usar el pasaje | 🔄 hecho (D-438), sale con la próxima tanda |
| P-13 | Salir con Escape; directo en zona segura propia, 10 s afuera | Escape abre la pregunta de salir; el servidor no hace esperar en la ciudad segura para tu facción ni en zona segura | 🔄 hecho, sale con la próxima tanda |
| P-14 | Mercaderes duplicados en las ciudades (los del Gremio) | Sacar los 4 vendedores del Gremio de las 11 ciudades y pasar lo que vendían al herrero, sastre y carpintero de cada una (tiendas de hasta 50) | 🔄 hecho (D-441), sale con la próxima tanda |
| P-15 | Un solo NPC de cada tipo en cada ciudad (también los repetidos del original: 2 Banqueros, 2 Markman, 2 Namatuflê) | Dejar uno solo; tiendas mostradas como grilla de casilleros, como el inventario | 🔄 hecho (D-441: también 1 Sacerdote en Banderbill, 1 Subastador y 1 Pescador en Lindos; tienda en casillas en el estilo clásico), sale con la próxima tanda |
| P-16 | Ventana (HUD) para la subasta | Todas las funciones: publicar con precio y duración, buscar/filtrar, ofertar, comprar ya, mis subastas, cobrar, historial; con el estilo clásico | 🔄 hecho, sale con la próxima tanda |
| P-17 | Panel de GM al escribir `/MOD` | Desplegables para todo; ir a mapas mostrando qué mapa es; dar objetos buscando por nombre o número con la vista previa del objeto | 🔄 hecho, sale con la próxima tanda |
| P-18 | FPS bajos | Medir y optimizar el dibujado del cliente | 🔄 hecho (C-206: gráficos juntos en un atlas, de ~590 a ~36 llamadas de dibujo por cuadro en Rinkel), sale con la próxima tanda |
| P-19 | Nombres detrás de estructuras | Ocultar el nombre cuando el personaje queda tapado por techos o paredes | 🔄 hecho (C-206: nombre y clan tapados por techos, paredes o árboles; el propio se ve siempre), sale con la próxima tanda |

## Sonido

| # | Pedido | Tareas | Estado |
|---|---|---|---|
| P-10 | Sonidos propios de hechizos con ElevenLabs | Reemplazar los repetidos o que no corresponden (Curar veneno, hielo, curaciones, invocaciones…); sonidos nuevos por parche | 🔄 hecho (28 hechizos), sale con la próxima tanda |
| P-11 | La montura perdió el sonido al andar | Cascos de caballo al andar montado (nunca silencio) | 🔄 hecho, sale con la próxima tanda |

## Gráficos (PixelLab, Tier 1)

| # | Pedido | Tareas | Estado |
|---|---|---|---|
| P-20 | Set Glacial: nombre, estadísticas y todo | Armadura Asesino/Ladrón + Bajos, Espada, efecto de hielo | ✅ |
| P-21 | Set Glacial completo | Pesada, túnica, liviana, casco, **gorro** para clases mágicas, escudo, báculo/arco; Bajos; íconos | 🔄 |
| P-22 | Varios sets temáticos más, no solo Glacial | 4–5 sets (Ígneo, Sombrío, Celestial, Tormenta, Silvestre…), cada uno en su escalón de nivel 30–50, mismas piezas que el Glacial | 🔄 |
| P-23 | Íconos rotos | Gorro de Hechicería (cuadrado azul) y otros | 🔄 |

## Combate, mascotas e invocaciones

| # | Pedido | Tareas | Estado |
|---|---|---|---|
| P-30 | Familiar ataca al objetivo correcto, Apocalipsis a un solo bicho | — | ✅ |
| P-31 | Tiempos de invocación: familiar 5 s, invocaciones 3 s, duran 60 s, 15 s de espera si mueren | — | ✅ |
| P-32 | Bichos que pegaban 2 veces seguidas | — | ✅ |

## Progresión y equipo

| # | Pedido | Tareas | Estado |
|---|---|---|---|
| P-40 | Progresión lenta: armaduras y hechizos nuevos cada 3–5 niveles | — | ✅ |
| P-41 | Tienda hasta 40, Sacro desde 30 | — | ✅ |
| P-42 | Rangos de facción por muertes de otras facciones | El dueño lo va a planificar | ⏸️ |
| P-43 | Hechizos de Paladín 90/91 sin vendedor, huecos de nivel en clases trabajadoras | | ⬜ |
| P-44 | Nombres e íconos únicos | Ningún objeto con el mismo nombre ni el mismo ícono que otro (báculos y demás); íconos nuevos recoloreados | 🔄 hecho, sale con la próxima tanda |
| P-45 | Sin huecos de equipo en ninguna clase | Guerrero sin arma después del 42/43 y todos los casos parecidos: arma, armadura, casco/gorro y escudo cada 3–5 niveles hasta el nivel máximo | 🔄 hecho, sale con la próxima tanda |
| P-46 | Armas contra dragones y jefes | Matadragones, Cazademonios y otras: mucho más daño contra su familia de criaturas y menos contra el resto; báculos que potencian hechizos contra esa familia; cómo se consiguen | 🔄 hecho, sale con la próxima tanda |

## Mundo

| # | Pedido | Tareas | Estado |
|---|---|---|---|
| P-50 | Inframundo todo de nivel 50–55 | Decidir rango por zona | ⏸️ |
| P-51 | Cartel y pirata del puerto de Orac | Faltan los datos | ⬜ |

## Otros

| # | Pedido | Tareas | Estado |
|---|---|---|---|
| P-60 | Cliente para Ubuntu y versión web | Lo dejamos para otro día | ⏸️ |
| P-61 | Administración: backup diario fuera del VPS, panel de estado, botón "publicar" en el editor, editor de personajes | | ⬜ |
