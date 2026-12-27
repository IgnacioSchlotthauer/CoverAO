#!/usr/bin/env bash
# Prende el código por mail al entrar a la cuenta (D-561). Se corre UNA sola vez en el VPS, después de que el
# pipeline desplegó una versión que lo incluye:
#
#   sudo bash /opt/coverao/data/instalar-correo/instalar-correo.sh
#
# Pide los datos de la casilla que va a mandar los mails (ver CORREO.md) y los guarda en /etc/coverao/correo.conf,
# que sólo lee root: no pasan por el chat, el repositorio ni el juego. Usa el Python de Ubuntu. No reinicia el
# juego ni toca cuentas, y los próximos despliegues lo actualizan solos. Correrlo de nuevo cambia la casilla.
# Para apagarlo: --sacar (las cuentas vuelven a entrar sólo con la contraseña).
set -euo pipefail

[ "$(id -u)" -eq 0 ] || { echo "Correr como root (sudo $0)" >&2; exit 1; }

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CONF=/etc/coverao/correo.conf
UNIDAD=/etc/systemd/system/coverao-correo.service
CARPETA=/var/lib/coverao/Correos

if [ "${1:-}" = "--sacar" ]; then
  systemctl disable --now coverao-correo 2>/dev/null || true
  rm -f "$UNIDAD" "$CONF" "$CARPETA/servicio"
  systemctl daemon-reload
  echo "Listo: ya no se mandan mails y se borró la clave de la casilla. Se entra sólo con la contraseña."
  exit 0
fi

if ! grep -aq "El staff nunca te va a pedir este" /opt/coverao/bin/ao-server 2>/dev/null; then
  echo "ERROR: el ao-server instalado todavía no pide el código por mail." >&2
  echo "       Esperá a que termine el despliegue de GitHub y volvé a correr este comando." >&2
  exit 1
fi
command -v python3 >/dev/null || { apt-get update -qq; DEBIAN_FRONTEND=noninteractive apt-get install -y -qq python3 >/dev/null; }

preguntar() { # preguntar "texto" "por defecto"
  local r
  read -rp "$1${2:+ [$2]}: " r </dev/tty
  r="$(printf '%s' "$r" | tr -d '[:cntrl:]' | sed 's/^ *//; s/ *$//')"
  printf '%s' "${r:-$2}"
}

CAMBIAR=s
if [ -s "$CONF" ]; then
  CAMBIAR="$(preguntar "Ya hay una casilla cargada. ¿Cambiarla? (s/n)" n)"
fi
if [ "$CAMBIAR" = s ]; then
  echo "La casilla que va a mandar los mails. Con Gmail alcanza con apretar Enter en las dos primeras."
  SERVIDOR="$(preguntar "Servidor de salida (SMTP)" smtp.gmail.com)"
  PUERTO="$(preguntar "Puerto" 587)"
  [[ "$PUERTO" =~ ^[0-9]+$ ]] || { echo "ERROR: el puerto es un número." >&2; exit 1; }
  USUARIO="$(preguntar "Usuario (en Gmail, el mail completo)" "")"
  [ -n "$USUARIO" ] || { echo "ERROR: falta el usuario." >&2; exit 1; }
  DE="$USUARIO"
  [[ "$USUARIO" == *@* && "$SERVIDOR" == smtp.gmail.com ]] || DE="$(preguntar "Mail que ve el jugador como remitente" "$([[ "$USUARIO" == *@* ]] && echo "$USUARIO")")"
  [[ "$DE" == *@*.* ]] || { echo "ERROR: el remitente tiene que ser un mail." >&2; exit 1; }
  read -rsp "Clave (en Gmail, la contraseña de aplicación; no se ve al pegarla): " K </dev/tty
  echo
  K="$(printf '%s' "$K" | tr -d '[:cntrl:]')"
  # Google muestra la suya en grupos separados por espacios.
  [ "$SERVIDOR" != smtp.gmail.com ] || K="${K// /}"
  [ -n "$K" ] || { echo "ERROR: sin la clave no se puede mandar." >&2; exit 1; }
  install -d -m 0755 /etc/coverao
  (umask 077; printf 'servidor=%s\npuerto=%s\nusuario=%s\nclave=%s\nde=%s\n' "$SERVIDOR" "$PUERTO" "$USUARIO" "$K" "$DE" > "$CONF.nueva")
  chown root:root "$CONF.nueva"
  mv -f "$CONF.nueva" "$CONF"
  unset K
fi

install -d -m 0700 -o coverao -g coverao "$CARPETA"
rm -f "$CARPETA/servicio"
install -m 0644 "$DIR/coverao-correo.service" "$UNIDAD"
systemctl daemon-reload
systemctl enable coverao-correo >/dev/null 2>&1
DESDE="$(date '+%Y-%m-%d %H:%M:%S')"
registro() { journalctl -u coverao-correo --since "$DESDE" --no-pager -q -o cat; }
systemctl restart coverao-correo

echo "==> Probando la casilla"
ANDA=
for _ in $(seq 40); do
  L="$(registro)"
  if grep -q '^Mandando mails' <<<"$L"; then ANDA=1; break; fi
  grep -q '^NO se pueden' <<<"$L" && break
  sleep 1
done
if [ -z "$ANDA" ]; then
  echo "ERROR: el servicio quedó instalado pero no puede mandar. Lo último que dijo:" >&2
  registro | tail -n 5 >&2
  echo "       Mientras no ande, el juego no le pide el código a nadie. Ver CORREO.md." >&2
  exit 1
fi

PARA="$(preguntar "Anda. ¿A qué mail te mando una prueba? (Enter para no mandar)" "")"
if [ -n "$PARA" ]; then
  F="$CARPETA/$(date +%s)-prueba"
  (umask 077; printf '%s\nPrueba de LegionAO\nSi te llegó este mail, el código para entrar a la cuenta ya funciona.\n' "$PARA" > "$F.nuevo")
  chown coverao:coverao "$F.nuevo"
  mv "$F.nuevo" "$F.mail"
  for _ in $(seq 40); do [ -e "$F.mail" ] || break; sleep 1; done
  registro | grep -- '-prueba.mail' | tail -n 1
  echo "Fijate si llegó, también en correo no deseado."
fi
echo
echo "Listo: al entrar, el juego le ofrece a cada jugador confirmar su mail. Desde ahí se pide el código en computadoras nuevas."
