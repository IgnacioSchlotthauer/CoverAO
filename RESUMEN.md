# RESUMEN — Migración del servidor de CoverAO (VB6) a Rust

Todo el código nuevo está en `server-rs/`. `Cliente/` y `Servidor/` no se tocaron: el servidor en
Rust lee los mapas, `.dat` e `.ini` originales desde `Servidor/` (ruta configurable) y escribe el
estado (charfiles, cuentas, clanes, logs) en una carpeta aparte (`save_dir`).

Documentos:
- [PLAN.md](PLAN.md): tareas por fase con su estado.
- [MIGRATION_LOG.md](MIGRATION_LOG.md): decisiones D-xxx, rarezas del original replicadas R-xxx y bloqueos B-xxx.
- [docs-migracion/](docs-migracion/): `INVENTARIO.md`, `PROTOCOLO.md`, `FORMATOS.md`, `FORMULAS.md`.
- Despliegue en [server-rs/deploy/](server-rs/deploy/): `COSTOS.md`, `CLIENTE.md`, `WINDOWS.md` y el instalador para Ubuntu.

## Qué está hecho y probado

| Fase | Estado | Cómo se probó |
|---|---|---|
| 0 Relevamiento | Hecho | Inventario de los 64 módulos, formularios y clases del `.vbp`, protocolo completo (248 paquetes cliente→servidor y 115 servidor→cliente), formatos binarios y fórmulas con `archivo:línea` |
| 1 Esqueleto | Hecho | Workspace con `vb6compat`, `ao-data`, `ao-protocol`, `ao-game` y `ao-server`; config `server.toml` |
| `vb6compat` | Hecho | `Integer`/`Long`/`Byte` con los errores de desborde de VB6, `CInt`/`CLng` con redondeo bancario, `Int`/`Fix`, `\` y `Mod`, el LCG exacto de `Rnd` y `RandomNumber`, `Mid`/`InStr`/`Left`/`Right`, `Val`/`CStr`, lectura y escritura de INI como `GetPrivateProfileString`/`WritePrivateProfileString`, Windows-1252. Tests unitarios con valores conocidos |
| 2 Datos | Hecho | Carga de **todo** `Servidor/` sin errores (851 mapas, objetos, NPCs, hechizos, balance, ciudades, etc.) con conteos y valores puntuales. Charfiles y cuentas: ida y vuelta con los 19 `.chr` reales y diff textual mínimo contra el original |
| 3 Protocolo | Hecho | Encode/decode de cada paquete con round-trip y bytes derivados del VB6. El original **no** usa cifrado ni checksum (D-002) |
| 4 Servidor mínimo | Hecho | Cliente falso en Rust: crea cuenta y personaje, camina, habla, ve a otros (`tests/fake_client.rs`) |
| 5 Lógica de juego | Hecho | Combate, hechizos, IA de NPCs y pathfinding, muerte y resurrección, inventario y equipo, skills, experiencia y niveles, comercio con NPCs y entre usuarios, banco, oficios (minería, tala, pesca, herrería, carpintería, etc.), clanes, facciones, party, mascotas, ~130 comandos de GM, centinela, efectos del GameTimer, worldsave, cárcel, encuestas, apuestas, duelos. **Todos** los paquetes del cliente tienen handler. Tests con valores calculados siguiendo el VB6 y citando `archivo:línea` |
| 6 Robustez | Hecho | Validación estricta (un paquete desconocido o mal formado cierra la conexión), buffer de entrada de 10240 como el original, SecurityIp (1 conexión por IP por segundo), guardado periódico y al cerrar, apagado limpio con SIGTERM/Ctrl+C. Fuzzing de paquetes al azar sin pánicos (`tests/fuzz.rs`, 4 semillas × 15 000 iteraciones). **Test de carga: 200 clientes durante 5 minutos, 0 desconexiones, 0 pánicos, CPU media 8 % de un núcleo, 282 MiB de RAM** |
| 7 Despliegue | Hecho | `Dockerfile` multi-stage, servicio systemd e `install-ubuntu.sh` (usuario sin privilegios, ufw, logrotate, backup diario por cron), instrucciones para Windows, `COSTOS.md` con mediciones reales, `CLIENTE.md` |

En números: 45 000 líneas de Rust, 186 tests, y `cargo build`, `cargo test` y
`cargo clippy --all-targets -- -D warnings` pasan en cada commit. Clippy también pasa para el
target `x86_64-pc-windows-msvc`.

### Fidelidad al original

- Las rarezas y bugs del VB6 que afectan al juego se **replican** y están documentados en
  `MIGRATION_LOG.md` (R-001 … R-103). Ejemplos: desbordes de `Integer`/`Byte` que cortan un
  handler, el anti-"telefrag" que desconecta sin aviso, el `/HOGAR` que manda al usuario 1.
- Las dos puertas traseras del original (contraseña maestra `ISNOTHING123456789` y el paquete
  `Beta`, que da nivel 50 al instante) se replican, pero se pueden apagar en `server.toml`. En la
  configuración de producción de `deploy/` están **apagadas** (D-060).
- Los errores de runtime de VB6 (desborde, índice fuera de rango, tipo) se modelan como
  `VbResult` y terminan donde terminaría el `On Error` del original (D-005).

## Qué falta / limitaciones conocidas

1. **Cliente VB6 real: probado el circuito básico.** El cliente compilado que trae el repo
   corrió con Wine contra el servidor en Rust, sin ninguna advertencia del servidor: crear
   cuenta, entrar, crear personaje, aparecer en el mapa, hablar, caminar, `/SALIR` con guardado
   y volver a entrar (`server-rs/deploy/CLIENTE.md`, capturas en `server-rs/deploy/capturas/`).
   Falta probar en un Windows real con pantalla el combate, los hechizos, el comercio y el resto
   de los formularios: en Wine sin aceleración el área de juego no se dibuja. **Ojo:** los
   `.ini` del cliente tienen que estar en CRLF; descargado como ZIP de GitHub el cliente se cae
   con error 9.
2. **No se probó que el VB6 lea un charfile escrito por Rust en un Windows real.** Sí se probó la
   ida y vuelta con los charfiles reales y que el diff textual sea mínimo (mismo formato, mismas
   claves, CRLF).
3. **Partes del original sin efecto en el juego que no se portan:** formularios y systray, IPC de
   estadísticas web (`ActualizaEstadisticasWeb`), `Statistics.ParseChat`, `AreasOptimizacion`. La
   IA pretoriana (`praetorians.bas`) tampoco: los NPC 900-904 que usa no existen en el
   `NPCs.dat` de CoverAO, así que ese código es inalcanzable con estos datos (D-028).
4. **Docker y Ubuntu:** la imagen se construyó y se probó en este entorno: arranque, 3 clientes
   que entran y guardan en el volumen, y `docker stop` con apagado limpio. `install-ubuntu.sh` se
   corrió en un contenedor Ubuntu 24.04: crea el usuario, las carpetas con sus permisos, la
   config, el cron y el logrotate; el servidor corre como `coverao` y el backup genera el
   `.tar.gz`. El contenedor no tiene systemd ni firewall, así que la unidad systemd sólo se
   verificó con `systemd-analyze verify` y la parte de `ufw` no se ejecutó.
5. **Windows:** compila (`cargo check`/`clippy` para `x86_64-pc-windows-msvc`), pero no se enlazó
   ni se ejecutó en un Windows real.
6. **Fase 8 (cliente en Rust):** opcional. Está planificada en `PLAN.md` (8.2-8.7), pero no se
   empezó a programar.

## BLOQUEADO

- **B-001 Push a GitHub — RESUELTO.** Durante la migración cada `git push` devolvía 403. Una vez
  reconectado el acceso a GitHub, la rama `claude/sweet-lovelace-ym0n01` (D-001: cumple el rol
  de `rust-migration`) quedó publicada en `origin`.

Ningún ítem del plan quedó BLOQUEADO por motivos técnicos.

## Cómo correrlo

### Desarrollo (Linux, macOS o Windows con Rust instalado)

```bash
cd server-rs
cp server.toml.example server.toml       # data_dir = "../Servidor", save_dir = "run-data"
cargo run --release --bin ao-server -- server.toml
```

Escucha en el puerto `StartPort` de `Servidor/Server.ini` (7666). Ctrl+C apaga guardando a todos.

### Ubuntu Server 24.04 (producción)

```bash
git clone <repo> && cd CoverAO
sudo server-rs/deploy/install-ubuntu.sh            # opcional: --puerto N --ssh-puerto N --sin-ufw
```

Queda como servicio `coverao`:
- comandos: `systemctl status|restart|stop coverao`, `journalctl -u coverao -f`;
- config en `/etc/coverao/server.toml`;
- estado del juego en `/var/lib/coverao`;
- backups diarios en `/var/backups/coverao`.

### Docker

```bash
docker build -f server-rs/Dockerfile -t coverao-server .
docker run -d --name coverao -p 7666:7666 -v coverao-estado:/var/lib/coverao coverao-server
```

`docker stop` manda SIGTERM, que guarda a todos antes de salir.

### Windows

Ver [server-rs/deploy/WINDOWS.md](server-rs/deploy/WINDOWS.md): `cargo build --release` y
`target\release\ao-server.exe server.toml`. Opcionalmente, NSSM para correrlo como servicio.

### Conectar el cliente original

La IP está fija en `Cliente/Codigo/Forms/frmConnect.frm` (`Form_Load`, `lServer(n).Ip`). Hay que
recompilar el cliente con la IP nueva, o redirigir `127.0.0.1:7666` con `netsh interface
portproxy`. Ver [server-rs/deploy/CLIENTE.md](server-rs/deploy/CLIENTE.md).

### Test de carga

```bash
cd server-rs && tools/loadtest.sh 200 300 17666
```

## Próximos pasos concretos

1. Si hace falta la rama con el nombre pedido:
   `git branch rust-migration origin/claude/sweet-lovelace-ym0n01`.
2. **Prueba completa con el cliente real en Windows.** El circuito básico ya funciona (ver
   arriba). Falta recorrer combate, hechizos, comercio, banco, clanes y comandos de GM, y anotar
   en `MIGRATION_LOG.md` cualquier diferencia.
3. **Compatibilidad cruzada de charfiles.** Abrir con el servidor VB6 un personaje guardado por
   Rust, y viceversa.
4. Instalar en un VPS Ubuntu 24.04 con `install-ubuntu.sh`, revisar el firewall, los backups y el
   apagado con `systemctl stop`, y repetir el test de carga ahí para confirmar `COSTOS.md`.
5. Decidir en producción los flags de `[compat]` (contraseña maestra, `Beta`, corrección de
   `NumUsers`, desborde de criminal, login estricto); ver D-007, D-020 y R-022 a R-024.
6. Opcional: Fase 8, un cliente en Rust que lea los recursos de `Cliente/` (plan en `PLAN.md`).
