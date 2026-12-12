#!/usr/bin/env bash
# Test de carga (Fase 6.5): levanta el servidor en release con datos de Servidor/, lanza
# `loadtest` y mide CPU/RAM del proceso del servidor cada 5 s.
# Uso: tools/loadtest.sh [clientes=200] [segundos=300] [puerto=17666]
set -euo pipefail
cd "$(dirname "$0")/.."
N=${1:-200}; SECS=${2:-300}; PORT=${3:-17666}
WORK=$(mktemp -d /tmp/coverao-load.XXXXXX)
cat > "$WORK/server.toml" <<TOML
data_dir = "$(cd ../Servidor && pwd)"
save_dir = "$WORK/run-data"
[network]
bind = "127.0.0.1"
port = $PORT
[log]
level = "warn"
[compat]
limite_conexiones_ip = false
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
./target/release/loadtest 127.0.0.1:$PORT "$N" 0 lt preparar | tee "$WORK/preparar.txt"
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
