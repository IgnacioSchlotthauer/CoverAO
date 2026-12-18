#!/usr/bin/env bash
# Backup diario del estado del juego (charfiles, cuentas, clanes y los .dat/.ini que el
# servidor reescribe). Lo ejecuta cron (/etc/cron.d/coverao). Guarda 14 días.
set -euo pipefail
ORIGEN=/var/lib/coverao
DESTINO=/var/backups/coverao
DIAS=14
mkdir -p "$DESTINO"
ARCHIVO="$DESTINO/coverao-$(date +%Y%m%d-%H%M).tar.gz"
cd "$ORIGEN"
partes=()
for p in Charfile Cuentas guilds Dat Server.ini; do
  [ -e "$p" ] && partes+=("$p")
done
tar -czf "$ARCHIVO.tmp" "${partes[@]}"
mv "$ARCHIVO.tmp" "$ARCHIVO"
chmod 0600 "$ARCHIVO"
find "$DESTINO" -name 'coverao-*.tar.gz' -mtime +"$DIAS" -delete
# Los logs diarios de ao-server (ao-server.log.AAAA-MM-DD) se borran a los 30 días.
find /var/log/coverao -name 'ao-server.log.*' -mtime +30 -delete
