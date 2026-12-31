# Cómo enganchar `ao-update` en el cliente (`ao-client`)

El actualizador es una librería sin dependencias gráficas. El cliente la llama **al arrancar,
antes de cargar recursos**, muestra una barra mientras trabaja y después sigue como siempre.

## 1. Dependencia

En `crates/ao-client/Cargo.toml`:

```toml
ao-update = { path = "../ao-update" }
```

## 2. Al arrancar

```rust
// El mismo host:puerto del juego (las actualizaciones viajan por el puerto 7666).
let servidor = format!("{}:{}", cfg.servidor_ip, cfg.servidor_puerto);

// Un build sin clave (desarrollo local) no puede verificar nada: no se intenta.
let tarea = match ao_update::Opciones::para_este_ejecutable(servidor) {
    Ok(mut opc) if opc.clave_publica.is_some() && cfg.actualizar_al_iniciar => {
        opc.timeout = std::time::Duration::from_secs(5);
        Some(ao_update::Tarea::iniciar(opc)) // corre en un hilo aparte
    }
    _ => None,
};
```

Cada cuadro, mientras `tarea.resultado()` sea `None`:

```rust
let p = tarea.progreso();
// p.fase.texto()  -> "Descargando actualización...", etc.
// p.fraccion()    -> 0.0..=1.0 para la barra
// p.archivo       -> archivo en curso (opcional, para mostrar)
// p.bytes_hechos / p.bytes_total -> "12,3 / 80,0 MB"
```

Cuando termina:

```rust
match tarea.resultado() {
    Some(ao_update::Resultado::Actualizado { reiniciar: true, .. }) => {
        // Se reemplazó el .exe: abrir el nuevo y salir YA (libera el .exe.old).
        let exe = std::env::current_exe().unwrap();
        let _ = ao_update::reiniciar(&exe);
        std::process::exit(0);
    }
    Some(r @ (ao_update::Resultado::SinServidor(_) | ao_update::Resultado::Fallo(_))) => {
        // No impide jugar: mostrar r.mensaje() unos segundos (o en la consola) y seguir.
    }
    Some(_) => { /* al día o actualizado sin reiniciar: seguir */ }
    None => { /* todavía trabajando */ }
}
```

Recién después cargar `Init/*.ind`, gráficos, etc. (así se usan los archivos nuevos).

Si se prefiere bloquear sin hilo: `ao_update::actualizar(&opc, &mut |p| { ... })` hace lo
mismo y devuelve el `Resultado`.

## 3. Reglas que el cliente tiene que respetar

- **Carpeta**: `para_este_ejecutable` usa la carpeta del `.exe`. Los recursos tienen que estar
  ahí (como en el ZIP del instalador). Si el cliente encontró los recursos en otro lado
  (p. ej. `Cliente/` del repo al desarrollar), no actualizar o ajustar `opc.dir`.
- **No tener archivos abiertos** durante la actualización: en Windows un archivo abierto no se
  puede reemplazar. Por eso se actualiza antes de cargar recursos. Leer con `std::fs::read`
  (abre y cierra) está bien.
- **Archivos del jugador**: el actualizador sólo toca los archivos que figuran en el manifiesto
  y nunca borra nada. La configuración del jugador (`.toml`), los logs y cualquier archivo que el
  cliente escriba **no tienen que estar en la carpeta que se publica**: el cliente los crea si
  no existen. Si se publicara uno, cada parche lo pisaría con el publicado.
- **Ejecutable**: el archivo marcado como `ejecutable` en el manifiesto (en el pipeline,
  `CoverAO.exe`) reemplaza al `.exe` en uso aunque el jugador lo haya renombrado. El viejo queda
  como `<nombre>.exe.old` y se borra solo en el arranque siguiente (`preparar_arranque`, que
  `actualizar` ya llama). Si otro juego abierto todavía corre desde ese `.old`, el nuevo va a `.old2`.
- **Dos juegos abiertos**: uno solo por vez actualiza la carpeta (`actualizando.lock`). El otro lo
  espera hasta 10 segundos y, si hubo cambios, se reinicia con la versión nueva.
- **Clave pública**: se embebe al compilar desde la variable de entorno
  `COVERAO_CLAVE_PUBLICA` (base64). El pipeline la calcula del secreto `CLIENTE_CLAVE_FIRMA`. Un
  build local sin esa variable tiene `clave_publica_embebida() == None`.

## 4. Qué hay en el servidor

```text
manifiesto.json      {"firma": "<ed25519 base64>", "contenido": {versión, fecha, archivos[ruta, tamano, sha256], ejecutable}}
objetos/<sha256>     cada archivo, nombrado por su hash
```

Lo arma `ao-publicar armar` y lo sirve `ao-server` (sección `[actualizaciones]`). En la carpeta
del cliente quedan `version-cliente.json` (versión instalada) y, mientras se baja un parche,
`.parche/` (se reanuda si se corta).

## 5. Probarlo sin el cliente gráfico

`cargo run --release -p ao-update --example cliente_prueba -- 127.0.0.1:7666 <clave_pública>`
actualiza la carpeta del ejemplo, incluido su propio ejecutable (sale con 3 si hay que
reiniciarlo).
