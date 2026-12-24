#!/usr/bin/env bash
# Instala el modo Battlemap (D-482) como segundo servicio en el VPS donde ya corre CoverAO.
# Se corre UNA sola vez, después de que el pipeline desplegó una versión que lo incluye:
#
#   cd /home/CoverAO && git pull && sudo server-rs/deploy/instalar-battle.sh
#
# Qué hace: comprueba que el binario y los datos instalados traigan el battle; crea
# /var/lib/coverao-battle y /var/log/coverao-battle; copia battle.toml a /etc/coverao (si no
# está); agrega `nombres_battle` a server.toml para que no se repitan nombres entre cuentas (el
# mundo lo toma en su próximo reinicio: este script NO reinicia el mundo); instala el servicio,
# el respaldo diario y la rotación de logs; abre el puerto 7667 y arranca coverao-battle.
# Es idempotente. No toca personajes ni cuentas. Más detalle y cómo sacarlo: deploy/BATTLE.md.
set -euo pipefail

[ "$(id -u)" -eq 0 ] || { echo "Correr como root (sudo $0)" >&2; exit 1; }

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BIN=/opt/coverao/bin
ETC=/etc/coverao
PUERTO=7667

# Un binario viejo no conoce las claves nuevas y el mundo no arrancaría con `nombres_battle`.
if ! [ -x "$BIN/ao-server" ] || ! grep -aq nombres_battle "$BIN/ao-server"; then
  echo "ERROR: el ao-server instalado en $BIN todavía no trae el Battlemap." >&2
  echo "       Esperá a que termine el despliegue de GitHub y volvé a correr este comando." >&2
  exit 1
fi
[ -f /opt/coverao/data/Dat/Battle.dat ] || { echo "ERROR: falta /opt/coverao/data/Dat/Battle.dat (lo copia el despliegue)" >&2; exit 1; }
[ -d /var/lib/coverao/Cuentas ] || { echo "ERROR: no encuentro las cuentas del mundo en /var/lib/coverao" >&2; exit 1; }

echo "==> Carpetas"
install -d -m 0750 -o coverao -g coverao /var/lib/coverao-battle /var/log/coverao-battle

echo "==> Configuración"
if [ -f "$ETC/battle.toml" ]; then
  echo "    $ETC/battle.toml ya existe: no se toca"
else
  install -m 0644 -o root -g root "$DIR/battle.toml" "$ETC/battle.toml"
fi
if grep -q '^[[:space:]]*nombres_battle' "$ETC/server.toml"; then
  echo "    server.toml ya tiene nombres_battle"
elif grep -q '^\[compat\]' "$ETC/server.toml"; then
  cp -p "$ETC/server.toml" "$ETC/server.toml.antes-battle"
  sed -i '0,/^\[compat\]/s||[compat]\nnombres_battle = "/var/lib/coverao-battle"  # no repetir nombres del battle entre cuentas (D-484)|' "$ETC/server.toml"
  echo "    nombres_battle agregado a server.toml (copia en server.toml.antes-battle)"
else
  echo "AVISO: server.toml no tiene [compat]; agregá a mano: nombres_battle = \"/var/lib/coverao-battle\"" >&2
fi

echo "==> Servicio, respaldo y logs"
install -m 0644 "$DIR/coverao-battle.service" /etc/systemd/system/coverao-battle.service
install -m 0755 -o root -g root "$DIR/coverao-backup.sh" "$BIN/coverao-backup.sh"
install -m 0755 -o root -g root "$DIR/coverao-deploy.sh" "$BIN/coverao-deploy"
install -m 0644 "$DIR/coverao.logrotate" /etc/logrotate.d/coverao
systemctl daemon-reload

echo "==> Puerto $PUERTO"
if command -v ufw >/dev/null 2>&1 && ufw status 2>/dev/null | grep -q '^Status: active'; then
  ufw allow "$PUERTO"/tcp comment 'CoverAO Battlemap' >/dev/null
  echo "    abierto en ufw"
fi
# Con el firewall nftables del VPS: el vigilante revisa los dos puertos cada 2 minutos.
install -m 0755 "$DIR/coverao-puerto.sh" "$BIN/coverao-puerto"
if [ -f /etc/systemd/system/coverao-puerto.service ]; then
  sed -i "s|^ExecStart=.*|ExecStart=$BIN/coverao-puerto 7666 $PUERTO|" /etc/systemd/system/coverao-puerto.service
  systemctl daemon-reload
fi
if command -v nft >/dev/null 2>&1; then
  "$BIN/coverao-puerto" "$PUERTO" || true
fi

echo "==> Arrancando coverao-battle"
systemctl enable coverao-battle >/dev/null 2>&1
DESDE="$(date '+%Y-%m-%d %H:%M:%S')"
systemctl restart coverao-battle
for _ in $(seq 60); do
  if journalctl -u coverao-battle --since "$DESDE" --no-pager -q | grep -q 'Escuchando en'; then
    echo
    echo "Listo: el Battlemap está andando en el puerto $PUERTO."
    echo "  Estado:  systemctl status coverao-battle"
    echo "  Logs:    journalctl -u coverao-battle -f"
    echo "  Config:  $ETC/battle.toml"
    echo "  Falta:   la regla de nombres repetidos empieza en el mundo con su próximo reinicio"
    echo "           (el próximo despliegue lo hace solo)."
    exit 0
  fi
  sleep 1
done
echo "ERROR: coverao-battle no arrancó en 60 s. El mundo no cambió. Log:" >&2
journalctl -u coverao-battle --since "$DESDE" --no-pager -q | tail -n 30 >&2
exit 1
