#!/usr/bin/env bash
# Prende el servicio que dibuja la cara de los jugadores con su foto (D-554). Se corre UNA sola vez en
# el VPS, después de que el pipeline desplegó una versión que lo incluye:
#
#   sudo bash /opt/coverao/data/instalar-fotos/instalar-fotos.sh
#
# Pide la clave de PixelLab (https://pixellab.ai, Account, API token) y la guarda en
# /etc/coverao/pixellab.clave, que sólo lee root: no pasa por el chat, el repositorio ni el juego.
# Instala Python con numpy y Pillow de Ubuntu. No reinicia el juego ni toca personajes, y los próximos
# despliegues lo actualizan solos. Correrlo de nuevo cambia la clave. Para apagarlo: --sacar.
set -euo pipefail

[ "$(id -u)" -eq 0 ] || { echo "Correr como root (sudo $0)" >&2; exit 1; }

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CLAVE=/etc/coverao/pixellab.clave
UNIDAD=/etc/systemd/system/coverao-fotos.service

if [ "${1:-}" = "--sacar" ]; then
  systemctl disable --now coverao-fotos 2>/dev/null || true
  rm -f "$UNIDAD" "$CLAVE" /var/lib/coverao/Fotos/servicio
  systemctl daemon-reload
  echo "Listo: el servicio de fotos quedó apagado y la clave borrada. La cara la vuelve a hacer el staff."
  exit 0
fi

if ! grep -aq "no se pueden dibujar fotos" /opt/coverao/bin/ao-server 2>/dev/null; then
  echo "ERROR: el ao-server instalado todavía no recibe fotos." >&2
  echo "       Esperá a que termine el despliegue de GitHub y volvé a correr este comando." >&2
  exit 1
fi

echo "==> Python con numpy y Pillow"
if ! python3 -c 'import numpy, PIL' 2>/dev/null; then
  export DEBIAN_FRONTEND=noninteractive
  apt-get update -qq
  apt-get install -y -qq python3 python3-numpy python3-pil >/dev/null
fi

if [ -s "$CLAVE" ]; then
  read -rsp "Clave de PixelLab (Enter deja la que ya está): " K </dev/tty
else
  read -rsp "Pegá la clave de PixelLab y apretá Enter (no se ve al pegarla): " K </dev/tty
fi
echo
K="$(printf '%s' "$K" | tr -d '[:space:]')"
if [ -n "$K" ]; then
  install -d -m 0755 /etc/coverao
  (umask 077; printf '%s' "$K" > "$CLAVE.nueva")
  chown root:root "$CLAVE.nueva"
  mv -f "$CLAVE.nueva" "$CLAVE"
fi
unset K
[ -s "$CLAVE" ] || { echo "ERROR: sin la clave no se puede dibujar." >&2; exit 1; }

install -d -m 0755 -o coverao -g coverao /var/lib/coverao/Fotos
install -m 0644 "$DIR/coverao-fotos.service" "$UNIDAD"
systemctl daemon-reload
systemctl enable coverao-fotos >/dev/null 2>&1
DESDE="$(date '+%Y-%m-%d %H:%M:%S')"
systemctl restart coverao-fotos

echo "==> Probando la clave"
for _ in $(seq 30); do
  L="$(journalctl -u coverao-fotos --since "$DESDE" --no-pager -q -o cat)"
  if grep -q '^Dibujando fotos' <<<"$L"; then
    grep '^Dibujando fotos' <<<"$L" | tail -n 1
    echo
    echo "Listo: ya se puede cargar la foto desde el juego (/FOTO)."
    exit 0
  fi
  grep -q '^NO se pueden' <<<"$L" && break
  sleep 1
done
echo "ERROR: el servicio quedó instalado pero no puede dibujar. Lo último que dijo:" >&2
journalctl -u coverao-fotos --since "$DESDE" --no-pager -q -o cat | tail -n 5 >&2
echo "       Si es la clave, volvé a correr este comando y pegala de nuevo." >&2
exit 1
