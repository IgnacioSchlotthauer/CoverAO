#!/usr/bin/env bash
# Instala el servidor de CoverAO (Rust) como servicio systemd en Ubuntu Server 24.04.
#
# Uso (desde la raíz del repo clonado, como root o con sudo):
#   sudo server-rs/deploy/install-ubuntu.sh [--puerto 7666] [--binario ruta/ao-server]
#                                           [--ssh-puerto 22] [--sin-ufw]
#
# Qué hace:
#   - instala paquetes (ufw, logrotate, cron y, si hace falta compilar, build-essential y Rust);
#   - compila ao-server en release (o usa --binario);
#   - crea el usuario de sistema sin privilegios "coverao" (sin shell ni login);
#   - copia los datos de Servidor/ a /opt/coverao/data (sólo lectura, sin el código VB6);
#   - estado del juego en /var/lib/coverao, logs en /var/log/coverao, config en /etc/coverao;
#   - instala el servicio systemd, la rotación de logs y el backup diario por cron;
#   - firewall ufw: deniega todo lo entrante salvo el puerto del juego (y SSH, para no
#     quedarse afuera del servidor; ver --ssh-puerto / --sin-ufw). Si ufw ya estaba activo sólo
#     agrega el puerto; si el servidor ya tiene otro firewall o servicios publicados (nftables,
#     Docker, k3s, nginx...) no activa ufw y avisa qué puerto abrir;
#   - instala /opt/coverao/bin/coverao-deploy para el pipeline de GitHub (deploy/PIPELINE.md).
# Es idempotente: se puede volver a correr para actualizar el binario o los datos.
# Nunca pisa /etc/coverao/server.toml ni el estado de /var/lib/coverao si ya existen.
set -euo pipefail

PUERTO=""
BINARIO=""
SSH_PUERTO=22
USAR_UFW=1
while [ $# -gt 0 ]; do
  case "$1" in
    --puerto) PUERTO="$2"; shift 2 ;;
    --binario) BINARIO="$2"; shift 2 ;;
    --ssh-puerto) SSH_PUERTO="$2"; shift 2 ;;
    --sin-ufw) USAR_UFW=0; shift ;;
    -h|--help) sed -n '2,20p' "$0"; exit 0 ;;
    *) echo "Opción desconocida: $1" >&2; exit 2 ;;
  esac
done

if [ "$(id -u)" -ne 0 ]; then
  echo "Correr como root (sudo $0)" >&2
  exit 1
fi

DEPLOY_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SERVER_RS="$(cd "$DEPLOY_DIR/.." && pwd)"
REPO="$(cd "$SERVER_RS/.." && pwd)"
DATOS_ORIGEN="$REPO/Servidor"
[ -f "$DATOS_ORIGEN/Server.ini" ] || { echo "No encuentro $DATOS_ORIGEN/Server.ini" >&2; exit 1; }

if [ -z "$PUERTO" ]; then
  PUERTO="$(sed -n 's/^StartPort=\([0-9]*\).*/\1/p' "$DATOS_ORIGEN/Server.ini" | head -1)"
  PUERTO="${PUERTO:-7666}"
fi

echo "==> Paquetes del sistema"
export DEBIAN_FRONTEND=noninteractive
apt-get update -q
apt-get install -y -q ca-certificates curl logrotate cron rsync ufw

echo "==> Binario"
if [ -z "$BINARIO" ]; then
  # Compila como el usuario que llamó a sudo (no como root), en su copia del repo.
  CONSTRUCTOR="${SUDO_USER:-root}"
  apt-get install -y -q build-essential pkg-config
  if ! sudo -u "$CONSTRUCTOR" -H bash -lc 'command -v cargo' >/dev/null 2>&1; then
    echo "    Instalando Rust (rustup, perfil mínimo) para $CONSTRUCTOR"
    sudo -u "$CONSTRUCTOR" -H bash -lc \
      'curl --proto "=https" --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal'
  fi
  sudo -u "$CONSTRUCTOR" -H bash -lc \
    "source \"\$HOME/.cargo/env\" 2>/dev/null || true; cd '$SERVER_RS' && cargo build --release --locked --bin ao-server"
  BINARIO="$SERVER_RS/target/release/ao-server"
fi
[ -x "$BINARIO" ] || { echo "No existe el binario $BINARIO" >&2; exit 1; }

echo "==> Usuario de sistema coverao"
if ! id coverao >/dev/null 2>&1; then
  useradd --system --home-dir /var/lib/coverao --no-create-home --shell /usr/sbin/nologin coverao
fi

echo "==> Carpetas"
install -d -m 0755 -o root -g root /opt/coverao /opt/coverao/bin /opt/coverao/data /etc/coverao
install -d -m 0750 -o coverao -g coverao /var/lib/coverao /var/log/coverao
install -d -m 0700 -o root -g root /var/backups/coverao

# Si el servicio ya existe, pararlo antes de reemplazar el binario (guarda a todos).
if systemctl list-unit-files coverao.service >/dev/null 2>&1 && systemctl is-active --quiet coverao; then
  echo "==> Deteniendo el servicio para actualizar"
  systemctl stop coverao
fi

install -m 0755 -o root -g root "$BINARIO" /opt/coverao/bin/ao-server
install -m 0755 -o root -g root "$DEPLOY_DIR/coverao-backup.sh" /opt/coverao/bin/coverao-backup.sh
install -m 0755 -o root -g root "$DEPLOY_DIR/coverao-deploy.sh" /opt/coverao/bin/coverao-deploy

echo "==> Datos originales -> /opt/coverao/data (sólo lectura)"
# Sin el código fuente VB6 ni los binarios de Windows; el estado mutable va a /var/lib/coverao.
rsync -a --delete \
  --exclude 'Codigo/' --exclude '*.VBP' --exclude '*.vbp' --exclude '*.vbw' --exclude '*.SCC' \
  "$DATOS_ORIGEN/" /opt/coverao/data/
if [ -d "$REPO/datos-editados" ]; then
  echo "==> Datos editados (datos-editados/) encima de los originales"
  rsync -a "$REPO/datos-editados/" /opt/coverao/data/
fi
chown -R root:root /opt/coverao/data
chmod -R u=rwX,go=rX /opt/coverao/data

echo "==> Configuración"
if [ ! -f /etc/coverao/server.toml ]; then
  install -m 0644 -o root -g root "$DEPLOY_DIR/server.toml" /etc/coverao/server.toml
  if [ "$PUERTO" != "7666" ]; then
    sed -i "s|^# port = 7666.*|port = $PUERTO|" /etc/coverao/server.toml
  fi
else
  echo "    /etc/coverao/server.toml ya existe: no se toca"
fi

echo "==> systemd, logrotate y cron"
install -m 0644 "$DEPLOY_DIR/coverao.service" /etc/systemd/system/coverao.service
install -m 0644 "$DEPLOY_DIR/coverao.logrotate" /etc/logrotate.d/coverao
install -m 0644 "$DEPLOY_DIR/coverao.cron" /etc/cron.d/coverao
# El journal guarda stdout/stderr del servicio; limitar su tamaño total.
install -d -m 0755 /etc/systemd/journald.conf.d
cat > /etc/systemd/journald.conf.d/coverao.conf <<'CONF'
[Journal]
SystemMaxUse=500M
CONF
systemctl restart systemd-journald || true
systemctl daemon-reload
systemctl enable coverao >/dev/null

echo "==> Firewall"
if [ "$USAR_UFW" != 1 ]; then
  echo "    --sin-ufw: no se toca el firewall. Abrí $PUERTO/tcp de entrada en el firewall que uses."
elif ufw status 2>/dev/null | grep -q '^Status: active'; then
  # ufw ya estaba activo: sólo se agrega el puerto del juego, sin cambiar sus políticas.
  ufw allow "$PUERTO"/tcp comment 'CoverAO' >/dev/null
  echo "    ufw ya estaba activo: se agregó $PUERTO/tcp"
else
  # Activar ufw con "deny incoming" en un servidor que ya tiene otro firewall o servicios
  # publicados (Docker, Kubernetes, nftables propio, webs) los deja sin acceso. En ese caso no
  # se activa: sólo se avisa qué puerto abrir.
  OTRO_FIREWALL=""
  for s in nftables firewalld k3s docker nginx apache2 caddy; do
    if systemctl is-active --quiet "$s" 2>/dev/null; then
      OTRO_FIREWALL="$OTRO_FIREWALL $s"
    fi
  done
  if iptables -S INPUT 2>/dev/null | grep -qv '^-P INPUT ACCEPT$'; then
    OTRO_FIREWALL="$OTRO_FIREWALL reglas-iptables"
  fi
  if [ -n "$OTRO_FIREWALL" ]; then
    echo "    AVISO: no se activa ufw porque el servidor ya tiene:$OTRO_FIREWALL"
    echo "    Abrí $PUERTO/tcp de entrada en el firewall que ya usás. Con nftables, por ejemplo:"
    echo "      nft add rule inet <tabla> input tcp dport $PUERTO accept"
    echo "    (y la misma regla en /etc/nftables.conf para que quede al reiniciar)."
  else
    echo "    ufw: entrante sólo $PUERTO/tcp (juego) y $SSH_PUERTO/tcp (SSH)"
    ufw default deny incoming >/dev/null
    ufw default allow outgoing >/dev/null
    ufw limit "$SSH_PUERTO"/tcp comment 'SSH' >/dev/null
    ufw allow "$PUERTO"/tcp comment 'CoverAO' >/dev/null
    ufw --force enable >/dev/null
    ufw status verbose
  fi
fi

echo "==> Iniciando"
systemctl restart coverao
sleep 3
systemctl --no-pager --lines=15 status coverao || true

cat <<FIN

Listo.
  Estado:       systemctl status coverao
  Logs:         journalctl -u coverao -f     (y /var/log/coverao/ao-server.log.*)
  Logs juego:   /var/lib/coverao/logs/
  Config:       /etc/coverao/server.toml     (después de editar: systemctl restart coverao)
  Backups:      /var/backups/coverao/        (diario 04:17, 14 días)
  Puerto:       $PUERTO/tcp
FIN
