# Despliegue automático con GitHub Actions

Cada push a `master` o a `claude/sweet-lovelace-ym0n01` que cambie `server-rs/`, `Servidor/`,
`datos-editados/`, los recursos del cliente (`Cliente/Graficos`, `Init`, `Interfaces`, `Recursos`)
o el workflow dispara [`.github/workflows/servidor.yml`](../../.github/workflows/servidor.yml):

1. Compila `ao-server` en release (Ubuntu 24.04 de GitHub).
2. Corre `cargo test` y `cargo clippy -- -D warnings`. **Si algo falla, no se despliega.**
3. Arma un paquete con el binario y los datos de `Servidor/` (sin el código VB6) con
   `datos-editados/` copiado encima, unos 10 MB.
4. Lo manda por SSH al VPS, donde [`coverao-deploy.sh`](coverao-deploy.sh):
   - copia los datos a `/opt/coverao/data`;
   - cambia el binario y guarda el anterior en `/opt/coverao/bin/ao-server.prev`;
   - reinicia `coverao` (SIGTERM: guarda a todos los conectados);
   - espera hasta 60 s a que el log diga `Escuchando en`. **Si no arranca, vuelve solo al
     binario anterior** y el workflow queda en rojo con el log del error.

Antes de eso, un job en Windows compila el cliente nuevo y, si está el secreto
`CLIENTE_CLAVE_FIRMA`, arma la carpeta firmada de parches del cliente; viaja en el mismo paquete
y el script la copia a `/opt/coverao/actualizaciones` (el servidor la reparte por el puerto del
juego). Si ese job falla, el servidor se despliega igual. Ver [ACTUALIZACIONES.md](ACTUALIZACIONES.md).

Nunca toca `/etc/coverao/server.toml` ni los personajes y cuentas de `/var/lib/coverao`.
Historial de despliegues en el VPS: `/var/log/coverao/deploys.log`.

También se puede lanzar a mano: GitHub → Actions → "Servidor CoverAO" → "Run workflow".

Sin los secretos configurados, el workflow compila y prueba igual, y avisa que no desplegó.

## Configuración (una sola vez)

### 1. En el VPS: el script de despliegue y una clave SSH que sólo pueda desplegar

Desde la carpeta del repo, actualizado (`git pull`):

```bash
install -m 0755 server-rs/deploy/coverao-deploy.sh /opt/coverao/bin/coverao-deploy
```

```bash
ssh-keygen -t ed25519 -N '' -C coverao-deploy -f /root/coverao-deploy
```

```bash
echo "restrict,command=\"/opt/coverao/bin/coverao-deploy\" $(cat /root/coverao-deploy.pub)" >> /root/.ssh/authorized_keys
```

`command=` ata la clave al script: con ella no se puede abrir una consola ni correr otra cosa,
sólo entregar un paquete. `restrict` además le quita reenvío de puertos, agente y terminal.

### 2. En GitHub: los secretos

Repo → Settings → Secrets and variables → Actions → "New repository secret":

| Secreto | Valor |
|---|---|
| `VPS_HOST` | IP o nombre del VPS (por ejemplo `153.76.114.208`) |
| `VPS_SSH_KEY` | contenido completo de `/root/coverao-deploy` (la clave **privada**, con las líneas `BEGIN`/`END`) |
| `VPS_KNOWN_HOSTS` | salida de `ssh-keyscan -t ed25519 IP_DEL_VPS`, corrido desde tu PC o desde el VPS |
| `VPS_USER` | opcional, por defecto `root` |
| `VPS_PORT` | opcional, por defecto `22` |

`VPS_KNOWN_HOSTS` hace que GitHub verifique que habla con tu VPS y no con otro.

Después de copiar la clave privada a GitHub, borrala del VPS:

```bash
rm /root/coverao-deploy
```

### 3. Probar

GitHub → Actions → "Servidor CoverAO" → "Run workflow". En el VPS:

```bash
tail /var/log/coverao/deploys.log
```

## Notas

- El firewall del VPS tiene que dejar entrar SSH desde GitHub. El `production_filter` de
  nftables limita SSH a 15 conexiones nuevas por minuto; un despliegue usa una sola.
- Si `fail2ban` llegara a bloquear una IP de GitHub (no debería: la clave es válida), el paso
  "Desplegar" falla por tiempo de espera; el servidor sigue con la versión anterior.
- Un despliegue reinicia el servidor: los jugadores conectados se desconectan unos segundos.
- Volver a una versión anterior: correr el workflow a mano sobre un commit viejo, o en el VPS
  `mv /opt/coverao/bin/ao-server.prev /opt/coverao/bin/ao-server && systemctl restart coverao`.
- El binario se compila en Ubuntu 24.04. Si el VPS tuviera una glibc más vieja no arrancaría;
  el script lo detecta y vuelve al anterior.

## Recuperar un respaldo

Cada noche se guarda todo en `/var/backups/coverao`, 14 días: `coverao-AAAAMMDD-HHMM.tar.gz` es el juego y
`coverao-battle-AAAAMMDD-HHMM.tar.gz`, el Battle. En los comandos, poné el nombre del archivo que elijas en lugar de `ARCHIVO`.

### El juego

```bash
systemctl stop coverao
mv /var/lib/coverao /var/lib/coverao-antes
install -d -m 0750 -o coverao -g coverao /var/lib/coverao
tar -xzf /var/backups/coverao/ARCHIVO -C /var/lib/coverao
chown -R coverao:coverao /var/lib/coverao
[ ! -f /etc/systemd/system/coverao-correo.service ] || install -d -m 0700 -o coverao -g coverao /var/lib/coverao/Correos
[ ! -f /etc/systemd/system/coverao-web.service ] || install -d -m 2750 -o coverao -g coverao-web /var/lib/coverao/Web
systemctl start coverao
for s in correo fotos web; do [ ! -f /etc/systemd/system/coverao-$s.service ] || systemctl restart coverao-$s; done
```

El último paso hace falta: los mails, las fotos y la página de la cuenta siguen mirando la carpeta vieja hasta que se reinician.

Los créditos se recuperan solos: el servidor ve que falta `creditos.db` y empieza desde la copia que trae el respaldo. Lo comprado
después de esa copia no está. No borres `/var/lib/coverao-antes` hasta comprobar que todo anda.

### El Battle

No toca el juego.

```bash
systemctl stop coverao-battle
mv /var/lib/coverao-battle /var/lib/coverao-battle-antes
install -d -m 0750 -o coverao -g coverao /var/lib/coverao-battle
tar -xzf /var/backups/coverao/ARCHIVO -C /var/lib/coverao-battle
chown -R coverao:coverao /var/lib/coverao-battle
systemctl start coverao-battle
```
