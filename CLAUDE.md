# LegionAO / CoverAO: reglas para trabajar en este repositorio

El juego es Argentum Online clásico (CoverAO, VB6) con el servidor y el cliente reescritos en Rust (`server-rs/`).

## Cláusula obligatoria: todo al día

**Cada cambio del juego se hace también en la wiki y en todos los lugares donde se cuenta.** Un cambio no está terminado si alguno quedó viejo. En el mismo commit:

1. `server-rs/web/novedades.md`: una línea, en palabras de quien juega. Si no se nota jugando, el mensaje del commit lleva `[sin novedades]`.
2. Las guías escritas a mano, si hablan de lo que cambió: `server-rs/web/guias/*.md` y `server-rs/crates/ao-client/assets/guia/primeros-pasos.md` (es la misma adentro del juego y en la wiki).
3. Lo que muestra el cliente: guía de clase, tutorial, `/AYUDA` (`Dat/Help.dat`), carteles y descripciones de objetos.
4. El documento de diseño que corresponda en `docs-migracion/` y la decisión en `MIGRATION_LOG.md` (D-nnn el servidor y los datos, C-nnn el cliente).

Objetos, criaturas, hechizos, mapas, clases y recetas de la wiki salen solos de los datos: no se escriben a mano.

Antes de subir: `python3 server-rs/tools/revisar_al_dia.py --rango origin/claude/sweet-lovelace-ym0n01..HEAD`. El pipeline lo corre también y **no despliega** si algo quedó viejo.

## Reglas que no se rompen

- No se modifica, mueve ni borra nada en `Cliente/` ni en `Servidor/`. Los datos se cambian en `datos-editados/` y los recursos en `cliente-editado/`.
- `cargo build`, `cargo test` y `cargo clippy -- -D warnings` pasan en cada commit. No se usa `cargo fmt`.
- Nada de `git push --force` ni comandos destructivos fuera del repositorio.
- El repositorio es público: ni claves, ni mails, ni la IP del servidor. Las claves viven en `/etc/coverao/` en el servidor.
- El estilo del juego no cambia: toda ventana nueva usa los marcos, botones y letras que ya tiene.
- El `.exe` viejo tiene que poder seguir entrando.

## Pedidos

Cada pedido se anota en `PEDIDOS.md`, separado en partes y con su estado, **antes** de empezar a trabajarlo.

## Datos

- `Dat/obj.dat` es UTF-16 LE con BOM y CRLF; `NPCs.dat`, cp1252 y LF; `Hechizos.dat`, `Help.dat` y `Tienda.dat`, cp1252.
- Después de tocarlos, desde `server-rs/`: `python3 tools/revisar_datos.py`, `tools/battle_datos.py --revisar` y `tools/ciudades_orden.py --revisar`.

## Subir

Un push que toca código o datos despliega solo al servidor y publica el parche del cliente. Uno que toca sólo `server-rs/web/` publica la web sin reiniciar el servidor.
