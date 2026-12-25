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
| Registro de arenas y batallas por equipos | `/var/lib/coverao-battle/logs/Battle-Partidas.log` y, para el reporte de balance, `Battle-Partidas.csv` |
| Sospechas de trampa | `/var/lib/coverao-battle/logs/Battle-Sospechas.log` |
| Denuncias de los jugadores | `/var/lib/coverao-battle/logs/Battle-Denuncias.log` |
| Lo que hacen los GMs con `/BATTLE` | `/var/lib/coverao-battle/logs/Battle-GM.log` |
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

## Varios en la misma conexión

Dos personajes con la misma IP no pueden estar a la vez ni cobrar por matarse. Para un ciber o una casa
conocida se agrega la IP en `/etc/coverao/battle.toml`, en la sección `[battle]`, y se reinicia:

    ip_sin_control = ["200.1.2.3"]

Sin esa línea (un `battle.toml` de antes), no hay excepciones. La misma cuenta sigue sin poder.

## Comandos de GM

Los GMs del battle son los de `Server.ini`, igual que en el mundo. En el cliente nuevo está todo en
`/MOD`, solapa **Battle**; a mano:

| Comando | Quién | Qué hace |
|---|---|---|
| `/BATTLE INFO nick` | cualquier GM | monedas, números, conexión (desde Semidiós), sospechas y denuncias |
| `/BATTLE ENTRE nick otro` | cualquier GM | las últimas 20 muertes entre los dos |
| `/BATTLE DENUNCIAS` | cualquier GM | las últimas denuncias |
| `/BATTLE SACAR nick` | Semidiós | lo manda a la base |
| `/BATTLE CONGELAR nick` (y `DESCONGELAR`) | Semidiós | sigue jugando, pero no gana monedas ni aparece en el ranking |
| `/BATTLE BANRANKED nick días` | Semidiós | no puede jugar arenas por esos días; con 0 se lo saca |
| `/BATTLE MONEDAS nick ±n motivo` | Dios | le da o le saca monedas; el motivo es obligatorio |
| `/BATTLE RESETSTATS nick temporada` | Dios | le borra las estadísticas de esa temporada, y los títulos que ganó en ella |
| `/BATTLE EVENTO BANDERA` (o `COLINA`, `EQUIPOS`, `BANDOS`) `[jugadores] [minutos]` | Semidiós | lanza el evento; `BANDERA 4 1` es de 2 contra 2 y empieza en un minuto |
| `/BATTLE EVENTO CANCELAR` | Semidiós | suspende el anunciado |
| `/BATTLE TORNEO [inscripción] [cupos] [minutos]` | Semidiós | abre un torneo de 1 contra 1; `TORNEO 0 4 1` es gratis, para 4, y empieza en un minuto |
| `/BATTLE TORNEO CANCELAR` | Semidiós | lo suspende, aunque se esté jugando, y devuelve las inscripciones |
| `/BATTLE CLAN Los+Halcones` | cualquier GM | quiénes son, sus puntos y su Elo |
| `/BATTLE CLAN NOMBRE Los+Halcones Nombre+Nuevo` | Dios | le cambia el nombre |
| `/BATTLE CLAN DISOLVER Los+Halcones` | Dios | lo termina, y no se puede volver atrás |
| `/BATTLE TEMPORADA` | cualquier GM | qué temporada es y cuándo termina |
| `/BATTLE TEMPORADA CERRAR n` | Dios | termina ahora la temporada `n` (tiene que ser la de ahora) y reparte los premios |

Los espacios del nombre se escriben con `+` (`Ana+María`). Menos `SACAR`, todos sirven aunque el personaje
no esté conectado.

## Temporadas

Terminan solas, el lunes a las 6 (hora del servidor), cuando se cumplen las semanas de `Semanas` en la sección
`[TEMPORADA]` de `Battle.dat`. No hay que hacer nada: se guarda la foto final, se reparten los títulos y arranca la
siguiente. La página del ranking muestra también las que terminaron.

Lo que se guarda, en la carpeta de datos del battle:

- `Battle/Estado.dat`: el número de la temporada, el día en que empezó y la última semana cerrada.
- `Battle/temporadas/T1.json`, `T2.json`...: las tablas finales de cada una.
- `logs/Battle-Temporadas.log`: a quién le tocó cada título. `logs/Battle-Nombres.log`: los cambios de nombre.

Cada lunes a las 6 también se cierra la semana: los tres que más mataron llevan un aura hasta el otro lunes. Las muertes
que hacen falta están en `[AURAS]` de `Battle.dat` y quiénes fueron, en `logs/Battle-Semanas.log`.

Los títulos y colores que se venden, y sus precios, están en `[TITULOS]` y `[COLORES]` de `Battle.dat`.

## Guerra de bandos

Se cierra sola cada lunes a las 6, después de la semana. Los puntos, el premio, el día y la hora de la batalla están en
`[BANDOS]` de `Battle.dat`. Quién entró a cada uno, cómo terminó cada semana y quiénes cobraron queda en
`logs/Battle-Bandos.log`. `/BATTLE EVENTO BANDOS 4 0` lanza la batalla en el momento, con cuatro en total: suma los mismos
100 puntos que la del sábado.

## Clanes

Los manejan los jugadores con `/CLAN`. Están todos en `Battle/clanes.json`, que se guarda solo; no conviene tocarlo con el
servidor prendido. Lo que sale fundar uno, cuántos entran y cómo son los desafíos está en `[CLANES]` de `Battle.dat`. Todo lo
que pasa (quién entró, quién salió, cada desafío) queda en `logs/Battle-Clanes.log`. Si un líder no juega por 30 días, el mando
pasa solo al oficial más antiguo.

## Qué clase gana de más

El reporte muestra cuánto gana cada clase, contra quién, y cuánto daño y curación hace por minuto. En
la consola, los últimos 14 días:

```bash
sudo /opt/coverao/bin/ao-server balance /etc/coverao/battle.toml 14
```

Con `0` en vez de `14` cuenta todo, y con `parejo` al final deja sólo las peleas entre equipos
parecidos. También está en el panel, `http://IP:7667/estado?token=...`, si pusiste un `[admin] token`
en `battle.toml`.

Para ajustar una clase sólo en el Battle están los porcentajes de `[BALANCE]` en
`datos-editados/Dat/Battle.dat`: daño, defensa y curación. Conviene juntar dos semanas de peleas
antes de tocarlos y mover de a 5 por semana.

## Apagarlo

    sudo systemctl disable --now coverao-battle

Los despliegues no lo vuelven a prender. Los personajes de batalla quedan guardados. Para volver a
usarlo: `sudo systemctl enable --now coverao-battle`.
