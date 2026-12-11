#!/usr/bin/env bash
# Recibe una versión nueva del servidor por SSH y la pone en marcha. Lo usa el pipeline de
# GitHub Actions (.github/workflows/servidor.yml); ver deploy/PIPELINE.md.
#
# Se instala en /opt/coverao/bin/coverao-deploy (lo hace install-ubuntu.sh) y se ata a una clave
# SSH con "command=" en /root/.ssh/authorized_keys, así esa clave sólo puede hacer esto:
#
#   restrict,command="/opt/coverao/bin/coverao-deploy" ssh-ed25519 AAAA... coverao-deploy
#
# Entrada por stdin: un .tar.gz con
#   ao-server   binario nuevo (obligatorio)
#   data/       contenido de Servidor/ sin el código VB6 (opcional)
#   VERSION     commit (opcional, sólo para el log)
#
# Pasos: descomprime en una carpeta temporal, copia los datos a /opt/coverao/data, cambia el
# binario guardando el anterior en ao-server.prev, reinicia el servicio (SIGTERM: guarda a todos)
# y espera a que vuelva a escuchar. Si no arranca, vuelve al binario anterior y sale con error.
# Nunca toca /etc/coverao/server.toml ni los personajes y cuentas de /var/lib/coverao.
set -euo pipefail

BIN=/opt/coverao/bin/ao-server
DATA=/opt/coverao/data
MAX_BYTES=$((300 * 1024 * 1024))
ESPERA_SEG=60

TMP="$(mktemp -d /var/tmp/coverao-deploy.XXXXXX)"
trap 'rm -rf "$TMP"' EXIT

echo "==> Recibiendo paquete"
head -c "$MAX_BYTES" | tar -xzf - -C "$TMP" --no-same-owner --no-same-permissions
[ -f "$TMP/ao-server" ] || { echo "ERROR: el paquete no trae ao-server" >&2; exit 1; }
head -c 4 "$TMP/ao-server" | grep -q $'\x7fELF' || { echo "ERROR: ao-server no es un binario Linux" >&2; exit 1; }
VERSION="$(cat "$TMP/VERSION" 2>/dev/null || echo desconocida)"
echo "    versión $VERSION"

if [ -d "$TMP/data" ]; then
  [ -f "$TMP/data/Server.ini" ] || { echo "ERROR: data/ no trae Server.ini" >&2; exit 1; }
  echo "==> Datos -> $DATA"
  # El servidor lee los datos al arrancar: copiarlos antes del reinicio es seguro.
  rsync -a --delete --exclude 'Codigo/' "$TMP/data/" "$DATA/"
  chown -R root:root "$DATA"
  chmod -R u=rwX,go=rX "$DATA"
fi

echo "==> Binario"
[ -f "$BIN" ] && cp -p "$BIN" "$BIN.prev"
install -m 0755 -o root -g root "$TMP/ao-server" "$BIN.new"
mv -f "$BIN.new" "$BIN"

esperar_arranque() {
  local desde="$1" i
  for ((i = 0; i < ESPERA_SEG; i++)); do
    if ! systemctl is-active --quiet coverao; then
      sleep 1
      continue
    fi
    if journalctl -u coverao --since "$desde" --no-pager -q | grep -q 'Escuchando en'; then
      return 0
    fi
    sleep 1
  done
  return 1
}

echo "==> Reiniciando coverao"
DESDE="$(date '+%Y-%m-%d %H:%M:%S')"
systemctl restart coverao
if esperar_arranque "$DESDE"; then
  journalctl -u coverao --since "$DESDE" --no-pager -q | tail -n 5
  echo "$(date -Is) $VERSION ok" >> /var/log/coverao/deploys.log
  echo "OK: versión $VERSION en marcha"
  exit 0
fi

echo "ERROR: la versión nueva no arrancó en ${ESPERA_SEG}s. Log:" >&2
journalctl -u coverao --since "$DESDE" --no-pager -q | tail -n 30 >&2
if [ -f "$BIN.prev" ]; then
  echo "==> Volviendo al binario anterior" >&2
  mv -f "$BIN.prev" "$BIN"
  systemctl restart coverao || true
fi
echo "$(date -Is) $VERSION FALLO (rollback)" >> /var/log/coverao/deploys.log
exit 1
