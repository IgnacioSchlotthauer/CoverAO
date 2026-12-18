# Requisitos de hardware y costos estimados

## Lo que se midió

Test de carga de la Fase 6.5 (`tools/loadtest.sh 200 300`). Los datos crudos están en
[medicion-carga-200.txt](medicion-carga-200.txt).

| | |
|---|---|
| Máquina | 4 vCPU Intel Xeon 2.10 GHz, 16 GB RAM, Linux. El servidor y los 200 clientes falsos corrieron en la misma máquina |
| Datos | `Servidor/` completo: 851 mapas, 5099 NPCs con IA activa |
| Carga | 200 personajes conectados a la vez durante 300 s. Cada uno, cada 250 ms: caminar (50 %), atacar (30 %), hablar (10 %) o pedir posición (10 %) |
| Resultado | 200/200 logueados, 0 desconectados por el servidor, **0 pánicos** |
| Paquetes cliente→servidor | 775 por segundo (≈ 3,9 por jugador por segundo) |
| Tráfico servidor→clientes | 67,7 KiB/s en total ≈ **0,34 KiB/s por jugador** |
| CPU del servidor | media **8,0 %** de un núcleo, p50 7,6 %, p95 10,8 %, pico 15 % |
| RAM del servidor (RSS) | **282 MiB** de pico. 280 MiB son el mundo cargado sin nadie conectado; los 200 jugadores suman menos de 2 MiB |
| Hilos | 3 (la lógica del juego corre en un solo hilo, como el VB6) |

Repetido en diciembre de 2026 (D-221) con los datos de producción (`Servidor/` + `datos-editados/`,
5389 NPCs), el protocolo del cliente nuevo, personajes de nivel 50 y una acción de cada 20 que usa
las opciones nuevas (chat global, crear/unirse/dejar party, `/CORREO`, `/FMSG`, meditar): 200/200
logueados, 0 pánicos, 772 paquetes/s, 57,9 KiB/s, CPU media 4,3 % (pico 9,2 %), RSS pico 283 MiB.
Los números de arriba siguen valiendo. El único desconectado (1 de 200) es el anti-"telefrag" del
VB6 (R-103): al entrar, un personaje guardado en un 3x3 lleno expulsa al que está parado ahí.

Al arrancar sin jugadores el servidor ya usa ≈ 280 MiB de RAM y 3-5 % de un núcleo (timers e IA
de NPCs).

### Límites de la medición

- Los clientes falsos ejercitan movimiento, ataque cuerpo a cuerpo, chat y la difusión por áreas.
  No lanzan hechizos, no comercian, no trabajan y casi no pelean contra NPCs. Un jugador real
  genera más tráfico y más cálculo que uno de estos clientes.
- Los 200 personajes estaban en una sola zona del mapa 34, que es el peor caso de difusión por
  área: cada movimiento se manda a muchos vecinos.
- El costo de CPU por área crece más rápido que lineal con la cantidad de gente en la misma zona.
  Por eso para 500 jugadores se estima con margen en lugar de multiplicar.

## Requisitos estimados

En las estimaciones de tráfico, la columna "medido" usa los 0,34 KiB/s por jugador del test y la
columna "conservador" usa 3 KiB/s por jugador (≈ 9 veces lo medido) para cubrir hechizos,
inventario, comercio y mapas concurridos. Un mes son 2,59 millones de segundos y se supone el
pico de jugadores conectados las 24 horas, así que es una cota superior.

| Jugadores simultáneos | CPU estimada (un núcleo) | RAM del proceso | vCPU recomendadas | RAM del VPS | Disco | Tráfico saliente/mes (medido → conservador) |
|---|---|---|---|---|---|---|
| 50 | 5-10 % | ≈ 300 MiB | 1 | 1 GB | 20 GB SSD | ≈ 45 GB → ≈ 390 GB |
| 200 | 10-30 % | ≈ 320 MiB | 2 | 2 GB | 25 GB SSD | ≈ 175 GB → ≈ 1,6 TB |
| 500 | 30-80 % | ≈ 400 MiB | 2-4 (priorizar núcleos rápidos) | 2-4 GB | 30 GB SSD | ≈ 440 GB → ≈ 3,9 TB |

- **CPU:** la lógica es de un solo hilo, así que importa más la velocidad de un núcleo que la
  cantidad. La segunda vCPU queda para el sistema, el journal, los backups y las rachas de
  guardado (`IntervaloWS`, el WorldSave y el guardado de todos los usuarios).
- **RAM:** el proceso casi no crece por jugador. El resto de la RAM del VPS es para el sistema
  operativo y la caché de disco. Con 1 GB alcanza para 50 jugadores; con 2 GB hay margen para
  compilar en el mismo VPS (`cargo build --release` usa más de 1 GB; si no hay memoria, compilar
  en otra máquina y usar `install-ubuntu.sh --binario`).
- **Disco:** sistema ≈ 5-8 GB, datos de `Servidor/` 58 MB, binario ≈ 10 MB. Cada personaje
  ocupa unos 4 KB de charfile más 4 KB de cuenta. Los backups diarios comprimidos se guardan 14
  días (`coverao-backup.sh`). Los logs rotan semanalmente y el journal está limitado a 500 MB.
- **Red:** el tráfico entrante es mucho menor que el saliente (paquetes de 1 a 30 bytes). Lo
  que más pesa es la latencia: conviene que el VPS esté cerca de los jugadores.

## Recomendación

| Tamaño | Para | Precio mensual |
|---|---|---|
| 1 vCPU / 1 GB / 20-25 GB SSD / ≥ 1 TB de tráfico | hasta ≈ 50 jugadores, o para pruebas | a verificar |
| **2 vCPU / 2 GB / 40 GB SSD / ≥ 2 TB de tráfico** | **hasta ≈ 200 jugadores (recomendado para arrancar)** | a verificar |
| 4 vCPU / 4 GB / 80 GB SSD / ≥ 4 TB de tráfico | ≈ 500 jugadores | a verificar |

Los precios no están incluidos a propósito: dependen del proveedor, la región y el momento, y
hay que verificarlos al contratar. Al comparar ofertas conviene revisar:

- que sea x86-64 o ARM64 con Ubuntu 24.04 disponible (el servidor compila en ambas);
- cuánto tráfico mensual incluye y cuánto cuesta el excedente;
- que tenga una región cercana a los jugadores (latencia);
- que permita IPv4 pública fija (el cliente original se conecta a una IP o nombre fijo, ver
  [CLIENTE.md](CLIENTE.md));
- si ofrece snapshots o backups automáticos, que complementan al backup diario local.

Para repetir la medición en el VPS elegido (con el servicio detenido, o en otro puerto):

```bash
cd server-rs && tools/loadtest.sh 200 300 17666
```
