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
# Dat/creditos-copia.db la hace el servidor cada 6 horas, y al minuto si se movió algo del mercado
# (creditos.db no se puede copiar en uso). Mercado son los comprobantes de las ventas abiertas y recientes.
# De Fotos van los dibujos comprados; las fotos de los jugadores, no.
for p in Charfile Cuentas guilds Dat Server.ini clave-servidor.key Correo Amigos \
  Casamientos.txt Subastas Buscados.dat MutesGlobal.dat MutesVoz.dat Borrados Caras Fotos Mercado; do
  [ -e "$p" ] && partes+=("$p")
done
tar -czf "$ARCHIVO.tmp" --exclude='Fotos/*.foto' --exclude='Fotos/*.llegando' --exclude='Fotos/*.error' --exclude=Fotos/servicio "${partes[@]}"
mv "$ARCHIVO.tmp" "$ARCHIVO"
chmod 0600 "$ARCHIVO"
# El modo Battlemap (D-482), si está instalado: personajes de batalla y registros de monedas.
BATTLE=/var/lib/coverao-battle
if [ -d "$BATTLE" ]; then
  ARCHIVO="$DESTINO/coverao-battle-$(date +%Y%m%d-%H%M).tar.gz"
  tar -czf "$ARCHIVO.tmp" -C "$BATTLE" .
  mv "$ARCHIVO.tmp" "$ARCHIVO"
  chmod 0600 "$ARCHIVO"
  find /var/log/coverao-battle -name 'ao-server.log.*' -mtime +30 -delete 2>/dev/null || true
fi
find "$DESTINO" -name 'coverao-*.tar.gz' -mtime +"$DIAS" -delete
# Los logs diarios de ao-server (ao-server.log.AAAA-MM-DD) se borran a los 30 días.
find /var/log/coverao -name 'ao-server.log.*' -mtime +30 -delete
