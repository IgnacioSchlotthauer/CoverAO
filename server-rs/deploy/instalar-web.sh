#!/usr/bin/env bash
# Pone en línea la página de la cuenta (D-564). Se corre UNA sola vez en el VPS, con el dominio ya comprado y el
# túnel creado en Cloudflare (los pasos están en WEB.md):
#
#   sudo bash /opt/coverao/data/instalar-web/instalar-web.sh
#
# Pide la dirección y el token del túnel, que queda en /etc/coverao/tunel.token y sólo lee root: no pasa por el chat ni
# por el repositorio. No abre puertos, no reinicia el juego ni toca cuentas o personajes, y los próximos despliegues la
# actualizan solos. Correrlo de nuevo cambia la dirección o el token. Para sacarla de línea: --sacar.
set -euo pipefail

[ "$(id -u)" -eq 0 ] || { echo "Correr como root (sudo $0)" >&2; exit 1; }

DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
CONF=/etc/coverao/web.toml
TOKEN=/etc/coverao/tunel.token
CARPETA=/var/lib/coverao/Web
UNIDADES=/etc/systemd/system
PUERTO=8088

if [ "${1:-}" = "--sacar" ]; then
  systemctl disable --now coverao-tunel coverao-web 2>/dev/null || true
  rm -f "$UNIDADES/coverao-tunel.service" "$UNIDADES/coverao-web.service" "$TOKEN" "$CONF" "$CARPETA/juego.sock"
  rmdir "$CARPETA" 2>/dev/null || true
  systemctl daemon-reload
  echo "Listo: la página de la cuenta quedó fuera de línea y se borró el token. El juego sigue igual."
  echo "Si no la vas a volver a usar, borrá también el túnel en Cloudflare."
  exit 0
fi

if ! grep -aq "Cuenta en la web: atendiendo" /opt/coverao/bin/ao-server 2>/dev/null || [ ! -f "$DIR/ao-web" ]; then
  echo "ERROR: el servidor instalado todavía no trae la página de la cuenta." >&2
  echo "       Esperá a que termine el despliegue de GitHub y volvé a correr este comando." >&2
  exit 1
fi

preguntar() { # preguntar "texto" "por defecto"
  local r
  read -rp "$1${2:+ [$2]}: " r </dev/tty
  r="$(printf '%s' "$r" | tr -d '[:cntrl:]' | sed 's/^ *//; s/ *$//')"
  printf '%s' "${r:-$2}"
}
leer() { [ ! -f "$CONF" ] || sed -n "s/^$1 = \"\(.*\)\"$/\1/p" "$CONF"; }

DOMINIO="$(preguntar "Dirección de la página de la cuenta (por ejemplo, cuenta.midominio.com)" "$(leer dominio)")"
DOMINIO="${DOMINIO#https://}"; DOMINIO="${DOMINIO%/}"; DOMINIO="${DOMINIO,,}"
[[ "$DOMINIO" =~ ^([a-z0-9]([a-z0-9-]*[a-z0-9])?\.)+[a-z]{2,}$ ]] || { echo "ERROR: \"$DOMINIO\" no es una dirección válida." >&2; exit 1; }
SITIO="$(preguntar "Dirección de la web principal, con https:// (Enter si todavía no hay)" "$(leer sitio)")"
[[ -z "$SITIO" || "$SITIO" =~ ^https://[A-Za-z0-9./_-]+$ ]] || { echo "ERROR: la web principal tiene que empezar con https://" >&2; exit 1; }

CAMBIAR=s
[ ! -s "$TOKEN" ] || CAMBIAR="$(preguntar "Ya hay un token del túnel cargado. ¿Cambiarlo? (s/n)" n)"
if [ "$CAMBIAR" = s ]; then
  echo "Pegá el token del túnel. También sirve pegar entero el comando de instalación que muestra Cloudflare."
  read -rsp "Token (no se ve al pegarlo): " K </dev/tty
  echo
  K="$(grep -oE 'eyJ[A-Za-z0-9+/=_-]{40,}' <<<"$K" | head -n 1 || true)"
  [ -n "$K" ] || { echo "ERROR: eso no es el token de un túnel (empieza con eyJ)." >&2; exit 1; }
  (umask 077; printf '%s' "$K" > "$TOKEN.nuevo")
  mv -f "$TOKEN.nuevo" "$TOKEN"
  unset K
fi

if ! cloudflared tunnel run --help 2>/dev/null | grep -- '--token-file' >/dev/null; then
  echo "==> Instalando cloudflared (del repositorio de Cloudflare)"
  install -d -m 0755 /usr/share/keyrings
  curl -fsSL https://pkg.cloudflare.com/cloudflare-main.gpg -o /usr/share/keyrings/cloudflare-main.gpg
  echo 'deb [signed-by=/usr/share/keyrings/cloudflare-main.gpg] https://pkg.cloudflare.com/cloudflared any main' > /etc/apt/sources.list.d/cloudflared.list
  apt-get update -qq
  DEBIAN_FRONTEND=noninteractive apt-get install -y -qq cloudflared >/dev/null
fi
[ -x /usr/bin/cloudflared ] || { echo "ERROR: falta /usr/bin/cloudflared." >&2; exit 1; }

echo "==> Página"
id coverao-web >/dev/null 2>&1 || useradd --system --user-group --no-create-home --shell /usr/sbin/nologin coverao-web
# El juego deja ahí el socket (la carpeta le pone el grupo) y ao-web lo puede usar, pero no crear nada.
install -d -m 2750 -o coverao -g coverao-web "$CARPETA"
printf 'escucha = "127.0.0.1:%s"\ndominio = "%s"\nsitio = "%s"\n' "$PUERTO" "$DOMINIO" "$SITIO" > "$CONF"
chmod 0644 "$CONF"
install -m 0755 "$DIR/ao-web" /opt/coverao/bin/ao-web.nuevo
mv -f /opt/coverao/bin/ao-web.nuevo /opt/coverao/bin/ao-web
install -m 0644 "$DIR/coverao-web.service" "$DIR/coverao-tunel.service" "$UNIDADES/"
systemctl daemon-reload
systemctl enable coverao-web coverao-tunel >/dev/null 2>&1
systemctl restart coverao-web coverao-tunel

pedir() { curl -sS -m 10 -X POST -H "Origin: https://$DOMINIO" -H 'Content-Type: application/json' -H 'X-Legion: 1' -d '{}' "$@"; }
probar() { # probar "qué" segundos comando...: hasta que conteste el juego
  local que="$1" n="$2" r=
  shift 2
  echo "==> Probando $que"
  for _ in $(seq "$n"); do
    r="$("$@" 2>&1 || true)"
    if grep -q '"afuera":true' <<<"$r"; then return 0; fi
    sleep 1
  done
  printf '%s\n' "$r" | head -c 300 >&2
  echo >&2
  return 1
}
if ! probar "la página con el juego" 20 pedir -H "Host: $DOMINIO" -H 'CF-Connecting-IP: 127.0.0.1' "http://127.0.0.1:$PUERTO/api/resumen"; then
  echo "ERROR: la página no pudo hablar con el juego. Mirá:" >&2
  echo "       journalctl -u coverao-web -u coverao -n 30 --no-pager" >&2
  exit 1
fi
if ! probar "https://$DOMINIO" 40 pedir "https://$DOMINIO/api/resumen"; then
  echo "La página anda, pero desde internet todavía no se llega. En Cloudflare, dentro del túnel:" >&2
  echo "  Routes > Add route > Published application, con $DOMINIO y Service URL http://localhost:$PUERTO" >&2
  echo "Si ya lo hiciste, esperá unos minutos y abrí https://$DOMINIO. Para ver el túnel:" >&2
  echo "  journalctl -u coverao-tunel -n 30 --no-pager" >&2
  exit 1
fi
echo
echo "Listo: la página de la cuenta está en https://$DOMINIO"
[ -f /etc/systemd/system/coverao-correo.service ] ||
  echo "AVISO: falta el código por mail (instalar-correo.sh). Sin eso no se puede cambiar la contraseña ni el mail desde la web."
