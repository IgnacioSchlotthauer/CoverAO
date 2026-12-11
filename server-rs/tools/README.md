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
