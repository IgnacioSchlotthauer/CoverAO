#!/usr/bin/env bash
# Test de carga (Fase 6.5): levanta el servidor en release con datos de Servidor/, lanza
# `loadtest` y mide CPU/RAM del proceso del servidor cada 5 s.
# Uso: tools/loadtest.sh [clientes=200] [segundos=300] [puerto=17666]
set -euo pipefail
cd "$(dirname "$0")/.."
N=${1:-200}; SECS=${2:-300}; PORT=${3:-17666}
WORK=$(mktemp -d /tmp/coverao-load.XXXXXX)
# Datos como en producción: Servidor/ con lo de datos-editados/ encima (enlaces simbólicos,
# como `enlazar` en ao-server/tests/alineacion.rs).
python3 - "$(cd .. && pwd)" "$WORK/data" <<'PY'
import os, sys
raiz, dst = sys.argv[1], sys.argv[2]
def enlazar(src, dst, reemplazar):
    os.makedirs(dst, exist_ok=True)
    for n in os.listdir(src):
        if not reemplazar and n == "Codigo":
            continue
        p = os.path.join(src, n)
        if os.path.isdir(p):
            d = next((os.path.join(dst, x) for x in os.listdir(dst) if x.lower() == n.lower()), os.path.join(dst, n))
            enlazar(p, d, reemplazar)
        else:
            if reemplazar:
                for x in os.listdir(dst):
                    if x.lower() == n.lower():
                        os.remove(os.path.join(dst, x))
            os.symlink(p, os.path.join(dst, n))
enlazar(os.path.join(raiz, "Servidor"), dst, False)
enlazar(os.path.join(raiz, "datos-editados"), dst, True)
PY
# Todas las opciones de [compat] quedan en su valor por defecto (las nuevas encendidas: correo,
# chat global, guardias defensores...). El paquete Beta sólo para subir a nivel 50 a los
# personajes de prueba en la pasada `preparar` (LOADTEST_NIVEL).
cat > "$WORK/server.toml" <<TOML
data_dir = "$WORK/data"
save_dir = "$WORK/run-data"
[network]
bind = "127.0.0.1"
port = $PORT
[log]
level = "warn"
[compat]
limite_conexiones_ip = false
beta_packet_enabled = true
TOML
cargo build --release -q --bin ao-server --bin loadtest
./target/release/ao-server "$WORK/server.toml" > "$WORK/server.log" 2>&1 &
SRV=$!
trap 'kill $SRV 2>/dev/null || true' EXIT
for _ in $(seq 1 120); do
  (exec 3<>/dev/tcp/127.0.0.1/$PORT) 2>/dev/null && break
  sleep 0.5
done
# Pasada 1: crear los personajes y dejarlos repartidos (ver la doc de loadtest.rs).
LOADTEST_NIVEL=1 ./target/release/loadtest 127.0.0.1:$PORT "$N" 0 lt preparar | tee "$WORK/preparar.txt"
HZ=$(getconf CLK_TCK)
cpu_ticks() { awk '{print $14+$15}' /proc/$SRV/stat; }
echo "t_s rss_kib cpu_pct threads" > "$WORK/metrics.txt"
(
  prev=$(cpu_ticks); t=0
  while kill -0 $SRV 2>/dev/null; do
    sleep 5; t=$((t+5))
    cur=$(cpu_ticks) || break
    rss=$(awk '/VmRSS/{print $2}' /proc/$SRV/status)
    thr=$(awk '/Threads/{print $2}' /proc/$SRV/status)
    pct=$(awk -v a=$prev -v b=$cur -v hz=$HZ 'BEGIN{printf "%.1f", (b-a)/hz/5*100}')
    echo "$t $rss $pct $thr" >> "$WORK/metrics.txt"
    prev=$cur
  done
) &
MON=$!
RSS0=$(awk '/VmRSS/{print $2}' /proc/$SRV/status)
# Pasada 2: la carga medida.
./target/release/loadtest 127.0.0.1:$PORT "$N" "$SECS" lt | tee "$WORK/loadtest.txt"
sleep 6
kill $MON 2>/dev/null || true
echo "RSS antes de la carga (mundo cargado, personajes ya creados, sin clientes): ${RSS0} KiB"
echo "Métricas en $WORK/metrics.txt:"
awk 'NR>1{n++; s+=$3; if($3>m)m=$3; if($2>r)r=$2} END{printf "CPU media %.1f%%  pico %.1f%%  RSS pico %d KiB (%.1f MiB)\n", s/n, m, r, r/1024}' "$WORK/metrics.txt"
kill -TERM $SRV; wait $SRV || true
echo "Pánicos en el log del servidor: $(grep -c 'panicked' "$WORK/server.log" || true)"
echo "Directorio de trabajo: $WORK"
