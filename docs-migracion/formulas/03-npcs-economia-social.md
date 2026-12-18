# 03 — NPCs, economía y sistemas sociales (catálogo de fórmulas y reglas)

Fuente: servidor VB6 `Servidor/Codigo/` (números de línea = originales). Formato de referencia `Archivo:línea`.

Convenciones de tipos VB6 → Rust: `Byte`=u8, `Integer`=i16, `Long`=i32, `Single`=f32, `Double`=f64, `Boolean`=bool (True = -1).
Reglas generales VB6 que aplican a todo el documento:

- Asignar un `Double`/`Single` a un entero (`Integer`/`Long`/`Byte`) redondea con **banker's rounding** (round-half-even), igual que `CInt`/`CLng`. `Int(x)` = floor, `Fix(x)` = truncar hacia 0.
- `/` siempre produce `Double`; `\` es división entera (operandos redondeados a entero con banker's antes de dividir, resultado truncado).
- Aritmética `Integer*Integer` se evalúa en `Integer` (overflow → error 6 si pasa ±32767); `Long` idem en 32 bits. Mezclar con `Double`/`Single` promueve.
- `val(s)` devuelve `Double`.
- `RandomNumber(a, b)` (`Matematicas.bas:49-56`): `Fix(Rnd * (b - a + 1)) + a` → entero uniforme en `[a, b]` (Long). `Rnd` es el LCG de VB6 (Single, 24 bits).
- `Distancia(wp1, wp2)` (`Matematicas.bas:36-39`) = `|dx| + |dy| + |dmap|*100` (Manhattan, Long).
- `Distance(x1,y1,x2,y2)` (`Matematicas.bas:41-47`) = `Sqr(dy^2 + dx^2)` (euclídea, Double).
- `Boolean` en comparaciones numéricas vale -1/0. `If x Then` es verdadero para cualquier valor ≠ 0.

---

## 1. IA de NPCs (`AI_NPC.bas`)

### 1.1 Tipos de IA (`Movement`)
`AI_NPC.bas:32-41`
```vb
Public Enum TipoAI
    ESTATICO = 1
    MueveAlAzar = 2
    NpcMaloAtacaUsersBuenos = 3
    NPCDEFENSA = 4
    GuardiasAtacanCriminales = 5
    SigueAmo = 8
    NpcAtacaNpc = 9
    NpcPathfinding = 10
End Enum
```
Valor cargado de `NPCs.dat` clave `Movement` (`MODULO_NPCs.bas:755`), copiado a `flags.OldMovement` (`:756`). Valores 6/7 no existen: caen en ningún `Case` (NPC quieto).

### 1.2 Rango de visión de NPCs
`AI_NPC.bas:48-49`
```vb
Public Const RANGO_VISION_X As Byte = 8
Public Const RANGO_VISION_Y As Byte = 6
```
Hardcodeado. "Ve" a un usuario si `Abs(u.X - npc.X) <= 8 And Abs(u.Y - npc.Y) <= 6` (caja, no círculo). Los usuarios recorridos son **todos los del mapa** (`ModAreas.ConnGroups(map).UserEntrys`), no sólo los del área.

### 1.3 Orquestación por tick — `NPCAI`
`AI_NPC.bas:680-758`
```vb
If .MaestroUser = 0 Then
    If .NPCtype = eNPCType.GuardiaReal Then
        Call GuardiasAI(NpcIndex, False)
    ElseIf .NPCtype = eNPCType.Guardiascaos Then
        Call GuardiasAI(NpcIndex, True)
    ElseIf .Hostile And .Stats.Alineacion <> 0 Then
        Call HostilMalvadoAI(NpcIndex)
    ElseIf .Hostile And .Stats.Alineacion = 0 Then
        Call HostilBuenoAI(NpcIndex)
    End If
End If
Select Case .Movement
    Case TipoAI.MueveAlAzar
        If .flags.Inmovilizado = 1 Then Exit Sub
        If .NPCtype = eNPCType.GuardiaReal Then
            If RandomNumber(1, 12) = 3 Then Call MoveNPCChar(NpcIndex, CByte(RandomNumber(eHeading.NORTH, eHeading.WEST)))
            Call PersigueCriminal(NpcIndex)
        ElseIf .NPCtype = eNPCType.Guardiascaos Then
            If RandomNumber(1, 12) = 3 Then ...
            Call PersigueCiudadano(NpcIndex)
        Else
            If RandomNumber(1, 12) = 3 Then ...
        End If
    Case NpcMaloAtacaUsersBuenos: IrUsuarioCercano
    Case NPCDEFENSA: SeguirAgresor
    Case GuardiasAtacanCriminales: PersigueCriminal
    Case SigueAmo: If Inmovilizado=1 Exit; SeguirAmo
    Case NpcAtacaNpc: AiNpcAtacaNpc
    Case NpcPathfinding: ...
End Select
```
Reglas:
1. **Fase de ataque** (sólo si no tiene amo): guardias reales/caos → `GuardiasAI`; hostil con `Alineacion<>0` → `HostilMalvadoAI`; hostil con `Alineacion=0` → `HostilBuenoAI`. `.Hostile` es Byte (0/1). Mascotas (`MaestroUser>0`) no atacan en esta fase (comentado, `:696-700`).
2. **Fase de movimiento**: movimiento al azar con probabilidad `1/12` (`RandomNumber(1,12)=3`), dirección uniforme `RandomNumber(NORTH..WEST)` (1..4).
3. Errores en `NPCAI` (`:762-767`): se loguea, `QuitarNPC` y `ReSpawnNpc` (el NPC se "reinicia").
4. Frecuencia: `NPCAI` corre cada 100 ms sólo si hay usuarios en el mapa y `Movement <> ESTATICO`; los golpes físicos están limitados por `CanAttack`, que se rearma cada 4 s (ver sección 16).

### 1.4 Ataque cuerpo a cuerpo en 4 direcciones (guardias)
`AI_NPC.bas:63-113` (`GuardiasAI(NpcIndex, DelCaos)`)
```vb
For headingloop = eHeading.NORTH To eHeading.WEST
    nPos = .Pos
    If .flags.Inmovilizado = 0 Or headingloop = .Char.heading Then
        Call HeadtoPos(headingloop, nPos)
        ...UI = MapData(nPos.map, nPos.X, nPos.Y).UserIndex
        If UI > 0 Then
            If UserList(UI).flags.Muerto = 0 And UserList(UI).flags.AdminPerseguible Then
                If Not DelCaos Then
                    If esRene(UI) Then  -> NpcAtacaUser; Exit Sub
                    ElseIf .flags.AttackedBy = UI And Not .flags.Follow Then -> NpcAtacaUser; Exit Sub
                Else
                    If Not esRene(UI) Then -> NpcAtacaUser; Exit Sub
                    ElseIf .flags.AttackedBy = UI And Not .flags.Follow Then -> NpcAtacaUser; Exit Sub
```
- Revisa sólo los 4 tiles adyacentes, en orden N, E, S, W (orden del enum `eHeading`). Ataca al **primero** que cumpla.
- Inmovilizado: sólo puede atacar en la dirección que mira.
- Guardia real ataca: renegados (`esRene`) o quien lo atacó. Guardia del caos ataca: todo no-renegado o quien lo atacó.
- Si `NpcAtacaUser` devuelve True, gira (`ChangeNPCChar`) hacia la víctima.
- Al final siempre `RestoreOldMovement` si no atacó.

Nota: "criminal" en este servidor = renegado (`criminal()` delega en `esRene()`). Guardia del caos ataca a cualquier no-renegado (ciudadanos, armadas, milicia, republicanos...).

### 1.5 `HostilMalvadoAI` (NPC hostil con alineación ≠ 0)
`AI_NPC.bas:119-175`
```vb
If UI > 0 And Not atacoPJ Then
    If UserList(UI).flags.Muerto = 0 Then
        atacoPJ = True
        If .flags.LanzaSpells Then
            If .flags.AtacaDoble Then
                If (RandomNumber(0, 1)) Then
                    If NpcAtacaUser(NpcIndex, UI) Then ChangeNPCChar...
                    Exit Sub
                End If
            End If
            Call ChangeNPCChar(NpcIndex, .Char.body, .Char.Head, headingloop)
            Call NpcLanzaUnSpell(NpcIndex, UI)
        End If
        If NpcAtacaUser(NpcIndex, UI) Then ChangeNPCChar...
        Exit Sub
    End If
ElseIf NPCI > 0 Then
    If Npclist(NPCI).MaestroUser > 0 And Npclist(NPCI).flags.Paralizado = 0 Then
        Call ChangeNPCChar(...)
        Call SistemaCombate.NpcAtacaNpc(NpcIndex, NPCI, False)
        Exit Sub
```
- Usuario adyacente vivo: si lanza hechizos y `AtacaDoble`, 50% (`RandomNumber(0,1)`≠0) sólo golpe físico; si no, lanza hechizo **y además** golpe físico en el mismo tick.
- Sin `AtacaDoble` pero con hechizos: hechizo + golpe físico siempre.
- No chequea `AdminPerseguible` ni invisibilidad (ataca adyacentes invisibles con golpe; `NpcLanzaUnSpell` sí aborta si invisible/oculto).
- Si en el tile hay una **mascota de usuario** no paralizada, la ataca (`NpcAtacaNpc`, tercer param False).

⚠ RAREZA: `UI > 0 And Not atacoPJ` con `ElseIf NPCI > 0`: si el usuario adyacente está muerto, `atacoPJ` no se setea y la rama `ElseIf` no se evalúa para ese tile (UI>0); sigue con el siguiente heading.

### 1.6 `HostilBuenoAI` (hostil con alineación 0)
`AI_NPC.bas:177-209`: sólo ataca (hechizo si `LanzaSpells>0` + golpe físico) al usuario adyacente que sea `flags.AttackedBy`, vivo y `AdminPerseguible`.

### 1.7 `IrUsuarioCercano` (Movement=3)
`AI_NPC.bas:211-281`
- Si inmovilizado: busca usuarios en la caja de visión **en la dirección que mira** (`Sgn(dx)=SignoEO` y `Sgn(dy)=SignoNS`, signos según heading N=(0,-1), E=(1,0), S=(0,1), W=(-1,0)). Si vivo → lanza hechizo (si tiene) y sale. ⚠ RAREZA: con heading N/S exige `Sgn(dx)=0` (misma columna exacta); en E/W exige misma fila.
- Si no inmovilizado (`:254-276`):
```vb
If Abs(UserList(UI).Pos.X - .Pos.X) <= RANGO_VISION_X Then
    If Abs(UserList(UI).Pos.Y - .Pos.Y) <= RANGO_VISION_Y Then
        If UserList(UI).flags.Muerto = 0 And UserList(UI).flags.invisible = 0 And UserList(UI).flags.Oculto = 0 And UserList(UI).flags.AdminPerseguible Then
            If .flags.LanzaSpells <> 0 Then Call NpcLanzaUnSpell(NpcIndex, UI)
            tHeading = FindDirection(NpcIndex, UserList(UI).Pos)
            Call MoveNPCChar(NpcIndex, tHeading)
            Exit Sub
        End If
        UserList(UI).flags.AdminPerseguible = True
...
If RandomNumber(0, 10) = 0 Then
    Call MoveNPCChar(NpcIndex, CByte(RandomNumber(eHeading.NORTH, eHeading.WEST)))
End If
```
- Persigue al **primer** usuario de la lista del mapa (orden de `UserEntrys`) que esté en rango, vivo, visible, no oculto y perseguible; lanza hechizo cada tick si puede y da un paso (`FindDirection`, `GameLogic.bas:940`).
- Si no hay nadie: paso aleatorio con prob. `1/11` (`RandomNumber(0,10)=0`).
- ⚠ RAREZA: `UserList(UI).flags.AdminPerseguible = True` (`:267`) se ejecuta para cualquier usuario en rango que NO cumplió la condición (muerto/invisible/oculto/no perseguible): **resetea el flag de admin "no perseguible"** de GMs cercanos.
- ⚠ RAREZA: no hay ataque físico aquí; el golpe ocurre en la fase de ataque (1.5) cuando queda adyacente. Tampoco hay filtro de "users buenos" pese al nombre.

### 1.8 `SeguirAgresor` (Movement=4, NPCDEFENSA, y mascotas atacando)
`AI_NPC.bas:287-433`
- Paralizado **o** inmovilizado: busca sólo en la dirección del heading (como 1.7). Sólo reacciona ante `UI = .flags.AttackedBy`.
  - Mascota: si `esCiuda(amo) And esCiuda(atacante)` → mensaje, `AttackedBy=0`, sale (`:330-336`).
  - Vivo, visible, no oculto: sin amo → hechizo si tiene, si no golpe físico si `Distancia<=1`; con amo → con hechizos `RandomNumber(1,10) < 5` (40%) hechizo, si no golpe si `Distancia<=1`.
  - El NPC número 92 (`ELEMENTALAGUA`) nunca golpea físicamente (`Numero <> 92`, hardcodeado `:346,359,367,412`).
- Libre (`:381-428`):
```vb
If Not criminal(.MaestroUser) And Not criminal(UI) And (UserList(.MaestroUser).flags.Seguro Or UserList(.MaestroUser).Faccion.ArmadaReal = 1) Then
    ... "La mascota no atacará a ciudadanos ..."; .flags.AttackedBy = 0; Call FollowAmo(NpcIndex); Exit Sub
...
If .flags.LanzaSpells > 0 Then
    bolo = (RandomNumber(1, 10) > 5)
Else
    bolo = False
End If
If bolo Then
    Call NpcLanzaUnSpell(NpcIndex, UI)
Else
    If Distancia(UserList(UI).Pos, Npclist(NpcIndex).Pos) <= 1 Then
        If Npclist(NpcIndex).Numero <> 92 Then Call NpcAtacaUser(NpcIndex, UI)
    End If
End If
tHeading = FindDirection(NpcIndex, UserList(UI).Pos)
Call MoveNPCChar(NpcIndex, tHeading)
```
  - Probabilidad de hechizo (si tiene): `RandomNumber(1,10) > 5` = 50%; si no, golpe si está a distancia Manhattan ≤ 1. Luego siempre intenta moverse hacia el agresor.
- ⚠ RAREZA: la regla de bando difiere entre ramas: inmovilizado usa `esCiuda` (ambos ciudadanos); libre usa `Not criminal` + (seguro activo o Armada Real). En la rama libre, si `.MaestroUser = 0`, `criminal(0)` accede a `UserList(0)`.
- ⚠ RAREZA: en la rama inmóvil la probabilidad de hechizo de mascota es `<5` (40%), en la libre `>5` (50%).

### 1.9 `RestoreOldMovement`
`AI_NPC.bas:435-443`: si no tiene amo, `Movement = OldMovement`, `Hostile = OldHostil`, `AttackedBy = 0`. Se llama al final de cada IA cuando no encontró objetivo → un NPC que fue atacado vuelve a su IA original **en el mismo tick** en que pierde de vista al agresor.

### 1.10 `PersigueCiudadano` / `PersigueCriminal`
`AI_NPC.bas:445-476` (caos): persigue al primer no-`criminal(UI)` vivo, visible, no oculto en la caja 8×6; hechizo si tiene y paso hacia él. (No chequea `AdminPerseguible`.)
`AI_NPC.bas:478-553` (real): igual pero `criminal(UI)` y además `AdminPerseguible`. Inmovilizado: sólo en la dirección del heading, sólo hechizo.
Nota: `criminal(UI)` es alias de `esRene(UI)` (`GameLogic.bas:55-60`: `criminal = esRene = (Faccion.Renegado)`, Byte→Boolean, ≠0 ⇒ True). `esCiuda = (Faccion.Ciudadano)` (`:61-63`).

### 1.11 `SeguirAmo` (Movement=8)
`AI_NPC.bas:555-580`
```vb
If .Target = 0 And .TargetNPC = 0 Then
    UI = .MaestroUser
    If Abs(UserList(UI).Pos.X - .Pos.X) <= RANGO_VISION_X Then
        If Abs(UserList(UI).Pos.Y - .Pos.Y) <= RANGO_VISION_Y Then
            If UserList(UI).flags.Muerto = 0 And invisible = 0 And Oculto = 0 And Distancia(.Pos, UserList(UI).Pos) > 3 Then
                tHeading = FindDirection(NpcIndex, UserList(UI).Pos)
                Call MoveNPCChar(NpcIndex, tHeading)
```
La mascota sigue al amo sólo si está dentro de la caja 8×6 **y** a distancia Manhattan > 3. ⚠ RAREZA: no compara mapa; `Abs` de X/Y entre mapas distintos puede dar "en rango".

### 1.12 `AiNpcAtacaNpc` (Movement=9)
`AI_NPC.bas:582-678`
```vb
For Y = .Pos.Y - RANGO_VISION_Y To .Pos.Y + RANGO_VISION_Y
    For X = .Pos.X - RANGO_VISION_Y To .Pos.X + RANGO_VISION_Y
        If X >= MinXBorder And X <= MaxXBorder And Y >= MinYBorder And Y <= MaxYBorder Then
            NI = MapData(.Pos.map, X, Y).NpcIndex
            If NI > 0 Then
                If .TargetNPC = NI Then
                    bNoEsta = True
                    If .Numero = ELEMENTALFUEGO Then
                        Call NpcLanzaUnSpellSobreNpc(NpcIndex, NI)
                        If Npclist(NI).NPCtype = DRAGON Then
                            Npclist(NI).CanAttack = 1
                            Call NpcLanzaUnSpellSobreNpc(NI, NpcIndex)
                        End If
                    Else
                        If Distancia(.Pos, Npclist(NI).Pos) <= 1 Then Call SistemaCombate.NpcAtacaNpc(NpcIndex, NI)
                    End If
                    If .flags.Inmovilizado = 1 Then Exit Sub
                    If .TargetNPC = 0 Then Exit Sub
                    tHeading = FindDirection(NpcIndex, Npclist(MapData(.Pos.map, X, Y).NpcIndex).Pos)
                    Call MoveNPCChar(NpcIndex, tHeading)
                    Exit Sub
```
- Busca su `TargetNPC` en el cuadrado. Elemental de fuego (NPC 93, `ELEMENTALFUEGO` `:43`) sólo lanza hechizos; si el objetivo es DRAGON, el dragón contraataca con hechizo y se le pone `CanAttack=1`.
- El resto golpea si Manhattan ≤ 1 y luego se mueve hacia él.
- Si no lo encuentra: mascota → `FollowAmo`; si no, restaura Movement/Hostile (sin resetear `AttackedBy`).
- ⚠ RAREZA (`:639`): el bucle X usa `RANGO_VISION_Y` (6), no `RANGO_VISION_X` → cuadrado 13×13, no 17×13.
- Inmovilizado: recorre desde la posición hacia el heading `For Y = .Pos.Y To .Pos.Y + SignoNS*6 Step IIf(SignoNS=0,1,SignoNS)`; con SignoNS=0 sólo la fila actual; idem X (`:612-613`).
- Constantes elementales (`:43-45`): `ELEMENTALFUEGO=93`, `ELEMENTALTIERRA=94`, `ELEMENTALAGUA=92` (números de NPC en NPCs.dat, hardcodeados).

### 1.13 Lanzamiento de hechizo del NPC
`AI_NPC.bas:857-870`
```vb
Sub NpcLanzaUnSpell(ByVal NpcIndex As Integer, ByVal UserIndex As Integer)
    If UserList(UserIndex).flags.invisible = 1 Or UserList(UserIndex).flags.Oculto = 1 Then Exit Sub
    If TieneObjetos(651, 1, UserIndex) Then Exit Sub
    Dim k As Integer
    k = RandomNumber(1, Npclist(NpcIndex).flags.LanzaSpells)
    Call NpcLanzaSpellSobreUser(NpcIndex, UserIndex, Npclist(NpcIndex).Spells(k))
```
- Hechizo uniforme entre los `LanzaSpells` (Byte, de NPCs.dat `LanzaSpells`, `Sp1..SpN`, `MODULO_NPCs.bas:809-813`).
- ⚠ RAREZA: el objeto **651** (hardcodeado) en el inventario del usuario lo hace **inmune a hechizos de NPC** (`TieneObjetos`, `Trabajo.bas:240`).
- `NpcLanzaUnSpellSobreNpc` no tiene esos filtros.

### 1.14 Pathfinding como IA (Movement=10)
`AI_NPC.bas:742-757, 770-855`
```vb
UserNear = Not Int(Distance(npc.X, npc.Y, target.X, target.Y)) > 1
...
If PFINFO.PathLenght = 0 Then ReCalculatePath = True
ElseIf Not UserNear(NpcIndex) And PathLenght = CurPos - 1 Then ReCalculatePath = True
...
PathEnd = CurPos = PathLenght
```
- `UserNear`: `Int(dist euclídea) <= 1` (incluye diagonal, √2 → 1).
- Recalcula si no hay camino o si terminó (`CurPos-1 = PathLenght`) y el target no está cerca. Si después de recalcular `NoPath` → paso aleatorio `RandomNumber(1,4)`.
- `PathFindingAI` (`:817-855`): busca el primer usuario (barrido Y externo, X interno, de -10 a +10) con `X > MinXBorder And X < MaxXBorder` (**estricto**), vivo, visible, no oculto, perseguible → `SeekPath`.
- ⚠ RAREZA: `PathEnd` es `CurPos = PathLenght`, por lo que el último nodo (`Path(PathLenght)`) nunca se recorre con `FollowPath` (cuando `CurPos = PathLenght` se pone `PathLenght=0` y se recalcula).
- Coordenadas X/Y intercambiadas a propósito (`:805-806`, `:844-845`, comentario "ops!").
- ⚠ RAREZA: `PFINFO.TargetUser` puede quedar apuntando a un usuario desconectado; `UserNear` lo usa sin validar.

---

## 2. Pathfinding (`PathFinding.bas`)

Constantes (`PathFinding.bas:82-84`): `ROWS=100`, `COLUMS=100`, `MAXINT=1000` (distancia "infinito"). Cola de `Queue.bas:37` `MAXELEM=1000`.

### 2.1 Caminabilidad
`PathFinding.bas:100-107`
```vb
IsWalkable = MapData(map, row, Col).Blocked = 0 And MapData(map, row, Col).NpcIndex = 0
If MapData(map, row, Col).UserIndex <> 0 Then
     If MapData(map, row, Col).UserIndex <> Npclist(NpcIndex).PFINFO.TargetUser Then IsWalkable = False
End If
```
Tile caminable: no bloqueado, sin NPC, sin usuario salvo el objetivo. **No** considera agua/tierra ni triggers.
⚠ RAREZA: se llama `IsWalkable(map, V.Y, V.X ...)` con parámetros `(row, Col)` pero accede `MapData(map, row, Col)` = `MapData(map, X=row, Y=col)`; como `V.X` guarda la Y real (coordenadas invertidas en `SeekPath:318-319`), el resultado es consistente.

### 2.2 Búsqueda (`SeekPath`)
`PathFinding.bas:300-340`
```vb
Public Sub SeekPath(ByVal NpcIndex As Integer, Optional ByVal MaxSteps As Integer = 30)
cur_npc_pos.X = Npclist(NpcIndex).Pos.Y
cur_npc_pos.Y = Npclist(NpcIndex).Pos.X
tar_npc_pos.X = Npclist(NpcIndex).PFINFO.Target.X
tar_npc_pos.Y = Npclist(NpcIndex).PFINFO.Target.Y
Call InitializeTable(TmpArray, cur_npc_pos)
Call InitQueue
Call Push(cur_npc_pos)
Do While (Not IsEmpty)
    If steps > MaxSteps Then Exit Do
    V = Pop
    If V.X = tar_npc_pos.X And V.Y = tar_npc_pos.Y Then Exit Do
    Call ProcessAdjacents(NpcMap, TmpArray, V, NpcIndex, tar_npc_pos)
Loop
Call MakePath(NpcIndex)
```
- ⚠ RAREZA: `steps` nunca se incrementa → `MaxSteps` (30) no limita nada; la búsqueda termina cuando la cola se vacía o se llega al destino.
- `InitializeTable` (`:377-398`) sólo inicializa la ventana `±30` alrededor del origen (DistV=1000). Celdas fuera de la ventana conservan valores de búsquedas previas (⚠ RAREZA: tabla global `TmpArray` compartida).
- `ProcessAdjacents` (`:108-225`) **no es BFS estándar**: muta `V` al empujar (avanza greedy hacia el target: primero −X si target a la izquierda, +X si a la derecha, −Y si arriba, +Y si abajo, cada dirección una vez por llamada via `flag(0..3)`; cuando queda alineado en X o Y explora +Y (o −Y) y −X (o +X)) y repite mientras haya progreso (`Loop While Otra`). Costo de cada paso: `DistV(vecino) = DistV(actual) + 1` sólo si vecino tenía `MAXINT`.
- `BackProcessAdjacents` (`:226-297`) está definido y no se usa.

### 2.3 Reconstrucción del camino
`PathFinding.bas:342-375`
```vb
Pasos = TmpArray(Target.Y, Target.X).DistV
PathLenght = Pasos
If Pasos = MAXINT Then NoPath = True: PathLenght = 0: Exit Sub
ReDim Path(0 To Pasos)
miV = Target
For i = Pasos To 1 Step -1
    Path(i) = miV
    miV = TmpArray(miV.Y, miV.X).PrevV
Next i
CurPos = 1: NoPath = False
```
Si el destino está a distancia 0 (Pasos=0) se crea un camino vacío con `PathLenght=0` → se recalcula cada tick.

### 2.4 Bloqueo de movimiento del NPC
`MODULO_NPCs.bas:523-581` (`MoveNPCChar`)
```vb
If LegalPosNPC(.Pos.Map, nPos.X, nPos.Y, .flags.AguaValida = 1) Then
    If .flags.AguaValida = 0 And HayAgua(.Pos.Map, nPos.X, nPos.Y) Then Exit Sub
    If .flags.TierraInvalida = 1 And Not HayAgua(.Pos.Map, nPos.X, nPos.Y) Then Exit Sub
    ...
    UserIndex = MapData(.Pos.Map, nPos.X, nPos.Y).UserIndex
    If UserIndex > 0 Then   ' "swap": el usuario es empujado a la posición del NPC
        ... .Pos.X = Npclist(NpcIndex).Pos.X : .Pos.Y = Npclist(NpcIndex).Pos.Y
        Call WriteForceCharMove(UserIndex, InvertHeading(nHeading))
    End If
    ...
ElseIf .MaestroUser = 0 Then
    If .Movement = TipoAI.NpcPathfinding Then .PFINFO.PathLenght = 0
End If
```
- Si `LegalPosNPC` acepta un tile con usuario, el NPC **intercambia posición** con él (empuja al usuario, típicamente admins/muertos/invisibles según `LegalPosNPC` en otro módulo).
- Si el movimiento falla, un NPC con pathfinding fuerza recálculo.

---

## 3. Ciclo de vida de NPCs: carga, spawn, respawn, muerte (`MODULO_NPCs.bas`)

### 3.1 Carga desde `NPCs.dat` (`OpenNPC`)
`MODULO_NPCs.bas:714-861`. Fuente: `LeerNPCs` (clsIniReader sobre `NPCs.dat`), sección `[NPC<n>]`.

| Campo | Clave .dat | Línea | Transformación |
|---|---|---|---|
| `Movement` | `Movement` | 755 | `val` → `TipoAI` |
| `flags.AguaValida` | `AguaValida` | 758 | Byte |
| `flags.TierraInvalida` | `TierraInValida` | 759 | Byte |
| `flags.Faccion` | `Faccion` | 760 | Byte |
| `flags.AtacaDoble` | `AtacaDoble` | 761 | Byte |
| `NPCtype` | `NpcType` | 763 | enum |
| `Attackable`/`Comercia`/`Hostile` | idem | 769-771 | Byte/Integer/Byte |
| **`GiveEXP`** | `GiveEXP` | **774** | **`val(...) * 200`** → Long |
| `flags.ExpCount` | — | 776 | `= GiveEXP` (Long) |
| `Veneno` | `Veneno` | 778 | Byte |
| `flags.Domable` | `Domable` | 780 | Integer |
| **`GiveGLD`** | `GiveGLD` | **782** | **`val(...) * 40`** → Long |
| `PoderAtaque`/`PoderEvasion` | idem | 784-785 | Long |
| `InvReSpawn` | `InvReSpawn` | 787 | Byte |
| `Stats.MaxHP/MinHP` | `MaxHP`/`MinHP` | 790-791 | Long |
| `Stats.MaxHIT/MinHIT/def/defM` | `MaxHIT`,`MinHIT`,`DEF`,`DEFm` | 792-795 | Integer |
| `Stats.Alineacion` | `Alineacion` | 796 | Integer |
| Inventario | `NROITEMS`, `Obj<i>`=`ObjIndex-Amount` | 799-807 | `ReadField(...,45)` (`45`='-') |
| **`ProbTirar`** | — | **803** | **hardcodeado `= 9`** |
| Hechizos | `LanzaSpells`, `Sp<i>` | 809-813 | |
| Entrenador | `NroCriaturas`, `CI<i>`, `CN<i>` | 815-822 | sólo si `NPCtype=Entrenador` |
| `flags.Respawn` | `ReSpawn` | 827-831 | si `Respawn=False` (param) se fuerza `1` (no respawnea) |
| `BackUp`, `RespawnOrigPos` (`OrigPos`), `AfectaParalisis` | | 833-835 | |
| Expresiones | `NROEXP`, `Exp<i>` | 843-847 | |
| `TipoItems` | `TipoItems` | 851 | |

```vb
.GiveEXP = val(Leer.GetValue("NPC" & NpcNumber, "GiveEXP")) * 200
.flags.ExpCount = .GiveEXP
.GiveGLD = val(Leer.GetValue("NPC" & NpcNumber, "GiveGLD")) * 40
```
- `val()*200` es Double → Long con banker's rounding. Overflow (error 6) si `GiveEXP > 10737418` (×200 > 2^31-1); `GiveGLD > 53687091`.
- ⚠ RAREZA: `SkillDomar` nunca se carga en `OpenNPC` (queda 0 tras reset) — el umbral real de doma está en otro módulo.
- ⚠ RAREZA: `NroSpells` no se setea (se usa `flags.LanzaSpells`), por lo que `ResetNpcMainInfo` (`:291`) nunca limpia `Spells()`.
- Si la sección no existe → devuelve 0 (`:738-741`). Si no hay índice libre → `MAXNPCS+1` (`NextOpenNPC`, `:583-599`); `MAXNPCS=10000` (`Declares.bas:285`).

### 3.2 Posición de spawn (`CrearNPC`)
`MODULO_NPCs.bas:349-456`
- Si `OrigPos` está dentro del mapa → aparece **exactamente** ahí (sin chequear legalidad).
- Si no: hasta `MAXSPAWNATTEMPS = 60` (`Declares.bas:46`) intentos:
```vb
Pos.X = RandomNumber(MinXBorder, MaxXBorder)
Pos.Y = RandomNumber(MinYBorder, MaxYBorder)
Call ClosestLegalPos(Pos, newpos, PuedeAgua, PuedeTierra)
...
If LegalPosNPC(newpos.Map, newpos.X, newpos.Y, PuedeAgua) And _
   Not HayPCarea(newpos) And TestSpawnTrigger(newpos, PuedeAgua) Then
```
  - Válido si: posición legal, **ningún usuario en el área** (`HayPCarea`) y trigger ∉ {1,2,3} (`TestSpawnTrigger`, `:338-347`).
  - Tras 60 intentos (`Iteraciones > 60`, o sea 61 intentos): usa la última `altpos` legal (ignorando "PC en área" y trigger); si no hubo, `ClosestLegalPos((50,50))`; si tampoco, se borra el NPC y se loguea.

### 3.3 `SpawnNpc` (invocaciones, mascotas, respawn sin posición fija)
`MODULO_NPCs.bas:612-683`: `OpenNPC(NpcIndex, Respawn)`; posición = `ClosestLegalPos` respetando agua/tierra; si falla, sin restricción de tierra; si falla, se borra y retorna 0. Con `FX`, sonido `SND_WARP` y FX `FXWARP`. **No** chequea usuarios en área ni triggers.

### 3.4 Respawn
`MODULO_NPCs.bas:685-689`
```vb
Sub ReSpawnNpc(MiNPC As npc)
If (MiNPC.flags.Respawn = 0) Then Call CrearNPC(MiNPC.Numero, MiNPC.Pos.Map, MiNPC.Orig)
End Sub
```
- **Instantáneo** (sin temporizador): al morir el NPC se crea uno nuevo en el mismo tick.
- `Respawn=0` en .dat → respawnea; `1` → no. Respawnea en `Orig` (si `Orig` dentro del mapa, en esa posición exacta; si no, posición aleatoria del mapa — ver 3.2). `Orig` sólo se setea en `CrearNPC` cuando `OrigPos` es válida; los NPCs creados con posición aleatoria tienen `Orig=(0,0,0)` → respawn aleatorio.
- `RespawnOrigPos` (`OrigPos` en .dat) se carga pero no se usa aquí.

### 3.5 Muerte del NPC (`MuereNpc`)
`MODULO_NPCs.bas:65-174`
Orden exacto:
1. Pretorianos (`:78-104`): si es el rey (`esPretoriano=4`) en `MAPA_PRETORIANO`, a todos los pretorianos del rectángulo `8..90 × 8..90` les setea `Invent.ArmourEqpSlot = IIf(rey.X > 50, 1, 5)` y llama `CrearClanPretoriano(rey.X)`. Otros pretorianos: `ArmourEqpSlot=0`, `pretorianosVivos -= 1`.
2. `QuitarNPC` (`:107`).
3. Si lo mató un usuario (`UserIndex>0`): sonido `Snd3`, limpia target, mascotas que tenían ese target → `FollowAmo`.
4. **Experiencia** (`:129-139`):
```vb
If MiNPC.flags.ExpCount > 0 Then
    If UserList(UserIndex).PartyIndex > 0 Then
        Call mdParty.ObtenerExito(UserIndex, MiNPC.flags.ExpCount, MiNPC.Pos.Map, MiNPC.Pos.X, MiNPC.Pos.Y)
    Else
        UserList(UserIndex).Stats.Exp = UserList(UserIndex).Stats.Exp + MiNPC.flags.ExpCount
        If UserList(UserIndex).Stats.Exp > MAXEXP Then _
            UserList(UserIndex).Stats.Exp = MAXEXP
        Call WriteConsoleMsg(2, UserIndex, "Has ganado " & MiNPC.flags.ExpCount & " puntos de experiencia.", ...)
    End If
    MiNPC.flags.ExpCount = 0
End If
```
   - Se otorga el **remanente** `flags.ExpCount` (la exp por daño se descuenta en el sistema de combate, fuera de alcance). `Stats.Exp` es Double; tope `MAXEXP = 199999999` (`Declares.bas:272`).
5. `NPCsMuertos += 1` si `< 32000` (Integer) (`:143-144`).
6. Refresca tag si cambió el estado renegado (`:146-154`); `CheckUserLevel` (`Modulo_UsUaRiOs.bas:326`).
7. Si **no es mascota** (`MaestroUser = 0`): `NPCTirarOro`, `NPC_TIRAR_ITEMS`, `ReSpawnNpc` (`:159-166`). Las mascotas no sueltan nada ni respawnean.
- ⚠ RAREZA: el oro se tira/entrega aunque `UserIndex = 0` (muerte no causada por usuario); con `GiveGLD > 100001` accede a `UserList(0)`.

### 3.6 Oro al morir (`NPCTirarOro`)
`MODULO_NPCs.bas:691-712`
```vb
If MiNPC.GiveGLD > 0 And MiNPC.GiveGLD < 100001 Then
    MiAux = MiNPC.GiveGLD
    Do While MiAux > MAX_INVENTORY_OBJS
        MiObj.amount = MAX_INVENTORY_OBJS
        MiObj.ObjIndex = iORO
        Call TirarItemAlPiso(MiNPC.Pos, MiObj)
        MiAux = MiAux - MAX_INVENTORY_OBJS
    Loop
    If MiAux > 0 Then  ' resto
        MiObj.amount = MiAux : MiObj.ObjIndex = iORO
        Call TirarItemAlPiso(MiNPC.Pos, MiObj)
    End If
ElseIf MiNPC.GiveGLD > 100001 Then
    UserList(UserIndex).Stats.GLD = UserList(UserIndex).Stats.GLD + MiNPC.GiveGLD
End If
```
- `GiveGLD = val(.dat GiveGLD) * 40` (3.1). Oro **fijo** (sin aleatoriedad, sin bonus).
- `1 ≤ GiveGLD ≤ 100000`: se tira al piso en pilas de `MAX_INVENTORY_OBJS = 10000` (`Declares.bas:493`) + resto. `iORO = 12` (`Declares.bas:390`).
- `GiveGLD > 100001`: se suma directo a la billetera del asesino, **sin tope `MAXORO`**.
- ⚠ RAREZA: `GiveGLD = 100001` exacto no da nada (hueco entre `< 100001` y `> 100001`). Con el multiplicador ×40 nunca ocurre (100001 no es múltiplo de 40), pero sí podría si el valor del .dat es fraccionario.
- `TirarItemAlPiso` (`Modulo_InventANDobj.bas:43-59`) busca tile libre con `Tilelibre(Pos, NuevaPos, Obj, NotPirata=True, True)`; si no encuentra, el objeto se pierde.

### 3.7 Drop de items del NPC (`NPC_TIRAR_ITEMS`)
`Modulo_InventANDobj.bas:62-80`
```vb
For i = 1 To MAX_INVENTORY_SLOTS
    If npc.Invent.Object(i).ObjIndex > 0 Then
        If RandomNumber(1, 100) <= npc.Invent.Object(i).ProbTirar Then
            MiObj.Amount = npc.Invent.Object(i).Amount
            MiObj.ObjIndex = npc.Invent.Object(i).ObjIndex
            Call TirarItemAlPiso(npc.Pos, MiObj)
```
- Cada slot (1..25, `MAX_INVENTORY_SLOTS=25` `Declares.bas:497`) se tira independientemente con probabilidad `ProbTirar/100` = **9%** (hardcodeado en `MODULO_NPCs.bas:803`), con la cantidad completa del slot.
- ⚠ RAREZA: los NPC comerciantes también tienen inventario (el mismo `Invent`) → si mueren sueltan items con 9% por slot. `CargarInvent` (reposición) no setea `ProbTirar` (queda el valor previo; tras `ResetNpcInv` no se resetea `ProbTirar` tampoco).

### 3.8 Reposición del inventario de comerciantes
`Modulo_InventANDobj.bas:155-224` (`QuitarNpcInvItem`, `CargarInvent`, `EncontrarCant`)
- Item **no crucial** (`ObjData.Crucial = 0`): resta cantidad; si el slot llega a ≤0 se vacía; si el NPC queda sin items y `InvReSpawn <> 1` → recarga **todo** el inventario de `NPCs.dat`.
- Item **crucial**: si el slot se agota y no queda otro slot con ese objeto, se repone inmediatamente con la cantidad original de `NPCs.dat` (`EncontrarCant` lee `Obj<i>` con `GetVar`, i=1..25).
- ⚠ RAREZA: `EncontrarCant` lee del disco con `GetVar` en cada venta (no del cache `LeerNPCs`).

### 3.9 Veneno de NPC
`MODULO_NPCs.bas:601-610`
```vb
N = RandomNumber(1, 100)
If N < 30 Then UserList(UserIndex).flags.Envenenado = 1
```
Probabilidad 29% (`< 30`), hardcodeado. Se llama desde combate si `npc.Veneno`.

### 3.10 Mascotas: contadores
- `MAXMASCOTAS = 3` (`Declares.bas:375`) por usuario; `MAXMASCOTASENTRENADOR = 7` (`Declares.bas:169`) criaturas por entrenador.
- `QuitarMascota` (`MODULO_NPCs.bas:47-59`): libera el primer slot con ese NpcIndex y `NroMascotas -= 1`.
- `QuitarMascotaNpc` (`:61-63`): `Npclist(Maestro).Mascotas -= 1`.
- `FollowAmo` (`:879-887`): `Follow=True`, `Movement=SigueAmo (8)`, `Hostile=0`, `Target=TargetNPC=0`.
- `DoFollow` (`:863-877`): alterna; al activar `AttackedBy = NameIndex(nombre)`, `Movement=NPCDEFENSA(4)`, `Hostile=0`.
- `Contadores.TiempoExistencia` (Long) se resetea en `ResetNpcCounters` (`:207-212`); la duración de invocaciones se maneja fuera de este alcance (timers / `modHechizos`).

---

## 4. Pretorianos (`praetorians.bas`)

Despacho por tick: `frmMain.frm:792-804` (`esPretoriano` 1=clérigo, 2=mago, 3=cazador, 4=rey, 5=guerrero). Los pretorianos **no** usan `NPCAI`.

### 4.1 Constantes
`praetorians.bas:30-57`
```vb
Public Const PRCLER_NPC As Integer = 900
Public Const PRGUER_NPC As Integer = 901
Public Const PRMAGO_NPC As Integer = 902
Public Const PRCAZA_NPC As Integer = 903
Public Const PRKING_NPC As Integer = 904
Private Const SONIDO_Dragon_VIVO As Integer = 30
Public Const ALCOBA1_X As Integer = 35
Public Const ALCOBA1_Y As Integer = 25
Public Const ALCOBA2_X As Integer = 67
Public Const ALCOBA2_Y As Integer = 25
```
`MAPA_PRETORIANO` = `Server.ini [INIT] MapaPretoriano` (`FileIO.bas:1579`).

### 4.2 Respawn del clan (`CrearClanPretoriano`)
`praetorians.bas:96-189`
- Al morir el rey se crea el clan en la **otra** alcoba: `If X < 50 Then alcoba2 (67,25) Else alcoba1 (35,25)` (`:120-126`).
- `pretorianosVivos = 7` (`:127`). Si hay un NPC en el centro se lo "telefragea" a `ClosestLegalPos` o se borra.
- Formación relativa al centro (`wp`), cada uno con `ClosestLegalPos(wp, nPos, False, True)`:
  rey (0,0); clérigo (+3,0); clérigo (−3,0); guerrero (−3,+3); guerrero (0,+3); guerrero (+3,+3); cazador (+2,−3); mago (−2,−3). Total 7 + rey.
- En `MuereNpc` (`MODULO_NPCs.bas:86-97`) antes de crear el clan, los pretorianos vivos del rango 8..90 reciben `Invent.ArmourEqpSlot = IIf(rey.X > 50, 1, 5)` (usado como "estado de migración de alcoba", ver 4.8).

### 4.3 Barrido de objetivos (común)
Caja `X ±8`, `Y ±7` alrededor del NPC. Cazador/mago/clérigo recorren con sentido aleatorio:
```vb
azar = Sgn(RandomNumber(-1, 1)) : If azar = 0 Then azar = 1
azar2 = Sgn(RandomNumber(-1, 1)) : If azar2 = 0 Then azar2 = 1
For X = NPCPosX + (azar * 8) To NPCPosX + (azar * -8) Step -azar
    For Y = NPCPosY + (azar2 * 7) To NPCPosY + (azar2 * -7) Step -azar2
```
(`praetorians.bas:227-241`). P(azar=+1) = 2/3, P(−1)=1/3.
⚠ RAREZA: no se verifican límites del mapa al indexar `MapData` (posible out-of-range cerca de bordes; el `On Error` lo captura y aborta la IA del tick).

### 4.4 Cazador (`PRCAZA_AI`, `:191-353`)
- Requiere `CanAttack = 1`. Filtro: `(invisible = 0 Or Oculto = 0)` ⚠ RAREZA (`Or` en vez de `And`: ataca invisibles no ocultos u ocultos no invisibles), vivo, no `AdminInvisible`, `AdminPerseguible`.
- Prioridad: clase Mago/Clérigo/Druida/Bardo (`EsMagoOClerigo`, `:1029-1036`) → elige y corta el bucle; si no, el más cercano por `Sqr(dx²+dy²)`.
- Lanza `Spells(1)` con `NpcLanzaSpellSobreUser`.
- Movimiento: si `ArmourEqpSlot<>0` → `CambiarAlcoba`; si `Pos.Y > 39` (`EstoyMuyLejos`, `:1790-1810`) → `VolverAlCentro`; con objetivo camina al punto medio `ALCOBA + (BT - ALCOBA) \ 2` (división entera); sin objetivo busca usuarios en `centro ±16 × ±14` fuera de su caja de visión.

### 4.5 Mago (`PRMAGO_AI`, `:355-558`)
- `Stats.MinHP < 750` (hardcodeado) → modo "rompe vara" (`quehacer=3`). Contador en `Invent.BarcoSlot` (reutilizado), inicial 6 (`:403-405`). Cada tick con `CanAttack=1`: `bs = BarcoSlot - 1`, `MagoDestruyeWand`; si `bs = 0` el mago muere (`MuereNpc(npcind, 0)`) tras la explosión.
- Invisible/oculto en rango: `RandomNumber(1,100) <= 35` → remueve invisibilidad (35%).
- Prioridad de objetivo: paralizados; si no, el primero.
- Lanza `Spells(1)` (apocalipsis) con `NpcLanzaSpellSobreUser2`.
- Explosión de la vara (`MagoDestruyeWand`, `:1302-1394`), a todos los usuarios y mascotas del rectángulo `8..95 × 8..95`:
```vb
dist = Sqr((UserList(PJInd).Pos.X - NPCPosX) ^ 2 + (UserList(PJInd).Pos.Y - NPCPosY) ^ 2)
danio = 880 / (dist ^ (3 / 7))
danioI = Abs(Int(danio))
If UserList(PJInd).flags.Privilegios And PlayerType.User Then UserList(PJInd).Stats.MinHP = UserList(PJInd).Stats.MinHP - danioI
```
  `danio`, `dist` Double; `danioI` Integer (overflow si dist→0 ⇒ división por 0 → error, capturado). Ej.: dist=1 ⇒ 880; dist=10 ⇒ `Int(880/10^0.4286)=Int(327.8)=327`.

### 4.6 Rey (`PRREY_AI`, `:560-717`)
- Mientras haya otro pretoriano en `±8 × ±7`, el rey **se cura al máximo** (`MinHP = MaxHP`, `:626`) y no ataca PJs.
- Con aliados: aliado paralizado → `RandomNumber(1,100) < 21` (20%) remueve parálisis; aliado envenenado → cura veneno; aliado herido → `NPCCuraLevesNPC` (+5 HP, `:1073-1076`).
- Sin aliados: elige el PJ más cercano (`dist` Integer = `Sqr(...)` con banker's rounding) no ciego. Si `EsAlcanzable` → `GreedyWalkTo`, si no → estupidez + ceguera (duración `IntervaloInvisible`, `:1164,1192`). Golpea adyacentes N/E/S/W y **resetea `CanAttack = 1`** (`:695`, "special speed ability", ataca a los 4 lados en el mismo tick).
- Sin objetivos y herido: se cura leves (+5).

### 4.7 Guerrero / Clérigo
- Guerrero (`:719-805`): objetivo más cercano (euclídeo) entre los `EsAlcanzable`; si `BestTarget=0` o `EstoyMuyLejos` → centro; golpe físico a adyacentes.
- Clérigo (`:807-1027`): prioridades `quehacer`: 3 = mascota no paralizada (paraliza mascota), 1 = paralizar PJ no paralizado visible, 2 = PJ paralizado o invisible (tormenta avanzada, `Spells(5)`), 4 = curar aliado herido (`NPCcuraNPC` +30 HP, `:1140-1143`). Remueve parálisis de aliados. Parálisis a NPC: `Contadores.Paralisis = IntervaloParalizado * 2` (`:1119`).
- `EsAlcanzable` (`:1847-1890`): alcoba izquierda `18 < PJ.X < 49`, `NPC.X <= 51`; derecha `52 < PJ.X < 81`, `NPC.X > 51`; ambas `14 < PJ.Y < 40`; ambos en `MAPA_PRETORIANO`.
- `EstoyLejos` (`:1817-1840`): izquierda `27 < X < 43`, derecha `59 < X < 75`, y `19 < Y < 31`.

### 4.8 Movimiento greedy y migración de alcoba
- `GreedyWalkTo` (`:1396-1656`): prioriza el eje con mayor diferencia; si ambos posibles elige con `RandomNumber(0,10)` par/impar (P(par)=6/11). Atascado: 5% (`RandomNumber(1,100) > 95`) grita "Maldito bastardo..." y pierde el turno (`CanAttack=0`).
- `CambiarAlcoba` (`:2040-2070`): máquina de estados en `Invent.ArmourEqpSlot` con waypoints: 2→(48,70), 6→(52,71), 1→(73,56), 7→(73,48), 5→(31,56), 3→(31,48); 4 u 8 → 0 (terminó). Desde el rey a la izquierda (X≤50) arranca en 5: 5→6→7→8; a la derecha arranca en 1: 1→2→3→4.
- `NpcLanzaSpellSobreUser2` (`:1237-1300`): requiere `CanAttack=1` y lo consume. `SubeHP=1` cura `RandomNumber(MinHP,MaxHP)` con tope; `SubeHP=2` daña `RandomNumber(MinHP,MaxHP)` sólo a `PlayerType.User`, sin modificadores de defensa mágica. Parálisis: `Counters.Paralisis = IntervaloParalizado`.

---

## 5. Comercio con NPC (`Comercio.bas`)

### 5.1 Constantes
`Comercio.bas:31`: `Public Const REDUCTOR_PRECIOVENTA As Byte = 3` (hardcodeado). `MAX_INVENTORY_OBJS = 10000`, `MAX_INVENTORY_SLOTS = 25`, `MAXORO = 90000000` (`Declares.bas:271`).

### 5.2 Factor de descuento por skill Comerciar
`Comercio.bas:238-244`
```vb
Private Function Descuento(ByVal UserIndex As Integer) As Single
    Descuento = 1 + UserList(UserIndex).Stats.UserSkills(eSkill.Comerciar) / 100
End Function
```
- `UserSkills` es Byte (0..100). `skill/100` es Double; el resultado se **guarda en Single** (f32). Rust: `(1.0f64 + skill as f64 / 100.0) as f32`.
- Rango: 1.00 (skill 0) a 2.00 (skill 100) ⇒ con skill 100 el precio de compra es la **mitad**.
- **No** interviene el Carisma ni la facción en este servidor.

### 5.3 Precio de compra al NPC
`Comercio.bas:75`
```vb
Precio = CLng((ObjData(Npclist(NpcIndex).Invent.Object(Slot).ObjIndex).Valor / Descuento(UserIndex) * Cantidad) + 0.5)
```
- `Valor` Long (de `Obj.dat`), `Descuento` Single → `Long / Single` = **Double**; `* Cantidad` (Integer) Double; `+ 0.5`; `CLng` con banker's rounding.
- Rust: `let d = descuento_f32 as f64; let x = valor as f64 / d * cantidad as f64 + 0.5; precio = round_half_even(x) as i32` (⚠ el `+0.5` seguido de banker's: si `valor/d*cant` es entero exacto `n`, `n+0.5` redondea a par → `n` o `n+1`).
- Validaciones previas (`:50-67`): `Cantidad < 1 Or Slot < 1` → salir; `Slot > 25` → salir; **`Cantidad > 10000` → BAN automático** ("anti-cheats", `:55-62`); slot del NPC vacío → salir; `Cantidad` se recorta al stock.
- ⚠ RAREZA (`:67`): el recorte usa `Npclist(UserList(UserIndex).flags.TargetNPC)` en vez de `NpcIndex`.
- Requiere `GLD >= Precio` (`:77`). Si `MeterItemEnInventario` falla, no cobra. Luego `GLD -= Precio`, `QuitarNpcInvItem` (ver 3.8).
- Llaves (`otLlaves`): al comprarlas se **reescribe `NPCs.dat`** con `obj<Slot>=<ObjIndex>-0` (venta única de casas, `:106-109`).
- Log si `ObjData.Log = 1` o si `amount = 1000` exacto y `NoLog <> 1`.

### 5.4 Precio mostrado en la ventana
`Comercio.bas:259-268`: `val As Single = Valor / Descuento(UserIndex)` (sin cantidad, sin `+0.5`, guardado en Single) → enviado al cliente.

### 5.5 Precio de venta al NPC
`Comercio.bas:158` y `:281-287`
```vb
Precio = Fix(SalePrice(ObjData(Objeto.ObjIndex).Valor) * Cantidad)
...
Public Function SalePrice(ByVal Valor As Long) As Single
    SalePrice = Valor / REDUCTOR_PRECIOVENTA
End Function
```
- `Valor / 3` → Double → **Single** (f32). `Single * Integer` = **Single**. `Fix` trunca. Rust: `let sp = (valor as f64 / 3.0) as f32; precio = (sp * cantidad as f32).trunc() as i32`.
- ⚠ El skill de comercio **no** afecta el precio de venta (sólo divide por 3).
- Precisión f32: para `Valor*Cantidad` > 2^24 (~16.7M) el resultado pierde precisión (no es un overflow, pero difiere de cálculo en f64).
- `GLD += Precio`, tope `MAXORO` (`:161-162`).
- Restricciones (`:117-153`, cadena `ElseIf` — se evalúa la **primera** que aplique):
  1. `ObjIndex = 0` → salir.
  2. `Newbie = 1` → "no comercio objetos para newbies".
  3. `(TipoItems <> OBJType And TipoItems <> otCualquiera) Or ObjIndex = iORO` → no interesado.
  4. `Real = 1` y nombre del NPC `<> "SR"` → no se vende armadura faccionaria.
  5. `Caos = 1` y nombre `<> "SC"` → idem.
  6. `amount < 0 Or Cantidad = 0` → salir.
  7. Slot fuera de rango → salir.
  8. Consejero → no puede vender.
- ⚠ RAREZA: por ser `ElseIf`, un ítem `Real=1` vendido al NPC "SR" (o `Caos=1` a "SC") **saltea** los chequeos 6-8 (consejeros pueden venderlo; cantidad 0 no corta).
- ⚠ RAREZA: el recorte `If Cantidad > amount` (`:113`) ocurre **antes** de validar el slot (`:145`); un slot inválido daría error de índice antes.
- El ítem vendido se agrega al inventario del NPC (`SlotEnNPCInv`, `:207-236`: primero slot con mismo objeto y `amount+cant <= 10000`, si no primer slot vacío), tope 10000. Si no hay slot, el objeto **desaparece** (pero el oro se paga igual).
- Al final de toda compra o venta concretada: `SubirSkill(UserIndex, eSkill.Comerciar)` (`:194`). Las salidas tempranas (sin dinero, inventario lleno, restricciones) no suben skill.

---

## 6. Comercio entre usuarios (`mdlCOmercioConUsuario.bas`)

Constantes: `MAX_ORO_LOGUEABLE As Long = 50000`, `MAX_OBJ_LOGUEABLE As Long = 1000` (`:25-26`); `FLAGORO = MAX_INVENTORY_SLOTS + 1 = 26` (`Declares.bas:501`).
`tCOmercioUsuario.cant` es **Long** (`:36`).

### 6.1 Inicio
`:43-74`: el comercio se abre sólo si ambos se apuntan mutuamente (`A.DestUsu = B And B.DestUsu = A`); si no, se envía invitación a `Destino` y se le setea `TargetUser = Origen`.

### 6.2 Oferta (validación en Protocol)
`Protocol.bas:3462-3497`: `amount` Long; `(Slot ∉ 1..25 And Slot <> 26) Or amount <= 0` → ignorar; oro: `amount <= GLD`; ítem: `amount <= Invent.Object(Slot).amount`.

### 6.3 Aceptación y transferencia
`mdlCOmercioConUsuario.bas:116-288`
1. Validaciones (`:123-151`): `DestUsu` en `1..MaxUsers`, ambos logueados, apuntado mutuo, nombres coinciden con `DestNick`.
2. `Acepto = True`; si el otro no aceptó, esperar.
3. Re-chequeo de cantidades (oro `cant <= GLD`; ítem `cant <= amount` del slot ofrecido). Si falla → se cancela para ambos.
4. Transferencia del **otro → este** (`:218-246`), luego **este → otro** (`:249-278`):
```vb
UserList(OtroUserIndex).Stats.GLD = UserList(OtroUserIndex).Stats.GLD - UserList(OtroUserIndex).ComUsu.cant
UserList(UserIndex).Stats.GLD = UserList(UserIndex).Stats.GLD + UserList(OtroUserIndex).ComUsu.cant
...
If MeterItemEnInventario(UserIndex, Obj2) = False Then
    Call TirarItemAlPiso(UserList(UserIndex).Pos, Obj2)
End If
Call QuitarObjetos(Obj2.ObjIndex, Obj2.amount, OtroUserIndex)
```
- ⚠ RAREZA: el oro recibido **no** se topa con `MAXORO` (puede superar 90M; overflow de Long a 2^31).
- ⚠ RAREZA: `Obj.amount` es **Integer** y `cant` Long: `Obj1.amount = cant` (`:179,194`) da overflow (error 6) si `cant > 32767`; con el límite de inventario 10000 no debería ocurrir.
- ⚠ RAREZA: se quita con `QuitarObjetos(ObjIndex, amount, user)`, que remueve ese **tipo** de objeto de cualquier slot, no necesariamente del slot ofrecido (puede tocar uno equipado).
- Si el receptor no tiene lugar, el objeto cae al piso en su posición.
- ⚠ RAREZA (`:156-159`): condición invertida, llama `FinComerciarUsu(OtroUserIndex)` sólo cuando el índice es **inválido**.
- ⚠ RAREZA: el log del lado "este → otro" (`:274`) invierte los nombres.
- Log de oro si `cant > 50000`; de ítem si `Log=1` o `amount > 1000` y `NoLog<>1`.

---

## 7. Banco (`modBanco.bas` + `Protocol.bas`)

### 7.1 Oro
- Retiro (`Protocol.bas:6187-6203`): NPC objetivo `Banquero`, `Distancia <= 10`, vivo; `If amount > 0 And amount <= .Stats.Banco Then Banco -= amount: GLD += amount`. `amount` Long. ⚠ RAREZA: sin tope `MAXORO` en GLD al retirar.
- Depósito (`Protocol.bas:6301-6317`): mismas condiciones; `amount > 0 And amount <= GLD` → `Banco += amount: GLD -= amount`. Sin tope en `Banco` (Long, overflow teórico > 2^31-1).
- Sin comisión ni interés.

### 7.2 Ítems
- Slots de bóveda: `MAX_BANCOINVENTORY_SLOTS = 40` (`Declares.bas:912`); máximo por slot `MAX_INVENTORY_OBJS = 10000`.
- Retiro (`modBanco.bas:83-161`): `Cantidad < 1` → salir; recorte al disponible; slot destino = primer slot del inventario con el mismo objeto y `amount + Cantidad <= 10000`, si no el primer slot vacío (`NroItems += 1`); si no hay → "No podés tener mas objetos.".
- Depósito (`modBanco.bas:188-255`): simétrico sobre la bóveda (40 slots), `QuitarUserInvItem` del inventario. Mensajes "No tienes mas espacio en el banco!!" / "El banco no puede cargar tantos objetos.".
- No hay restricción por tipo de ítem (se pueden depositar ítems newbie, faccionarios, equipados — `QuitarUserInvItem` gestiona el desequipe).

---

## 8. Inventario, uso de ítems, equipamiento y caída al morir (`InvUsuario.bas`, `Modulo_InventANDobj.bas`)

Tipos: `UserObj.amount` **Integer** (i16), `Obj.amount` Integer, `Stats.GLD` Long, `UserAtributos()` **Byte**, `MinHP/MaxHP/MinMAN/MaxMAN/MinHam/MinAGU` Integer, `ELV` Byte. `LimiteNewbie = 12` (`Declares.bas:144`): `EsNewbie = ELV <= 12` (`GameLogic.bas:39-41`).

### 8.1 Meter ítem en inventario (stacking)
`InvUsuario.bas:385-435`
```vb
Slot = 1
Do Until Invent.Object(Slot).ObjIndex = MiObj.ObjIndex And _
         Invent.Object(Slot).amount + MiObj.amount <= MAX_INVENTORY_OBJS
   Slot = Slot + 1
   If Slot > MAX_INVENTORY_SLOTS Then Exit Do
Loop
If Slot > MAX_INVENTORY_SLOTS Then
   ' primer slot vacío; si no hay -> False
   UserList(UserIndex).Invent.NroItems = UserList(UserIndex).Invent.NroItems + 1
End If
If Invent.Object(Slot).amount + MiObj.amount <= MAX_INVENTORY_OBJS Then
   ...ObjIndex = MiObj.ObjIndex : amount = amount + MiObj.amount
Else
   Invent.Object(Slot).amount = MAX_INVENTORY_OBJS
End If
MeterItemEnInventario = True
```
- Primer slot con el mismo objeto donde entre **toda** la cantidad; si no, primer slot vacío. No parte pilas. Máximo por slot 10000.
- ⚠ RAREZA: si `MiObj.amount > 10000` en un slot vacío, se recorta a 10000 y el excedente **se pierde** devolviendo `True`. `Slot` es Byte.

### 8.2 Quitar ítem (`QuitarUserInvItem`)
`InvUsuario.bas:256-279`: si `amount <= Cantidad` y está equipado → `Desequipar`; si montando y es la montura → `DoEquita` (desmonta). `amount -= Cantidad`; si `<= 0` libera slot y `NroItems -= 1`.

### 8.3 Agarrar del piso (`GetObj`)
`InvUsuario.bas:438-489`
- Requiere `ObjData.Agarrable <> 1` (⚠ el campo significa "NO agarrable" cuando vale 1).
- **Oro (ObjIndex hardcodeado 12)** → `GLD += amount` **sin tope MAXORO** (⚠ RAREZA) y se borra del piso.
- Otros: `MeterItemEnInventario`; se borra la pila completa del piso (`EraseObj(amount)`). Log si `Log=1` o `amount > 9000` (`MAX_INVENTORY_OBJS - 1000`).

### 8.4 Tirar ítem (`DropObj`)
`InvUsuario.bas:311-355`: recorta `num` a lo que tiene; sólo si el tile está vacío o tiene el mismo objeto; `num = min(num, 10000 - piso.amount)`. `MakeObj` (`:370-383`) suma al apilado del piso. Log GM; log si `Log=1` o `amount > 5000`.

### 8.5 Tirar oro (`TirarOro`)
`InvUsuario.bas:164-254`
```vb
If (Cantidad > 0) And (Cantidad <= UserList(UserIndex).Stats.GLD) Then
    If Cantidad > 50000 Then ... LogDesarrollo(... "Cercanos: " ...)   ' usuarios en ±10 tiles
    TeniaOro = GLD
    If Cantidad > 500000 Then
        Extra = Cantidad - 500000
        Cantidad = 500000
    End If
    Do While (Cantidad > 0)
        If Cantidad > MAX_INVENTORY_OBJS And GLD > MAX_INVENTORY_OBJS Then
            MiObj.amount = MAX_INVENTORY_OBJS
        Else
            MiObj.amount = Cantidad
        End If
        Cantidad = Cantidad - MiObj.amount
        ... AuxPos = TirarItemAlPiso(Pos, MiObj, NotPirata)
        If AuxPos.X <> 0 And AuxPos.Y <> 0 Then GLD = GLD - MiObj.amount
        loops = loops + 1 : If loops > 100 Then Exit Sub
    Loop
    If TeniaOro = GLD Then Extra = 0
    If Extra > 0 Then GLD = GLD - Extra
```
- Máximo físico tirado: 500000 en hasta 50 pilas de 10000; el **excedente (`Extra`) se destruye** (se descuenta sin aparecer en el piso) salvo que no se haya podido tirar nada.
- Si no hay tile libre para una pila, esa pila no se descuenta (oro conservado).
- Mercenario con barco `BarcoObjIndex = 476` (hardcodeado): `NotPirata=False` (puede tirar en agua).
- ⚠ RAREZA: `MiObj.amount = Cantidad` (Long→Integer) es seguro sólo porque `Cantidad <= 10000` en esa rama.

### 8.6 Caída de ítems al morir
Llamador: `Modulo_UsUaRiOs.bas:1196-1202`
```vb
If TriggerZonaPelea(UserIndex, UserIndex) <> eTrigger6.TRIGGER6_PERMITE Then
    If Not EsNewbie(UserIndex) Or criminal(UserIndex) Then
        Call TirarTodo(UserIndex)
    Else
        Call TirarTodosLosItemsNoNewbies(UserIndex)
    End If
End If
```
`TirarTodo` (`InvUsuario.bas:1422-1436`):
```vb
If MapData(map, X, Y).Trigger = 6 Then Exit Sub
If MapInfo(map).Seguro = 1 Then Exit Sub
Call TirarTodosLosItems(UserIndex)
If UserList(UserIndex).Stats.GLD < 100001 Then Call TirarOro(UserList(UserIndex).Stats.GLD, UserIndex)
```
- No se pierde nada en trigger 6 (zona de pelea) ni en mapas `Seguro=1`.
- **Oro**: se tira todo sólo si `GLD <= 100000`; con más de 100000 **no se pierde nada de oro**.
- `ItemSeCae` (`:1437-1452`):
```vb
ItemSeCae = (.Real <> 1 Or .NoSeCae = 0) And _
            (.Caos <> 1 Or .NoSeCae = 0) And _
            .OBJType <> eOBJType.otLlaves And _
            .OBJType <> eOBJType.otBarcos And _
            .NoSeCae = 0
```
  Equivale a: no es llave, no es barco, `NoSeCae = 0` (de `Obj.dat`). Los términos Real/Caos son redundantes.
- `TirarTodosLosItems` (`:1454-1496`): por slot 1..25, busca tile con `Tilelibre(Pos, NuevaPos, MiObj, NotPirata, True)` (Mercenario+barco 476 → `False`) y `DropObj(..., MAX_INVENTORY_OBJS, ...)` (toda la pila).
- **Pendiente del sacrificio** (`SACRI = 1081`, `Declares.bas:164`): si el anillo equipado es 1081, al primer ítem que caería se tira **sólo el pendiente** (1 unidad) y se sale: el resto del inventario se conserva. ⚠ RAREZA: el chequeo está dentro del bucle, tras `Tilelibre`; si el usuario no tiene ningún ítem que "se caiga", el pendiente no se consume. El oro (`TirarOro`) se tira igual porque el `Exit Sub` sólo sale de `TirarTodosLosItems`.
- Newbies ciudadanos: `TirarTodosLosItemsNoNewbies` (`:1504-1532`) tira sólo ítems no-newbie que caen, y **no tira oro**; sólo si el tile destino está vacío.
  ⚠ RAREZA (`:1520`): `MiObj.amount = ...Invent.Object(i).ObjIndex` (asigna el índice en vez de la cantidad; sólo afecta a la búsqueda de `Tilelibre`). No chequea `MapInfo.Seguro`.

### 8.7 Restricciones para equipar/usar
- **Nivel** (`:609-614`, `:924-929`): `If Obj.MinELV <> 0 And Obj.MinELV > ELV` → rechaza.
- **Newbie** (`:616-619`, `:931-934`): `Obj.Newbie = 1 And Not EsNewbie` → rechaza.
- **Clase** (`ClasePuedeUsarItem`, `:58-98`):
```vb
If ObjData(ObjIndex).ClaseTipo = 0 Then
    If ObjData(ObjIndex).ClaseProhibida(1) > 0 Then
        For i = 1 To NUMCLASES
            If ObjData(ObjIndex).ClaseProhibida(i) = UserList(UserIndex).Clase Then
                ClasePuedeUsarItem = False
                Exit Function
            End If
        Next i
    End If
Else
    If (Clase = Gladiador Or Guerrero Or Paladin Or Cazador Or Mercenario) Then
        If ObjData(ObjIndex).ClaseTipo = 1 Then ClasePuedeUsarItem = True Else ClasePuedeUsarItem = False
    End If
End If
ClasePuedeUsarItem = True
```
  ⚠ RAREZA: la rama `ClaseTipo <> 0` no tiene `Exit Function`, y la línea 92 pone `True` siempre → **`ClaseTipo` no restringe nada**; sólo funciona la lista `ClaseProhibida` (y sólo si `ClaseProhibida(1) > 0`). Con `ObjIndex=0` devuelve False.
- **Sexo** (`SexoPuedeUsarItem`, `:564-580`): `Mujer=1` → no hombres; si no, `Hombre=1` → no mujeres.
- **Facción** (`FaccionPuedeUsarItem`, `:583-597`): `Real=1` → `esArmada`; `Caos=1` → `esCaos`; `Milicia<>0` → `esMili`; resto libre. (No hay requisito por rango.)
- **Raza** (`CheckRazaUsaRopa`, `:871-902`):
```vb
If ObjData(ItemIndex).RazaTipo > 0 Then
    If Raza = Humano Or Elfo Or Orco Or Drow Then
        CheckRazaUsaRopa = (RazaTipo = 1)
    ElseIf Raza = Orco Then          ' inalcanzable
        CheckRazaUsaRopa = (RazaTipo = 3)
    Else
        CheckRazaUsaRopa = (RazaTipo = 2)   ' Enano/Gnomo
    End If
Else
    If Raza = Humano Or Elfo Or Drow Or Orco Then CheckRazaUsaRopa = (RazaEnana = 0) Else CheckRazaUsaRopa = (RazaEnana = 1)
End If
```
  ⚠ RAREZA: la rama `Orco → RazaTipo=3` es inalcanzable (Orco ya cae en la primera). Razas "altas" = H/E/O/D; "bajas" = resto (Enano, Gnomo).
- Qué chequeo aplica a cada tipo (`EquiparInvItem`, `:599-869`):

| Tipo | Clase | Sexo | Raza | Facción | Extra |
|---|---|---|---|---|---|
| Flechas (`otFlechas`) | ✓ | | | ✓ | |
| Armadura SubTipo 0 (ropa) | ✓ | ✓ | ✓ | ✓ | no navegando |
| Casco SubTipo 1 | ✓ | | | | no navegando |
| Escudo SubTipo 2 | ✓ | | | ✓ | no navegando |
| Arma (`otWeapon`) | ✓ | | | ✓ | desequipa nudillos |
| Anillo | ✓ | | | ✓ | |
| Nudillos | ✓ | | | | desequipa arma |
| Runa (`otRuna`) | | | | | sólo en mapa no-PK → warp a Nix (34,40,87) hardcodeado |

  Re-equipar el mismo slot equipado = desequipar (toggle).
  ⚠ RAREZA (`:822`): en Runa, `If muerto = 1` compara un `String` vacío con 1 (código muerto tras el warp; nunca entra).

### 8.8 Uso de consumibles (`UseInvItem`, `:904-1402`)
Intervalos: arma proyectil sin `ModoCombate` rechaza; `IntervaloPermiteUsar` para todo (arma proyectil con `False`). Pociones además `IntervaloPermiteGolpeUsar(UserIndex, False)` (`:1076`).

| Tipo | Regla | Línea |
|---|---|---|
| Comida `otUseOnce` | `MinHam = min(MinHam + Obj.MinHam, MaxHam)`; `Hambre=0`; consume 1 | 965-979 |
| Poción invisibilidad `OtPOTSINVI` | si no invisible: `invisible = 1` (sin contador, sin duración en este bloque); consume 1 | 983-997 |
| Bolsa de oro `otGuita` | `GLD += amount` (sin tope), vacía el slot entero | 999-1010 |
| Bebida `otBebidas` | `MinAGU = min(MinAGU + Obj.MinSed, MaxAGU)`; `Sed=0` | 1171-1183 |
| Botella vacía | requiere agua en `TargetX/Y` → ítem `IndexAbierta` | 1232-1246 |
| Botella llena | sed como bebida → ítem `IndexCerrada` | 1250-1265 |
| Pergamino | requiere `MaxMAN > 0`, `Hambre = 0` y `Sed = 0` → `AgregarHechizo` | 1269-1285 |
| Pasaje | NPC con nombre que empieza en "Pirata", `Distancia <= 3`, `UserSkills(5) >= Obj.CantidadSkill` (skill índice 5 hardcodeado); warp, `MinAGU=MinHam=0`, `Sed=Hambre=1` | 1358-1396 |
| Barco/Montura | requiere tile de agua/tierra adyacente legal (`LegalPos(...,True,False)` en 4 vecinos) o ya navegando/montando | 1327-1356 |

**Pociones** (`otPociones`, `TipoPocion` de `Obj.dat`, `:1084-1167`):
```vb
Case 1 'agilidad
    .flags.DuracionEfecto = Obj.DuracionEfecto
    .Stats.UserAtributos(eAtributos.Agilidad) = .Stats.UserAtributos(eAtributos.Agilidad) + RandomNumber(Obj.MinModificador, Obj.MaxModificador)
    If .Stats.UserAtributos(eAtributos.Agilidad) > MAXATRIBUTOS Then .Stats.UserAtributos(eAtributos.Agilidad) = MAXATRIBUTOS
Case 2 'fuerza  (idem con Fuerza)
Case 3 'roja
    .Stats.MinHP = .Stats.MinHP + RandomNumber(Obj.MinModificador, Obj.MaxModificador)
    If .Stats.MinHP > .Stats.MaxHP Then .Stats.MinHP = .Stats.MaxHP
Case 4 'azul
    .Stats.MinMAN = .Stats.MinMAN + Porcentaje(.Stats.MaxMAN, 4) + .Stats.ELV \ 2 + 40 / .Stats.ELV
    If .Stats.MinMAN > .Stats.MaxMAN Then .Stats.MinMAN = .Stats.MaxMAN
Case 5 'violeta: si Paralizado=1 -> Paralizado=0 y consume; si no, no consume
Case 6 'negra: UserSkills(Liderazgo) = 100
Case 7 'mensaje y Exit Sub (código posterior muerto)
```
- Agilidad/Fuerza: `Byte + Long` → Long; tope `MAXATRIBUTOS = 35` (`Declares.bas:276`). Se asigna a Byte (overflow si negativo). `DuracionEfecto` (Long, de `Obj.dat`) se **sobrescribe** (no acumula), y el atributo sube cada vez → apilar pociones sube el atributo hasta 35. La restauración al vencer `DuracionEfecto` usa `UserAtributosBackUP` (fuera de alcance).
- Roja: `MinHP` Integer + Long → tope `MaxHP`.
- **Azul (maná)**: `Porcentaje(Total, Porc) = (Total * Porc) / 100` (`Matematicas.bas:32-34`, Long·Long → `/` Double → **Long con banker's**). `ELV \ 2` entero. `40 / ELV` Double. Suma total en Double, asignada a `MinMAN` (Integer) con banker's rounding. Rust:
  `let p = round_half_even((max_man as f64 * 4.0) / 100.0) as i32; let v = min_man as f64 + p as f64 + (elv / 2) as f64 + 40.0 / elv as f64; min_man = round_half_even(v) as i16; min_man = min(min_man, max_man)`.
- ⚠ RAREZA (Case 5/7): la poción violeta no consume si no estás paralizado; Case 7 nunca hace nada. Case 6 fija Liderazgo en 100 sin chequeos.
- ⚠ RAREZA: tras el `Select`, `UpdateUserInv` se llama siempre (`:1169`) aunque no se consumió.

### 8.9 Otros
- `TieneObjetosRobables` (`:32-56`): cualquier ítem que no sea llave, montura ni barco.
- `QuitarNewbieObj` (`:100-124`): al dejar de ser newbie quita todos los ítems `Newbie=1` (10000 unidades por slot) y si el mapa tiene `Restringir="NEWBIE"` lo teletransporta a `Nix`.
  ⚠ RAREZA (`:105-107`): el `If ... Then _` de una línea sólo cubre `QuitarUserInvItem`; `UpdateUserInv` se ejecuta siempre.

---

## 9. Facciones (`ModFacciones.bas`)

Modelo (`Declares.bas:1134-1148`, `tFacciones`): flags Byte `ArmadaReal`, `Ciudadano`, `FuerzasCaos`, `Renegado`, `Milicia`, `Republicano`; contadores **Integer** `CiudadanosMatados`, `RenegadosMatados`, `RepublicanosMatados`, `MilicianosMatados`, `ArmadaMatados`, `CaosMatados`; `Rango` Byte.
Tres bandos base: Ciudadano (→ Armada Real), Renegado (→ Caos), Republicano (→ Milicia).

### 9.1 Contador de matados
`Modulo_UsUaRiOs.bas:1291-1301` (`ContarMuerte`)
```vb
If EsNewbie(muerto) Then Exit Sub
If TriggerZonaPelea(muerto, Atacante) = TRIGGER6_PERMITE Then Exit Sub
If UserList(muerto).Faccion.ArmadaReal = 1 Then .Faccion.ArmadaMatados = .Faccion.ArmadaMatados + 1
If UserList(muerto).Faccion.Milicia = 1 Then .Faccion.MilicianosMatados = .Faccion.MilicianosMatados + 1
If UserList(muerto).Faccion.FuerzasCaos = 1 Then .Faccion.CaosMatados = .Faccion.CaosMatados + 1
```
- Sólo cuentan víctimas **no newbies** (ELV > 12) fuera de zona de pelea, y sólo si la víctima es Armada/Milicia/Caos.
- ⚠ RAREZA: `CiudadanosMatados`, `RenegadosMatados` y `RepublicanosMatados` **nunca se incrementan** en juego (sólo vía comando GM `Protocol.bas:7984-7997`, tope `MAXUSERMATADOS = 65000` que además excede Integer → overflow). Sin tope en `+1` (Integer, overflow a 32768).

### 9.2 Enlistarse (NPC `Noble`, `Distancia <= 4`, vivo; `Protocol.bas:5195-5225`)
NPC `flags.Faccion` (de NPCs.dat `Faccion`): 1 = Armada, 2 = Milicia, 3 = Caos.

| Facción | Requisitos (en orden) | Kills que cuentan | Líneas |
|---|---|---|---|
| Armada Real | no ser Armada; `Ciudadano = 1`; no Caos/Milicia; kills ≥ **15**; `ELV ≥ 25`; si es fundador de clan "Neutro" → rechaza | Renegados + Republicanos + Milicianos + Caos | `ModFacciones.bas:151-240` |
| Milicia | no ser Milicia; `Republicano = 1` (si `= 0` rechaza); no Caos/Armada; kills ≥ **10**; `ELV ≥ 25`; fundador de clan neutro → rechaza | Renegados + Armada + Ciudadanos | `:77-150` |
| Caos | no ser Caos; kills ≥ **30**; `ELV ≥ 40` | Renegados + Armada + Ciudadanos + Milicianos + Republicanos | `:9-76` |

```vb
' Caos (ModFacciones.bas:10-11)
Dim Matados As Integer
Matados = (RenegadosMatados + ArmadaMatados + CiudadanosMatados + MilicianosMatados + RepublicanosMatados)
```
- `Matados` Integer: la suma Integer+Integer da **overflow** si > 32767 (Armada usa la suma inline en el `If`, también Integer).
- Al enlistar: flag de ejército = 1, flag base = 0 (`Ciudadano=0` / `Republicano=0` / `Renegado=0`), `Rango = 1`. Se entrega 1 armadura (ver 9.4). Armada/Milicia: si el clan es "Neutro" el usuario es **expulsado del clan** (`m_EcharMiembroDeClan(-1, ...)`).
- ⚠ RAREZA (Caos): no exige ser Renegado ni rechaza Armada/Milicia/Ciudadano: un ciudadano/armada nivel 40 con 30 kills puede ser Caos y queda con ambos flags. No chequea clan neutro.
- ⚠ RAREZA (Caos): cuenta `RenegadosMatados` (su propio bando) como enemigos. Milicia y Armada también cuentan `RenegadosMatados`.

### 9.3 Recompensas / ascenso de rango (`Protocol.bas:5296-5321`)
```vb
' Armada (ModFacciones.bas:242-257)
If Rango = 10 Then Exit Sub
Matados = RenegadosMatados + CaosMatados + MilicianosMatados + RepublicanosMatados   ' Long
If Matados < matadosArmada(Rango) Then "Mata N Criminales más": Exit Sub
Rango = Rango + 1
If Rango >= 6 Then  -> entrega armadura de 2da jerarquía
```
| Facción | Tope rango | Tabla de kills (rango actual → requerido) | Kills que cuentan | Ítem desde | Líneas |
|---|---|---|---|---|---|
| Armada | 10 | `matadosArmada`: 1→25, 2→35, 3→45, 4→55, 5→65, 6→75, 7→85, 8→95, 9→105 | Ren+Caos+Mil+Rep | Rango ≥ 6 | `:242-298`, `:536-557` |
| Caos | 10 | `matadosCaos`: 1→40, 2→50, 3→60, 4→70, 5→80, 6→90, 7→100, 8→120, 9→130 | Ren+**Caos**+Mil+Rep | Rango ≥ 6 | `:334-387`, `:558-579` |
| Milicia | 7 | **usa `matadosArmada`** (25,35,45,55,65,75) | Ren+Armada+Ciud | Rango ≥ 4 | `:299-333` |

- Acumulativo (no se descuentan kills al ascender). Un ascenso por interacción.
- ⚠ RAREZA: Milicia llama `matadosArmada` en vez de `matadosMilicia` (`:307`); `matadosMilicia` (20,30,40,50,60,70, `:580-595`) no se usa.
- ⚠ RAREZA: Caos cuenta `CaosMatados` (miembros de su propia facción) y no `ArmadaMatados`/`CiudadanosMatados`.
- ⚠ RAREZA: el ítem de 2da jerarquía se entrega **en cada ascenso** a partir del umbral (Armada/Caos rangos 6..10 → 5 armaduras; Milicia 4..7 → 4).
- Si el inventario está lleno, la armadura cae al piso.

### 9.4 Armaduras faccionarias (ObjIndex hardcodeados)
`bajos = 1` si raza Enano o Gnomo, si no 0. `ObjIndex = base + bajos`.

| Clase | Caos ingreso | Caos 2da | Armada ingreso | Armada 2da |
|---|---|---|---|---|
| Clérigo | 1500 | 1522 | 1544 | 1566 |
| Mago | 1502 | 1524 | 1546 | 1568 |
| Guerrero | 1504 | 1526 | 1548 | 1570 |
| Asesino | 1506 | 1528 | 1550 | 1572 |
| Bardo | 1508 | 1530 | 1552 | 1574 |
| Druida | 1510 | 1532 | 1554 | 1576 |
| Gladiador | 1512 | 1534 | 1556 | 1578 |
| Paladín | 1514 | 1536 | 1558 | 1580 |
| Cazador | 1516 | 1538 | 1560 | 1582 |
| Mercenario | 1518 | 1540 | 1562 | 1584 |
| Nigromante | 1520 | 1542 | 1564 | 1586 |

Milicia ingreso: bajos → 1587, altos → 1588 (`:128-132`, no por clase). Milicia 2da (`:322-327`): magos (Clérigo, Mago, Bardo, Druida, Nigromante) 1592+bajos; físicos (Guerrero, Gladiador, Cazador, Mercenario, Paladín, Asesino) 1590+bajos.
Clase no listada → `ObjIndex = 0` → `MeterItemEnInventario` con objeto 0.

### 9.5 Expulsión / retiro
`:388-469`: flag de ejército = 0, flag base = 1, `Rango = 0`; desequipa armadura y escudo de esa facción; `QuitarItemsFaccionarios` (`:596-609`) borra **todos** los ítems con `Caos=1 Or Real=1 Or Milicia=1` (de cualquier facción). No se resetean los contadores de matados.
⚠ RAREZA (`:408,435,462`): `Desequipar(UserIndex, EscudoEqpObjIndex)` pasa el **ObjIndex** como slot (parámetro `ByVal Slot As Byte` → overflow si ObjIndex > 255; si ≤ 255 desequipa un slot arbitrario). El escudo luego se borra igual con `QuitarItemsFaccionarios`.

### 9.6 Títulos
`TituloCaos` (`:470-493`), `TituloReal` (`:494-517`), `TituloMilicia` (`:518-535`): tablas de texto por `Rango` (1..10 / 1..10 / 1..7).

---

## 10. Party (`mdParty.bas`, `clsParty.cls`)

### 10.1 Constantes
`mdParty.bas:32-67`
```vb
Public Const MAX_PARTIES As Integer = 300
Public Const MINPARTYLEVEL As Byte = 15            ' no usado (chequeo comentado, :94)
Public Const PARTY_MAXMEMBERS As Byte = 5
Public Const PARTY_EXPERIENCIAPORGOLPE As Boolean = False
Public Const MAXPARTYDELTALEVEL As Byte = 7        ' no usado
Public Const MAXDISTANCIAINGRESOPARTY As Byte = 2
Public Const PARTY_MAXDISTANCIA As Byte = 18
Public Const CASTIGOS As Boolean = False
Public ExponenteNivelParty As Single
```
`ExponenteNivelParty` = `Balance.dat [PARTY] ExponenteNivelParty` (`FileIO.bas:645`), valor actual **1.75** (`Servidor/Dat/Balance.dat:207-208`), guardado como Single.

### 10.2 Crear party
- `PuedeCrearParty` (`mdParty.bas:92-103`, llamado desde `Protocol.bas:5412`):
```vb
If CInt(UserList(UserIndex).Stats.UserAtributos(eAtributos.Carisma)) * UserList(UserIndex).Stats.UserSkills(eSkill.Liderazgo) < 100 Then -> rechaza
ElseIf Muerto = 1 Then -> rechaza
```
  `CInt(Byte) * Byte` = Integer (sin overflow: ≤ 255·255). Requisito: **Carisma × Liderazgo ≥ 100**.
- `CrearParty` (`:105-140`): no estar en party, vivo, **`Liderazgo >= 5`**; slot libre en `Parties(1..300)`; el creador es líder.

### 10.3 Ingreso
- Solicitud (`:142-171`): el aspirante hace click en un miembro (`TargetUser`) que tenga party → `PartySolicitud = PartyIndex`.
- Aprobación del líder (`:235-272`) y `clsParty.PuedeEntrar` (`clsParty.cls:335-395`):
```vb
esImperio = (ArmadaReal = 1 Or Ciudadano = 1)
esNeutral = (FuerzasCaos = 1 Or Renegado)
esRepubli = (Republicano = 1 Or Milicia = 1)
rv = Distancia(UserList(p_members(1).UserIndex).Pos, UserList(UserIndex).Pos) <= MAXDISTANCIAINGRESOPARTY
If rv Then rv = (p_members(PARTY_MAXMEMBERS).UserIndex = 0)
' por cada miembro: imperio no se mezcla con Rene/Caos/Mili/Repu; neutral no con Armada/Ciuda/Mili/Repu; republicano no con Armada/Ciuda/Rene/Caos
```
  - Distancia Manhattan al **líder** ≤ 2 (incluye `|dmap|*100`).
  - Máximo 5 miembros. **Sin restricción de nivel** (MINPARTYLEVEL/MAXPARTYDELTALEVEL no se usan).

### 10.4 Reparto de experiencia por NPC muerto
Llamada: `MuereNpc` → `mdParty.ObtenerExito(UserIndex, ExpCount, map, x, y)` (`MODULO_NPCs.bas:131`) → `clsParty.ObtenerExito` (`clsParty.cls:108-150`).
```vb
p_expTotal = p_expTotal + ExpGanada
For i = 1 To PARTY_MAXMEMBERS
    UI = p_members(i).UserIndex
    If UI > 0 Then
        expThisUser = CDbl(ExpGanada * (UserList(p_members(i).UserIndex).Stats.ELV ^ ExponenteNivelParty) / p_SumaNivelesElevados)
        If mapa = UserList(UI).Pos.map And UserList(UI).flags.Muerto = 0 Then
            If Distance(UserList(UI).Pos.X, UserList(UI).Pos.Y, X, Y) <= PARTY_MAXDISTANCIA Then
                p_members(i).Experiencia = p_members(i).Experiencia + expThisUser
                If p_members(i).Experiencia < 0 Then p_members(i).Experiencia = 0
                If PARTY_EXPERIENCIAPORGOLPE Then ...   ' False: no se aplica en el momento
```
- **Fórmula**: `exp_i = ExpGanada · ELV_i^e / Σ_{j∈party} ELV_j^e`, con `e = ExponenteNivelParty = 1.75`.
- Tipos: `ExpGanada` Long; `ELV ^ e` Double (Byte ^ Single → Double); producto Double; `/ p_SumaNivelesElevados` (**Single**, promovido a Double); `expThisUser` Double. `p_expTotal` Long (overflow teórico).
- El denominador incluye a **todos** los miembros (también muertos o lejanos): la parte de los que no califican **se pierde** (no se redistribuye).
- Condición para recibir: mismo mapa que el NPC, vivo, distancia **euclídea** ≤ 18 desde la posición del NPC.
- La exp se **acumula** en `p_members(i).Experiencia` (Double) y se acredita a `Stats.Exp` (con `Fix`, tope `MAXEXP`) recién en:
  - `SaleMiembro` (al salir/ser expulsado; o todos si el líder sale, `:195-259`),
  - `FlushExperiencia` (`:398-431`) vía `ActualizaExperiencias` (`mdParty.bas:324-347`): sólo en `ReiniciarServidor` (`General.bas:1304`), comando GM de guardar chars (`Protocol.bas:11718`) y botones de `frmServidor` (`:588`, `:671`). Pausa el juego (`PauseToggle`) durante el reparto.
- `p_SumaNivelesElevados` (Single): suma `ELV^ExponenteNivelParty` al entrar (`:188`), resta al salir (`:234,252`). Al subir de nivel (`Modulo_UsUaRiOs.bas:594` → `UpdateSumaNivelesElevados`, `clsParty.cls:75-82`):
```vb
p_SumaNivelesElevados = p_SumaNivelesElevados - ((Lvl - 1) ^ 1.75) + Lvl ^ 1.75
```
  ⚠ RAREZA: usa **1.75 hardcodeado**, no `ExponenteNivelParty`; si se cambia Balance.dat, la suma se desincroniza. Acumula error de redondeo Single.
  ⚠ RAREZA (`:234`, `:252`): al salir se resta el nivel de `UserIndex` (el que sale) — correcto en `:252`, pero en la disolución por el líder (`:234`) se resta el nivel del líder por cada miembro (irrelevante: la party se destruye).
- Penalización por muerte (`Modulo_UsUaRiOs.bas:1282`): `ObtenerExito(UserIndex, ELV * -10 * CantMiembros, ...)` → `mdParty.ObtenerExito` sale si `Exp <= 0` y `CASTIGOS = False` (`mdParty.bas:350-352`) → **sin efecto**.
- ⚠ RAREZA (`clsParty.cls:96`): `MiExperiencia` empieza el bucle en `i = 0` → `p_members(0)` fuera de rango (array `1 To 5`) → error en tiempo de ejecución si se llama.
- ⚠ RAREZA (`FlushExperiencia :418-423`): la rama para `Experiencia <= 0` resta si `|Exp| > |Fix(Experiencia)|`, si no pone `Exp = 0`; como `Experiencia` se clampa a ≥0 sólo ocurre con 0 → `Exp += 0` (o `Exp = 0` si `Exp = 0`).

### 10.5 Liderazgo
- `HacerLeader` (`clsParty.cls:261-308`): intercambia posición 1 con el nuevo líder (con su exp acumulada). El líder es siempre `p_members(1)`.
- `SaleMiembro` con `i = 1` (el líder) **disuelve** la party (todos cobran su exp acumulada).
- `CompactMemberList` (`:436-455`) compacta huecos al salir un miembro.

---

## 11. Clanes (`modGuilds.bas`, `clsClan.cls`)

Persistencia: todo en INI bajo `App.Path\GUILDS\` (`guildsinfo.inf`, `<clan>-members.mem`, `-solicitudes.sol`, `-propositions.pro`, `-relaciones.rel`, `-votaciones.vot`), leído/escrito en cada acceso (`clsClan.cls:56-62,98-100,124-128`).

### 11.1 Constantes
`modGuilds.bas:37-76`
```vb
Private Const MAX_GUILDS As Integer = 1000
Private Const CANTIDADMAXIMACODEX As Byte = 8
Public Const MAXASPIRANTES As Byte = 10
Private Const MAXANTIFACCION As Byte = 5
Public Enum ALINEACION_GUILD: ALINEACION_LEGION = 1, ALINEACION_CRIMINAL = 2, ALINEACION_NEUTRO = 3, ALINEACION_CIUDA = 4, ALINEACION_ARMADA = 5, ALINEACION_MASTER = 6
Public Enum RELACIONES_GUILD: GUERRA = -1, PAZ = 0, ALIADOS = 1
```
`clsClan.cls:64-66`: `NEWSLENGTH = 1024`, `DESCLENGTH = 256`, `CODEXLENGTH = 256`; URL truncada a 40 (`:448`).
Strings de alineación (`modGuilds.bas:588-620`): Neutro, "Legión oscura", "Armada Real", "Game Masters", "Legal" (ciudadano), "Criminal".
No hay límite de miembros por clan.

### 11.2 Fundar clan
`PuedeFundarUnClan` (`modGuilds.bas:464-517`):
```vb
If UserList(UserIndex).GuildIndex > 0 Then -> "Ya perteneces a un clan"
If UserList(UserIndex).Stats.ELV < 25 Or UserList(UserIndex).Stats.UserSkills(eSkill.Liderazgo) < 90 Then -> rechazo
If TieneObjetos(406, 1, UserIndex) = False Then -> "Necesitas Una Gema Lunar"
Select Case Alineacion
    ARMADA: ArmadaReal = 1 ; CIUDA: esCiuda ; CRIMINAL: esRene ; LEGION: FuerzasCaos = 1
    MASTER: sólo Dios/Admin ; NEUTRO: ArmadaReal = 0 And FuerzasCaos = 0
```
- Requisitos: **nivel ≥ 25**, **Liderazgo ≥ 90**, objeto **406 (Gema Lunar)** hardcodeado. ⚠ RAREZA: el mensaje dice "100 Skills" pero el chequeo es `< 90`.
- `CrearNuevoClan` (`:324-384`): nombre válido (`GuildNameValido`, `:648-668`: tras `LCase`, sólo `a-z`, espacio o `Chr(255)`; vacío inválido), no repetido (case-insensitive), `CANTIDADDECLANES < 1000`. Al éxito consume **1 Gema Lunar** (`QuitarObjetos(406, 1, ...)`, `:383`). Fundador = líder = primer miembro. Todos los demás clanes pasan a `PAZ` con el nuevo (`ProcesarFundacionDeOtroClan`, `clsClan.cls:179-182`).
- ⚠ RAREZA: el codex se guarda en índices `1..CantCodex` en `CrearNuevoClan` (`:360-362`) pero `ChangeCodexAndDesc` (`:301-307`) usa `0..UBound` y completa `i..8` → índices desplazados. `SendGuildDetails` lee `1..8`.

### 11.3 Requisitos de pertenencia por alineación
`m_EstadoPermiteEntrar` (online, `modGuilds.bas:568-585`):
```vb
Case ALINEACION_ARMADA
    m_EstadoPermiteEntrar = esArmada(UserIndex) And IIf(ELV >= 25, ArmadaReal <> 0, True)
Case ALINEACION_LEGION
    m_EstadoPermiteEntrar = esArmada(UserIndex) And IIf(ELV >= 25, FuerzasCaos <> 0, True)
Case ALINEACION_NEUTRO
    m_EstadoPermiteEntrar = ArmadaReal = 0 And FuerzasCaos = 0
Case ALINEACION_CIUDA:    esCiuda(UserIndex)
Case ALINEACION_CRIMINAL: esRene(UserIndex)
Case Else: True
```
- ⚠ RAREZA (`:574`): clan **Legión** exige `esArmada` (y, si ELV ≥ 25, también Caos) → prácticamente nadie cumple salvo con ambos flags.
- ⚠ RAREZA: en Armada el `IIf` es redundante (siempre exige `esArmada`), por lo que newbies/no enlistados no pueden entrar pese al `IIf`.
- Offline (`m_EstadoPermiteEntrarChar`, `:519-566`) usa una lógica **distinta** basada en `[REP] Promedio` del .chr: Armada → `Promedio >= 0` y (ELV<25 o `EjercitoReal<>0`); Legal → `Promedio >= 0`; Criminal → `Promedio < 0`; Neutro → `EjercitoReal=0 And EjercitoCaos=0`; Legión → `Promedio < 0` y (ELV<25 o `EjercitoCaos<>0`).
- Al subir a nivel 25 en un clan Legión/Armada se expulsa al miembro (`Modulo_UsUaRiOs.bas:596-605`).

### 11.4 Aspirantes / ingreso
`a_NuevoAspirante` (`:1460-1512`): no tener clan, **no newbie** (ELV > 12), cumplir `m_EstadoPermiteEntrar`, `CantidadAspirantes < 10`. Retira la solicitud anterior (una sola solicitud activa por personaje, `.chr [GUILD] ASPIRANTEA`).
`a_AceptarAspirante` (`:1514-1576`): sólo el líder; re-valida estado (online u offline) y que no tenga clan.
⚠ RAREZA: `a_RechazarAspirante` (`:1336-1358`) no verifica que el usuario sea líder.

### 11.5 Permanencia y puntos antifacción
`m_ValidarPermanencia` (`:128-220`), llamado al conectar si ya no cumple (`m_ConectarMiembroAClan`, `:108-125`):
```vb
If SumaAntifaccion Then guilds(GuildIndex).PuntosAntifaccion = guilds(GuildIndex).PuntosAntifaccion + 1
CambioAlineacion = (m_EsGuildFounder(UserList(UserIndex).name, GuildIndex) Or guilds(GuildIndex).PuntosAntifaccion = MAXANTIFACCION)
If CambioAlineacion Then
    Call guilds(GuildIndex).CambiarAlineacion(ALINEACION_NEUTRO)
    guilds(GuildIndex).PuntosAntifaccion = MAXANTIFACCION
    ' recorre miembros: los que no cumplen la nueva alineación salen; el fundador que no cumple es expulsado de su facción
Else
    Call m_EcharMiembroDeClan(-1, UserList(UserIndex).name)
End If
```
- Cada miembro que se conecta sin cumplir la alineación suma **+1 punto antifacción** y es expulsado. Con **5 puntos** (`= MAXANTIFACCION`, igualdad exacta) o si el que no cumple es el **fundador**, el clan pasa a **Neutro**.
- ⚠ RAREZA (`:144`): `If GuildIndex > CANTIDADDECLANES And GuildIndex <= 0` (siempre False; debería ser `Or`).
- ⚠ RAREZA: una vez en 5, como se re-escribe 5 y luego `+1` da 6, la igualdad `= 5` ya no vuelve a cumplirse (sólo relevante si el clan vuelve a tener alineación facciosa).

### 11.6 Expulsión / salida
`m_PuedeSalirDeClan` (`:438-462`): sistema (`-1`) siempre puede; usuario normal sólo si es líder o se va él mismo; **el fundador nunca puede salir/ser echado** (`Fundador <> Nombre`). Si sale el líder, el liderazgo vuelve al fundador (`:248,266`).

### 11.7 Elecciones
- Abrir (`v_AbrirElecciones`, `:685-709`; `clsClan.cls:492-496`): sólo el líder; `EleccionesFinalizan = DateAdd("d", 1, Now)` (**24 horas**).
- Votar (`v_UsuarioVota`, `:711-749`): el votado debe ser miembro; un voto por miembro, no se puede cambiar.
- Escrutinio (`v_RutinaElecciones`, `:751-769`) se ejecuta en cada `DoBackUp`/WorldSave (`FileIO.bas:429`). `RevisarElecciones` (`clsClan.cls:564-608`): si `EleccionesFinalizan < Now`:
  - `ContarVotos` (`:518-562`): sólo cuentan votos de miembros **actuales**; `MayorValor` (`clsdicc.cls:115-134`) devuelve el/los más votados (empates concatenados con ",") y `CantGanadores` = cantidad de empatados.
  - 1 ganador y todavía miembro → nuevo **líder**. Empate (>1) → sólo noticia, no cambia líder. Sin votos → noticia.
  - Se cierran elecciones y se borra el archivo de votos.
  - ⚠ RAREZA (`:584`): el mensaje de empate dice "con N votos" usando `CantGanadores` (cantidad de empatados), no los votos.
  - ⚠ RAREZA: el bucle de `MayorValor` usa `max <= valor`, así que en empate el orden de concatenación depende del orden de inserción.

### 11.8 Relaciones: guerra, paz, alianza
| Acción | Requisitos | Efecto | Línea |
|---|---|---|---|
| Declarar guerra | líder; otro clan válido ≠ propio; no estar ya en guerra | unilateral: ambos clanes `GUERRA`; anula propuestas mutuas | `modGuilds.bas:963-1008` |
| Proponer paz | líder; relación actual `GUERRA`; sin propuesta igual pendiente del otro | guarda propuesta en el otro clan | `:1196-1248` |
| Proponer alianza | líder; relación actual `PAZ` | idem | `:1238-1245` |
| Aceptar paz | líder; relación `GUERRA`; propuesta de paz pendiente | ambos `PAZ` | `:1011-1056` |
| Aceptar alianza | líder; relación `PAZ`; propuesta de alianza pendiente | ambos `ALIADOS` | `:1146-1193` |
| Rechazar | líder; propuesta pendiente | anula y deja noticia en el otro clan | `:1058-1143` |

- No hay forma directa de romper una alianza salvo declarar guerra (GUERRA desde cualquier estado).
- ⚠ RAREZA (`:984-985`): `GetRelacion(GIG)` se evalúa antes de validar `GIG` (si el clan no existe, `GIG=0` → índice fuera de rango).
- ⚠ RAREZA (`clsClan.cls:670-677`, `AnularPropuestas`): el `Exit Sub` está **dentro** del `For` sin condición → sólo examina el primer elemento de la lista de paz; si hay propuestas de paz nunca revisa las de alianza.
- ⚠ RAREZA (`modGuilds.bas:419-425`): el bucle de aliados en `SendGuildNews` no incrementa `go` (sobrescribe `allies(0)`).
- `Relacion2String` (`:622-633`): `ALIADOS` aparece dos veces en el `Select` (la segunda, "?", inalcanzable).

---

## 12. Domar e invocaciones (referencias fuera del alcance principal)

### 12.1 Domar (`Trabajo.bas:607-706`, incluido por pedido)
```vb
If UserList(UserIndex).NroMascotas < MAXMASCOTAS Then
    If Npclist(NpcIndex).MaestroNpc > 0 Or Npclist(NpcIndex).MaestroUser > 0 Then Exit Sub
    If Not PuedeDomarMascota(UserIndex, NpcIndex) Then Exit Sub
    puntosDomar = CInt(UserAtributos(eAtributos.Carisma)) * CInt(UserSkills(eSkill.Domar))
    If UserList(UserIndex).Invent.AnilloEqpObjIndex = FLAUTAMAGICA Then
        puntosRequeridos = Npclist(NpcIndex).flags.Domable * 0.8
    Else
        puntosRequeridos = Npclist(NpcIndex).flags.Domable
    End If
    If puntosRequeridos <= puntosDomar And RandomNumber(1, 5) = 1 Then  ' éxito
        ... MaestroUser = UserIndex : FollowAmo : ReSpawnNpc(Npclist(NpcIndex))
        If Not MapInfo(map).Pk Then QuitarNPC (la mascota queda "guardada" en MascotasType)
    End If
    If Clase = Druida Or (RandomNumber(1, 3) < 3) Then SubirSkill(UserIndex, Domar)
```
- `puntosDomar` Integer = Carisma × skill Domar (≤ 35·100). `puntosRequeridos` Integer = `Domable` (Integer, NPCs.dat `Domable`) × 0.8 con **banker's rounding** si tiene la flauta mágica.
- Probabilidad de éxito cuando alcanza los puntos: **20%** (`RandomNumber(1,5) = 1`).
- `PuedeDomarMascota` (`:697-706`): como máximo **2 mascotas del mismo tipo** (`numMascotas <= 1` antes de domar). Máximo total `MAXMASCOTAS = 3`.
- Domar provoca el **respawn** del NPC original (se crea otro salvaje).
- Subida de skill: Druida siempre, otras clases 2/3.

### 12.2 Duración de invocaciones
`Contadores.TiempoExistencia` (Long): se decrementa en `General.bas:959-962` (por tick del timer que lo llama) y al llegar a 0 → `MuereNpc(mascota, 0)` (no suelta oro/ítems por ser mascota, ver 3.5). Mascotas domadas tienen `TiempoExistencia = 0` (permanentes, se guardan al desloguear `FileIO.bas:1895`).

---

## 13. Centinela anti-macro (`modCentinela.bas`)

### 13.1 Constantes
`modCentinela.bas:38-43`
```vb
Private Const NPC_CENTINELA_TIERRA As Integer = 16
Private Const NPC_CENTINELA_AGUA As Integer = 16
Private Const TIEMPO_INICIAL As Byte = 2   ' minutos
```
`centinelaActivado` (Boolean, default False) se alterna por comando GM (`Protocol.bas:12189`).

### 13.2 Ciclo
- `PasarMinutoCentinela` (`:227-253`) llamado cada 60 s desde `AutoSave_Timer` (`frmMain.frm:366-383`, `Interval = 60000`).
  - Sin usuario en revisión → `GoToNextWorkingChar`.
  - Con usuario: `TiempoRestante -= 1`; si llega a 0 → `CentinelaFinalCheck` + siguiente; si no, si `Distancia(centinela, user) > 5` re-warpea el NPC junto al usuario y avisa "tienes un minuto más".
- `GoToNextWorkingChar` (`:75-112`): **primer** usuario (índice ascendente 1..LastUser) logueado, `Counters.Trabajando > 0`, privilegio `User`, sin `CentinelaOK`. Le asigna `TiempoRestante = 2`, `clave = RandomNumber(1, 32000)`, `spawnTime = GetTickCount And &H7FFFFFFF`, y spawnea el NPC 16 (`SpawnNpc(..., FX=True, Respawn=False)`) en `ClosestLegalPos` del usuario (`:255-274`; agua o tierra usan el mismo NPC 16).
- `CallUserAttention` (`:56-73`) cada 5 s (`Auditoria_Timer`, `frmMain.frm:340-349`): si pasaron ≥ 5000 ms desde el spawn y el usuario no respondió, sonido + FX + repite la clave.
- Respuesta `/CENTINELA <clave>` (`CentinelaCheckClave`, `:173-192`): correcta y del usuario revisado → `CentinelaOK = True`, `RevisandoUserIndex = 0` (el NPC queda hasta el próximo minuto).
- **Castigo** (`CentinelaFinalCheck`, `:114-171`): si no respondió en ~2 minutos → **ban** (`flags.Ban = 1`, `.chr [FLAGS] Ban=1`, `[PENAS] Cant += 1`, `P<n>="CENTINELA : BAN POR MACRO INASISTIDO <fecha hora>"`) y desconexión.
- `ResetCentinelaInfo` (`:194-205`): pone `CentinelaOK = False` a todos (salvo el revisado) — se llama en cada WorldSave (`FileIO.bas:430`).
- Logout del revisado (`:276-294`): se cancela la revisión **sin castigo**.
- ⚠ RAREZA: el tiempo real de respuesta es entre 1 y 2 minutos (depende de en qué segundo del ciclo de 60 s empieza).

---

## 14. Torneo (`modTorneo.bas`)

`modTorneo.bas:1-36` (módulo incompleto, **sin `Option Explicit`**):
```vb
Private Const MapaTorneo As Byte = 2
Public TorneoAct As Boolean
Private LvlMin As Byte, LvlMax As Byte, Raza As Byte, Clase As Byte, Faccion As Byte
Public Sub Torneo_Crear(ByVal NivelMin As Byte, ByVal NivelMax As Byte, ByVal eRaza As Byte, ByVal eClase As Byte, ByVal eCriminal As Byte)
    LvlMin = NivelMin : LvlMax = NivelMax : Raza = eRaza : Clase = eClase
    Faccion = efaccion        ' variable inexistente -> Variant Empty -> 0
    Text = "Se ha decidido organizar un torneo automatico..." ' Raza: 0 Todas, 1 "Petisos", 2 "Altos"
End Sub
```
- Convenciones documentadas en comentarios: Raza 0=todas, 1=enanos ("Petisos"), 2=altos; Clase 0=todas; Facción 0=todas, 1=Caos, 2=Armada, 3=Ciudadanos, 4=Criminales.
- ⚠ RAREZA: `efaccion` no existe (debería ser `eCriminal`) → `Faccion` siempre 0. El texto se arma pero **nunca se envía**; `Torneo_Crear` y `TorneoAct` no se usan en ningún otro módulo. Funcionalidad **inexistente** en la práctica.

---

## 15. Áreas de visión (`ModAreas.bas`)

### 15.1 Geometría
`ModAreas.bas:63-100` (`InitAreas`)
```vb
For LoopC = 0 To 11
    AreasRecive(LoopC) = (2 ^ LoopC) Or IIf(LoopC <> 0, 2 ^ (LoopC - 1), 0) Or IIf(LoopC <> 11, 2 ^ (LoopC + 1), 0)
Next LoopC
For LoopC = 1 To 100
    PosToArea(LoopC) = LoopC \ 9
Next LoopC
For LoopC = 1 To 100
    For loopX = 1 To 100
        AreasInfo(LoopC, loopX) = (LoopC \ 9 + 1) * (loopX \ 9 + 1)
```
- Mapa 100×100 dividido en **áreas de 9×9 tiles**; índice de área en cada eje `a = coord \ 9` ∈ 0..11 (el área 0 cubre 1..8 y el área 11 sólo 99..100).
- Máscaras (Integer): `AreaPertenece = 2^a`; `AreaRecive(a) = 2^a | 2^(a-1) | 2^(a+1)` (vecinas). Un mensaje "al área" llega a un receptor si `(receptor.AreaReciveX And emisor.AreaPerteneceX) <> 0 And (receptor.AreaReciveY And emisor.AreaPerteneceY) <> 0` (`modSendData.bas:294-303`) → **visión = bloque 3×3 áreas = 27×27 tiles** (no centrado en el jugador; depende de la grilla).
- `AreaID = (X\9 + 1) * (Y\9 + 1)` (Byte, 1..144).
  ⚠ RAREZA: el `AreaID` es un **producto**, no único (ej. áreas (0,1) y (1,0) dan ambas 2; (2,3), (3,2), (1,5) y (5,1) dan 12). `CheckUpdateNeededUser/Npc` sale temprano si `AreaID` no cambió (`:138`, `:278`), por lo que al cruzar entre dos áreas con el mismo producto **no se envían** los chars/objetos nuevos. Fiel al original: reproducir tal cual.
- `PosToArea` se calcula y no se usa.

### 15.2 Actualización al moverse (`CheckUpdateNeededUser` / `CheckUpdateNeededNpc`)
`ModAreas.bas:132-270` / `:272-356`. Con `Min = AreasInfo.MinX/MinY` guardados (esquina de la ventana 27×27):

| Heading | Filas/columnas nuevas a enviar | Nuevo Min guardado |
|---|---|---|
| NORTH | Y ∈ [MinY−9, MinY−1], X ∈ [MinX, MinX+26] | MinY −= 9 |
| SOUTH | Y ∈ [MinY+27, MinY+35], X ∈ [MinX, MinX+26] | MinY += 9 |
| WEST | X ∈ [MinX−9, MinX−1], Y ∈ [MinY, MinY+26] | MinX −= 9 |
| EAST | X ∈ [MinX+27, MinX+35], Y ∈ [MinY, MinY+26] | MinX += 9 |
| USER_NUEVO (255) | `MinY = ((Y\9) − 1) * 9`, `MaxY = MinY + 26`; idem X | ese Min |

- Clamp a `[1, 100]` sólo de los límites del barrido (los `Min` guardados pueden ser ≤ 0).
- Usuario: envía `AreaChanged`, crea chars de usuarios (bidireccional, partículas 1..15 e invisibilidad), NPCs y objetos no fijos (puertas: bloqueo de `X` y `X−1`). NPC: sólo si `MapInfo.NumUsers <> 0`, se envía el NPC a los usuarios del barrido.
- ⚠ RAREZA: el `heading` usado es el del movimiento; un warp/teleport no-nuevo que salta más de un área dejaría huecos (sólo `USER_NUEVO` reconstruye todo).

### 15.3 Grupos de conexión por mapa
- `ConnGroups(map).UserEntrys` (lista de usuarios del mapa, Long). Capacidad inicial `OptValue` = `AreasStats.dat [Mapa<n>] <CurDay>-<CurHour>` (mínimo 1) (`:92-99`).
- `CurDay = IIf(Weekday(Date) > 6, 1, 2)` (⚠ RAREZA: sólo **sábado** cuenta como fin de semana; domingo `Weekday=1` → 2). `CurHour = Fix(Hour(time) \ 3)` (franjas de 3 h, 0..7).
- `AreasOptimizacion` (`:102-130`), cada minuto (`frmMain.frm:380`): al cambiar de franja, escribe `CInt((EntryValue + OptValue) \ 2)` (promedio entero, `\` trunca) para la franja **vieja** y carga la nueva.
- `AgregarUser`/`QuitarUser` (`:358-434`): agregan/quitan manteniendo orden (corrimiento); `ReDim Preserve` si se supera `OptValue`. El orden de esta lista determina a quién persigue primero un NPC (sección 1).

### 15.4 Otras ventanas
- `HayPCarea(Pos)` (`TCP.bas:769-784`): ventana `X ± (MinXBorder−1)`, `Y ± (MinYBorder−1)` con `MinXBorder = 1 + XWindow\2 = 9`, `MinYBorder = 1 + YWindow\2 = 7` (`General.bas:343-346`, `XWindow=17`, `YWindow=13`, `Declares.bas:462-463`) → caja **17×13** (±8, ±6). Usada para impedir spawn de NPCs a la vista.
- `MinXBorder..MaxXBorder = 9..92`, `MinYBorder..MaxYBorder = 7..94` (`General.bas:343-346`): zona válida de spawn aleatorio y de pasos de IA.

---

## 16. Temporizadores relevantes (`frmMain.frm`)

| Timer | Intervalo | Efecto | Línea |
|---|---|---|---|
| `TIMER_AI` | 100 ms | por cada NPC activo: paralizado → `EfectoParalisisNpc`; pretoriano → IA propia; si no, `NPCAI` sólo si `MapInfo.NumUsers > 0` y `Movement <> ESTATICO` | `frmMain.frm:773-832` |
| `npcataca` | 4000 ms | `CanAttack = 1` para todos los NPCs (cadencia de ataque) | `:730-739` |
| `AutoSave` | 60000 ms | `AreasOptimizacion`, `PasarMinutoCentinela`, ... | `:366-383` |
| `Auditoria` | 1000 ms | cada 5 ticks `CallUserAttention` (centinela) | `:340-349` |

Error en `TIMER_AI` → `MuereNpc(NpcIndex, 0)` (`:829-831`), que con `MaestroUser = 0` **tira oro/ítems y respawnea**.
