# CoverAO — 50 planes de trabajo

Estado: ⬜ pendiente · 🔄 en curso · ✅ hecho · ⛔ bloqueado (con motivo).
Prioridad: **P1** = para jugar ya, **P2** = importante, **P3** = mejora.
Regla de siempre: `Cliente/` y `Servidor/` no los toca el código del servidor; los editores
son herramientas que el usuario usa sobre los datos que elija.

## A. Editores (lo que pediste para el fin de semana)

| # | Plan | Prio | Estado |
|---|------|------|--------|
| 1 | Editor de mapas web local (`ao-editor`): abrir cualquier `.csm`, ver capas 1-4 con los gráficos reales del cliente, zoom y desplazamiento | P1 | ✅ |
| 2 | Editor de mapas: pintar pisos y capas con un selector de gráficos (`Graficos.ind`) | P1 | ✅ |
| 3 | Editor de mapas: bloqueos, triggers, salidas entre mapas (teleports), luces, partículas | P1 | ✅ |
| 4 | Editor de mapas: poner/sacar NPCs y objetos con buscador por nombre | P1 | ✅ |
| 5 | Editor de mapas: guardar el `.csm` del servidor y del cliente (y reempaquetar `Mapas.iao`) con copia de respaldo | P1 | ✅ |
| 6 | Editor de mapas: propiedades del mapa (nombre, música, zona segura/insegura, terreno, restricciones) | P2 | ✅ |
| 7 | Editor de mapas: mapa nuevo vacío y "duplicar mapa" | P2 | ✅ |
| 8 | Editor de datos: NPCs (`NPCs.dat`) con formulario, buscador y validación | P1 | ✅ |
| 9 | Editor de datos: objetos (`obj.dat`) | P1 | ✅ |
| 10 | Editor de datos: hechizos (`Hechizos.dat`) | P1 | ✅ |
| 11 | Editor de datos: balance de clases y razas, experiencia por nivel, `Server.ini`/`Balance` | P2 | ✅ |
| 12 | Editor de datos: comercio (inventarios de NPCs vendedores), drops y respawns | P2 | ✅ |
| 13 | Editor de datos: GMs y permisos (`Server.ini [Dioses]`/`[SemiDioses]`/`[Consejeros]`) | P2 | ✅ |
| 14 | Los editores guardan en Windows-1252 y conservan comentarios, orden y claves desconocidas | P1 | ✅ |
| 15 | Botón "publicar": `git commit` + `git push` desde el editor → el pipeline despliega solo | P2 | ✅ D-449 (pestaña Publicar del editor de datos) |
| 16 | Editor de personajes guardados (`.chr`): nivel, oro, posición, inventario (para soporte) | P3 | ✅ D-449 (pestaña Personajes) |

## B. Servidor: revisión módulo por módulo contra el VB6

| # | Plan | Prio | Estado |
|---|------|------|--------|
| 17 | Combate cuerpo a cuerpo y a distancia: revisar contra `SistemaCombate.bas` | P1 | ✅ |
| 18 | Hechizos y efectos (paralizar, invisibilidad, envenenar, invocar) contra `modHechizos.bas` | P1 | ✅ |
| 19 | IA de NPCs (movimiento, persecución, guardias, mascotas) contra `AI_NPC.bas` | P1 | ✅ |
| 20 | Muerte, resurrección, penalizaciones, ciudadano/criminal | P1 | ✅ |
| 21 | Inventario, equipar, tirar/agarrar, límites de peso y slots | P1 | ✅ |
| 22 | Skills, experiencia y subida de nivel | P1 | ✅ |
| 23 | Comercio con NPCs y entre usuarios | P2 | ✅ |
| 24 | Banco y bóveda | P2 | ✅ |
| 25 | Trabajo: minería, tala, pesca, herrería, carpintería, fundición | P2 | ✅ |
| 26 | Clanes | P2 | ✅ |
| 27 | Facciones (armada/caos) | P2 | ✅ |
| 28 | Party | P2 | ✅ |
| 29 | Comandos de GM (todos los `/` del cliente) | P2 | ✅ parcial (todos tienen handler; GM no revisado rama por rama) |
| 30 | Cambio de mapa, teleports y nombres de mapa (bug ya corregido, verificar el resto) | P1 | ✅ |
| 31 | Paquetes con numeración corrida del cliente 2015 (`Hogar`) | P1 | ✅ |
| 32 | Cada paquete del cliente real tiene respuesta (ninguno deja al cliente esperando o lo desconecta) | P1 | ✅ |
| 33 | Test de humo diario: cliente falso que hace login, camina, pelea, compra, guarda | P2 | ✅ en cada despliegue en vez de una vez por día: `punta_a_punta.rs` y `prueba_juego*.rs` corren en el pipeline y, si fallan, no se publica |

## C. Cliente (el `.exe` de 2015 y alternativas)

| # | Plan | Prio | Estado |
|---|------|------|--------|
| 34 | Botón "Mapa del juego" que no abre: diagnosticar en el emulador | P1 | ✅ diagnosticado: el botón no tiene código en el .exe (no se arregla con archivos) |
| 35 | Cierre al tocar sonido: música faltante (`Midi/`, `Mp3/`) → MIDIs mudos en el ZIP | P1 | ✅ causa real: control Slider1(1) inexistente → parche de 1 byte en el ZIP (falta probar en Windows) |
| 36 | Cierre en `/SALIR`: panel de cuenta diferido (mitigado) | P1 | ✅ parcial |
| 37 | Nuevo ZIP del cliente con todo lo anterior | P1 | ✅ |
| 38 | Investigar clientes de Argentum de código abierto con WASD, pantalla completa y FPS altos | P1 | ✅ ver docs-migracion/CLIENTES.md |
| 39 | Decidir camino de cliente: compilar el VB6 del repo vs. adaptar un cliente abierto vs. cliente propio | P1 | ✅ recomendado: cliente propio en Rust (3-5 semanas jugable) |
| 40 | Pantalla completa / ventana: qué opciones tiene el `.exe` actual y cómo forzarlas | P2 | ✅ el .exe no tiene pantalla completa (diff VB6 propuesto en CLIENTES.md) |
| 41 | Auto-actualizador del cliente (para no mandar ZIPs nuevos) | P2 | ✅ hecho (ao-update + ao-publicar); se activa con el secreto CLIENTE_CLAVE_FIRMA |
| 42 | Cliente propio en Rust que lea los recursos de `Cliente/` (fase 8 del PLAN) | P3 | ✅ jugable (ao-client); faltan pruebas en Windows real, hechizos/comercio/clanes sin probar jugando |

## D. Operación del VPS y del pipeline

| # | Plan | Prio | Estado |
|---|------|------|--------|
| 43 | El pipeline también despliega cambios de `Servidor/` (datos): ya lo hacía (reinicia el servidor) | P1 | ✅ |
| 44 | Backup diario de personajes y cuentas, con copia fuera del VPS | P2 | 🔄 el diario en el VPS está (`coverao-backup.sh`); la copia afuera, postergada por el dueño |
| 45 | Panel de estado: jugadores online, uso de CPU/RAM, último despliegue | P3 | ✅ D-449 (`/estado`; falta que el dueño ponga `[admin] token`) |
| 46 | Comando `/RELOAD*` desde el editor sin reiniciar el servidor | P2 | ⛔ no conviene: lo que se edita llega al VPS por el botón Publicar, que ya reinicia (3 s) y pasa las pruebas antes |
| 47 | Instalador que no activa `ufw` si hay otro firewall (hecho) y que guarda la regla de nftables | P2 | ✅ |
| 48 | Límite de SSH por IP en vez de global en `production_filter` (guía) | P3 | ✅ `server-rs/deploy/FIREWALL.md` |

## E. Documentación

| # | Plan | Prio | Estado |
|---|------|------|--------|
| 49 | `EDITAR.md` con los editores nuevos, paso a paso para el fin de semana | P1 | ✅ (y `EDITOR-MAPAS.md`, `EDITOR-DATOS.md`, `CREAR-ITEMS.md`) |
| 50 | `RESUMEN.md` y `PLAN.md` actualizados con lo que quede hecho y lo que falte | P1 | ✅ 24/12 |

## F. Segunda ronda: dejar el juego completo (pedido del 12/12)

| # | Plan | Dónde | Estado |
|---|------|-------|--------|
| 51 | Estudiar un AO de código abierto más avanzado (ao-org/AO Libre y otros) y documentar cada sistema contra CoverAO, con lista de faltantes priorizada (`docs-migracion/REFERENCIA-AO.md`) | docs | ✅ |
| 52 | Runa usable estando muerto | servidor | ✅ |
| 53 | Poción violeta (cura veneno) usable sin estar paralizado | servidor | ✅ |
| 54 | Auditoría de todos los tipos de objeto al usar y equipar contra el VB6, con tests | servidor | ✅ |
| 55 | Vida por nivel según clase y constitución: tabla y propuesta (mago con 34 de vida a nivel 19) | servidor | ✅ |
| 56 | HUD: textos dentro de sus cuadros (oro) y versión "clásico mejorado" nítida, con el mismo estilo | cliente | ✅ |
| 57 | Opciones y todos los diálogos rediseñados con proporciones y estilo del juego | cliente | ✅ |
| 58 | Macros: tecla por macro y "auto-usar" por macro configurables en Controles, probado de punta a punta | cliente | ✅ |
| 59 | Descripción de cada objeto al pasar el mouse (inventario, banco, comercio) | cliente + datos | ✅ |
| 60 | Datos del juego para el cliente (`Init/coverao-datos.json`) generados en cada despliegue desde `Servidor/` + `datos-editados/` | pipeline | ✅ |
| 61 | Mapa del mundo: "estás acá", clic en cada mapa con sus criaturas, vida, exp, oro y drops con % | cliente + datos | ✅ |
| 62 | `/HOGAR` con un sacerdote elegido fija la ciudad de hogar; la runa lleva ahí (vivo) o a su sacerdote (muerto) | servidor | ✅ |
| 63 | Ciudades por facción: seguras para los suyos y neutrales para todos; guardias contra las facciones enemigas | servidor + datos | ✅ |
| 64 | Renegados no expulsados al entrar (R-023 activado por defecto) | servidor | ✅ |
| 65 | Resucitar con el sacerdote sin fallas (clic en la cabeza, sin reiniciar la espera, vida llena) | servidor | ✅ |
| 66 | Faltantes de REFERENCIA-AO §3, servidor y datos (#4, #8, #10, #11, #12, #15, #16, #17, error 9 del paquete 16) + sacerdotes y hogar por facción, ortografía (D-079..D-090) | servidor + datos | ✅ |
| 67 | Faltantes de REFERENCIA-AO §3, cliente (#5 modificadores de raza, #13 atajos 1-0 y fabricar N, #14 cambio de contraseña; `CiudadesFaccion.dat` en el editor de datos) + colores por facción, mapa del mundo, cursores y login (C-001) | cliente | ✅ |
| 68 | Bajar del barco sólo en la costa, agua del barco sin apilarse, color de nombre de los NPC por facción, contraseña sin mayúsculas forzadas | servidor + cliente | ✅ |
| 69 | Faltantes de REFERENCIA-IMPERIUM §6, servidor y datos: bloque de alineación (#1-#8), salas de `/DUELO` y `/DEATH` (#9), Timbero, Milicia, newbie, runa, `/HOGAR` muerto, skills de montar/navegar, Materializar, Veterinaria, morir en ciudad propia, pasajes, arenas sin salida (D-094..D-105) | servidor + datos | ✅ |
| 70 | Faltantes de REFERENCIA-IMPERIUM, cliente: foro con publicar, panel de GM, edición del MOTD, correo (ventana), mensajes predefinidos, consejo, enlaces, montura, noche, partículas de mapa, aviso de zona segura / enemiga, confirmación de `/RETIRAR`, sin `/BETA`; pantalla completa sin bordes y versión del parche en el login (C-003) | cliente | ✅ |
