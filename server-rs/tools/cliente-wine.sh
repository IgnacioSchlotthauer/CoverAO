#!/usr/bin/env bash
# Prepara y abre el cliente ORIGINAL de CoverAO (VB6) con Wine en Linux, para probarlo contra el
# servidor en Rust sin una PC con Windows. No modifica nada de Cliente/: trabaja sobre una copia.
#
# Uso (como usuario NO root; Wine no arranca como root en algunos entornos):
#   server-rs/tools/cliente-wine.sh [carpeta-de-trabajo=~/coverao-cliente]
#
# Requisitos (Ubuntu 24.04), como root:
#   dpkg --add-architecture i386 && apt-get update
#   apt-get install -y --no-install-recommends wine wine32:i386 wine64 winetricks cabextract \
#       libgl1:i386 libgl1-mesa-dri:i386 libglx-mesa0:i386
#   (sin pantalla: apt-get install -y xvfb y exportar DISPLAY=:99 con `Xvfb :99 &`)
#
# Qué hace:
#   1. Copia Cliente/ a la carpeta de trabajo y pone el ejecutable compilado que trae el repo
#      (Cliente/Codigo/CODIGO/Forms/Hunter AO.exe, apunta a 127.0.0.1:7666) en la raíz.
#   2. Convierte a CRLF los .ini/.txt de la copia: el repo los guarda con LF y el lector de INI del
#      cliente corta líneas en vbCrLf (sin esto, error 9 en CargarParticulas).
#   3. Crea un prefijo de Wine, instala MFC42 (lo necesita CSWSK32.OCX, el socket del cliente) y
#      registra los OCX/DLL que trae Cliente/.
#   4. Abre el cliente. El servidor en Rust tiene que estar escuchando en 127.0.0.1:7666.
set -euo pipefail

if [ "$(id -u)" -eq 0 ]; then
  echo "Correr como usuario normal, no root." >&2
  exit 1
fi
REPO="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
DEST="${1:-$HOME/coverao-cliente}"
export WINEPREFIX="${WINEPREFIX:-$DEST/prefijo-wine}"
export WINEDEBUG="${WINEDEBUG:--all}"
: "${DISPLAY:?Falta DISPLAY (en un servidor sin pantalla: Xvfb :99 & export DISPLAY=:99)}"

echo "==> Copia del cliente en $DEST"
mkdir -p "$DEST/cliente"
(cd "$REPO/Cliente" && tar --exclude=./Codigo -cf - .) | (cd "$DEST/cliente" && tar -xf -)
cp "$REPO/Cliente/Codigo/CODIGO/Forms/Hunter AO.exe" "$DEST/cliente/Cover AO.exe"

echo "==> Fines de línea CRLF en los .ini/.txt de la copia"
find "$DEST/cliente" \( -iname '*.ini' -o -iname '*.txt' \) -print0 |
  while IFS= read -r -d '' f; do
    grep -q $'\r' "$f" || sed -i 's/$/\r/' "$f"
  done

if [ ! -d "$WINEPREFIX/drive_c" ]; then
  echo "==> Prefijo de Wine en $WINEPREFIX"
  wineboot -i >/dev/null 2>&1 || true
  winetricks -q mfc42
fi
SYS="$WINEPREFIX/drive_c/windows/syswow64"
[ -d "$SYS" ] || SYS="$WINEPREFIX/drive_c/windows/system32"

echo "==> Registrando OCX y DLL del cliente"
C="$DEST/cliente"
for f in msvbvm60.dll dx8vb.dll MSWINSCK.OCX CSWSK32.OCX COMDLG32.OCX RICHTX32.OCX MSINET.OCX \
         Captura.ocx FM20.DLL vbabdx.dll aamd532.dll zlib.dll Unzip32.dll ECmodule.dll; do
  cp "$C/$f" "$SYS/"
done
cp "$C/Msvbvm50.dll" "$SYS/MSVBVM50.DLL"   # lo usa Captura.ocx
REGSVR="C:\\windows\\syswow64\\regsvr32.exe"
[ -d "$WINEPREFIX/drive_c/windows/syswow64" ] || REGSVR="regsvr32"
for f in dx8vb.dll MSWINSCK.OCX CSWSK32.OCX COMDLG32.OCX RICHTX32.OCX MSINET.OCX Captura.ocx FM20.DLL; do
  wine "$REGSVR" /s "$f" || echo "    (no se pudo registrar $f)"
done

echo "==> Abriendo el cliente (elegir un servidor de la lista antes de conectar)"
cd "$C"
exec wine "Cover AO.exe"
