# Auditoría 1: combate, hechizos, IA, muerte, inventario y niveles

Comparé el VB6 (`Servidor/Codigo/*.bas`) con el port Rust (`server-rs/crates/ao-game/src/`)
función por función y rama por rama. Busqué ramas faltantes, condiciones invertidas, textos y
`FontType` de los mensajes, *off-by-one*, cantidad y orden de llamadas a `RandomNumber`, tipos
(`Integer`/`Long`/`Byte`/`Single`), redondeo bancario (`CInt`/`CLng`), intervalos y paquetes
enviados. No volví a tocar las rarezas que ya están registradas en `MIGRATION_LOG.md`
(R-023, R-026, R-028 a R-043, R-063, R-064 y D-023 a D-029): el port las replica a propósito.

**Resultado general:** el port es muy fiel. En el comportamiento de juego encontré **una**
diferencia real (A1-01, un caso límite de overflow). También corregí **un** desvío de logging
(A1-02: `LogDesarrollo` no escribía el archivo en esos lugares). No encontré diferencias en
fórmulas, uso del RNG, mensajes ni orden de paquetes.

## Diferencias encontradas

| ID | Qué | VB6 | Rust (antes) | Corregido | Test |
|---|---|---|---|---|---|
| A1-01 | `ContarMuerte`: los contadores `ArmadaMatados`/`MilicianosMatados`/`CaosMatados` son `Integer` (Declares.bas:1148-1150) y la sub no tiene `On Error`. Al pasar de 32767 da error 6, que sube al llamador y corta la secuencia de muerte. | Modulo_UsUaRiOs.bas:1291-1301 | `wrapping_add`: el contador pasaba a -32768 y la muerte seguía | Sí. `contar_muerte` devuelve `VbResult` con `checked_add` y `Overflow`. Los tres llamadores lo propagan con `?` (combate.rs:1076, hechizos.rs:236, hechizos.rs:1711). | `auditoria_combate.rs::contar_muerte_desborda_como_integer` |
| A1-02 | `LogDesarrollo` en combate, inventario y niveles: el VB escribe `logs\desarrollo<Mes><Año>.log`. Según D-029, el port escribe en `<save_dir>/logs/`. Estos lugares sólo emitían un evento `tracing` y no escribían el archivo. | SistemaCombate.bas:345, InvUsuario.bas:197/342/346/474/479, Modulo_UsUaRiOs.bas:589 | `tracing::info!(target: "desarrollo")` | Sí. Ahora usan `World::log_desarrollo` (combate.rs:373, inv.rs:151/269/414, niveles.rs:277). Los textos no cambian. | `auditoria_combate.rs::matar_npc_da_experiencia_y_sube_dos_niveles` (verifica las líneas `paso a nivel 2/3`) |

Las dos diferencias no tienen efecto visible en una partida normal. A1-01 sólo ocurre después
de 32767 muertes de miembros de una misma facción.

## Detalle por módulo

"OK" significa que comparé la función rama por rama y no encontré diferencias.

### 17. Combate (SistemaCombate.bas ↔ combate.rs)

| Función VB6 (línea) | Rust (línea) | Resultado |
|---|---|---|
| MinimoInt / MaximoInt (42, 50) | combate.rs:20, 26 | OK |
| PoderEvasionEscudo / PoderEvasion (58, 62) | combate.rs:165, 176 | OK |
| PoderAtaqueArma / Proyectil / Wrestling (72, 90, 108) | combate.rs:182 (`poder_ataque_actual`) | OK |
| UserImpactoNpc (126) | combate.rs:223 | OK (orden de RNG igual) |
| NpcImpacto (159) | combate.rs:237 | OK (incluye el rechazo con escudo y `SubirSkill`) |
| CalcularDaño (209) | combate.rs:262 | OK (`ModifClase` como `Single` → `f32`) |
| UserDañoNpc (302) | combate.rs:351 | OK |
| NpcDaño (365) | combate.rs:390 | OK |
| CheckPets / AllFollowAmo (453, 468) | combate.rs:499, 517 | OK |
| NpcAtacaUser (478) | combate.rs:527 | OK |
| NpcImpactoNpc / NpcDañoNpc / NpcAtacaNpc (534, 547, 570) | combate.rs:602, 611, 654 | OK (R-032) |
| UsuarioAtacaPuesto (626) | combate.rs:712 | OK |
| UsuarioAtacaNpc / UsuarioAtaca (700, 730) | combate.rs:758, 799 | OK |
| UsuarioImpacto (814) | combate.rs:877 | OK (R-033) |
| UsuarioAtacaUsuario / UserDañoUser (878, 915) | combate.rs:903, 950 | OK |
| UsuarioAtacadoPorUsuario / AllMascotasAtacanUser (1054, 1097) | combate.rs:1097, 1144 | OK |
| PuedeAtacar / PuedeAtacarNPC (1110, 1201) | combate.rs:1157, 1226 | OK |
| CalcularDarExp (1352) | combate.rs:1365 | OK |
| TriggerZonaPelea / UserEnvenena (1395, 1421) | combate.rs:1414, 1435 | OK |
| Trabajo.bas: QuitarSta, DoApuñalar, DoHurtar, DoHandInmo, Desarmar, RobarObjeto | combate.rs:1454-1603 | OK (R-030) |
| Protocol.bas: HandleAttack, HandleWorkLeftClick (proyectiles/magia), HandleCastSpell | protocol.rs | OK (intervalos de modNuevoTimer.bas) |

### 18. Hechizos y efectos (modHechizos.bas, General.bas ↔ hechizos.rs, efectos.rs)

| Función VB6 (línea) | Rust (línea) | Resultado |
|---|---|---|
| NpcLanzaSpellSobreUser / NpcLanzaSpellSobreNpc (36, 151) | hechizos.rs:154, 285 | OK (R-037) |
| TieneHechizo / AgregarHechizo (184, 201) | inv.rs:1791, 1766 | OK |
| DecirPalabrasMagicas / PuedeLanzar (226, 239) | hechizos.rs:343, 359 | OK (R-036) |
| HechizoTerrenoEstado / HechizoInvocacion (305, 347) | hechizos.rs:421, 484 | OK |
| HandleHechizoTerreno / Usuario / NPC (406, 445, 484) | hechizos.rs:560, 587, 618 | OK |
| LanzarHechizo (520) | hechizos.rs:638 | OK |
| HechizoEstadoUsuario (581) | hechizos.rs:762 | OK (revivir con instrumentos de Bardo y Druida incluido) |
| HechizoEstadoNPC (976) | hechizos.rs:1097 | OK (con `RemoverParalisis`, un NPC que no es guardia ni de su amo sigue de largo sin mensaje, igual que en el VB) |
| HechizoPropNPC (1116) | hechizos.rs:1233 | OK (`daño*0.9`/`*0.8`/`*1.04` con `CLng`) |
| InfoHechizo (1187) | hechizos.rs:1318 | OK (orden FX → wave → partícula) |
| HechizoPropUsuario (1223) | hechizos.rs:1444 | OK (R-038/R-039; los mensajes de hambre y sed salen en el mismo orden respecto de `UpdateHungerAndThirst`) |
| UpdateUserHechizos / ChangeUserHechizo (1652, 1686) | tcp.rs:1207 | OK |
| DesplazarHechizo (1707) | hechizos.rs:1794 | OK |
| General.bas: EfectoFrio, EfectoLava, EfectoInvisibilidad, EfectoCegueEstu, EfectoParalisisUser/Npc, RecStamina, EfectoVeneno, DuracionPociones, HambreYSed, Sanar, EfectoLluvia, Intemperie, TiempoInvocacion (924-1206) | efectos.rs:31-315, ai_npc.rs:218, mascotas.rs:106 | OK (R-064) |
| frmMain.frm GameTimer_Timer (532) | efectos.rs:348 | OK (lluvia/descanso/regeneración en el mismo orden) |

### 19. IA de NPCs y mascotas (AI_NPC.bas, MODULO_NPCs.bas, PathFinding.bas ↔ ai_npc.rs, npc.rs, muerte.rs, pathfinding.rs, mascotas.rs)

| Función VB6 (línea) | Rust (línea) | Resultado |
|---|---|---|
| GuardiasAI (63) | ai_npc.rs:397 | OK |
| HostilMalvadoAI (119) | ai_npc.rs:434 | OK (`atacoPJ` nunca vale True al evaluarse; con un usuario muerto en el tile no se evalúa el `ElseIf NPCI`) |
| HostilBuenoAI (177) | ai_npc.rs:481 | OK |
| IrUsuarioCercano (211) | ai_npc.rs:538 | OK (incluye el `AdminPerseguible = True`) |
| SeguirAgresor (287) | ai_npc.rs:593 | OK (`RandomNumber(1,10) < 5` en una rama y `> 5` en la otra, como en el original) |
| RestoreOldMovement / PersigueCiudadano / PersigueCriminal / SeguirAmo (435, 445, 478, 555) | ai_npc.rs:695, 705, 722, 750 | OK |
| AiNpcAtacaNpc (582) | ai_npc.rs:784 | OK (usa `RANGO_VISION_Y` también en X, como el original) |
| NPCAI (680) | ai_npc.rs:282 | OK (manejo de error: QuitarNPC + ReSpawnNpc) |
| UserNear / ReCalculatePath / PathEnd / FollowPath / PathFindingAI (770-817) | ai_npc.rs:853-904 | OK |
| NpcLanzaUnSpell / NpcLanzaUnSpellSobreNpc (857, 866) | ai_npc.rs:937, 955 | OK |
| PathFinding.bas completo (96-377) | pathfinding.rs | OK (R-042) |
| GameLogic.bas FindDirection / Rodeado / PuedeNpc | ai_npc.rs:54-216 | OK (R-041) |
| MODULO_NPCs.bas QuitarMascota (47) | npc.rs:475 | OK |
| MuereNpc (65) | muerte.rs:43 | OK (`EraCriminal` no cambia entre las dos lecturas, así que `RefreshCharStatus` nunca se dispara) |
| NpcEnvenenarUser / SpawnNpc / ReSpawnNpc / NPCTirarOro (601, 612, 685, 691) | muerte.rs:169, npc.rs:723, muerte.rs:161, 131 | OK |
| Modulo_UsUaRiOs.bas WarpMascotas (1405) | mascotas.rs:25 | OK (R-063) |

### 20. Muerte, resurrección, ciudadano/criminal (Modulo_UsUaRiOs.bas ↔ muerte.rs, usuarios.rs)

| Función VB6 (línea) | Rust (línea) | Resultado |
|---|---|---|
| ActStats (38) | muerte.rs:177 | OK |
| DoResucitar / RevivirUsuario / DarVida (71, 86, 92) | muerte.rs:442, 421, 478 | OK |
| ChangeUserChar / EraseUserChar / MakeUserChar (156, 172, 264) | usuarios.rs:187, 152, 67 | OK (R-023) |
| RefreshCharStatus (201) | muerte.rs:513 | OK |
| MoveUserChar (645) | usuarios.rs:219 | OK (intercambio con un *casper* incluido) |
| EsMascotaCiudadano / NPCAtacado (952, 962) | muerte.rs:573, 592 | OK |
| UserDie (1101) | muerte.rs:229 | OK |
| **ContarMuerte (1291)** | muerte.rs:204 | **A1-01 corregida** |
| Tilelibre / WarpUserChar (1303, 1350) | inv.rs:1660, usuarios.rs:312 | OK |
| Cerrar_Usuario / CancelExit (1498, 1527) | usuarios.rs:413, 454 | OK |
| VolverCriminal / VolverCiudadano (1612, 1629) | muerte.rs:553, 568 | OK (sólo refrescan el estado, como en el original) |
| GameLogic.bas esArmada/esCaos/esMili/criminal/esCiuda/esRene | facciones/gamelogic | OK |

### 21. Inventario, equipar, tirar y agarrar (InvUsuario.bas, Modulo_InventANDobj.bas ↔ inv.rs)

| Función VB6 (línea) | Rust (línea) | Resultado |
|---|---|---|
| TieneObjetosRobables / ClasePuedeUsarItem / QuitarNewbieObj / LimpiarInventario (32, 58, 100, 126) | inv.rs:40, 60, 80, 100 | OK (R-026) |
| TirarOro (164) | inv.rs:128 | OK. A1-02: ahora escribe el log |
| QuitarUserInvItem / UpdateUserInv (256, 281) | inv.rs:204 | OK |
| DropObj / EraseObj / MakeObj (311, 357, 370) | inv.rs:230, 281, 321 | OK. A1-02: ahora escribe el log |
| MeterItemEnInventario / GetObj (385, 438) | inv.rs:342, 386 | OK. A1-02: ahora escribe el log |
| Desequipar (491) | inv.rs:430 | OK (R-028) |
| SexoPuedeUsarItem / FaccionPuedeUsarItem / CheckRazaUsaRopa (564, 583) | inv.rs | OK |
| EquiparInvItem (599) | inv.rs:573 | OK |
| UseInvItem (904), todos los `Case` (pociones 1-7, llaves, botellas, pergaminos, instrumentos, monturas, barcos, pasajes) | inv.rs:872 | OK (R-031) |
| TirarTodo / ItemSeCae / TirarTodosLosItems / TirarTodosLosItemsNoNewbies (1422-1504) | inv.rs:1539-1621 | OK (R-029) |
| Modulo_InventANDobj.bas: TirarItemAlPiso, NPC_TIRAR_ITEMS, QuedanItems, EncontrarCant, QuitarNpcInvItem, CargarInvent (43-206) | inv.rs:1701-1855 | OK |
| Protocol.bas: HandlePickUp, HandleDrop, HandleUseItem, HandleEquipItem | protocol.rs | OK |

### 22. Skills, experiencia y niveles (Modulo_UsUaRiOs.bas ↔ niveles.rs)

| Función VB6 (línea) | Rust (línea) | Resultado |
|---|---|---|
| CheckUserLevel (326) | niveles.rs:130 | OK (R-034; ELU ×1.4/1.35/1.3/1.225/1.25 con `CLng`, la vida sale de `ModVida` y el RNG en el mismo orden). A1-02: ahora escribe el log |
| PuedeApuñalar / SubirSkill (1040, 1050) | niveles.rs:393, 342 | OK |

## Tests nuevos

`server-rs/crates/ao-server/tests/auditoria_combate.rs` carga el mundo real desde `Servidor/` y
cubre:

- `equipar_y_desequipar_arma`: EquiparInvItem `otWeapon` y el *toggle* que desequipa
  (`WeaponAnim`, `Equipped`, `WeaponEqpSlot` y `NINGUN_ARMA`).
- `matar_npc_da_experiencia_y_sube_dos_niveles`: con GiveEXP/ExpCount 1000 y MaxHP 10, el
  usuario pasa de nivel 1 (ELU 300) a nivel 3 con exp 280 y ELU 588
  (`CLng(300*1.4)=420`, `CLng(420*1.4)=588`). Verifica NPCsMuertos, que MaxHP sube y la
  línea de `LogDesarrollo`.
- `morir_y_resucitar`: UserDie (cuerpo 8, cabeza 500, MinHP/MinSta 0, SeguroResu).
  DoResucitar no hace nada antes de 5000 ms. DarVida deja MinHP = Constitución (18).
- `npc_mata_al_usuario`: NpcDaño con golpe 50 mata a un usuario de 20 de vida.
- `contar_muerte_desborda_como_integer`: A1-01.

## No revisado o revisado sólo por encima

- `praetorians.bas` (IA pretoriana): no está portada (D-028).
- `Statistics.bas`: no está portado (D-026).
- `UpdateUserInv`/`ChangeUserInv`, el armado de paquetes y `ModAreas`: sólo revisé los
  paquetes que envían las funciones de arriba, no el armado byte a byte (eso es de
  PROTOCOLO.md).
- `mascotas.rs`: revisé `WarpMascotas` y `TiempoInvocacion`. No comparé línea por línea
  los *handlers* de entrenador (`HandleTrain`, `HandleTrainList`, `HandlePetStand`,
  `HandlePetFollow`).
- `LogGM` en GetObj/DropObj sigue como `tracing` (`target: "gm"`). Es del alcance GM de otra
  auditoría.
