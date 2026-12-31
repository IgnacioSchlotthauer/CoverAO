# syntax=docker/dockerfile:1
# Imagen del servidor de CoverAO en Rust (multi-stage).
#
# Se construye desde la RAÍZ del repo (necesita server-rs/ y Servidor/):
#   docker build -f server-rs/Dockerfile -t coverao-server .
#   docker run -d --name coverao -p 7666:7666 -p 7666:7666/udp -v coverao-estado:/var/lib/coverao coverao-server
#
# Los datos originales de Servidor/ quedan dentro de la imagen, de sólo lectura, en /opt/coverao/data.
# Todo lo que el juego escribe (Charfile, Cuentas, guilds, logs, Dat/*.dat que el VB6 reescribe,
# Server.ini) va al volumen /var/lib/coverao (save_dir). La primera vez se siembra con los
# Charfile/Cuentas/guilds/logs de Servidor/.
# Logs: `docker logs coverao` (stdout) y además /var/log/coverao/ao-server.log.AAAA-MM-DD dentro
# del contenedor (montá un volumen en /var/log/coverao para conservarlos).
# `docker stop` manda SIGTERM: el servidor guarda a todos y escribe "server cerrado." en Main.log.

FROM rust:1-bookworm AS build
WORKDIR /src
COPY server-rs/ ./server-rs/
WORKDIR /src/server-rs
RUN cargo build --release --locked --bin ao-server \
 && strip target/release/ao-server

FROM debian:bookworm-slim
RUN apt-get update \
 && apt-get install -y --no-install-recommends ca-certificates tzdata \
 && rm -rf /var/lib/apt/lists/* \
 && useradd --system --home-dir /var/lib/coverao --shell /usr/sbin/nologin coverao \
 && mkdir -p /var/lib/coverao /var/log/coverao /etc/coverao \
 && chown coverao:coverao /var/lib/coverao /var/log/coverao
COPY --from=build /src/server-rs/target/release/ao-server /usr/local/bin/ao-server
COPY Servidor/ /opt/coverao/data/
COPY server-rs/deploy/server.toml /etc/coverao/server.toml
# Zona horaria de las fechas de los logs y del charfile (el VB6 usaba la hora local de Windows).
ENV TZ=America/Argentina/Buenos_Aires
USER coverao
VOLUME ["/var/lib/coverao"]
# UDP: chat de voz (deploy/VOZ.md).
EXPOSE 7666/tcp 7666/udp
STOPSIGNAL SIGTERM
ENTRYPOINT ["/usr/local/bin/ao-server", "/etc/coverao/server.toml"]
