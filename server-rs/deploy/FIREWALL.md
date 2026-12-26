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

## El puerto del Battlemap (7667)

El modo Battlemap (`coverao-battle.service`, ver [BATTLE.md](BATTLE.md)) escucha en el puerto
**7667**. `instalar-battle.sh` lo abre y le dice al vigilante que revise los dos
(`coverao-puerto 7666 7667`); los despliegues siguientes lo mantienen así mientras el servicio
esté instalado. Sin el Battlemap instalado, el vigilante sigue mirando sólo el 7666.

## El UDP del chat de voz

El chat de voz ([VOZ.md](VOZ.md)) usa el mismo número de puerto, pero en UDP. No se abre solo:
`instalar-voz.sh` lo abre una vez y deja la marca `/etc/coverao/voz-udp`, y desde ahí el vigilante
también lo reabre si se pierde.

## Que un ataque al SSH no te deje afuera

La regla actual (`tcp dport 22 ct state new limit rate 15/minute burst 30 packets accept`) cuenta
las conexiones de **todo internet juntas**: cuando los robots prueban contraseñas se gastan el
cupo y el SSH te da "Connection timed out" a vos también, aunque las webs anden. Se arregla
contando por IP.

En `/etc/nftables.conf`, dentro de `table inet production_filter`, agregá los dos conjuntos al lado
de los de Cloudflare:

    set ssh_por_ip { type ipv4_addr; flags dynamic, timeout; timeout 5m; }
    set ssh_por_ip6 { type ipv6_addr; flags dynamic, timeout; timeout 5m; }

y en `chain input` cambiá la línea del puerto 22 por estas dos:

    tcp dport 22 ct state new add @ssh_por_ip { ip saddr limit rate 15/minute burst 30 packets } accept
    tcp dport 22 ct state new add @ssh_por_ip6 { ip6 saddr limit rate 15/minute burst 30 packets } accept

Antes de aplicarlo, comprobá que el archivo no tenga errores (no cambia nada):

    nft -c -f /etc/nftables.conf

**Hacelo con la consola web (VNC) del proveedor abierta**, por si algo sale mal, y sin cerrar la
sesión de SSH que ya tenés. No recargues el archivo entero sin mirar antes qué más hay cargado:
Kubernetes y Docker agregan sus propias tablas y un `flush ruleset` se las lleva.

Lo que de verdad corta esos ataques es entrar con clave en vez de contraseña
(`PasswordAuthentication no` en `/etc/ssh/sshd_config`, después de probar que tu clave entra).
