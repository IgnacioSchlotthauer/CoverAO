# El puerto del juego en un servidor con firewall propio

En el VPS de producción el firewall es la tabla de nftables `inet production_filter` (política
`drop`). Algo en ese servidor vuelve a cargar las reglas todos los días y se pierde la regla que
abre el puerto 7666, así que nadie puede entrar aunque el servidor esté andando.

Solución: un timer de systemd (`coverao-puerto.timer`) corre cada 2 minutos
`/opt/coverao/bin/coverao-puerto`, que agrega la regla sólo si falta (y lo anota en el log del
sistema: `journalctl -t coverao`). Lo instala solo el script de despliegue (`coverao-deploy`)
desde el segundo despliegue después de este cambio, porque el script nuevo se instala al terminar
el primero.

Para instalarlo ya, en el VPS:

    cd /home/CoverAO && git pull && sudo install -m 0755 server-rs/deploy/coverao-puerto.sh /opt/coverao/bin/coverao-puerto && sudo install -m 0755 server-rs/deploy/coverao-deploy.sh /opt/coverao/bin/coverao-deploy

y después el próximo despliegue (cualquier push) crea el timer. Para comprobarlo:

    systemctl list-timers coverao-puerto.timer
    journalctl -t coverao -n 5

Si además querés que la regla no se pierda nunca, agregala a `/etc/nftables.conf` debajo de la
línea de Cloudflare v6 (`tcp dport 7666 accept comment "CoverAO"`).
