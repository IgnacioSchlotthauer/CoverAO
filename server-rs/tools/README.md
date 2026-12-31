# Herramientas de relevamiento

Scripts usados en la Fase 0 para generar `docs-migracion/PROTOCOLO.md` y verificar los mapas.
Trabajan sobre copias UTF-8 de las fuentes VB6 (las originales son Windows-1252):

```bash
mkdir -p /tmp/src && for f in ../Servidor/Codigo/*; do iconv -f cp1252 -t utf-8 "$f" | tr -d '\r' > /tmp/src/$(basename "$f"); done
python3 tools/proto_extract.py /tmp/src/Protocol.bas /tmp/proto.json /tmp/proto_tables.md
(cd ../Servidor/Maps && python3 ../../server-rs/tools/csm_check.py 1 2 3)
```

- `enums.py`: lee enums VB6 y compara los de servidor y cliente.
- `proto_extract.py`: extrae despacho, campos leídos por cada `Handle*` y escritos por cada
  `Write*`/`PrepareMessage*`.
- `csm_check.py`: parsea mapas `.csm` y valida coordenadas y tamaños.
- `inventario_mundo.py [REPO] [--md]`: inventario de todos los mapas desplegados (tipo, peligro,
  salidas, alcance desde las ciudades, diagnóstico) → `docs-migracion/MUNDO-INVENTARIO.*` y
  `MUNDO-SALIDAS.csv` (D-381, PLAN-MUNDO.md). Tarda ~1,5 min.
- `csmio.py`: lee y escribe mapas `.csm` enteros (capas, bloqueos, triggers, luces, partículas,
  objetos, NPCs, salidas, nombre) para editar `datos-editados/Maps` desde Python
  (`csmio.leer(ruta)`, `csmio.escribir(mapa, ruta)`, `csmio.nombre`, `csmio.poner_nombre`). Escribe
  sin los bytes basura del final que traen algunos originales (el juego no los lee). D-400.
- `gen_protocol.py`: genera `crates/ao-protocol/src/{client,server}.rs` desde `proto.json`
  (después correr `cargo fmt`):
  `python3 tools/gen_protocol.py /tmp/proto.json /tmp/src/Protocol.bas crates/ao-protocol/src && cargo fmt`
- `cmp_client_server.py`: compara lo que escribe el cliente original con lo que lee el
  servidor y viceversa (hay falsos positivos en lecturas condicionales del cliente):
  `python3 tools/cmp_client_server.py /tmp/proto.json /tmp/cli/Protocol.bas`
