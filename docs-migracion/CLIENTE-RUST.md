# Cliente nuevo de CoverAO en Rust — plan

## Objetivo
Un cliente que reemplace a `Cover AO.exe` (VB6, 2012) con:
- el **mismo protocolo** que el servidor (`ao-protocol`), así conviven cliente viejo y nuevo;
- los **mismos recursos** de `Cliente/` (gráficos, mapas, índices, sonidos), sin convertir nada a mano;
- WASD, pantalla completa, FPS libres o con tope, sin cierres al cambiar de ventana;
- **un solo ejecutable que se actualiza solo**: al abrir descarga los parches nuevos (recursos, mapas
  y el propio `.exe`) del servidor del juego. Nadie vuelve a bajar un ZIP.

## Decisiones
| Tema | Decisión | Por qué |
|---|---|---|
| Lenguaje / motor | Rust + `macroquad` | Ventana, entrada, OpenGL y audio en una sola librería chica; compila a Windows y Linux; no pierde el dispositivo al cambiar de ventana. |
| Protocolo | crate `ao-protocol` existente | Ya está probado contra el servidor; un solo lugar donde vive el formato. |
| Recursos | crate nuevo `ao-recursos` (sale de `ao-editor`) | El editor de mapas ya lee `.csm`, `graficos.ind`, `personajes.ind`, `cabezas.ind`. Lo comparten editor y cliente. |
| Actualizaciones | HTTP servido por el **mismo `ao-server` en el puerto 7666** | No hay que abrir puertos, ni dominio, ni nginx: si llegás al juego, llegás a los parches. El servidor distingue una conexión HTTP (`GET `) de una del juego por los primeros bytes. |
| Seguridad de parches | Manifiesto firmado con **ed25519** + SHA-256 por archivo | El canal es HTTP sin cifrar; la firma impide que alguien en el medio meta un `.exe` falso. La clave privada vive solo en los secretos de GitHub. |
| Auto-reemplazo del `.exe` | Renombrar el `.exe` en uso a `.old`, escribir el nuevo, reiniciar | Windows permite renombrar un ejecutable abierto pero no sobrescribirlo. |
| Compilación para Windows | Job de GitHub Actions en `windows-latest` | Compila nativo; acá se prueba en Linux y con Wine (target `x86_64-pc-windows-gnu`). |
| Publicación | El pipeline compila el cliente, arma el manifiesto, lo firma y lo sube al VPS junto con el servidor | Un push = servidor + cliente actualizados. |
| Textos | Español rioplatense, mismos mensajes que el cliente VB6 | Fidelidad. |

## Fases
Cada fase termina con: compila, tests, clippy, y una prueba real contra el servidor local (cliente
falso o el cliente nuevo manejado por un script) con capturas.

### F0 — Base compartida
- [x] `ao-recursos`: lectores de `.csm`, `graficos.ind` (Grh y animaciones), `personajes.ind`,
      `cabezas.ind`, `cascos.ind`, `armas.dat`, `escudos.dat`, `fxs.ind`, `particulas.ini`, fuentes;
      carga de `.bmp` con negro transparente. `ao-editor` pasa a usarlo (sin cambiar su comportamiento).
- [x] `ao-protocol`: confirmar que codifica TODOS los paquetes cliente→servidor y decodifica TODOS
      los servidor→cliente; completar lo que falte con tests de ida y vuelta.

### F1 — Ver el mundo
- [x] Ventana redimensionable, pantalla completa (Alt+Enter y opción), tope de FPS configurable o libre.
- [x] Dibujo del mapa en 4 capas, techos que se ocultan bajo techo (triggers), animaciones, cámara
      centrada con desplazamiento suave entre casillas.
- [x] Personajes: cuerpo, cabeza, casco, arma, escudo, en 4 direcciones con animación de caminar;
      nombres y colores (ciudadano/criminal/GM); NPCs; objetos en el piso; FX y partículas.

### F2 — Entrar al juego
- [x] Pantallas: conectar (servidor de la config), crear cuenta, entrar a la cuenta, lista de
      personajes, crear personaje (raza, clase, género, cabeza, atributos), borrar.
- [x] Mensajes de error del servidor iguales al cliente viejo.

### F3 — Jugar lo básico
- [x] Movimiento con WASD y con flechas (configurable), predicción local y corrección del servidor.
- [x] Chat (normal, gritar, susurrar, clan, party), comandos `/`, consola con colores y FontType.
- [x] Barras de vida/maná/energía/hambre/sed/experiencia, oro, nivel, ping en pantalla.
- [x] Inventario (usar, equipar, tirar, agarrar), hechizos (lista, lanzar con click), atacar,
      flechas, meditar, descansar, ocultarse.
- [x] Muerte (fantasma), resucitar. (Fantasma probado; `/RESUCITAR` implementado, sin probar en el sacerdote.)

### F4 — Ventanas del juego
- [ ] Comercio con NPC, banco, comercio entre usuarios. (Implementados; banco probado, los otros dos sin probar jugando: ver `crates/ao-client/ESTADO.md`.)
- [ ] Trabajo y oficios (herrería, carpintería, minería, etc.). (Implementados, sin probar jugando.)
- [x] Clanes, party, facciones, estadísticas, skills, opciones (teclas, sonido, video).
- [x] Mapa del mundo con la posición propia.

### F5 — Sonido
- [x] Efectos `.wav` de `Cliente/` (golpes, hechizos, pasos).
- [ ] Música: MIDI con sintetizador por software (si los archivos existen) o silencio. (Hoy: `Musica/<n>.ogg|.wav` si existen, si no silencio; `Cliente/` no trae música. Sin MIDI.)

### F6 — Actualizador (en paralelo con F1–F3)
- [x] `ao-update`: formato del manifiesto (versión, lista de archivos con ruta, tamaño, SHA-256),
      firma ed25519, verificación, descarga con reintentos y reanudación, aplicación atómica
      (descarga a `.parche/`, verifica todo, recién ahí reemplaza), auto-reemplazo del `.exe`.
- [x] `ao-server`: si una conexión empieza con `GET `, servir archivos de `actualizaciones_dir`
      (solo lectura, sin listar carpetas, sin `..`, con límite de conexiones y de tamaño).
- [x] Herramienta `ao-publicar`: arma la carpeta de actualizaciones desde los recursos + el `.exe`,
      genera y firma el manifiesto.
- [x] Pipeline: job Windows que compila el cliente; el paquete de despliegue incluye la carpeta de
      actualizaciones; secreto `CLIENTE_CLAVE_FIRMA`.
- [ ] Primer instalador: un ZIP con el `.exe` y los recursos de hoy; desde ahí, todo por parches.
      (El pipeline ya lo arma como artifact `CoverAO-cliente`; falta el primer ZIP real con el
      cliente terminado. Guía: `server-rs/deploy/ACTUALIZACIONES.md`; integración en el
      cliente: `server-rs/crates/ao-update/INTEGRACION.md`, ya enganchado en `ao-client` (`src/actualizar.rs`).)

### F7 — Terminación
- [x] Opciones guardadas en un `.toml` del usuario; registro de errores en un archivo para soporte.
- [ ] Prueba de varias horas sin pérdida de memoria; prueba en Windows real por el usuario.
- [x] Guía para jugadores (`server-rs/deploy/CLIENTE-NUEVO.md`).

## Criterio de "terminado" del cliente
Un jugador nuevo descarga un ZIP una sola vez, abre el juego, crea cuenta y personaje, juega
(caminar, pelear, hechizos, comerciar, banco, trabajar, clan, party) y, cuando se publica un cambio,
el cliente se actualiza solo al abrir.
