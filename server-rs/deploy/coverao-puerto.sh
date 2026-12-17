#!/bin/sh
# Vuelve a abrir el puerto del juego si el firewall "production_filter" (nftables) lo perdió.
# Lo corre cada 2 minutos el timer coverao-puerto.timer (lo instala coverao-deploy o el comando
# de deploy/FIREWALL.md). En un servidor sin esa tabla no hace nada.
PUERTO="${1:-7666}"
nft list chain inet production_filter input >/dev/null 2>&1 || exit 0
nft list chain inet production_filter input | grep -q "dport $PUERTO " && exit 0
nft add rule inet production_filter input tcp dport "$PUERTO" accept comment '"CoverAO"'
logger -t coverao "puerto $PUERTO reabierto en inet production_filter"
