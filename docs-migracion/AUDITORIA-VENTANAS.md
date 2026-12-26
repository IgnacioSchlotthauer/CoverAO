# Auditoría de ventanas del cliente nuevo (C-194)

Pedido del dueño: "no te olvides de ningún modal que quede sin gráficos iguales a los del juego".
Se revisó cada ventana, diálogo y panel de `server-rs/crates/ao-client` contra su formulario del
VB6 (`Cliente/Codigo/Forms/*.frm`) y su imagen (`Me.Picture = LoadInterface(...)`, la `Picture` del
`.frx` o los `Image` de botones en `Cliente/Interfaces/`).

## Cómo se probó

- Cliente en 800×600 con la interfaz clásica **mejorada** (la de fábrica) y, para comparar, con el
  clásico exacto.
- Personaje GM Prysthel, servidor local.
- Cada ventana se abrió con `/PROBARVENTANA <NOMBRE>`, que sólo funciona con `COVERAO_PRUEBAS`.
  Se sumaron:
  - COMERCIONPC, CANTIDAD, OPCIONES, SALIR, AMIGOS, FAMILIAR, MAPA, MAPALOCAL;
  - MACRO, MENSAJES, CONSEJO, SOLICITUD, MENSAJE, CARTEL, MENUCHAT, QUESTS, OFICIO.
- El Enter que manda el comando ya no le llega a la ventana que se abre. Antes cerraba Cantidad,
  Pregunta, Consejo y el aviso apenas aparecían.

Capturas en la carpeta de trabajo: `.../scratchpad/ventanas/`.

- `antes/`: el estado previo.
- `despues/`: con los arreglos.
- `exacto/`: el clásico exacto.
- `lado_*.png`: antes y después lado a lado.

## Criterio

Cada ventana cae en uno de dos casos:

- **Tenía imagen en el VB6**: se dibuja con esa imagen y los controles en las posiciones del `.frm`.
  En la mejorada la imagen se reescala nítida (Lanczos).
- **Era un formulario común de Windows**, sin imagen. Se usa el estilo compartido:
  - En el exacto, Windows gris con barra azul, como se veía el viejo.
  - En la mejorada, el estilo "medieval" de `ui.rs`:
    - fondo: el castillo de `Main.jpg` oscurecido;
    - bisel plateado de los marcos de `Main.jpg` y `launcher.jpg`;
    - títulos en serif dorada;
    - campos negros hundidos, como los de `launcher.jpg` y `frmConnect`.

  Ninguna queda como un panel genérico de depuración.

Leyenda de la columna "Arte original": **sí** = usa la imagen del juego; **estilo** = el formulario
no tenía imagen y usa el estilo compartido; **parcial** / **no** = el problema que había (la columna
"Estado" dice cómo quedó).

## Tabla

### Antes de entrar al juego

| Ventana | Form VB6 | Imagen original | Arte original | Problemas encontrados → estado | Captura |
|---|---|---|---|---|---|
| Conectar | `frmConnect` | `conectar.jpg`, `btnConectar*`, `btnCuenta*`, `btnPass*` | sí | Ninguno. Los campos negros son los del `.frm` (`BackColor &H0`). | `antes/login.png` |
| Crear cuenta | `frmCrearCuenta` | Pergamino del `.frx` (570×512) | **no → sí** | Era una ventana medieval sobre `conectar.jpg`. Ahora usa el pergamino original, limpio de "1.3.2" y de las etiquetas viejas que decían "Contraseá". | `lado_crearcuenta.png` |
| Recuperar contraseña (D-208) | — (no existía) | — | estilo | Ninguno. | `antes/recuperar.png` |
| Panel de cuenta | `frmPanelAccount` | `cuenta.jpg`, `acc*over/down` | sí | Ninguno. | `c180/base.png` |
| Borrar personaje (D-207) | — | — | estilo | Ninguno. | — |
| Crear personaje | `frmCrearPersonaje` | `creapj.jpg`, `crear*`, `volver*`, `mascotanodisp.jpg`, retratos | **parcial → sí** | La caja "Mascota o familiar" era una caja negra con "No disponible". Ahora:<br>• clases sin familiar: `mascotanodisp.jpg`;<br>• Mago, Druida, Cazador, Clérigo, Bardo y Nigromante: sus retratos (`elefuego`, `ely`, `lobo`…) rotando, y "Se elige en el juego con /FAMILIAR". | `lado_crearpj.png` |
| Conectando… | — (el VB no tenía) | `info.jpg` + `pregcancelar*` | **no → sí** | Era un panel genérico. | (código; la conexión falla al instante en la prueba) |
| Avisos (`MsgBox`) | `frmMensaje` | `info.jpg`, `infoaceptar*` | **no → sí** | Era un panel genérico con borde dorado. Ahora: `info.jpg` 261×179, texto blanco centrado, *Aceptar* con over/down. Si el texto no entra, va en el panel de antes. | `lado_mensaje.png` |

### Pantalla de juego (HUD)

| Ventana | Form VB6 | Imagen original | Arte original | Problemas encontrados → estado | Captura |
|---|---|---|---|---|---|
| Pantalla de juego | `frmMain` | `Main.jpg`, `Inventory.jpg`, `hechizos.jpg`, `Menu.jpg` | sí | Ninguno. | `antes/conjuros.png`, `antes/menu.png` |
| Menú de la pluma (prefijos del chat) | `PopupMenu` (`Shermie`) | — | **no → estilo** | Era una caja negra con borde gris y selección azul. En la mejorada pasa al estilo medieval, 8 px más ancho para que "Familiar" no toque el borde. | `despues/menuchat.png` |
| Cartel (`ShowSignal`) | `frmMain` | El grh del cartel | sí | Ninguno. Con grh 0, la caja de respaldo. | `antes/cartel.png` |

### Ventanas con imagen propia

| Ventana | Form VB6 | Imagen original | Arte original | Problemas encontrados → estado | Captura |
|---|---|---|---|---|---|
| Comercio con NPC | `frmComerciar` | `comerciar.jpg`, `comprar*`, `vender*`, `mas*`, `menos*`, `salir*` | sí | En la mejorada, las listas blancas puras tapaban los paneles tallados. Ahora son de pergamino claro, letra marrón, elegido en marrón oscuro y "Nada" apagado. El exacto sigue blanco, como el `ListBox` del VB. | `despues/comercionpc.png` |
| Bóveda | `frmBancoObj` | `boveda.jpg`, `retirar*`, `depositar*` | **parcial → sí** | Las mismas listas. Además, la tira del oro (agregada, D-210) era una barra oscura pegada abajo. Ahora es la madera de `boveda.jpg` con el bisel de sus marcos, letra oscura y el campo de pergamino. | `lado_boveda.png` |
| Cantidad a tirar | `frmCantidad` | `Cantidad.jpg`, `dejar*`, `dejartodo*` | sí | Ninguno. | `despues/cantidad.png` |
| Estadísticas y skills | `frmEstadisticas` | `estisticas.jpg` | sí | Ninguno. | `antes/estadisticas.png` |
| Mapa del mundo | `frmMapa` | `mapa1` / `mapa2` | sí | Ninguno (C-170 y C-176). | `antes/mapa.png` |
| Mapa del lugar | `frmMap` | El mapa del lugar | sí | Ninguno. | `antes/mapalocal.png` |

### Formularios de Windows (estilo compartido)

En el exacto se ven como Windows gris; en la mejorada, con el estilo medieval.

| Ventana | Form VB6 | Arte original | Problemas encontrados → estado | Captura |
|---|---|---|---|---|
| Herrero | `frmHerrero` | estilo | "Cant." en 9 px se leía mal. En la mejorada pasa a 10,5 px dorado. | `despues/herrero.png` |
| Carpintero | `frmCarp` | estilo | El mismo "Cant.". | `antes/carpintero.png` |
| Alquimia y Sastrería | `frmAlqui` / `frmSastre` (V0.9) | estilo | Ninguno. | `antes/oficio.png` |
| Comercio entre usuarios | `frmComerciarUsu` | estilo | Ninguno. | `antes/comercio.png` |
| Administración del clan | `frmGuildLeader` | estilo | Ninguno. | `antes/lider.png` |
| Fundar clan, códice y web | `frmGuildFoundation`, `frmGuildDetails`, `frmGuildURL` | estilo | Ninguno. | `antes/fundar.png` |
| Listas: entrenador, ofertas de paz, clanes, invocar | `frmEntrenador`, `frmPeaceProp`, `frmGuildAdm`, `frmSpawnList` | estilo | Ninguno. | `antes/entrenador.png`, `antes/paz.png` |
| Detalles: clan, personaje, noticias | `frmGuildBrief`, `frmCharInfo`, `frmGuildNews` | estilo | Ninguno. | `antes/info.png` |
| Petición y solicitud de ingreso | `frmUserRequest`, `frmSolicitud` | estilo | Ninguno. | `antes/peticion.png`, `antes/solicitud.png` |
| Party | — | estilo | Ninguno. | `antes/party.png` |
| Opciones | `frmOpciones` | estilo | Ninguno. | `antes/opciones.png` |
| Asignar macro | `frmBindKey` | estilo | Ninguno. | `antes/macro.png` |
| Mensajes predefinidos | `frmMessageTxt` | estilo | Ninguno. | `antes/mensajes.png` |
| Consejo | `frmtip` | estilo | Ninguno. | `despues/consejo.png` |
| MOTD | `frmCambiaMotd` | estilo | Ninguno. | `antes/motd.png` |
| Panel GM | `frmPanelGm` | estilo | En la mejorada las solapas, con letra más grande, no entraban: "Mensajes" se cortaba y "Admin" se salía de la ventana. Ahora los anchos salen del texto y llenan el marco (`repartir_solapas`). | `lado_panelgm.png` |
| Pregunta del panel GM | `InputBox` | estilo | Ninguno. | `despues/pregunta.png` |
| Confirmación Sí/No | `MsgBox vbYesNo` | **no → sí** | Era una ventana "Atención". En la clásica pasa a `preg.jpg` con *Aceptar* y *Cancelar* (`pregaceptar*` / `pregcancelar*`). Esa imagen estaba en `Interfaces/` y no la usaba ninguna ventana. | `lado_confirmar.png` |
| ¿Querés salir? | — | **no → estilo** | Era un panel suelto sin título ni X. Ahora es una ventana como las demás. | `lado_salir.png` |
| Foro | `frmForo` | estilo | Ninguno. | `antes/foro.png` |
| Correo | `frmCorreo` | estilo | Ninguno. | `antes/correo.png` |
| Amigos (D-205) | — | estilo | Ninguno. | `antes/amigos.png` |
| Familiar (D-350) | — | estilo | Ninguno; no se tocó (otro agente lo cambió hace poco). | `antes/familiar.png` |
| Misiones (D-191) | — | estilo | Ninguno. | `antes/quests.png` |
| Asignar skills | `frmSkills3` | — | Sólo existe en la interfaz nueva: en la clásica, los skills están en Estadísticas. | — |

## Resumen

- 42 ventanas, diálogos y pantallas revisados.
- Con el arte original del juego: 15. Antes eran 11: se sumaron Crear cuenta, Avisos, Conectando y
  Confirmación.
- Con el estilo compartido: 26. Eran formularios sin imagen en el VB6 o no existían. La que falta,
  Asignar skills, no existe en la clásica.
- Con panel genérico: 0. Antes eran 4:
  - Avisos;
  - Conectando;
  - ¿Querés salir?;
  - menú de la pluma.
- Además: Bóveda (tira del oro y listas), Comercio (listas), Crear personaje (caja de familiar),
  Panel GM (solapas) y Herrero y Carpintero (Cant.).

## Pendiente y notas

- ~~`creapj.jpg` todavía dice "Cover AO 1.3.2"~~: resuelto en C-195 (`assets/clasica/creapj.jpg`
  dice "Legion AO").
- Los retratos de familiares miden 58×81, como en el viejo. Se ven chicos: con un dibujante (MCP
  de arte) se podrían rehacer más grandes.
- Recuperar contraseña, Borrar personaje, Amigos, Familiar y Misiones no tienen arte original
  (son funciones nuevas). Usan el estilo compartido. Si se quiere, se les puede hacer un fondo
  propio con el mismo arte.
- Las imágenes de los `.frx` de `frmMensaje`, `frmBancoObj`, `frmComerciar`, `frmPanelAccount` y
  `frmLauncher` son idénticas a las de `Interfaces/` que ya se usan. Las de `frmCantidad` y
  `frmEstadisticas` difieren, pero el VB6 las reemplazaba al abrir (`Me.Picture = LoadInterface`)
  por las de `Interfaces/`, que son las que se usan. La única imagen de formulario que faltaba era
  la de `frmCrearCuenta`.

## Cambios después de la revisión del dueño (C-195)

El dueño encontró "horrible" el aviso con el pergamino amarillo de `info.jpg` y muy claro el
pergamino de Crear cuenta: el juego es oscuro. Se hizo un **panel oscuro** propio
(`ao-client/src/oscuro.rs`: tablas de madera oscura, marco dorado doble con rombos, título dorado,
letra clara, botones oscuros con borde dorado) y lo usan, en todos los modos:

| Ventana | Antes (C-194) | Ahora (C-195) | Captura |
|---|---|---|---|
| Avisos (`MsgBox`) | `info.jpg` | panel oscuro, *Aceptar* | `lado_mensaje.png` |
| Conectando… | `info.jpg` + `pregcancelar*` | panel oscuro, *Cancelar* | (la conexión falla al instante en la prueba) |
| Confirmación Sí/No | `preg.jpg` | panel oscuro, *Aceptar* / *Cancelar* | `lado_confirmar.png` |
| ¿Querés salir? | ventana con título | panel oscuro, tres botones | `lado_salir.png` |
| Crear cuenta | pergamino de `frmCrearCuenta` | panel oscuro sobre `cuenta.jpg` | `lado_crearcuenta.png` |
| Recuperar contraseña | estilo compartido | panel oscuro | `lado_recuperar.png` |
| Borrar personaje | estilo compartido | panel oscuro | — |
| Bóveda / Comercio (listas, mejorada) | pergamino claro, letra marrón | fondo casi negro, letra clara cálida, elegido en franja dorada | `lado_boveda.png` |
| Crear personaje | facción apretada; familiar "se elige en el juego" | facción arriba de la vista previa; familiar y nombre elegibles | `lado_crearpj.png` |
| Entrada | logo "Cover AO" y la web | logo "Legion AO" (`conectar.jpg`/`cuenta.jpg` editadas) | `lado_login.png` |

Capturas en el scratchpad de la sesión: `ventanas2/antes`, `ventanas2/despues` y `ventanas2/lado_*.png`.
Las ventanas del juego con el estilo compartido oscuro de antes (pregunta del GM, Consejo, Noticias
del clan...) ya eran oscuras y quedan igual.
