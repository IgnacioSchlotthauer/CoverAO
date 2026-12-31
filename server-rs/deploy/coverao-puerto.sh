#!/bin/sh
# Vuelve a abrir los puertos del juego (los argumentos; por defecto 7666, el mundo; 7667 es el
# Battlemap) si el firewall "production_filter" (nftables) lo perdió.
# Lo corre cada 2 minutos el timer coverao-puerto.timer (lo instala coverao-deploy o el comando
# de deploy/FIREWALL.md). En un servidor sin esa tabla no hace nada.
# El chat de voz (D-531) usa el mismo número en UDP: se abre sólo si existe /etc/coverao/voz-udp,
# que lo crea deploy/instalar-voz.sh.
[ $# -gt 0 ] || set -- 7666
nft list chain inet production_filter input >/dev/null 2>&1 || exit 0
abrir() {
  nft list chain inet production_filter input | grep -q "$1 dport $2 " && return 0
  nft add rule inet production_filter input "$1" dport "$2" accept comment '"CoverAO"'
  logger -t coverao "puerto $2/$1 reabierto en inet production_filter"
}
for PUERTO in "$@"; do
  abrir tcp "$PUERTO"
  if [ -e /etc/coverao/voz-udp ]; then abrir udp "$PUERTO"; fi
done
