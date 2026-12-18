# Correr el servidor en Windows

El servidor está pensado para Ubuntu Server, pero el mismo código compila en Windows 10/11 y
Windows Server 2019 o posterior (64 bits).

`cargo check` y `cargo clippy -- -D warnings` pasan para el target `x86_64-pc-windows-msvc`.
Se verificó compilando desde Linux, sin enlazar el `.exe` ni ejecutarlo en un Windows real.

## 1. Compilar

1. Instalá Rust con `rustup-init.exe` desde https://rustup.rs. Elegí la toolchain
   `stable-x86_64-pc-windows-msvc`; el instalador ofrece instalar las "Build Tools for Visual
   Studio" (C++), que son necesarias para enlazar.
2. En una consola (`cmd` o PowerShell), dentro de la carpeta `server-rs` del repo:

   ```bat
   cargo build --release --bin ao-server
   ```

   El ejecutable queda en `server-rs\target\release\ao-server.exe`.

## 2. Configurar

Copiá `server.toml.example` a `server.toml` (en `server-rs\`) y ajustá:

```toml
data_dir = "..\\Servidor"        # carpeta Servidor\ original (sólo se lee)
save_dir = "run-data"            # charfiles, cuentas, clanes y logs que escribe el juego

[network]
bind = "0.0.0.0"
# port = 7666                    # por defecto: StartPort de Server.ini

[log]
level = "info"
dir = "logs-rs"                  # opcional: ao-server.log.AAAA-MM-DD, uno por día
```

Las rutas relativas se resuelven desde la carpeta del `server.toml`. Con `save_dir` distinto de
`data_dir`, la primera vez se copian `Charfile\`, `Cuentas\`, `guilds\` y `logs\` de `Servidor\`
y desde ahí el juego escribe sólo en `save_dir`. Si ponés `save_dir` igual a `data_dir`, escribe
sobre `Servidor\` como hacía el VB6.

## 3. Ejecutar

```bat
cd server-rs
target\release\ao-server.exe server.toml
```

Para cerrar ordenadamente (guarda a todos los usuarios y escribe `server cerrado.` en
`logs\Main.log`) usá **Ctrl+C** en esa consola. Cerrar la ventana con la X no da tiempo a guardar.

Firewall de Windows: al primer arranque Windows pregunta si se permite el acceso a la red.
Permitilo, o creá la regla a mano (PowerShell como administrador):

```powershell
New-NetFirewallRule -DisplayName "CoverAO" -Direction Inbound -Protocol TCP -LocalPort 7666 -Action Allow
```

## 4. Como servicio (opcional)

Windows no trae un mecanismo para registrar un ejecutable de consola común como servicio.
La forma más simple es [NSSM](https://nssm.cc) (programa externo, a descargar aparte):

```bat
nssm install CoverAO "C:\ruta\server-rs\target\release\ao-server.exe" "C:\ruta\server-rs\server.toml"
nssm set CoverAO AppDirectory "C:\ruta\server-rs"
nssm set CoverAO AppStopMethodConsole 30000
nssm start CoverAO
```

`AppStopMethodConsole` hace que NSSM mande Ctrl+C al detener el servicio, así el servidor guarda
antes de salir.

Otra opción es el Programador de tareas, con una tarea "Al iniciar el sistema" que ejecute el
`.exe` con el `server.toml` como argumento. Esa tarea no hace un apagado ordenado al detenerla.

## 5. Backups

Lo que hay que respaldar está en `save_dir`: `Charfile\`, `Cuentas\`, `guilds\`, `Dat\` (los
`.dat` que el juego reescribe) y `Server.ini` si fue modificado por comandos de GM. Por ejemplo,
con una tarea programada diaria:

```bat
tar -czf D:\backups\coverao-%DATE:~-4%%DATE:~3,2%%DATE:~0,2%.tar.gz -C C:\ruta\server-rs\run-data Charfile Cuentas guilds
```

(`tar` viene incluido en Windows 10 1803 y posteriores.)

## 6. Cliente

Para conectar el cliente original ver [CLIENTE.md](CLIENTE.md). Si el cliente corre en la misma
PC que el servidor, funciona sin cambios porque apunta a `127.0.0.1:7666`.
