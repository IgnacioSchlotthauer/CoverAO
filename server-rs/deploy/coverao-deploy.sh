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
#   actualizaciones/  carpeta de parches del cliente armada por ao-publicar (opcional; ver
#               deploy/ACTUALIZACIONES.md). Va a /opt/coverao/actualizaciones, que el servidor
#               sirve por HTTP en el puerto del juego. Si no viene, se deja la que había.
#   coverao-deploy    versión nueva de este script (opcional): se instala al terminar bien,
#               para que los cambios del script lleguen solos en el próximo despliegue.
#
# Pasos: descomprime en una carpeta temporal, copia los datos a /opt/coverao/data, cambia el
# binario guardando el anterior en ao-server.prev, reinicia el servicio (SIGTERM: guarda a todos)
# y espera a que vuelva a escuchar. Si no arranca, vuelve al binario anterior y sale con error.
# Si está instalado el Battlemap (coverao-battle.service, D-482) también lo reinicia, después del
# mundo; si no está, no hace nada. Lo mismo los servicios de las caras con foto (D-554), de los mails (D-561) y de la
# página de la cuenta (D-564).
# Nunca toca /etc/coverao/server.toml ni los personajes y cuentas de /var/lib/coverao.
set -euo pipefail

BIN=/opt/coverao/bin/ao-server
DATA=/opt/coverao/data
ACT=/opt/coverao/actualizaciones
MAX_BYTES=$((1024 * 1024 * 1024))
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

if [ -d "$TMP/actualizaciones" ]; then
  if [ -f "$TMP/actualizaciones/manifiesto.json" ] && [ -d "$TMP/actualizaciones/objetos" ]; then
    echo "==> Actualizaciones del cliente -> $ACT"
    install -d -m 0755 -o root -g root "$ACT" "$ACT/objetos"
    # Quien está bajando el parche justo ahora tiene la lista anterior: sus archivos se quedan hasta el
    # despliegue siguiente. Primero los nuevos, después el manifiesto (de forma atómica) y al final se borra lo que sobra.
    quedan="$TMP/objetos-que-quedan"
    { ls "$TMP/actualizaciones/objetos"; grep -oE '[0-9a-f]{64}' "$ACT/manifiesto.json" 2>/dev/null || true; } | LC_ALL=C sort -u > "$quedan"
    rsync -a "$TMP/actualizaciones/objetos/" "$ACT/objetos/"
    install -m 0644 -o root -g root "$TMP/actualizaciones/manifiesto.json" "$ACT/manifiesto.json.new"
    mv -f "$ACT/manifiesto.json.new" "$ACT/manifiesto.json"
    find "$ACT/objetos" -maxdepth 1 -type f -printf '%f\n' | LC_ALL=C sort | LC_ALL=C comm -23 - "$quedan" | (cd "$ACT/objetos" && xargs -r -d '\n' rm -f --)
    chown -R root:root "$ACT"
    chmod -R u=rwX,go=rX "$ACT"
  else
    echo "AVISO: actualizaciones/ sin manifiesto.json u objetos/: se deja la versión anterior" >&2
  fi
fi

echo "==> Binario"
[ -f "$BIN" ] && cp -p "$BIN" "$BIN.prev"
install -m 0755 -o root -g root "$TMP/ao-server" "$BIN.new"
mv -f "$BIN.new" "$BIN"

# Instala la versión del script que vino en el paquete (si es un script bash válido). `mv`
# reemplaza el archivo sin tocar el que está corriendo ahora.
actualizar_este_script() {
  local nuevo="$TMP/coverao-deploy" destino=/opt/coverao/bin/coverao-deploy
  [ -f "$nuevo" ] || return 0
  if head -n 1 "$nuevo" | grep -q '^#!/usr/bin/env bash' && bash -n "$nuevo"; then
    install -m 0755 -o root -g root "$nuevo" "$destino.new"
    mv -f "$destino.new" "$destino"
    echo "    script de despliegue actualizado"
  else
    echo "AVISO: el coverao-deploy del paquete no es válido; se conserva el actual" >&2
  fi
}

esperar_arranque() {
  local desde="$1" servicio="${2:-coverao}" i
  for ((i = 0; i < ESPERA_SEG; i++)); do
    if ! systemctl is-active --quiet "$servicio"; then
      sleep 1
      continue
    fi
    if journalctl -u "$servicio" --since "$desde" --no-pager -q | grep -q 'Escuchando en'; then
      return 0
    fi
    sleep 1
  done
  return 1
}

# D-482: el modo Battlemap corre como segundo servicio sólo si el dueño lo instaló con
# deploy/instalar-battle.sh. Sin instalar, el despliegue es el de siempre.
hay_battle() {
  [ -f /etc/systemd/system/coverao-battle.service ] && [ -f /etc/coverao/battle.toml ]
}

# Reinicia el battle con el binario nuevo. Un problema del battle avisa pero no hace fallar el
# despliegue ni vuelve atrás el mundo, que ya está andando.
reiniciar_battle() {
  hay_battle || return 0
  systemctl is-enabled --quiet coverao-battle 2>/dev/null || { echo "    coverao-battle está desactivado: no se reinicia"; return 0; }
  echo "==> Reiniciando coverao-battle"
  local desde
  desde="$(date '+%Y-%m-%d %H:%M:%S')"
  if systemctl restart coverao-battle && esperar_arranque "$desde" coverao-battle; then
    journalctl -u coverao-battle --since "$desde" --no-pager -q | tail -n 3
  else
    echo "AVISO: el Battlemap no arrancó con la versión nueva (el mundo sí). Log:" >&2
    journalctl -u coverao-battle --since "$desde" --no-pager -q | tail -n 20 >&2 || true
  fi
}

# D-554: el servicio que dibuja las caras con foto, sólo si el dueño lo instaló con
# deploy/instalar-fotos.sh. Se reinicia únicamente si cambió, para no cortar un dibujo.
actualizar_fotos() {
  local unidad=/etc/systemd/system/coverao-fotos.service de="$DATA/instalar-fotos" marca=/opt/coverao/fotos.sha nueva
  [ -f "$unidad" ] && [ -f "$de/fotos/servicio.py" ] || return 0
  nueva="$(cat "$de/coverao-fotos.service" "$de"/fotos/* | sha256sum | cut -d' ' -f1)"
  [ "$nueva" != "$(cat "$marca" 2>/dev/null)" ] || return 0
  echo "==> Actualizando coverao-fotos"
  install -m 0644 "$de/coverao-fotos.service" "$unidad"
  systemctl daemon-reload
  systemctl try-restart coverao-fotos && echo "$nueva" > "$marca"
}

# Lo mismo con el que manda los mails (D-561), si el dueño lo prendió con deploy/instalar-correo.sh.
actualizar_correo() {
  local unidad=/etc/systemd/system/coverao-correo.service de="$DATA/instalar-correo" marca=/opt/coverao/correo.sha nueva
  [ -f "$unidad" ] && [ -f "$de/correo/servicio.py" ] || return 0
  nueva="$(cat "$de/coverao-correo.service" "$de"/correo/* | sha256sum | cut -d' ' -f1)"
  [ "$nueva" != "$(cat "$marca" 2>/dev/null)" ] || return 0
  echo "==> Actualizando coverao-correo"
  install -m 0644 "$de/coverao-correo.service" "$unidad"
  systemctl daemon-reload
  systemctl try-restart coverao-correo && echo "$nueva" > "$marca"
}

# La página de la cuenta (D-564), si el dueño la puso en línea con deploy/instalar-web.sh.
actualizar_web() {
  local unidad=/etc/systemd/system/coverao-web.service de="$DATA/instalar-web" bin=/opt/coverao/bin/ao-web marca=/opt/coverao/web.sha nueva
  [ -f "$unidad" ] && [ -f "$de/ao-web" ] || return 0
  nueva="$(cat "$de/ao-web" "$de/coverao-web.service" "$de/coverao-tunel.service" | sha256sum | cut -d' ' -f1)"
  [ "$nueva" != "$(cat "$marca" 2>/dev/null)" ] || return 0
  echo "==> Actualizando coverao-web"
  install -m 0755 "$de/ao-web" "$bin.nuevo" && mv -f "$bin.nuevo" "$bin"
  install -m 0644 "$de/coverao-web.service" "$de/coverao-tunel.service" /etc/systemd/system/
  systemctl daemon-reload
  systemctl try-restart coverao-web && echo "$nueva" > "$marca"
}

# El respaldo diario (cron): la lista de lo que guarda crece con el juego.
actualizar_respaldo() {
  local de="$DATA/instalar-battle/coverao-backup.sh" a=/opt/coverao/bin/coverao-backup.sh
  [ -f "$de" ] && ! cmp -s "$de" "$a" || return 0
  bash -n "$de" && install -m 0755 -o root -g root "$de" "$a.nuevo" && mv -f "$a.nuevo" "$a" && echo "    respaldo diario actualizado"
}

# Vigilante del firewall: el puerto del juego se pierde cuando algo recarga las reglas de
# nftables (production_filter). Un timer lo vuelve a abrir cada 2 minutos. Ver deploy/FIREWALL.md.
# El UDP del chat de voz, sólo si el dueño lo abrió con deploy/instalar-voz.sh. El script es el mismo
# que deploy/coverao-puerto.sh.
instalar_vigilante_puerto() {
  command -v nft >/dev/null 2>&1 || return 0
  cat > /opt/coverao/bin/coverao-puerto <<'SCRIPT'
#!/bin/sh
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
SCRIPT
  chmod 0755 /opt/coverao/bin/coverao-puerto
  local puertos=7666
  hay_battle && puertos="7666 7667"
  cat > /etc/systemd/system/coverao-puerto.service <<UNIT
[Unit]
Description=Reabrir el puerto de CoverAO en nftables si se perdió
After=nftables.service

[Service]
Type=oneshot
ExecStart=/opt/coverao/bin/coverao-puerto $puertos
UNIT
  cat > /etc/systemd/system/coverao-puerto.timer <<'UNIT'
[Unit]
Description=Revisar cada 2 minutos que el puerto de CoverAO siga abierto

[Timer]
OnBootSec=30s
OnUnitActiveSec=2min

[Install]
WantedBy=timers.target
UNIT
  systemctl daemon-reload
  systemctl enable --now coverao-puerto.timer >/dev/null 2>&1 || true
  # shellcheck disable=SC2086
  /opt/coverao/bin/coverao-puerto $puertos || true
}
instalar_vigilante_puerto || echo "AVISO: no se pudo instalar el vigilante del puerto" >&2

echo "==> Reiniciando coverao"
DESDE="$(date '+%Y-%m-%d %H:%M:%S')"
systemctl restart coverao
if esperar_arranque "$DESDE"; then
  journalctl -u coverao --since "$DESDE" --no-pager -q | tail -n 5
  echo "$(date -Is) $VERSION ok" >> /var/log/coverao/deploys.log
  reiniciar_battle || true
  actualizar_fotos || echo "AVISO: no se pudo actualizar coverao-fotos" >&2
  actualizar_correo || echo "AVISO: no se pudo actualizar coverao-correo" >&2
  actualizar_web || echo "AVISO: no se pudo actualizar coverao-web" >&2
  actualizar_respaldo || echo "AVISO: no se pudo actualizar el respaldo diario" >&2
  actualizar_este_script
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
