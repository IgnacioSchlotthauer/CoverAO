# Web y wiki de LegionAO

Un generador en Python arma toda la web a partir de los datos del juego. No hay que tocar páginas a
mano: si cambia un objeto, un hechizo o un mapa, la wiki cambia sola con el próximo despliegue.

    python3 server-rs/web/generar.py --cliente CARPETA --salida dist/web

`CARPETA` es el cliente ya armado (`Graficos`, `Init` con `coverao-datos.json` y `coverao-guia.json`,
`Recursos` con los mapas). Necesita Pillow y numpy. Con `--reusar` no vuelve a dibujar los mapas, que es
lo único que tarda. Para verla: `python3 -m http.server -d dist/web`.

| Archivo | Qué tiene |
|---|---|
| `generar.py` | La wiki: objetos, criaturas, hechizos, clases, razas, mapas, oficios y el buscador. Al final revisa que no haya enlaces rotos |
| `portada.py` | La página de entrada |
| `graficos.py` | Dibuja objetos, personajes y mapas como el juego |
| `sitio.py`, `md.py` | La plantilla de las páginas y el Markdown de las guías |
| `guias/*.md`, `novedades.md`, `reglas.md` | **Los textos. Es lo que se edita a mano** |
| `../crates/ao-client/assets/guia/primeros-pasos.md` | La guía de nivel 1, la misma que se ve adentro del juego |
| `estatico/` | Estilo, buscador, letras, ícono y capturas de la portada |

En los textos, `[[Espada Larga]]` enlaza a la página de ese objeto, criatura, hechizo o mapa, y
`[[Minas Dorck|las minas]]` cambia lo que se lee.

La chance de soltar algo se muestra sólo en criaturas comunes: en los jefes y las gemas dice `?`.

## Cómo se publica

`.github/workflows/web.yml`, después de cada despliegue del servidor o cuando cambia esta carpeta:

1. Toma el cliente del último despliegue (`CoverAO-cliente`).
2. Lo deja como ZIP en la Release `cliente`: `releases/download/cliente/LegionAO.zip`, siempre la misma dirección.
3. Arma la web y la publica en GitHub Pages.

Hace falta activarlo una vez: Settings, Pages, Source: **GitHub Actions**. Hasta entonces la web se arma
pero no se publica nada (tampoco la Release), y la corrida avisa.

Para un dominio propio alcanza con cargarlo ahí mismo: todos los enlaces son relativos.
