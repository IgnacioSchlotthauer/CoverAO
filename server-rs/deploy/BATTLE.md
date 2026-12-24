# Poner en marcha el Battlemap en el VPS

El Battlemap (PvP a nivel máximo con personajes aparte, `docs-migracion/PLAN-BATTLEMAP.md`) corre
como un **segundo servicio** del mismo `ao-server`: `coverao-battle`, en el puerto **7667**, con su
propia carpeta `/var/lib/coverao-battle`. El mundo (`coverao`, puerto 7666) no cambia.

Viene apagado. Para prenderlo, **una sola vez**, después de que termine el despliegue de GitHub
que lo incluye, en el VPS:

    sudo bash /opt/coverao/data/instalar-battle/instalar-battle.sh

El instalador llega con cada despliegue. El comando se puede repetir sin problema. Si algo falta (por ejemplo, el despliegue todavía no
terminó) lo dice y no cambia nada. Al final tiene que decir "Listo: el Battlemap está andando en
el puerto 7667".

Desde ahí, cada despliegue reinicia los dos, el respaldo diario guarda las dos carpetas
(`coverao-*.tar.gz` y `coverao-battle-*.tar.gz` en `/var/backups/coverao`) y el vigilante del
firewall cuida los dos puertos. Si el VPS tiene un firewall aparte en el panel del proveedor, hay
que abrir 7667/tcp también ahí.

| Qué | Dónde |
|---|---|
| Configuración | `/etc/coverao/battle.toml` (después de tocarla: `systemctl restart coverao-battle`) |
| Personajes de batalla | `/var/lib/coverao-battle/Charfile`, listas por cuenta en `Cuentas/` |
| Registro de muertes | `/var/lib/coverao-battle/logs/Battle-Muertes.csv` |
| Registro de monedas | `/var/lib/coverao-battle/logs/Battle-Monedas.log` |
| Mapas, precios, kit, monedas | `datos-editados/Dat/Battle.dat` del repo (llega con el despliegue) |
| Logs del servicio | `journalctl -u coverao-battle -f` y `/var/log/coverao-battle/` |

Las cuentas son las del mundo: se crean, se recuperan y se les cambia la contraseña en el mundo. El
battle las lee y no puede escribirlas (el servicio tiene esa carpeta en sólo lectura).

## Ranking en la web

`http://SERVIDOR:7667/ranking` (y `/ranking.json` para hacer otra cosa con los datos). Es pública y sin
contraseña: muestra sólo nombre de personaje, clase, raza y números, hasta 50 por tabla, y se renueva
una vez por minuto. Cada IP puede pedirla hasta 60 veces por minuto. Se apaga con
`ranking_web = false` en `/etc/coverao/battle.toml`; un `battle.toml` de antes, sin esa línea, la tiene
prendida.

## Apagarlo

    sudo systemctl disable --now coverao-battle

Los despliegues no lo vuelven a prender. Los personajes de batalla quedan guardados. Para volver a
usarlo: `sudo systemctl enable --now coverao-battle`.
