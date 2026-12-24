#!/bin/sh
# Vuelve a abrir los puertos del juego (los argumentos; por defecto 7666, el mundo; 7667 es el
# Battlemap) si el firewall "production_filter" (nftables) lo perdió.
# Lo corre cada 2 minutos el timer coverao-puerto.timer (lo instala coverao-deploy o el comando
# de deploy/FIREWALL.md). En un servidor sin esa tabla no hace nada.
[ $# -gt 0 ] || set -- 7666
nft list chain inet production_filter input >/dev/null 2>&1 || exit 0
for PUERTO in "$@"; do
  nft list chain inet production_filter input | grep -q "dport $PUERTO " && continue
  nft add rule inet production_filter input tcp dport "$PUERTO" accept comment '"CoverAO"'
  logger -t coverao "puerto $PUERTO reabierto en inet production_filter"
done
