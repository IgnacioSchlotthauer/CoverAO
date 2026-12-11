# MIGRATION_LOG

Decisiones, dudas, diferencias detectadas con el original y bloqueos. Formato: `D-xxx` decisión,
`R-xxx` rareza del original (se replica salvo que se indique), `B-xxx` bloqueo.

## Decisiones

- **D-001 Rama.** La consigna pide trabajar en `rust-migration`; el entorno donde corre esta sesión
  sólo permite publicar en `claude/sweet-lovelace-ym0n01`. Se trabaja y commitea en
  `claude/sweet-lovelace-ym0n01` (que cumple el rol de `rust-migration`); para tener la rama con
  el nombre pedido basta `git branch rust-migration origin/claude/sweet-lovelace-ym0n01`.
- **D-002 Sin cifrado.** `SERVER.VBP` compila con `CondComp="UsarQueSocket = 1 : ConUpTime = 1"`;
  `SeguridadAlkon` no está definido, así que no hay cifrado ni checksum. `Encriptar=1` y
  `CrcSubKey` de Server.ini no tienen efecto. El port no implementa cifrado.
- **D-003 Rutas case-insensitive.** Windows no distingue mayúsculas; el código pide `Mapa1.csm`,
  `Obj.dat`, `Ciudades.dat` y en disco hay `mapa1.csm`, `obj.dat`, `Ciudades.Dat`. El port
  resuelve cada ruta buscando sin distinguir mayúsculas.
- **D-004 obj.dat en UTF-16.** `Servidor/Dat/obj.dat` está en UTF-16LE con BOM. El VB6 lo lee con
  `clsIniReader` (`Line Input` ANSI), lo que en Windows real no funcionaría (probablemente el
  servidor en producción tenía una versión ANSI y el archivo se convirtió al subirlo). El port
  detecta BOM UTF-16/UTF-8 y decodifica; sin BOM usa Windows-1252. No se modifica el archivo.
- **D-005 Errores de runtime VB6.** El proyecto compila con chequeos de overflow y de límites
  activos (`OverflowCheck=0`/`BoundsCheck=0` en el .vbp = casillas "Remove…" desmarcadas). Un
  desborde de Integer lanza error 6, que normalmente atrapa el `On Error` de la rutina (muchas
  usan `On Error Resume Next` o `GoTo Errhandler` con log). Estrategia: `vb6compat` ofrece
  aritmética "checked" que devuelve `Err(VbError::Overflow)`; cada rutina portada propaga el
  error hasta el punto equivalente al `On Error` del original y hace lo mismo que él (abortar la
  rutina y loguear, o continuar con la siguiente sentencia). Donde el efecto sobre el juego sea
  nulo se simplifica y se documenta en el código.
- **D-006 RNG.** No hay `Randomize` en todo el servidor ⇒ `Rnd` arranca siempre en la semilla
  por defecto de VB6. El port implementa el LCG de VB6 exacto con la misma semilla inicial; la
  secuencia sólo coincidirá si el orden de eventos coincide (imposible en general por timing),
  pero la distribución y los rangos de `RandomNumber` son idénticos.
- **D-007 Backdoors y cheats del original (se replican, desactivables).** Ver R-001/R-002. Como
  la consigna permite ser "igual o más estricto" en validación, se agregan flags en
  `server.toml` (`compat.master_password_enabled`, `compat.beta_packet_enabled`) con default
  **igual al original (activados)** y se recomienda desactivarlos en producción.

- **D-008 Locale numérico.** El servidor corría en Windows con configuración regional española
  (separador decimal `,`). `Val()` no depende del locale (siempre `.`), pero `CInt("..")`/
  `CLng("..")`/`CDbl("..")` sí. Los datos reales sólo tienen enteros en esos campos; el port
  acepta tanto `,` como `.` como separador decimal en las conversiones estrictas.
- **D-009 `vbNullString` en `WriteVar`.** Pasar `vbNullString` a `WritePrivateProfileString`
  borra la clave (p.ej. `HandleCloseGuild`, y `SaveUser` con `Desc` nunca asignada: por eso
  `ETER.chr` no tiene `Desc=`). El port modela el valor como `Option<&str>`.

## Rarezas del original (se replican)

- **R-001** `ConectarCuenta` (Cuentas.bas:90) acepta la contraseña maestra `ISNOTHING123456789`
  para cualquier cuenta.
- **R-002** Paquete `Beta` (ID 247, Protocol.bas `HandleBeta`): cualquier usuario logueado puede
  subirse a nivel 50 con todas las skills en 100 (arg=1) o resetear stats (arg=2).
- **R-003** Mapas `.csm` con bytes sobrantes al final (629 de 873): basura de escrituras previas,
  ignorada por el VB6 y por el port.
- **R-004** Mapas sin `mapaN.dat` quedan con `Pk = True` (`Pk = (Val("") = 0)`).
- **R-005** `ReadBoolean` sólo devuelve True si el byte es exactamente 1.
- **R-006** Strings de red con largo negativo se leen como vacías consumiendo sólo 2 bytes.
- **R-007** `LAST_CLIENT_PACKET_ID = 244` pero hay 248 paquetes; 245–247 no resetean `IdleCount`.
- **R-008** `Server.ini` usa comentarios en línea (`IntervaloWS=180 'Cantidad de minutos`);
  funciona porque luego se aplica `Val()`.

- **R-009** `ReadField` (General.bas:501) con un número de campo mayor a la cantidad de campos
  "da la vuelta": `ReadField(4, "1-58-45", "-")` = `"1"`, `ReadField(3, "408-50", "-")` = `"408"`.

## Diferencias inevitables / no portadas

- UI de formularios (frmMain, frmServidor, systray, IPC de estadísticas): se reemplazan por logs y
  por la config. Los botones de frmServidor que tienen efecto de juego (recargar, backup, apagar)
  se exponen como comandos GM existentes o señales.
- Rutas con `\` del VB6 se traducen a rutas nativas.

## Bloqueos

- **B-001 Push a GitHub.** `git push` a `origin` devuelve 403: la app de Claude no tiene acceso
  de escritura al repositorio `IgnacioSchlotthauer/CoverAO`. Los commits quedan en la rama local
  `claude/sweet-lovelace-ym0n01`. Para publicarlos: conectar GitHub en
  https://claude.ai/connect-github (e instalar la Claude GitHub App en el repo) y hacer push.
