# Monturas

Cómo funciona el sistema (P-335; D-657 a D-659). Los números de cada una están en `datos-editados/Dat/obj.dat` (`ObjType=44`) y lo que corren, en
`server-rs/crates/ao-protocol/src/cuerpos.rs`.

## Los tres niveles

| Nivel | Corre | Una baldosa | Defensa | Desde el nivel |
|---|---|---|---|---|
| A pie | 100 % | 222 ms | 0 | |
| Común | 120 % | 185 ms | 15 | 10 |
| Reforzada | 125 % | 178 ms | 30 | 20 |
| De guerra | 130 % | 171 ms | 40 a 50 | 28 |

Una reforzada le saca a una común una baldosa cada 24, y una de guerra, una cada 12: se nota al viajar y no decide sola una persecución. 130 es lo máximo que dieron
las versiones de referencia.

La defensa se parece a la de las barcas: común como la Barca, reforzada como la Galera, de guerra como la Carabela y el Galeón. A un guerrero de nivel 50 le bajan cada
golpe de otro guerrero un 5, un 11 y hasta un 20 %. No se monta en dungeons ni bajo techo. El golpe (`MinHIT`, `MaxHIT`) no se usa, como en el VB6.

## Todas

| Montura | Objeto | Para quién | Nivel / Equitación | Defensa | Cómo se consigue |
|---|---|---|---|---|---|
| Montura (Altos, Bajos) | 1342, 1343 | todos | 10 / 25 | 15 | establo, 280.000 |
| Huargo | 1344 | orcos | 10 / 25 | 15 | establo, 280.000 |
| Montura Reforzada Blanca y Acorazada (Altos, Bajos) | 1345 a 1348 | todos | 20 / 50 | 30 | establo, 410.000 |
| Huargo Reforzado | 1349 | orcos | 20 / 50 | 30 | establo, 410.000 |
| Jabalí Acorazado | 2119 | enanos y gnomos | 20 / 50 | 30 | establo, 410.000 |
| Montura de Nigromante (Altos, Bajos) | 1350, 1359 | nigromantes | 28 / 70 | 40 | establo, 700.000 |
| Huargo de Guerra | 2120 | orcos | 28 / 70 | 40 | establo, 700.000 |
| Corcel de Batalla (Altos, Bajos) | 2080, 2081 | todos | 34 / 85 | 40-42 | establo, 1.200.000 |
| Unicornio (Altos, Bajos) | 1351, 2121 | todos | 34 / 85 | 30, y 10 contra hechizos | 2 % del Gran Hechicero Garveloth (mapa 833) |
| Oso de Guerra (Altos, Bajos) | 2082, 2083 | todos | 40 / 100 | 43-46 | establo, 2.000.000 |
| León Blanco (Altos, Bajos) | 2084, 2085 | todos | 46 / 100 | 47-50 | establo, 3.500.000 |
| Guiverno (Altos, Bajos) | 2122, 2123 | todos | 50 / 100 | 50 | 1 % del Gran Dragón Negro (211), el Dragón Legendario (760) y los dos Rey Dragón (250 y 826; el de 826 pide cinco jugadores, los demás ocho) |

- Orcos y nigromantes llegan a las de guerra seis niveles antes que los demás: es la ventaja de su línea. El dueño recordaba un tercer nivel "que lo pueden usar o los
  orcos o los nigromantes"; en V0.9 el de los nigromantes existía y los orcos tenían los dos huargos.
- El precio de cada una son entre 2 y 5 horas de caza en el nivel que pide, sin contar el descuento de Comercio.
- El Guiverno casi no mejora al León: es un trofeo, y nadie necesita cazar dragones para estar al día.
- El Unicornio cambia defensa por resistencia mágica: sirve contra magos.

## Las skins

Se ven sobre cualquier montura que se tenga puesta y no cambian su defensa.

- **Sin ventaja**, de 400 a 700 créditos: productos 340 a 344 y 364 a 368. El Corcel, el Oso y el León (350 a 352) dejaron de venderse el 31/12/2026
  (D-666), porque son monturas del juego. El que compró una la conserva y le puede comprar los colores.
- **Premium**, 1.000 créditos: 356 a 359. Corren 125 o 2 más que la montura de verdad: 125 sobre una común, 127 sobre una reforzada, 132 sobre una de guerra.

## Para sumar una

1. El cuerpo, en `MONTURAS` (`cuerpos.rs`), con su nivel. Si es nuestro, también en `cliente-editado/cuerpos-nuevos.txt`, con el que ve el `.exe` viejo.
2. El objeto: `RazaTipo` 1 altos, 2 enanos y gnomos, 3 orcos. `OtraRaza=1342,1343`: por cuál se le cambia a quien ya la tenía y no es de esa raza (altos, bajos).
3. `NoSeCae=1` y `Crucial=1`, como las demás.
4. Las dibujadas por nosotros las escribe `server-rs/tools/graficos_nuevos/monturas.py` (`NUEVAS` y `SKINS2`).
5. `python3 tools/revisar_datos.py`: falla si no está en la tabla, si pide una Equitación que en ese nivel no se tiene o si una más alta corre o defiende menos.
