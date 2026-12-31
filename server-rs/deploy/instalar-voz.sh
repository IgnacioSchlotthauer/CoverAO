#!/usr/bin/env bash
# Abre en el firewall el UDP del chat de voz por cercanía (D-531). Se corre UNA sola vez en el VPS,
# después de que el pipeline desplegó una versión que lo incluye:
#
#   sudo bash /opt/coverao/data/instalar-voz/instalar-voz.sh
#
# La voz va por UDP en el mismo número que el juego (7666 y, si está el Battlemap, 7667). Deja una
# marca en /etc/coverao/voz-udp para que el vigilante del puerto y los próximos despliegues lo
# mantengan abierto. No reinicia nada ni toca personajes. Para cerrarlo: --cerrar.
set -euo pipefail

[ "$(id -u)" -eq 0 ] || { echo "Correr como root (sudo $0)" >&2; exit 1; }

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN=/opt/coverao/bin
MARCA=/etc/coverao/voz-udp
PUERTOS=(7666)
[ -f /etc/systemd/system/coverao-battle.service ] && PUERTOS+=(7667)

con_ufw() { command -v ufw >/dev/null 2>&1 && ufw status 2>/dev/null | grep '^Status: active' >/dev/null; }
con_nft() { command -v nft >/dev/null 2>&1 && nft list chain inet production_filter input >/dev/null 2>&1; }

if [ "${1:-}" = "--cerrar" ]; then
  rm -f "$MARCA"
  for P in "${PUERTOS[@]}"; do
    if con_ufw; then ufw delete allow "$P"/udp >/dev/null || true; fi
    if con_nft; then
      nft -a list chain inet production_filter input | sed -n "s/.*udp dport $P .*# handle \([0-9]*\)$/\1/p" |
        while read -r H; do nft delete rule inet production_filter input handle "$H"; done
    fi
  done
  echo "Listo: el UDP del chat de voz quedó cerrado (${PUERTOS[*]})."
  exit 0
fi

if ! grep -aq "Chat de voz: UDP" "$BIN/ao-server" 2>/dev/null; then
  echo "ERROR: el ao-server instalado en $BIN todavía no trae el chat de voz." >&2
  echo "       Esperá a que termine el despliegue de GitHub y volvé a correr este comando." >&2
  exit 1
fi

touch "$MARCA"
if con_ufw; then
  for P in "${PUERTOS[@]}"; do ufw allow "$P"/udp comment 'CoverAO voz' >/dev/null; done
  echo "==> Abierto en ufw: UDP ${PUERTOS[*]}"
fi
if con_nft; then
  install -m 0755 "$DIR/coverao-puerto.sh" "$BIN/coverao-puerto"
  "$BIN/coverao-puerto" "${PUERTOS[@]}"
  for P in "${PUERTOS[@]}"; do
    nft list chain inet production_filter input | grep "udp dport $P " >/dev/null ||
      { echo "ERROR: no se pudo abrir el UDP $P en nftables" >&2; exit 1; }
  done
  echo "==> Abierto en nftables: UDP ${PUERTOS[*]}"
fi
if ! con_ufw && ! con_nft; then
  echo "AVISO: no encontré ufw activo ni la tabla production_filter: si hay otro firewall, abrí UDP ${PUERTOS[*]}." >&2
fi

if ss -lunH 2>/dev/null | grep ":7666 " >/dev/null; then
  echo
  echo "Listo: el chat de voz está andando (UDP ${PUERTOS[*]})."
else
  echo "ERROR: el puerto quedó abierto, pero el servidor no está atendiendo la voz." >&2
  echo "       Mirá:  journalctl -u coverao --no-pager | grep -i voz | tail" >&2
  exit 1
fi
