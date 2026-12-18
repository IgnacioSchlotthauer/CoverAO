# 02 — Usuarios, progresión, regeneración y trabajo (catálogo de fórmulas)

Fuente: servidor VB6 `Servidor/Codigo/` (números de línea = originales). Formato `Archivo:línea`.
Alcance: `Modulo_UsUaRiOs.bas`, `General.bas`, `Trabajo.bas`, `Matematicas.bas`, `modNuevoTimer.bas`, `GameLogic.bas`, `Acciones.bas` (+ `Declares.bas` para constantes/tipos). Se citan puntualmente otros archivos (`TCP.bas`, `FileIO.bas`, `Admin.bas`, `InvUsuario.bas`, `frmMain.frm`) cuando una regla pedida vive allí.

Datos de configuración usados (valores actuales del repo):
- `Servidor/Server.ini` sección `[INTERVALOS]` (leída en `FileIO.bas:1584-1656`).
- `Servidor/Dat/Balance.dat` (leído en `FileIO.bas:605-646`, `Sub LoadBalance`). **Codificación Windows-1252/Latin-1** (clave `Leñador`): leer como Latin-1 en Rust.

---

## 0. Reglas generales VB6 (aplican a todo el documento)

Tipos: `Byte`=u8 (0..255; negativo o >255 → error 6 Overflow), `Integer`=i16, `Long`=i32, `Single`=f32, `Double`=f64, `Boolean` (True=-1, False=0).

- Asignar `Double`/`Single` a entero (`Byte`/`Integer`/`Long`) ⇒ **redondeo banker's** (half-to-even), igual que `CInt`/`CLng`/`CByte`. Ej.: `x = 2.5` → 2; `x = 3.5` → 4.
- `Int(x)` = floor (hacia −∞). `Fix(x)` = truncar hacia 0. `Round(x, 0)` = **banker's** también.
- `/` siempre da `Double`. `\` es división entera: operandos redondeados (banker's) a entero, resultado truncado.
- `Integer op Integer` se evalúa en 16 bits (overflow → error 6); `Long` en 32 bits. `Single op Long` → `Double`. Literales con decimales son `Double`.
- Precedencia: aritmética > comparación > `Not` > `And` > `Or`. `And`/`Or` son **bitwise** (con Booleans -1/0 funcionan como lógicos, pero con Bytes no).
- Un error de runtime sin `On Error` en la función sube al llamador; en el game loop (`GameTimer_Timer`) cae en `hayerror` y **aborta el resto del bucle de usuarios de ese tick** (`frmMain.frm:672-673`).

### 0.1 RandomNumber — `Matematicas.bas:49-56`
```vb
Public Function RandomNumber(ByVal LowerBound As Long, ByVal UpperBound As Long) As Long
'**************************************************************
'Author: Juan Martín Sotuyo Dodero
'Last Modify Date: 3/06/2006
'Generates a random number in the range given - recoded to use longs and work properly with ranges
'**************************************************************
    RandomNumber = Fix(Rnd * (UpperBound - LowerBound + 1)) + LowerBound
End Function
```
- `r = Rnd()` (Single en [0,1)); `RandomNumber = trunc(r * (U − L + 1)) + L` → entero uniforme en `[L, U]`.
- `Rnd * Long` se promueve a `Double` (el producto en f64 de un f32).
- Casos borde (relevantes, se dan en el código): si `U = L − 1` (rango vacío, p.ej. `RandomNumber(1, 0)` o `RandomNumber(2, 1)`) ⇒ `Rnd*0 = 0` ⇒ devuelve **L**. Si `U < L − 1` ⇒ `Fix(Rnd * negativo)` ∈ {0, −1, …} truncado hacia 0, p.ej. `RandomNumber(2, 0)` ⇒ `Fix(-r)` = 0 ⇒ **2**.
- `Rnd` de VB6: LCG de 24 bits, `seed = (seed * &H43FD43FD + &HC39EC3) And &HFFFFFF`, `Rnd = seed / 2^24` (Single). Semilla inicial por defecto `&H50000`.
- ⚠ RAREZA: **no hay ningún `Randomize` en todo el servidor** (grep sobre `*.bas/*.frm/*.cls`). La secuencia de `Rnd` es idéntica en cada arranque. Para fidelidad bit a bit habría que replicar el LCG con semilla 0x50000 y el orden exacto de llamadas (impráctico); se recomienda decidir explícitamente.

### 0.2 Porcentaje — `Matematicas.bas:32-34`
```vb
Public Function Porcentaje(ByVal Total As Long, ByVal Porc As Long) As Long
    Porcentaje = (Total * Porc) / 100
End Function
```
`Porcentaje = round_half_even((Total*Porc) / 100.0)`. `Total*Porc` en i32 (overflow si > 2^31). **No es floor**: `Porcentaje(50,5)=2` (2.5→2), `Porcentaje(70,5)=4` (3.5→4), `Porcentaje(30,5)=2` (1.5→2).

### 0.3 Distancias — `Matematicas.bas:36-47`
```vb
Distancia = Abs(wp1.X - wp2.X) + Abs(wp1.Y - wp2.Y) + (Abs(wp1.map - wp2.map) * 100)
Distance = Sqr(((Y1 - Y2) ^ 2 + (X1 - X2) ^ 2))
```
`Distancia`: Manhattan + 100 por mapa distinto (Long). `Distance`: euclídea, Double (args Variant).

### 0.4 GetTickCount
`Declares.bas:1527`: `Declare Function GetTickCount Lib "kernel32" () As Long` (u32 de Windows reinterpretado como i32). Casi todo el código usa `GetTickCount() And &H7FFFFFFF` (31 bits). Ver rarezas en §10 y §5.4.

---

## 1. Constantes de estadísticas (`Declares.bas`)

| Constante | Valor | Línea |
|---|---|---|
| `STAT_MAXELV` (Byte) | 50 | `Declares.bas:579` |
| `STAT_MAXHP` (Integer) | 999 | `:580` |
| `STAT_MAXSTA` | 999 | `:581` |
| `STAT_MAXMAN` | 9999 | `:582` |
| `STAT_MAXHIT_UNDER36` (Byte) | 99 | `:583` |
| `STAT_MAXHIT_OVER36` | 999 | `:584` |
| `STAT_MAXDEF` | 99 | `:585` |
| `MAXREP` | 6000000 | `:270` |
| `MAXORO` | 90000000 | `:271` |
| `MAXEXP` (Long) | 199999999 | `:272` |
| `MAXUSERMATADOS` | 65000 | `:274` |
| `MAXATRIBUTOS` / `MINATRIBUTOS` | 35 / 6 | `:276-277` |
| `NUMSKILLS` / `NUMATRIBUTOS` / `NUMCLASES` / `NUMRAZAS` | 27 / 5 / 18 / 6 | `:340,344,348,352` |
| `MAXSKILLPOINTS` (Byte) | 100 | `:356` |
| `MAXMASCOTAS` | 3 | `:375` |
| `LimiteNewbie` (Byte) | 12 | `:144` |
| `MIN_APUÑALAR` | 10 | `:334` |
| `TIEMPO_INICIOMEDITAR` | 2000 (no usado en el alcance) | `:156` |
| `AumentoSTDef` | 15 | `:444` |
| `AumentoSTLadron` | 18 (=15+3) | `:445` |
| `AumentoSTMago` | 14 (=15−1) | `:446` |
| `AumentoSTLeñador` | 38 (=15+23) | `:447` |
| `AumentoSTPescador` | 35 (=15+20) | `:448` |
| `AumentoSTMinero` | 40 (=15+25) | `:449` |
| `AdicionalHPGuerrero` / `AdicionalHPCazador` | 2 / 1 (no usados) | `:441-442` |
| `EsfuerzoTalarGeneral` / `EsfuerzoTalarLeñador` | 4 / 2 | `:247-248` |
| `EsfuerzoPescarPescador` / `EsfuerzoPescarGeneral` | 1 / 3 | `:250-251` |
| `EsfuerzoExcavarMinero` / `EsfuerzoExcavarGeneral` | 2 / 5 | `:253-254` |
| `vlASALTO`,`vlASESINO`,`vlCAZADOR`,`vlNoble`,`vlLadron`,`vlProleta` | 100,1000,5,5,25,2 (no usados en el alcance; reputación antigua) | `:378-383` |
| `Leña` / `LingoteHierro/Plata/Oro` | 58 / 386,387,388 | `:279-282` |
| `HACHA_LEÑADOR`, `PIQUETE_MINERO`, `SERRUCHO_CARPINTERO`, `MARTILLO_HERRERO` | 127, 187, 198, 389 | `:288-298` |
| `FOGATA_APAG` / `FOGATA` | 136 / 63 | `:292-293` |
| `RED_PESCA` / `CAÑA_PESCA` | 543 / 138 | `:300-301` |
| `Pescado`; `PESCADO1..4` | 139; 139, 544, 545, 546 | `:391-398` |
| `iCuerpoMuerto` / `iCabezaMuerto` | 8 / 500 | `:386-387` |
| `iFragataFantasmal/Real/Caos` | 87 / 190 / 189 | `:62-64` |
| `FLAUTAMAGICA` / `SACRI` | 208 / 1081 | `:165,164` |
| `XWindow`/`YWindow` | 17 / 13 | `:462-463` |

Tipos de `UserStats` (`Declares.bas:944-978`): `GLD, Banco: Long`; `MaxHP, MinHP, MaxSta, MinSta, MaxMAN, MinMAN, MaxHIT, MinHIT, MaxHam, MinHam, MaxAGU, MinAGU, def: Integer`; **`Exp: Double`**; `ELV: Byte`; `ELU: Long`; `UserSkills(1..27), UserAtributos(1..5), UserAtributosBackUP: Byte`; `SkillPts: Integer`.
Contadores (`Declares.bas:1084-1131`): `HPCounter, STACounter, Frio, Lava, COMCounter, AGUACounter, Veneno, Paralisis, Ceguera, Invisibilidad, TiempoOculto: Integer`; `IdleCount, IntervaloMeditar, IntervaloRevive, Timer*: Long`; `Salir: Integer`.

Enums relevantes: `eClass` (`Declares.bas:95-114`): Clerigo=1, Mago=2, Guerrero=3, Asesino=4, Ladron=5, Bardo=6, Druida=7, Gladiador=8, Paladin=9, Cazador=10, Pescador=11, Herrero=12, Leñador=13, Minero=14, Carpintero=15, Sastre=16, Mercenario=17, nigromante=18. `eRaza` (`:121-128`): Humano=1, Elfo, Drow, Gnomo, Enano, Orco. `eSkill` (`:401-429`): Tacticas=1 … Equitacion=27 (Meditar=10, Ocultarse=11, Domar=12, Robar=14, Supervivencia=16, Pesca=18, Mineria=19, Talar=20, Herreria=22, Carpinteria=23, Navegacion=26). `eTrigger` (`:193-201`): BAJOTECHO=1, trigger_2=2, POSINVALIDA=3, ZONASEGURA=4, ANTIPIQUETE=5, ZONAPELEA=6.

---

## 2. Creación de personaje (`TCP.bas:284-471`, fuera del alcance pero pedido)

### 2.1 Atributos (“dados”)
`TCP.bas:332-342`
```vb
UserList(UserIndex).Stats.UserAtributos(eAtributos.Fuerza) = Fuerza + ModRaza(UserRaza).Fuerza
UserList(UserIndex).Stats.UserAtributos(eAtributos.Agilidad) = Agilidad + ModRaza(UserRaza).Agilidad
UserList(UserIndex).Stats.UserAtributos(eAtributos.Inteligencia) = Inteligencia + ModRaza(UserRaza).Inteligencia
UserList(UserIndex).Stats.UserAtributos(eAtributos.Carisma) = Carisma + ModRaza(UserRaza).Carisma
UserList(UserIndex).Stats.UserAtributos(eAtributos.Constitucion) = Constitucion + ModRaza(UserRaza).Constitucion
'Tiró los dados antes de llegar acá??
If UserList(UserIndex).Stats.UserAtributos(eAtributos.Fuerza) = 0 Then
```
- `atributo = dado_cliente (Byte) + ModRaza (Single)` → Single → Byte (banker's; valores enteros).
- ⚠ RAREZA: **no hay tirada de dados en el servidor**. Los 5 valores llegan del cliente (`Protocol.bas:1402-1406`, `ReadByte`) y sólo se valida que Fuerza final ≠ 0. No hay límite superior ni `MINATRIBUTOS/MAXATRIBUTOS`.
- ⚠ Overflow: si `dado + ModRaza < 0` (p.ej. Gnomo Fuerza −5 con dado < 5) ⇒ asignación a Byte → error 6 (no hay `On Error` en `ConnectNewUser`; lo atrapa el handler de `HandleLoginNewChar`).
- `ModRaza` (`Balance.dat [MODRAZA]`, cargado `FileIO.bas:620-626`, tipo Single `Declares.bas:901-907`):

| Raza | Fue | Agi | Int | Car | Con |
|---|---|---|---|---|---|
| Humano | +2 | +1 | +1 | 0 | +2 |
| Elfo | 0 | +3 | +3 | +2 | 0 |
| Drow | +1 | 0 | +2 | −1 | +1 |
| Enano | +3 | −1 | −7 | −1 | +4 |
| Gnomo | −5 | +2 | +4 | 0 | −1 |
| Orco | +5 | −2 | −6 | −4 | +3 |

### 2.2 Skills iniciales
`TCP.bas:344-355`
```vb
For LoopC = 1 To NUMSKILLS
    UserList(UserIndex).Stats.UserSkills(LoopC) = skills(LoopC - 1)
    totalskpts = totalskpts + Abs(UserList(UserIndex).Stats.UserSkills(LoopC))
Next LoopC
If totalskpts > 10 Then  ' -> LogHackAttemp, BorrarUsuario, CloseSocket
```
Suma de skills enviada por el cliente ≤ 10 (total Long).

### 2.3 HP / Stamina / Hambre / Sed / Maná / Golpe / Oro / Nivel iniciales
`TCP.bas:368-416`
```vb
Dim MiInt As Long
MiInt = RandomNumber(1, UserList(UserIndex).Stats.UserAtributos(eAtributos.Constitucion) \ 3)
UserList(UserIndex).Stats.MaxHP = 15 + MiInt
UserList(UserIndex).Stats.MinHP = 15 + MiInt
MiInt = RandomNumber(1, UserList(UserIndex).Stats.UserAtributos(eAtributos.Agilidad) \ 6)
If MiInt = 1 Then MiInt = 2
UserList(UserIndex).Stats.MaxSta = 20 * MiInt
UserList(UserIndex).Stats.MinSta = 20 * MiInt
UserList(UserIndex).Stats.MaxAGU = 100 : MinAGU = 100
UserList(UserIndex).Stats.MaxHam = 100 : MinHam = 100
If UserClase = eClass.Mago Then
    MiInt = UserList(UserIndex).Stats.UserAtributos(eAtributos.Inteligencia) * 3
    MaxMAN = MiInt : MinMAN = MiInt
ElseIf Clerigo Or Druida Or Bardo Or Asesino Or nigromante Then
    MaxMAN = 50 : MinMAN = 50
ElseIf Guerrero Or Cazador Then
    MinMAN = 0 : MaxMAN = 0
End If
If Mago/Clerigo/Druida/Bardo/Asesino/nigromante Then UserHechizos(1) = 2
MaxHIT = 2 : MinHIT = 1
GLD = 39700
Exp = 0 : ELU = 300 : ELV = 1
```
(Se compactó la sintaxis de las asignaciones dobles; el original es una asignación por línea.)
- `HP = 15 + U[1, Con\3]` (`\` entero; si Con<3 → rango vacío → 1).
- `Sta = 20 * max(2, U[1, Agi\6])` (si sale 1 se fuerza 2).
- Maná: Mago `Int*3`; Clérigo/Druida/Bardo/Asesino/Nigromante 50; Guerrero/Cazador 0; el resto (Paladín, Ladrón, Gladiador, trabajadores, Mercenario, Sastre) **no se asigna** → queda el valor del slot (normalmente 0 tras reset).
- Oro inicial 39700 (hardcodeado). ELU inicial 300.

### 2.4 Inventario inicial
`TCP.bas:419-461`: `NroItems = 6`. Slot1: obj 854 ×1; Slot2: 879 ×1; Slot3: 574 ×1 (registrado como arma equipada: `WeaponEqpObjIndex = 574`, `WeaponEqpSlot = 3`, aunque `.Equipped = 0` ⚠ RAREZA); Slot4: ropa por raza ×1 equipada (Humano 463, Elfo 464, Drow 465, Enano 240, Orco 465, Gnomo 240); Slot5: obj 37 ×100; Slot6: obj 38 ×100.

---

## 3. Experiencia y subida de nivel

### 3.1 CheckUserLevel — `Modulo_UsUaRiOs.bas:326-638`
Variables: `Pts, AumentoHIT, AumentoMANA, AumentoSTA, AumentoHP, aux: Integer`; `Promedio: Double`; `DistVida(1 To 5): Integer` (`:341-350`).

**Bucle y ELU** (`:356-409`):
```vb
If UserList(UserIndex).Stats.ELV >= STAT_MAXELV Then
    UserList(UserIndex).Stats.Exp = 0
    UserList(UserIndex).Stats.ELU = 0
    Exit Sub
End If
With UserList(UserIndex)
    Do While .Stats.Exp >= .Stats.ELU
        If .Stats.ELV >= STAT_MAXELV Then
            .Stats.Exp = 0
            .Stats.ELU = 0
            Exit Sub
        End If
        ...
        If .Stats.ELV = 1 Then
            Pts = 10
        Else
            'For multiple levels being rised at once
            Pts = Pts + 5
        End If
        .Stats.ELV = .Stats.ELV + 1
        .Stats.Exp = .Stats.Exp - .Stats.ELU
        If .Stats.ELV < 15 Then
            .Stats.ELU = .Stats.ELU * 1.4
        ElseIf .Stats.ELV < 21 Then
            .Stats.ELU = .Stats.ELU * 1.35
        ElseIf .Stats.ELV < 33 Then
            .Stats.ELU = .Stats.ELU * 1.3
        ElseIf .Stats.ELV < 41 Then
            .Stats.ELU = .Stats.ELU * 1.225
        ElseIf .Stats.ELV = 50 Then
            .Stats.ELU = 0
            .Stats.Exp = 0
        Else
            .Stats.ELU = .Stats.ELU * 1.25
        End If
        If UserList(UserIndex).Stats.ELV > 50 Then
            ... WriteUpdateUserStats : Exit Sub
        End If
```
- Multiplicador según el **nivel nuevo** (ya incrementado): 2–14 ×1.4; 15–20 ×1.35; 21–32 ×1.3; 33–40 ×1.225; 41–49 ×1.25; 50 → ELU=0, Exp=0.
- `ELU (Long) = round_half_even(ELU_prev (f64) * k)`.
- Exp es Double; `Exp -= ELU` conserva el excedente.
- Skill points: primer nivel subido desde ELV=1 da 10; cada nivel adicional en la misma llamada +5. Si se sube desde ELV≥2, el primer nivel da 5 (Pts arranca en 0 → `0+5`). Se suman a `SkillPts` al final (`:621-629`).

Tabla ELU resultante (ELU para pasar del nivel N al N+1, partiendo de 300 en nivel 1; calculada con f64 + half-even):

| N | ELU | N | ELU | N | ELU | N | ELU | N | ELU |
|---|---|---|---|---|---|---|---|---|---|
| 1 | 300 | 11 | 8673 | 21 | 187287 | 31 | 2581913 | 41 | 21275696 |
| 2 | 420 | 12 | 12142 | 22 | 243473 | 32 | 3356487 | 42 | 26594620 |
| 3 | 588 | 13 | 16999 | 23 | 316515 | 33 | 4111697 | 43 | 33243275 |
| 4 | 823 | 14 | 23799 | 24 | 411470 | 34 | 5036829 | 44 | 41554094 |
| 5 | 1152 | 15 | 32129 | 25 | 534911 | 35 | 6170116 | 45 | 51942618 |
| 6 | 1613 | 16 | 43374 | 26 | 695384 | 36 | 7558392 | 46 | 64928272 |
| 7 | 2258 | 17 | 58555 | 27 | 903999 | 37 | 9259030 | 47 | 81160340 |
| 8 | 3161 | 18 | 79049 | 28 | 1175199 | 38 | 11342312 | 48 | 101450425 |
| 9 | 4425 | 19 | 106716 | 29 | 1527759 | 39 | 13894332 | 49 | 126813031 |
| 10 | 6195 | 20 | 144067 | 30 | 1986087 | 40 | 17020557 | 50 | 0 |

(Sólo vale para ELU “limpio”; el ELU persistido en el .chr puede diferir por /PERDON u otros cambios externos.)

⚠ RAREZA (nivel 50): al llegar a ELV=50 se pone ELU=0, Exp=0 y se aplican las ganancias de HP/etc. normalmente; luego el `Do While` reevalúa `0 >= 0` (verdadero), entra, ve `ELV >= STAT_MAXELV` y hace `Exit Sub` **antes** de sumar `Pts` (`:621-629`), antes del chequeo de newbie (`:612-618`) y sin `WriteUpdateUserStats` (`:633`). ⇒ Los skillpoints de todos los niveles subidos en la llamada que alcanza el 50 se pierden. La rama `ELV > 50` (`:405-409`) es inalcanzable.

**Ganancia de HP** (`:411-463`):
```vb
Promedio = ModVida(.Clase) - (21 - .Stats.UserAtributos(eAtributos.Constitucion)) * 0.5
aux = RandomNumber(0, 100)
If Promedio - Int(Promedio) = 0.5 Then
    'Es promedio semientero
    DistVida(1) = DistribucionSemienteraVida(1)
    DistVida(2) = DistVida(1) + DistribucionSemienteraVida(2)
    DistVida(3) = DistVida(2) + DistribucionSemienteraVida(3)
    DistVida(4) = DistVida(3) + DistribucionSemienteraVida(4)
    If aux <= DistVida(1) Then
        AumentoHP = Promedio + 1.5
    ElseIf aux <= DistVida(2) Then
        AumentoHP = Promedio + 0.5
    ElseIf aux <= DistVida(3) Then
        AumentoHP = Promedio - 0.5
    Else
        AumentoHP = Promedio - 1.5
    End If
Else
    If .Clase = eClass.Mago Then
        If aux <= 33 Then
            AumentoHP = Promedio + 1
        ElseIf aux <= 66 Then
            AumentoHP = Promedio
        Else
            AumentoHP = Promedio - 1
        End If
    Else
        DistVida(1) = DistribucionSemienteraVida(1)
        DistVida(2) = DistVida(1) + DistribucionEnteraVida(2)
        DistVida(3) = DistVida(2) + DistribucionEnteraVida(3)
        DistVida(4) = DistVida(3) + DistribucionEnteraVida(4)
        DistVida(5) = DistVida(4) + DistribucionEnteraVida(5)
        If aux <= DistVida(1) Then
            AumentoHP = Promedio + 2
        ElseIf aux <= DistVida(2) Then
            AumentoHP = Promedio + 1
        ElseIf aux <= DistVida(3) Then
            AumentoHP = Promedio
        ElseIf aux <= DistVida(4) Then
            AumentoHP = Promedio - 1
        Else
            AumentoHP = Promedio - 2
        End If
    End If
End If
```
- `Promedio = ModVida[clase] − (21 − Con)·0.5` (f64; `21 − Con` en Integer). `aux ∈ [0,100]` (101 valores).
- “Semientero” sólo si la parte fraccionaria es exactamente 0.5 (comparación f64 exacta). En cualquier otro caso (entero **o** fracción tipo .2/.7) va a la rama “entera”.
- `AumentoHP (Integer) = round_half_even(Promedio ± k)`. Con fracciones no-.5 (p.ej. Asesino 8.7) el redondeo decide.
- Con `Balance.dat` actual (S1..S4=25; E1..E5=20): semientero → `aux≤25` (26/101) +1.5, `≤50` (25/101) +0.5, `≤75` −0.5, resto (25/101) −1.5. Entero (no Mago) → `aux≤25` (26/101) +2, `≤45` (20/101) +1, `≤65` 0, `≤85` −1, resto (15/101) −2. Mago entero → `≤33` (34/101) +1, `≤66` (33/101) 0, resto (34/101) −1.
- ⚠ RAREZA: en la rama entera `DistVida(1)` usa `DistribucionSemienteraVida(1)` (25) en vez de `DistribucionEnteraVida(1)` (20) (`:445`). Distribución resultante sesgada (suma 105 → último bucket 15).
- `ModVida` (`Balance.dat [MODVIDA]`, Double, `FileIO.bas:629-631`; claves por `ListaClases`, `General.bas:280-297`): Guerrero 10, Cazador 10, Paladin 9.5, Asesino 8.7, Ladron 7, Clerigo 8.6, Bardo 8.1, Mago 7, Druida 8.2, Minero 6.5, Leñador 6.5, Pescador 6.5, Herrero 6.5, Carpintero 6.5, Gladiador 9.9, Nigromante 7.5.
- ⚠ RAREZA: `Mercenario` y `Sastre` **no existen** en `Balance.dat` ⇒ `val("") = 0` ⇒ `ModVida = 0` ⇒ `Promedio = −(21−Con)/2` (negativo con Con<21) ⇒ **pierden MaxHP al subir de nivel** (`MaxHP` puede incluso volverse negativo). Las entradas `Bandido`/`Pirata` de Balance.dat no se usan.

**Golpe / Maná / Stamina por clase** (`:465-540`):

| Clase | AumentoHIT | AumentoMANA (Integer, half-even) | AumentoSTA |
|---|---|---|---|
| Guerrero | ELV>35 ? 2 : 3 | 0 | 15 |
| Cazador | ELV>35 ? 2 : 3 | 0 | 15 |
| Mercenario | 3 | 0 | 15 |
| Paladin | ELV>35 ? 1 : 3 | `Int` | 15 |
| Ladron | 1 | 0 | 18 |
| Mago | 1 | `2.7 * Int` | 14 |
| Leñador | 2 | 0 | 38 |
| Minero | 2 | 0 | 40 |
| Pescador | 1 | 0 | 35 |
| Clerigo | 2 | `2 * Int` | 15 |
| Druida | 2 | `2.2 * Int` | 15 |
| Asesino | ELV>35 ? 1 : 3 | `0.95 * Int` | 15 |
| Bardo | 2 | `2 * Int` | 15 |
| Gladiador | ELV>35 ? 2 : 3 | 0 | 15 |
| nigromante | 2 | `2.4 * Int` | 15 |
| Herrero, Carpintero, resto (Sastre) | 2 | 0 | 15 |

`Int` = `UserAtributos(Inteligencia)` actual (incluye efecto de poción si está activa). `ELV` ya es el nivel nuevo. Casos .5 exactos con half-even: Mago Int 15 → 40.5→**40**, Int 25 → 67.5→**68**, Int 35 → 94.5→**94**; Asesino Int 10 → 9.5→**10**, Int 30 → 28.5→**28**.

**Aplicación y topes** (`:543-591`):
```vb
.Stats.MaxHP = .Stats.MaxHP + AumentoHP
If .Stats.MaxHP > STAT_MAXHP Then .Stats.MaxHP = STAT_MAXHP
.Stats.MaxSta = .Stats.MaxSta + AumentoSTA
If .Stats.MaxSta > STAT_MAXSTA Then .Stats.MaxSta = STAT_MAXSTA
.Stats.MaxMAN = .Stats.MaxMAN + AumentoMANA
If .Stats.MaxMAN > STAT_MAXMAN Then .Stats.MaxMAN = STAT_MAXMAN
.Stats.MaxHIT = .Stats.MaxHIT + AumentoHIT
If .Stats.ELV < 36 Then
    If .Stats.MaxHIT > STAT_MAXHIT_UNDER36 Then .Stats.MaxHIT = STAT_MAXHIT_UNDER36
Else
    If .Stats.MaxHIT > STAT_MAXHIT_OVER36 Then .Stats.MaxHIT = STAT_MAXHIT_OVER36
End If
.Stats.MinHIT = .Stats.MinHIT + AumentoHIT   ' mismos topes
...
.Stats.MinHP = .Stats.MaxHP
```
- Sólo tope superior (no inferior). Al subir de nivel HP se llena; Sta/Maná **no** se rellenan.
- Nivel 25 (`:597-607`): si el clan tiene alineación `"Legión oscura"` o `"Armada Real"` → expulsado del clan.
- Fin (`:612-618`): si dejó de ser newbie (`ELV > 12`) → `QuitarNewbieObj` y, si el mapa tiene `Restringir="NEWBIE"`, warp a (1,50,50).

### 3.2 Fuentes de experiencia en el alcance
- **Subir skill**: +50 Exp por cada punto de skill ganado naturalmente (`Modulo_UsUaRiOs.bas:1083-1084`), tope `MAXEXP`, y llama a `CheckUserLevel`.
- **Matar usuario** `ActStats` (`Modulo_UsUaRiOs.bas:38-70`):
```vb
DaExp = CInt(UserList(VictimIndex).Stats.ELV) * 2
.Stats.Exp = .Stats.Exp + DaExp
If .Stats.Exp > MAXEXP Then .Stats.Exp = MAXEXP
```
`Exp += 2·ELV_víctima` (Integer). No llama a `CheckUserLevel` (la subida ocurre en el próximo evento que lo invoque).
⚠ RAREZA (`:54-61`): `EraCriminal = criminal(attacker)` se calcula e inmediatamente se compara con `criminal(attacker)` → nunca difiere → `RefreshCharStatus` jamás se llama desde aquí.
- NPCs: `CalcularDarExp` (`SistemaCombate.bas:1352`, fuera de alcance). Apuñalar a NPC da exp por `daño*2` (§8.10).
- Muerte en party: `mdParty.ObtenerExito(UserIndex, ELV * -10 * CantMiembros, ...)` (`Modulo_UsUaRiOs.bas:1281-1283`) — penalización de exp de party (Integer: `Byte * Integer`).

### 3.3 Newbie
`GameLogic.bas:39-41`: `EsNewbie = ELV <= LimiteNewbie` (12).

---

## 4. Skills: subida natural

### 4.1 SubirSkill — `Modulo_UsUaRiOs.bas:1050-1093`
```vb
If .flags.Hambre = 0 And .flags.Sed = 0 Then
    If .Stats.UserSkills(Skill) = MAXSKILLPOINTS Then Exit Sub
    Dim Lvl As Integer
    Lvl = .Stats.ELV
    If Lvl > UBound(LevelSkill) Then Lvl = UBound(LevelSkill)
    If .Stats.UserSkills(Skill) >= LevelSkill(Lvl).LevelValue Then Exit Sub
    Dim Prob As Integer
    If Lvl <= 3 Then
        Prob = 25
    ElseIf Lvl > 3 And Lvl < 6 Then
        Prob = 35
    ElseIf Lvl >= 6 And Lvl < 10 Then
        Prob = 40
    ElseIf Lvl >= 10 And Lvl < 20 Then
        Prob = 45
    Else
        Prob = 50
    End If
    If RandomNumber(1, Prob) = 7 Then
        .Stats.UserSkills(Skill) = .Stats.UserSkills(Skill) + 1
        .Stats.Exp = .Stats.Exp + 50
        If .Stats.Exp > MAXEXP Then .Stats.Exp = MAXEXP
        Call WriteUpdateExp(UserIndex)
        Call CheckUserLevel(UserIndex)
    End If
End If
```
- Requiere no tener hambre ni sed. Prob de subir = 1/Prob: niveles 1–3: 1/25; 4–5: 1/35; 6–9: 1/40; 10–19: 1/45; ≥20: 1/50.
- Tope por nivel `LevelSkill(ELV)` (`General.bas:221-270`, hardcodeado; `UBound = 50`, `Declares.bas:1503`):

| ELV | máx | ELV | máx | ELV | máx | ELV | máx |
|---|---|---|---|---|---|---|---|
| 1 | 3 | 11 | 27 | 21 | 53 | 31 | 77 |
| 2 | 5 | 12 | 30 | 22 | 55 | 32 | 80 |
| 3 | 7 | 13 | 33 | 23 | 57 | 33 | 83 |
| 4 | 10 | 14 | 35 | 24 | 60 | 34 | 85 |
| 5 | 13 | 15 | 37 | 25 | 63 | 35 | 87 |
| 6 | 15 | 16 | 40 | 26 | 65 | 36 | 90 |
| 7 | 17 | 17 | 43 | 27 | 67 | 37 | 93 |
| 8 | 20 | 18 | 45 | 28 | 70 | 38 | 95 |
| 9 | 23 | 19 | 47 | 29 | 73 | 39 | 97 |
| 10 | 25 | 20 | 50 | 30 | 75 | 40–50 | 100 |

(Los skillpoints asignados manualmente con `SkillPts` no pasan por este tope.)

### 4.2 Navegación / Equitación (requisitos)
- `DoNavega` (`Trabajo.bas:117-126`):
```vb
Dim ModNave As Long
ModNave = ModNavegacion(UserList(UserIndex).Clase)
If UserList(UserIndex).Stats.UserSkills(eSkill.Navegacion) / ModNave < Barco.MinSkill Then
```
`ModNavegacion` (`Trabajo.bas:529-540`, Single): Mercenario 1, Pescador 1.2, resto 2.3.
⚠ RAREZA: `ModNave` es **Long** ⇒ 1.2→1 y 2.3→2 (half-even). Requisito efectivo: `skill / {1,1,2} >= MinSkill` (división f64).
- `DoEquita` (`Trabajo.bas:180`): `UserSkills(Equitacion) < ObjData(Obj).MinSkill` → no puede. No monta si `Trigger >= 20` (`:186`).
- Fundición (`Trabajo.bas:231`): `MinSkill <= UserSkills(Mineria) / ModFundicion(clase)`; `ModFundicion` (Single, `:543-554`): Minero 1, Herrero 1.2, resto 3 (aquí sí se usa el Single, sin truncar).
- `ModCarpinteria` (`:556-565`), `ModHerreriA` (`:567-577`), `ModDomar` (`:579-590`) están definidas pero **no se usan** en ningún lado.

---

## 5. Regeneración, hambre/sed, efectos por tick

Todas estas rutinas se llaman desde `GameTimer_Timer` (`frmMain.frm:532-674`), **una vez por tick de 40 ms** por usuario logueado (ver §11). Patrón común de contador:
`If counter < N Then counter += 1 Else (acción; counter = 0)` ⇒ la acción ocurre **cada N+1 ticks**.

Valores de `Server.ini` (ticks): `SanaIntervaloSinDescansar=1600`, `StaminaIntervaloSinDescansar=10`, `SanaIntervaloDescansar=100`, `StaminaIntervaloDescansar=5`, `IntervaloSed=6000`, `IntervaloHambre=6500`, `IntervaloVeneno=500`, `IntervaloParalizado=500`, `IntervaloInvisible=500`, `IntervaloOculto=500`, `IntervaloFrio=15` (variables `Integer`, `Admin.bas:51-66`).

### 5.1 Orden de llamadas en el tick (`frmMain.frm:552-652`)
1. `DoTileEvents` (teleports).
2. Si `Paralizado=1` → `EfectoParalisisUser`; si `Ceguera=1 Or Estupidez` → `EfectoCegueEstu`.
3. Si vivo: `EfectoLava` (sólo `Privilegios And User`), `EfectoFrio` (si `Desnudo<>0` y User), `DoMeditar` (si meditando), `EfectoVeneno` (si envenenado y User), `EfectoInvisibilidad` / `DoPermanecerOculto` (si no `AdminInvisible`), `DuracionPociones`, `HambreYSed`.
4. Si `Hambre=0 And Sed=0`: si llueve (`Lloviendo`) sólo regenera si **no** está a la intemperie; usa intervalos “Descansar” o “SinDescansar” según `flags.Descansar`. `Sanar` y luego `RecStamina`. Si descansando y `MaxHP=MinHP And MaxSta=MinSta` → deja de descansar.
5. `TiempoInvocacion` si tiene mascotas. Si muerto: `DoResucitar` si `Resucitando`.

### 5.2 Sanar (HP) — `General.bas:1184-1206`
```vb
If MapData(...).Trigger = 1 And _
   MapData(...).Trigger = 2 And _
   MapData(...).Trigger = 4 Then Exit Sub
Dim mashit As Integer
If UserList(UserIndex).Stats.MinHP < UserList(UserIndex).Stats.MaxHP Then
    If UserList(UserIndex).Counters.HPCounter < Intervalo Then
        UserList(UserIndex).Counters.HPCounter = UserList(UserIndex).Counters.HPCounter + 1
    Else
        mashit = RandomNumber(2, Porcentaje(UserList(UserIndex).Stats.MaxSta, 5))
        UserList(UserIndex).Counters.HPCounter = 0
        UserList(UserIndex).Stats.MinHP = UserList(UserIndex).Stats.MinHP + mashit
        If UserList(UserIndex).Stats.MinHP > UserList(UserIndex).Stats.MaxHP Then UserList(UserIndex).Stats.MinHP = UserList(UserIndex).Stats.MaxHP
        Call WriteConsoleMsg(1, UserIndex, "Has sanado.", FontTypeNames.FONTTYPE_INFO)
        EnviarStats = True
    End If
End If
```
- Cada `Intervalo+1` ticks: `HP += U[2, Porcentaje(MaxSta, 5)]`, tope MaxHP. Sin descansar: 1601 ticks (~64 s); descansando: 101 ticks (~4 s).
- ⚠ RAREZA: la regeneración de **HP usa MaxSta** (no MaxHP).
- ⚠ RAREZA: la condición de trigger (`=1 And =2 And =4`) es imposible ⇒ nunca sale ⇒ se regenera en cualquier trigger.
- Si `Porcentaje(MaxSta,5) < 2` ⇒ rango vacío/negativo ⇒ siempre 2 (ver §0.1).

### 5.3 RecStamina — `General.bas:1084-1108`
```vb
(misma condición imposible de Trigger 1 And 2 And 4)
Dim massta As Integer
If UserList(UserIndex).Stats.MinSta < UserList(UserIndex).Stats.MaxSta And Not UserList(UserIndex).flags.Entrenando = 1 Then
    If UserList(UserIndex).Counters.STACounter < Intervalo Then
        UserList(UserIndex).Counters.STACounter = UserList(UserIndex).Counters.STACounter + 1
    Else
        EnviarStats = True
        UserList(UserIndex).Counters.STACounter = 0
        If UserList(UserIndex).flags.Desnudo Then Exit Sub 'Desnudo no sube energía. (ToxicWaste)
        massta = RandomNumber(1, Porcentaje(UserList(UserIndex).Stats.MaxSta, 5))
        UserList(UserIndex).Stats.MinSta = UserList(UserIndex).Stats.MinSta + massta
        If UserList(UserIndex).Stats.MinSta > UserList(UserIndex).Stats.MaxSta Then
            UserList(UserIndex).Stats.MinSta = UserList(UserIndex).Stats.MaxSta
        End If
    End If
End If
```
- Cada `Intervalo+1` ticks (sin descansar 11 ticks ≈ 0.44 s; descansando 6 ticks ≈ 0.24 s): `Sta += U[1, Porcentaje(MaxSta,5)]`, tope MaxSta. Desnudo: consume el ciclo pero no recupera (y `EnviarStats=True` igual). Entrenando=1 no recupera.

### 5.4 Meditación — `Trabajo.bas:1352-1431`
```vb
UserList(UserIndex).Counters.IdleCount = 0
Dim TActual As Long
TActual = GetTickCount() And &H7FFFFFFF
If TActual - UserList(UserIndex).Counters.IntervaloMeditar < 540 Then
    Exit Sub
Else
    UserList(UserIndex).Counters.IntervaloMeditar = GetTickCount()
End If
If UserList(UserIndex).Counters.bPuedeMeditar = False Then
    UserList(UserIndex).Counters.bPuedeMeditar = True
End If
If UserList(UserIndex).Stats.MinMAN >= UserList(UserIndex).Stats.MaxMAN Then Exit Sub
(... cálculo de Suerte por skill Meditar: 35/30/28/24/22/20/18/15/10/7/5 — NO SE USA ...)
cant = Porcentaje(UserList(UserIndex).Stats.MaxMAN, PorcentajeRecuperoMana)
If cant <= 0 Then cant = 1
UserList(UserIndex).Stats.MinMAN = UserList(UserIndex).Stats.MinMAN + cant
If UserList(UserIndex).Stats.MinMAN > UserList(UserIndex).Stats.MaxMAN Then _
    UserList(UserIndex).Stats.MinMAN = UserList(UserIndex).Stats.MaxMAN
Call WriteUpdateMana(UserIndex)
Call SubirSkill(UserIndex, Meditar)
```
- Cada ≥540 ms reales (hardcodeado): `MinMAN += max(1, Porcentaje(MaxMAN, PorcentajeRecuperoMana))`, tope MaxMAN; intenta subir skill Meditar. **Determinista** (el `RandomNumber` está comentado; la tabla `Suerte` es código muerto). Skill Meditar no afecta la cantidad.
- `PorcentajeRecuperoMana` (Integer, `Admin.bas:80`) = `Balance.dat [EXTRA] PorcentajeRecuperoMana=20` (`FileIO.bas:642`).
- `cant` Integer ← Long (≤ 9999·20/100, sin overflow).
- ⚠ RAREZA/overflow: se guarda `GetTickCount()` **sin máscara** pero se compara con `TActual` **enmascarado**. Si Windows lleva > 2^31 ms (~24,8 días) encendido, `IntervaloMeditar` es negativo y `TActual - IntervaloMeditar ≥ 2^31` ⇒ **Overflow (error 6)** en Long; `DoMeditar` no tiene `On Error` ⇒ salta al `hayerror` de `GameTimer` y aborta el resto del bucle de usuarios en cada tick mientras alguien medite.

### 5.5 Hambre y sed — `General.bas:1146-1182`
```vb
If Not UserList(UserIndex).flags.Privilegios And PlayerType.User Then Exit Sub
'Sed
If UserList(UserIndex).Stats.MinAGU > 0 Then
    If UserList(UserIndex).Counters.AGUACounter < IntervaloSed Then
        UserList(UserIndex).Counters.AGUACounter = UserList(UserIndex).Counters.AGUACounter + 1
    Else
        UserList(UserIndex).Counters.AGUACounter = 0
        UserList(UserIndex).Stats.MinAGU = UserList(UserIndex).Stats.MinAGU - 10
        If UserList(UserIndex).Stats.MinAGU <= 0 Then
            UserList(UserIndex).Stats.MinAGU = 0
            UserList(UserIndex).flags.Sed = 1
        End If
        fenviarAyS = True
    End If
End If
'hambre  (idéntico con MinHam, COMCounter, IntervaloHambre, flags.Hambre)
```
- `(Not Privilegios) And User` ⇒ sale si el bit `User` (&H1) no está (GMs sin bit User no tienen hambre/sed).
- Sed: −10 cada 6001 ticks (~240 s); hambre: −10 cada 6501 ticks (~260 s). Al llegar a 0 → flag Hambre/Sed=1 (bloquea regeneración y subida de skills). No se reduce si ya está en 0. No hay daño por hambre/sed.

### 5.6 Veneno — `General.bas:1110-1124`
```vb
If UserList(UserIndex).Counters.Veneno < IntervaloVeneno Then
  UserList(UserIndex).Counters.Veneno = UserList(UserIndex).Counters.Veneno + 1
Else
  UserList(UserIndex).Counters.Veneno = 0
  N = RandomNumber(1, 5)
  UserList(UserIndex).Stats.MinHP = UserList(UserIndex).Stats.MinHP - N
  If UserList(UserIndex).Stats.MinHP < 1 Then Call UserDie(UserIndex)
  Call WriteUpdateHP(UserIndex)
End If
```
Cada 501 ticks (~20 s): `HP -= U[1,5]`; si < 1 → muere. ⚠ RAREZA: no clampa MinHP a 0 antes de `UserDie` (UserDie lo pone en 0 igualmente, `Modulo_UsUaRiOs.bas:1137`). Veneno no expira solo.

### 5.7 Frío (desnudo) — `General.bas:968-995`
```vb
Dim modifi As Integer
If UserList(UserIndex).Counters.Frio < IntervaloFrio Then
    UserList(UserIndex).Counters.Frio = UserList(UserIndex).Counters.Frio + 1
Else
    If MapInfo(UserList(UserIndex).Pos.map).Terreno = Nieve Then
        modifi = Porcentaje(UserList(UserIndex).Stats.MaxHP, 5)
        UserList(UserIndex).Stats.MinHP = UserList(UserIndex).Stats.MinHP - modifi
        If UserList(UserIndex).Stats.MinHP < 1 Then
            UserList(UserIndex).Stats.MinHP = 0
            Call UserDie(UserIndex)
        End If
        Call WriteUpdateHP(UserIndex)
    Else
        modifi = Porcentaje(UserList(UserIndex).Stats.MaxSta, 5)
        Call QuitarSta(UserIndex, modifi)
        Call WriteUpdateSta(UserIndex)
    End If
    UserList(UserIndex).Counters.Frio = 0
End If
```
- Sólo se invoca si `flags.Desnudo <> 0` y es User (`frmMain.frm:563`). Cada 16 ticks (~0.64 s): en mapa `Terreno="NIEVE"` (`Declares.bas:219`) `HP -= Porcentaje(MaxHP,5)` (puede matar); en cualquier otro terreno `Sta -= Porcentaje(MaxSta,5)` (mín 0).
- No existe efecto de calor/desierto.
- Desnudo: `DarCuerpoDesnudo` (`General.bas:34-78`) pone `flags.Desnudo=1` y cuerpo por género/raza: H: Humano 21, Drow 32, Elfo 21, Gnomo 53, Enano 53, Orco 248; M: Humano 39, Drow 40, Elfo 259, Gnomo 60, Enano 60, Orco 249.

### 5.8 Lava — `General.bas:997-1021`
```vb
If UserList(UserIndex).Counters.Lava < IntervaloFrio Then 'Usamos el mismo intervalo que el del frio
    UserList(UserIndex).Counters.Lava = UserList(UserIndex).Counters.Lava + 1
Else
    If HayLava(...) Then
        UserList(UserIndex).Stats.MinHP = UserList(UserIndex).Stats.MinHP - Porcentaje(UserList(UserIndex).Stats.MaxHP, 5)
        If UserList(UserIndex).Stats.MinHP < 1 Then ... MinHP = 0 : UserDie
        Call WriteUpdateHP(UserIndex)
    End If
    UserList(UserIndex).Counters.Lava = 0
End If
```
Cada 16 ticks: si el tile tiene `Graphic(1)` en 5837..5852 (`HayLava`, `General.bas:116-131`) → `HP -= Porcentaje(MaxHP,5)`. `MinHP (Integer) − Long` → asignación a Integer.

### 5.9 Lluvia — `General.bas:924-952`
```vb
If MapInfo(...).Zona <> "DUNGEON" Then
    If Trigger <> 1 And Trigger <> 2 And Trigger <> 4 Then Intemperie = True
Else
    Intemperie = False
End If
...
modifi = Porcentaje(UserList(UserIndex).Stats.MaxSta, 3)
Call QuitarSta(UserIndex, modifi)
```
`EfectoLluvia`: a la intemperie `Sta -= Porcentaje(MaxSta,3)`. Lo llama `tLluvia_Timer` (§11) — ⚠ RAREZA: ese timer **nunca se habilita**, así que la lluvia sólo bloquea la regeneración a la intemperie (§5.1).

### 5.10 Invisibilidad (hechizo) — `General.bas:1024-1037`
Cada 501 ticks (~20 s) desde que se activó: `invisible = 0`, contador a 0; si no está oculto → mensaje y `SetInvisible False`.

### 5.11 Parálisis, ceguera/estupidez, pociones
- `EfectoParalisisUser` (`General.bas:1071-1082`): `If Paralisis > 0 Then Paralisis -= 1 Else Paralizado=0, Inmovilizado=0`. (Decremento por tick; la duración inicial la fija quien paraliza.)
- `EfectoCegueEstu` (`General.bas:1051-1068`): mismo patrón con `Counters.Ceguera` (comparte contador para ceguera y estupidez).
- `DuracionPociones` (`General.bas:1126-1144`): `DuracionEfecto -= 1` por tick; al llegar a 0 restaura los 5 atributos desde `UserAtributosBackUP`.
- `EfectoParalisisNpc` (`General.bas:1040-1049`): idem para NPC (llamado desde `TIMER_AI`).
- `TiempoInvocacion` (`General.bas:955-966`): por tick, `TiempoExistencia -= 1` de cada mascota con valor > 0; al llegar a 0 → `MuereNpc`.

### 5.12 Ocultarse — `Trabajo.bas:69-114`
```vb
Dim Suerte As Double
Dim res As Integer
Dim Skill As Integer
Skill = UserList(UserIndex).Stats.UserSkills(eSkill.Ocultarse)
Suerte = (((0.000002 * Skill - 0.0002) * Skill + 0.0064) * Skill + 0.1124) * 100
res = RandomNumber(1, 100)
If res <= Suerte Then
    UserList(UserIndex).flags.Oculto = 1
    Suerte = (-0.000001 * (100 - Skill) ^ 3)
    Suerte = Suerte + (0.00009229 * (100 - Skill) ^ 2)
    Suerte = Suerte + (-0.0088 * (100 - Skill))
    Suerte = Suerte + (0.9571)
    Suerte = Suerte * IntervaloOculto
    UserList(UserIndex).Counters.TiempoOculto = Suerte
    ...
    Call SubirSkill(UserIndex, Ocultarse)
Else
    (mensaje si UltimoMensaje <> 4)
End If
UserList(UserIndex).Counters.Ocultando = UserList(UserIndex).Counters.Ocultando + 1
```
- `P(éxito) = res ≤ S`, `S(s) = 100·(2e-6·s³ − 2e-4·s² + 0.0064·s + 0.1124)` (f64). Duración (ticks) `TiempoOculto = round_half_even(IntervaloOculto · (−1e-6·d³ + 9.229e-5·d² − 0.0088·d + 0.9571))`, `d = 100 − s`.
- Tabla (IntervaloOculto=500):

| skill | 0 | 10 | 20 | 30 | 40 | 50 | 60 | 70 | 80 | 90 | 100 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| S (%) | 11.24 | 15.84 | 17.64 | 17.84 | 17.64 | 18.24 | 20.84 | 26.64 | 36.84 | 52.64 | 75.24 |
| ticks | 0 | 92 | 166 | 225 | 273 | 311 | 344 | 375 | 405 | 439 | 479 |

- Sólo sube skill si tuvo éxito. Precondiciones en `Protocol.bas:2195-2224` (no navegando, no montando, no ya oculto).
- `DoPermanecerOculto` (`Trabajo.bas:36-67`), por tick:
```vb
UserList(UserIndex).Counters.TiempoOculto = UserList(UserIndex).Counters.TiempoOculto - 1
If UserList(UserIndex).Counters.TiempoOculto <= 0 Then
    UserList(UserIndex).Counters.TiempoOculto = IntervaloOculto
    If UserList(UserIndex).Clase = eClass.Cazador And UserList(UserIndex).Stats.UserSkills(eSkill.Ocultarse) > 90 Then
        If UserList(UserIndex).Invent.ArmourEqpObjIndex = 648 Or UserList(UserIndex).Invent.ArmourEqpObjIndex = 360 Then
            Exit Sub
        End If
    End If
    UserList(UserIndex).Counters.TiempoOculto = 0
    UserList(UserIndex).flags.Oculto = 0
    (si no invisible: mensaje + SetInvisible False)
End If
```
⚠ RAREZA: Cazador con skill Ocultarse > 90 y armadura 648 o 360 queda oculto **indefinidamente** (el contador se recarga a `IntervaloOculto`). Con skill 0, `TiempoOculto = 0` ⇒ al siguiente tick −1 ⇒ se desoculta enseguida. Tiene etiqueta `Errhandler` sin `On Error` (código muerto).

### 5.13 Resurrección / muerte
- `RevivirUsuario` (`Modulo_UsUaRiOs.bas:86-90`): `Resucitando=True`, `IntervaloRevive = GetTickCount` (**sin máscara**).
- `DoResucitar` (`:71-84`): `If TActual(masked) - IntervaloRevive < 5000 Then Exit Sub Else DarVida`. ⇒ resucita 5 s después. ⚠ Mismo overflow que §5.4 con uptime > 2^31 ms.
- `DarVida` (`:92-154`): `muerto=0`, `MinHP = UserAtributos(Constitucion)` con tope MaxHP; borra empollar; restaura cuerpo (barco según facción/criminal, o desnudo + cabeza original).
- Sacerdote (`Acciones.bas:102-117`): distancia ≤ 10 (`Distancia`); si `Revividor` o (`ResucitadorNewbie` y newbie) → `RevivirUsuario` si muerto y cura `MinHP = MaxHP`.

---

## 6. Muerte del usuario y caída de oro/ítems

### 6.1 UserDie — `Modulo_UsUaRiOs.bas:1101-1289`
- Si `EnDuelo=1` → warp a `AuxPos` y aviso (`:1113-1117`); si `EnDeath=1` → `RevivirUsuario` y sale (`:1119-1124`).
- `MinHP=0, MinSta=0, AtacadoPorUser=0, Envenenado=0, muerto=1, SeguroResu=True` (`:1137-1144`). Resetea NPCs que lo atacaban, parálisis, estupidez, descanso, meditación, invisibilidad/ocultamiento.
- Caída (`:1196-1203`):
```vb
If TriggerZonaPelea(UserIndex, UserIndex) <> eTrigger6.TRIGGER6_PERMITE Then
    ' << Si es newbie no pierde el inventario >>
    If Not EsNewbie(UserIndex) Or criminal(UserIndex) Then
        Call TirarTodo(UserIndex)
    Else
        Call TirarTodosLosItemsNoNewbies(UserIndex)
    End If
End If
```
- Desequipa todo; restaura atributos si había poción (`:1243-1247`); cuerpo `iCuerpoMuerto/iCabezaMuerto` o `iFragataFantasmal` si navega; desmonta; mata todas las mascotas (`MuereNpc`); `NroMascotas = 0`; penalización party (§3.2).
- `TirarTodo` (`InvUsuario.bas:1422-1436`, fuera del alcance): sale si `Trigger = 6` o `MapInfo.Seguro = 1`; tira ítems (`ItemSeCae`) y **todo el oro sólo si `GLD < 100001`** (`TirarOro(GLD)`). ⚠ RAREZA: con 100001+ de oro no se cae nada de oro. Con el pendiente `SACRI` (1081) equipado se pierde sólo el pendiente (`InvUsuario.bas:1478-1486`).

### 6.2 ContarMuerte — `Modulo_UsUaRiOs.bas:1291-1301`
No cuenta si la víctima es newbie o en zona de pelea `TRIGGER6_PERMITE`. Incrementa `ArmadaMatados/MilicianosMatados/CaosMatados` (Integer, sin tope → overflow a 32768) según la facción de la víctima.

### 6.3 Salir del juego
- `Cerrar_Usuario` (`Modulo_UsUaRiOs.bas:1498-1520`): `Salir = IIf((Privilegios And User) And MapInfo.Pk, IntervaloCerrarConexion, 0)` → 10 s (`Server.ini IntervaloCerrarConexion=10`) en mapa inseguro para users, 0 en otro caso. Quita invisibilidad/ocultamiento.
- `PasarSegundo` (`General.bas:1215-1267`, cada 1 s): `Salir -= 1`; si `<= 0` desconecta y reconecta a la cuenta. Con `Salir=0` sale en el próximo segundo.
- Anti-empollar (`General.bas:1238-1258`): si `EstaEmpo=1` (muerto sobre un ítem, `Empollando` `Modulo_UsUaRiOs.bas:1565-1572`), `EmpoCont += 1` por segundo; a los 15 avisa, a los 30 desconecta.
- Inactividad: `CheckIdleUser` (`frmMain.frm:313-338`) cada minuto `IdleCount += 1`; `>= 5` → `Cerrar_Usuario`. Conexiones no logueadas: `IdleCount += 1` por tick y cierra si `> IntervaloParaConexion` (3000 ticks ≈ 120 s, `frmMain.frm:656-662`).

---

## 7. Criminal / ciudadano (facciones)

- `criminal(u) = esRene(u) = (Faccion.Renegado)` (Byte→Boolean; `GameLogic.bas:55-60`). `esCiuda = Faccion.Ciudadano`, `esRepu = Faccion.Republicano`, `esFaccion = ArmadaReal=1 Or FuerzasCaos=1 Or Milicia=1` (`:43-66`). **No hay sistema de reputación numérica** en el alcance (las constantes `vl*` y `tReputacion` no se usan aquí).
- `VolverCriminal` (`Modulo_UsUaRiOs.bas:1612-1627`): sale si `Trigger = ZONAPELEA`; si `Privilegios And (User Or Consejero)` y `ArmadaReal=1` → `ExpulsarFaccionReal`; luego `RefreshCharStatus`. ⚠ RAREZA: **no pone `Renegado=1`**; “volverse criminal” sólo expulsa de la Armada.
- `VolverCiudadano` (`:1629-1637`): sólo `RefreshCharStatus`.
- `NPCAtacado` (`:962-1038`): si el NPC es mascota de un no-criminal → `VolverCriminal` + NPC se defiende. Si `Alineacion = 0` y es `GuardiaReal` o no es mascota → `VolverCriminal`. Si el NPC no es tuyo → `Movement = NPCDEFENSA`, `Hostile = 1`.
- Cambio de facción con NPC tipo 18 (`Acciones.bas:118-148`): distancia ≤ 3; facción 1 (Imperio): si `ArmadaMatados>0 Or CiudadanosMatados>0` rechaza; si no `Renegado=0, Ciudadano=1, Republicano=0`. Facción 2 (República): si `MilicianosMatados>0 Or RepublicanosMatados>0` rechaza; si no `Republicano=1`.
  ⚠ RAREZA: en la rama 1 usa `UserList(tempIndex)` con `tempIndex` = **índice del NPC** (`:125`, `:130`) para chequear matados y resetear `Rango` → lee/escribe otro usuario.
- `DoRobar` vuelve criminal al ladrón (ver §8.8).

---

## 8. Trabajo

Intervalo común: `IntervaloPermiteTrabajar` (`IntervaloTrabajo=700` ms, §10) se verifica en `Protocol.bas` antes de llamar a Talar/Minería/Pesca/Robar/Fundir. Todas las rutinas que suman `Counters.Trabajando` lo hacen para el centinela.

`QuitarSta` (`Trabajo.bas:1223-1227`): `MinSta -= Cantidad; if MinSta < 0 → 0`. **No se verifica stamina suficiente** antes de talar/minar/pescar/robar: se puede trabajar con 0 de stamina.

### 8.1 Talar — `Trabajo.bas:1229-1292`
```vb
If MapInfo(UserList(UserIndex).Pos.Map).Pk = False Then ... Exit Sub
If UserList(UserIndex).Clase = eClass.Leñador Then
    Call QuitarSta(UserIndex, EsfuerzoTalarLeñador)
Else
    Call QuitarSta(UserIndex, EsfuerzoTalarGeneral)
End If
Skill = UserList(UserIndex).Stats.UserSkills(eSkill.Talar)
Suerte = Int(-0.00125 * Skill * Skill - 0.3 * Skill + 49)
res = RandomNumber(1, Suerte)
If res <= 6 Then
    If UserList(UserIndex).Clase = eClass.Leñador Then
        MiObj.amount = RandomNumber(1, 4)
    Else
        MiObj.amount = 1
    End If
    MiObj.ObjIndex = Leña
    (MeterItemEnInventario o TirarItemAlPiso)
End If
Call SubirSkill(UserIndex, Talar)
```
- No en mapa seguro (`Pk=False`). Sta −2 (Leñador) / −4. `Suerte = floor(−0.00125·s² − 0.3·s + 49)` (Integer). Éxito si `U[1,Suerte] ≤ 6` ⇒ `P = min(1, 6/Suerte)`. Leñador obtiene `U[1,4]` leñas, resto 1. Siempre intenta `SubirSkill` (éxito o no).
- Tabla `Suerte(s)` (compartida con pesca y minería):

| skill | 0 | 10 | 20 | 30 | 40 | 50 | 60 | 70 | 80 | 90 | 100 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Suerte | 49 | 45 | 42 | 38 | 35 | 30 | 26 | 21 | 17 | 11 | 6 |

- Requisitos previos (`Protocol.bas`, fuera del alcance): hacha `HACHA_LEÑADOR` equipada, objetivo `otArboles` a Manhattan ≤ 2.

### 8.2 Minería — `Trabajo.bas:1293-1350`
```vb
If UserList(UserIndex).Clase = eClass.Minero Then
    Call QuitarSta(UserIndex, EsfuerzoExcavarMinero)
Else
    Call QuitarSta(UserIndex, EsfuerzoExcavarGeneral)
End If
Skill = UserList(UserIndex).Stats.UserSkills(eSkill.Mineria)
Suerte = Int(-0.00125 * Skill * Skill - 0.3 * Skill + 49)
res = RandomNumber(1, Suerte)
If res <= 5 Then
    If UserList(UserIndex).flags.TargetObj = 0 Then Exit Sub
    MiObj.ObjIndex = ObjData(UserList(UserIndex).flags.TargetObj).MineralIndex
    If UserList(UserIndex).Clase = eClass.Minero Then
        MiObj.amount = RandomNumber(1, 6) '(NicoNZ) 04/25/2008
    Else
        MiObj.amount = 1
    End If
    ...
End If
Call SubirSkill(UserIndex, Mineria)
```
- Sta −2 (Minero) / −5. Éxito `U[1,Suerte] ≤ 5` (**5**, no 6) ⇒ con skill 100 `P = 5/6`. Minero `U[1,6]` minerales; resto 1. Mineral = `MineralIndex` del yacimiento (`Obj.dat`).
- No chequea mapa seguro. ⚠ RAREZA: si `TargetObj = 0` tras un éxito → `Exit Sub` sin `SubirSkill` ni contador (stamina ya descontada).

### 8.3 Pesca con caña — `Trabajo.bas:811-868`
- No en mapa seguro. Sta −1 (Pescador) / −3. `Suerte` igual que talar. Éxito `res ≤ 6`. Pescador `U[1,4]` × `Pescado` (139); resto 1. Siempre `SubirSkill(Pesca)`.

### 8.4 Pesca con red — `Trabajo.bas:870-931`
```vb
Suerte = Int(-0.00125 * iSkill * iSkill - 0.3 * iSkill + 49)
If Suerte > 0 Then
    res = RandomNumber(1, Suerte)
    If res < 6 Then
        If EsPescador = True Then
            MiObj.amount = RandomNumber(1, 5)
        Else
            MiObj.amount = 1
        End If
        MiObj.ObjIndex = PecesPosibles(RandomNumber(LBound(PecesPosibles), UBound(PecesPosibles)))
```
- Sta −1/−3; éxito `res < 6` (≤5); Pescador `U[1,5]`, resto 1; pez uniforme entre {139, 544, 545, 546}. No chequea mapa seguro. No incrementa `Counters.Trabajando`. Red requiere Manhattan ≤ 2 al agua (`Protocol.bas`).
- Orden de `RandomNumber`: primero `res`, luego cantidad, luego tipo de pez.

### 8.5 Fundición (lingotes) — `Trabajo.bas:227-239`, `482-527`
```vb
Private Function MineralesParaLingote(ByVal Lingote As iMinerales) As Integer
    Select Case Lingote
        Case iMinerales.HierroCrudo:  MineralesParaLingote = 14
        Case iMinerales.PlataCruda:   MineralesParaLingote = 20
        Case iMinerales.OroCrudo:     MineralesParaLingote = 35
        Case Else:                    MineralesParaLingote = 10000
    End Select
End Function
...
If UserList(UserIndex).Invent.Object(Slot).amount < MineralesParaLingote(obji) Or _
    ObjData(obji).OBJType <> eOBJType.otMinerales Then ... Exit Sub
UserList(UserIndex).Invent.Object(Slot).amount = UserList(UserIndex).Invent.Object(Slot).amount - MineralesParaLingote(obji)
...
MiObj.amount = 1
MiObj.ObjIndex = ObjData(UserList(UserIndex).flags.TargetObjInvIndex).LingoteIndex
```
(Los `Case` están en líneas separadas en el original.) Requisito: `MinSkill(mineral) <= Mineria / ModFundicion(clase)` (§4.2). 14 hierro (192) / 20 plata (193) / 35 oro (194) → 1 lingote (`LingoteIndex` del mineral). Determinista; no consume stamina; **no sube skill**.

### 8.6 Herrería — `Trabajo.bas:287-413`
- `PuedeConstruir = HerreroTieneMateriales And Herreria >= ObjData.SkHerreria` (`:336-339`), y el ítem debe estar en `ArmasHerrero`/`ArmadurasHerrero`.
- Stamina: Herrero `ENERGIA_TRABAJO_HERRERO = 2`, resto `ENERGIA_TRABAJO_NOHERRERO = 6` (`Trabajo.bas:32-33`); si no alcanza, no construye.
- Consume `LingH/LingP/LingO` de `Obj.dat`; produce 1 ítem; siempre `SubirSkill(Herreria)`. Determinista (sin chance de fallo). No usa `ModHerreriA`.
- `QuitarObjetos` (`:258-285`): recorre slots, **desequipa** cada slot que tenga el ítem, resta y arrastra el faltante al siguiente slot.

### 8.7 Carpintería — `Trabajo.bas:428-480`
Requiere `Madera` leñas (obj 58), `Carpinteria >= SkCarpinteria`, ítem en `ObjCarpintero` y **`WeaponEqpObjIndex = SERRUCHO_CARPINTERO` (198)**. Stamina 2 (Carpintero) / 6. Produce 1; `SubirSkill(Carpinteria)`. Determinista.

### 8.8 Robar — `Trabajo.bas:939-1069`
- Sale si mapa no-PK, ladrón con seguro, zona de pelea distinta de `TRIGGER6_AUSENTE`, o ambos Caos. `QuitarSta(Ladron, 15)` siempre.
- `GuantesHurto` = tiene anillo equipado con `DefensaMagicaMin = 0` y `DefensaMagicaMax = 0`.
- Sólo si la víctima tiene bit `User`:
  - `Suerte` por skill Robar: 0–10→35, 11–20→30, 21–30→28, 31–40→24, 41–50→22, 51–60→20, 61–70→18, 71–80→15, 81–90→10, 91–99→7, 100→5. Éxito si `U[1,Suerte] < 3` ⇒ `P = 2/Suerte`.
  - Éxito: si `RandomNumber(1,50) < 25` (24/50) **y** clase Ladrón → roba objeto (`RobarObjeto`); si no, oro: Ladrón con guantes `U[100,1000]`, sin guantes `U[80,800]`; otras clases `U[1,100]`; `N = min(N, GLD víctima)` (N Integer); ladrón tope `MAXORO`.
  - Siempre (éxito o fallo): si no es renegado ni de facción → `VolverCriminal`; si es Armada → `ExpulsarFaccionReal`; `SubirSkill(Robar)`.
- `RobarObjeto` (`:1100-1167`): con `RandomNumber(1,12) < 6` (5/12) recorre slots 1→25, si no recorre **20→1**; en cada slot robable, `RandomNumber(1,10) < 4` (3/10) para elegirlo. Cantidad `num (Byte) = min(U[1,5], amount)`. ⚠ RAREZA: la búsqueda hacia atrás empieza en 20 (no en `MAX_INVENTORY_SLOTS`=25): slots 21–25 sólo robables en la pasada hacia adelante. Llama `CancelExit(víctima)`.
- `ObjEsRobable` (`:1077-1093`): no llaves, no equipado, no `Real`, no `Caos`, no monturas, no barcos.

### 8.9 Hurtar / inmovilizar / desarmar (golpes especiales; llamados desde `SistemaCombate.bas:897-899`)
- `DoHurtar` (`Trabajo.bas:1433-1461`): sólo **Gladiador** (comentario dice “Bandido”) con guantes (anillo con DefMag 0/0). `RandomNumber(1,100) < 20` (19%) → `RobarObjeto`.
- `DoHandInmo` (`:1463-1490`): si víctima no paralizada y tiene “guantes”: `RandomNumber(1,100) <= 25` → `Paralizado=1`, `Paralisis = IntervaloParalizado / 2` (=250 ticks, Integer half-even). ⚠ RAREZA: `If res < TieneObjetos(869, 1, UserIndex) Then Exit Sub` con `res = 0` sin asignar: `0 < True(-1)` y `0 < False(0)` son siempre falsos ⇒ el chequeo del obj 869 nunca bloquea. No chequea clase.
- `Desarmar` (`:1492-1540`): `Suerte` por skill Artes Marciales (misma tabla que robar); `U[1,Suerte] <= 2` ⇒ `P = 2/Suerte` → desequipa el arma de la víctima. Sin chequeo de clase/guantes aquí.

### 8.10 Apuñalar — `Trabajo.bas:1169-1220`
```vb
Select Case UserList(UserIndex).Clase
    Case eClass.Asesino
        Suerte = Int(((0.00003 * Skill - 0.002) * Skill + 0.098) * Skill + 4.25)
    Case eClass.Clerigo, eClass.Paladin
        Suerte = Int(((0.000003 * Skill + 0.0006) * Skill + 0.0107) * Skill + 4.93)
    Case eClass.Bardo
        Suerte = Int(((0.000002 * Skill + 0.0002) * Skill + 0.032) * Skill + 4.81)
    Case Else
        Suerte = Int(0.0361 * Skill + 4.39)
End Select
If RandomNumber(0, 100) < Suerte Then
    If VictimUserIndex <> 0 Then
        If UserList(UserIndex).Clase = eClass.Asesino Then
            daño = Round(daño * 1.4, 0)
        Else
            daño = Round(daño * 1.5, 0)
        End If
        UserList(VictimUserIndex).Stats.MinHP = UserList(VictimUserIndex).Stats.MinHP - daño
    Else
        Npclist(VictimNpcIndex).Stats.MinHP = Npclist(VictimNpcIndex).Stats.MinHP - Int(daño * 2)
        Call SubirSkill(UserIndex, Apuñalar)
        Call CalcularDarExp(UserIndex, VictimNpcIndex, daño * 2)
    End If
```
- `P = Suerte/101` (`RandomNumber(0,100)`, 101 valores). Tabla `Suerte`:

| skill | 0 | 10 | 20 | 30 | 40 | 50 | 60 | 70 | 80 | 90 | 100 |
|---|---|---|---|---|---|---|---|---|---|---|---|
| Asesino | 4 | 5 | 5 | 6 | 6 | 7 | 9 | 11 | 14 | 18 | 24 |
| Clérigo/Paladín | 4 | 5 | 5 | 5 | 6 | 7 | 8 | 9 | 11 | 12 | 15 |
| Bardo | 4 | 5 | 5 | 6 | 6 | 7 | 7 | 8 | 9 | 10 | 12 |
| Otros | 4 | 4 | 5 | 5 | 5 | 6 | 6 | 6 | 7 | 7 | 8 |

- Vs usuario: daño extra = `Round(daño·1.4)` (Asesino) / `Round(daño·1.5)` (resto), **banker's** (`Round(x,0)` de VB6), y se resta **además** del golpe normal; no sube skill, no chequea muerte aquí. Vs NPC: `daño·2` (Integer; ⚠ overflow si `daño > 16383`), sube skill y da exp por `daño*2`.
- `PuedeApuñalar` (`Modulo_UsUaRiOs.bas:1040-1048`): arma con `Apuñala=1` y (`skill Apuñalar >= 10` o clase Asesino).

### 8.11 Domar — `Trabajo.bas:607-689`
```vb
puntosDomar = CInt(UserList(UserIndex).Stats.UserAtributos(eAtributos.Carisma)) * CInt(UserList(UserIndex).Stats.UserSkills(eSkill.Domar))
If UserList(UserIndex).Invent.AnilloEqpObjIndex = FLAUTAMAGICA Then
    puntosRequeridos = Npclist(NpcIndex).flags.Domable * 0.8
Else
    puntosRequeridos = Npclist(NpcIndex).flags.Domable
End If
If puntosRequeridos <= puntosDomar And RandomNumber(1, 5) = 1 Then
    ...
End If
'Entreno domar. Es un 30% más dificil si no sos druida.
If UserList(UserIndex).Clase = eClass.Druida Or (RandomNumber(1, 3) < 3) Then
    Call SubirSkill(UserIndex, Domar)
End If
```
- `puntosDomar = Car·Skill` (Integer, máx 35·100=3500). `requeridos = Domable` (Integer, de NPCs.dat) ×0.8 con Flauta Mágica (208) (half-even). Éxito: `requeridos ≤ puntos` **y** 1/5. Máx 3 mascotas; máx 2 del mismo tipo (`PuedeDomarMascota`, `:697-715`).
- Intento de subir skill: Druida siempre; resto 2/3. ⚠ Notar que `RandomNumber(1,5)` **siempre se evalúa** (VB `And` no hace short-circuit), y `RandomNumber(1,3)` también aunque sea Druida (`Or` sin short-circuit) — importa para el orden de la secuencia de Rnd.
- En mapa seguro (`Pk = False`) la mascota se quita del mapa pero queda registrada en `MascotasType`.
- `ModDomar` no se usa.

### 8.12 Fogatas
- `TratarDeHacerFogata` (`Trabajo.bas:741-809`): requiere leña (obj 58) en el tile, distancia ≤ 2, vivo, `amount >= 3`. `Suerte` (Byte) por Supervivencia: 0–5 → 3, 6–34 → 2, ≥35 → 1. Éxito `U[1,Suerte] = 1`. Crea `amount \ 3` fogatas apagadas (136). Siempre `SubirSkill(Supervivencia)`.
- `AccionParaRamita` (`Acciones.bas:334-391`): distancia ≤ 2; no en `ZONASEGURA` ni mapa no-PK. `Suerte` (Byte): 2–5 → 3; 6–10 → 2; `>= 10 And Skill` → 1 (bitwise; equivale a ≥11). Éxito `= 1`; si la zona del mapa no es `"CIUDAD"` crea `FOGATA` (63) y la agrega al `TrashCollector`.
  ⚠ RAREZA: con Supervivencia 0 o 1 ningún caso aplica ⇒ `Suerte = 0` ⇒ `RandomNumber(1,0) = 1` ⇒ **éxito garantizado**.

---

## 9. Otras reglas numéricas del alcance

- `HayAgua` (`General.bas:99-114`): `Graphic(1)` en [1505,1520] ∪ [5665,5680] ∪ [13547,13562] **y** `Graphic(2) = 0`, con mapa/x/y en rango (1..100).
- Bordes jugables (`General.bas:343-346`): `MinXBorder = 1 + 17\2 = 9`, `MaxXBorder = 100 − 8 = 92`, `MinYBorder = 1 + 13\2 = 7`, `MaxYBorder = 100 − 6 = 94`. `InMapBounds`, `LegalPos`, `MoveToLegalPos`, `LegalPosNPC` (`GameLogic.bas:237-611`) rechazan fuera de estos bordes.
- `ClosestLegalPos` / `ClosestStablePos` (`GameLogic.bas:247-337`): búsqueda en cuadrados de radio 0..12 (el último encontrado en el barrido gana porque fuerza el fin de los `For`); si no encuentra → (0,0).
- `FindLegalPos` (`GameLogic.bas:504-575`): radio 1..5; ⚠ el `Exit For` sale del `For tX` en el primer tile sin user/NPC aunque esté fuera de bordes (en cuyo caso sigue con la siguiente fila).
- `Tilelibre` (`Modulo_UsUaRiOs.bas:1303-1348`): radio 0..15; descarta tiles con otro objeto, con suma > `MAX_INVENTORY_OBJS` (10000) o con `TileExit`.
- ⚠ RAREZA `Rodeado` (`GameLogic.bas:1209-1219`): chequea 4 veces la misma posición `X+1`.
- Rango de acción `Accion` (`Acciones.bas:49`): `|dy| > RANGO_VISION_Y Or |dx| > RANGO_VISION_X` → ignora. Comercio/banco: `Distancia > 3` rechaza (`:74`, `:94`).
- `ParticleToLevel` (`GameLogic.bas:1254-1285`): ELV<13 → 42; <25 → 81; <35 → 41; <50 → 39; =57 → 36; =59 → 26; =60 → 107 (o 109/113/110/112/108/110 si el flag de facción vale 50); resto 107. (Niveles > 50 no existen en la práctica; flags de facción son 0/1, nunca 50.)
- `PuedeAtravesarAgua` = `Navegando=1 Or Vuela=1` (`Modulo_UsUaRiOs.bas:640-643`).
- `DoTileEvents` (`GameLogic.bas:76-210`): mapas `Restringir` = NEWBIE (newbie o GM), ARMADA, CAOS, FACCION; si no cumple → `ClosestStablePos`. Al cambiar de mapa resetea los NPCs que lo atacaban.

---

## 10. Timers de acción del usuario (`modNuevoTimer.bas`)

Patrón (`:39-53` y análogos):
```vb
TActual = GetTickCount() And &H7FFFFFFF
If TActual - UserList(UserIndex).Counters.TimerLanzarSpell >= IntervaloUserPuedeCastear Then
    If Actualizar Then UserList(UserIndex).Counters.TimerLanzarSpell = TActual
    IntervaloPermiteLanzarSpell = True
Else
    IntervaloPermiteLanzarSpell = False
End If
```

| Función | Línea | Contador | Intervalo (variable ← clave Server.ini, valor ms) | Efectos extra al permitir |
|---|---|---|---|---|
| `IntervaloPermiteLanzarSpell` | `:39-53` | `TimerLanzarSpell` | `IntervaloUserPuedeCastear` ← `IntervaloLanzaHechizo` = 1400 | — |
| `IntervaloPermiteAtacar` | `:55-69` | `TimerPuedeAtacar` | `IntervaloUserPuedeAtacar` ← `IntervaloUserPuedeAtacar` = 1500 | también `TimerGolpeUsar = TActual` |
| `IntervaloPermiteGolpeUsar` | `:71-90` | `TimerGolpeUsar` | `IntervaloGolpeUsar` = 0 | — |
| `IntervaloPermiteMagiaGolpe` | `:92-111` | (base `TimerLanzarSpell`) | `IntervaloMagiaGolpe` = 0 | devuelve False si `TimerMagiaGolpe > TimerLanzarSpell`; al permitir setea `TimerMagiaGolpe`, `TimerPuedeAtacar`, `TimerGolpeUsar` |
| `IntervaloPermiteGolpeMagia` | `:113-131` | (base `TimerPuedeAtacar`) | `IntervaloGolpeMagia` = 0 | False si `TimerGolpeMagia > TimerPuedeAtacar`; setea `TimerGolpeMagia`, `TimerLanzarSpell` |
| `IntervaloPermiteTrabajar` | `:148-159` | `TimerPuedeTrabajar` | `IntervaloUserPuedeTrabajar` ← `IntervaloTrabajo` = 700 | — |
| `IntervaloPermiteUsar` | `:162-185` | `TimerUsar` | `IntervaloUserPuedeUsar` = 125 | resetea `failedUsageAttempts`; cada rechazo `+1`, al llegar **exactamente a 20** → aviso a admins y `CloseSocket` |
| `IntervaloPermiteUsarArcos` | `:187-199` | `TimerPuedeUsarArco` | `IntervaloFlechasCazadores` = 1400 | — |

Variables `Long` (`Admin.bas:67-76`); lectura `FileIO.bas:1626-1654`.
⚠ RAREZA: tras ~24,8 días de uptime de Windows, `TActual` (31 bits) vuelve a 0 y `TActual − Timer` queda muy negativo ⇒ la acción queda bloqueada hasta que `TActual` supere el valor guardado (≈ otros 24,8 días) para jugadores con timers previos al wrap.

Otros intervalos en ms reales hardcodeados: meditación 540 ms (`Trabajo.bas:1364`), resurrección 5000 ms (`Modulo_UsUaRiOs.bas:77`).

Intervalos de `Server.ini` leídos pero sin uso en el alcance: `IntervaloWAVFX=190`, `IntervaloInvocacion=1001`, `IntervaloMover=200` (no se lee), `IntervaloTimerExec=50` (no se lee), `IntervaloAutoReiniciar` (no se lee en LoadSini). `IntervaloWS=180` → `MinutosWs` (si < 60 → 180, `FileIO.bas:1649-1650`).

---

## 11. Timers del game loop (`frmMain.frm`)

Intervalo de diseño en `frmMain.frm:31-117`. Habilitación en `General.bas:415-428` (`Sub Main`). Varios intervalos se sobrescriben en `LoadSini` (`FileIO.bas:1629-1646`). Nota: el control Timer de VB6 tiene resolución del reloj de Windows (~15,6 ms), así que 40 ms reales ≈ 46,8 ms; para la migración conviene usar el intervalo nominal.

| Timer | Intervalo | Habilitado | Evento | Qué hace |
|---|---|---|---|---|
| `GameTimer` | 40 ms (frm `:76-81`) | Sí (`General.bas:418`) | `frmMain.frm:532-674` | Bucle de usuarios 1..MaxUsers: `DoTileEvents`, parálisis, ceguera/estupidez, lava, frío, meditar, veneno, invisibilidad, ocultamiento, pociones, hambre/sed, `Sanar`/`RecStamina` (según lluvia/intemperie/descanso), fin de descanso, `TiempoInvocacion`, `DoResucitar`; conexiones no logueadas: `IdleCount` vs `IntervaloParaConexion`; `FlushBuffer`. Ver §5.1. Un error aborta el resto del bucle de ese tick. |
| `TIMER_AI` | frm 100; **Server.ini `IntervaloNpcAI=380`** ms (`FileIO.bas:1629`) | Sí (`:422`) | `:773-832` | Si no hay backup ni pausa: para cada NPC activo: paralizado → `EfectoParalisisNpc`; pretorianos → IA específica; si no, inmovilizado → `EfectoParalisisNpc` y `NPCAI` si hay usuarios en el mapa y no es `ESTATICO`. Error → `MuereNpc` del NPC. |
| `npcataca` | frm 4000; **Server.ini `IntervaloNpcPuedeAtacar=1600`** ms (`FileIO.bas:1632`) | Sí (`:423`) | `:730-739` | `CanAttack = 1` para todos los NPC 1..LastNPC (ritmo de ataque de NPCs). |
| `Auditoria` | 1000 ms (`:70-75`) | Sí (`:420`) | `:340-364` | Cada 5 s `modCentinela.CallUserAttention`; cada 1 s `PasarSegundo` (cuenta regresiva de /salir, anti-empollar 15/30 s) y `ActualizaEstadisticasWeb`. |
| `AutoSave` | 60000 ms (`:94-99`) | Sí (`:416`) | `:366-419` | Por minuto: `AreasOptimizacion`, `PasarMinutoCentinela`; aviso en `MinutosWs−1`; worldsave `DoBackUp` + `aClon.VaciarColeccion` cada `MinutosWs` (180) min; cada 16 min (contador 0..15) `ReSpawnOrigPosNpcs` + `LimpiarMundo` (borra fogatas del TrashCollector y mantenimiento IP); `PurgarPenas`; `CheckIdleUser` (desconecta con 5 min de inactividad); escribe `logs\numusers.log`. Usa `Static Minutos` local (oculta la global `Minutos`). |
| `tPiqueteC` | 6000 ms (`:31-36`) | Sí (`:417`) | `:891-944` | Por usuario logueado: si está en trigger `ANTIPIQUETE` (5) → `PiqueteC += 1` y aviso; si `> 23` (24 ciclos ≈ 144 s) → `Encarcelar(TIEMPO_CARCEL_PIQUETE = 10)` y reset; fuera del trigger → 0. Además `m_ValidarPermanencia` del clan (expulsión/alineación/líder). |
| `FX` | 4000 ms (`:64-69`) | Sí (`:419`) | `:522-530` | `SonidosMapas.ReproducirSonidosDeMapas` (sonidos ambientales). |
| `KillLog` | 60000 ms (`:106-111`) | Sí (`:421`) | `:698-709` | Borra `connect.log`, `haciendo.log`, `stats.log`, `Asesinatos.log`, `HackAttemps.log` y `wsapi.log` (salvo `nokillwsapi.txt`). |
| `packetResend` | 10 ms (`:37-41`) | Sí (sin `Enabled=False` en el .frm ⇒ habilitado por defecto) | `:741-763` | Reintenta enviar `outgoingData` pendiente de cada slot con `ConnIDValida`. |
| `securityTimer` | 10000 ms (`:42-47`) | Sólo con `#If SeguridadAlkon` (`General.bas:425-427`) | `:765-771` | `Security.SecurityCheck` (compilación condicional). |
| `tLluvia` | frm 500; Server.ini `IntervaloPerdidaStaminaLluvia=9999` (`FileIO.bas:1646`) | **Nunca** | `:834-847` | Si llueve, `EfectoLluvia` para 1..LastUser (−3% MaxSta a la intemperie). ⚠ RAREZA: código muerto (no se habilita en ningún lado). |
| `tLluviaEvent` | 60000 ms (`:82-87`) | **Nunca** | `:849-889` | Sin lluvia: a partir de 15 min, 2%/min de empezar; a los 1440 min forzado. Con lluvia: termina a los 5 min o 2%/min antes. ⚠ RAREZA: nunca habilitado; la lluvia sólo cambia por comando de GM (`Protocol.bas:9657`, `:9665`). |

Equivalencias útiles de los contadores por tick (40 ms nominales): Sanar sin descansar 1601 ticks ≈ 64 s; descansando 101 ≈ 4,04 s; Stamina 11 ≈ 0,44 s / 6 ≈ 0,24 s; Sed 6001 ≈ 240 s; Hambre 6501 ≈ 260 s; Veneno/Invisibilidad 501 ≈ 20 s; Frío/Lava 16 ≈ 0,64 s; Parálisis por `DoHandInmo` 250 ticks ≈ 10 s.

---

## 12. Resumen de rarezas (⚠) para decidir en la migración

1. Sin `Randomize`: secuencia `Rnd` fija por arranque (§0.1).
2. `Sanar` usa `MaxSta` para curar HP; condición de trigger imposible en `Sanar`/`RecStamina` (§5.2-5.3).
3. `DoMeditar`/`DoResucitar` mezclan `GetTickCount` con y sin máscara → overflow con uptime > 24,8 días (§5.4, §5.13); wrap de 31 bits en `modNuevoTimer` (§10).
4. Nivel 50: se pierden los skillpoints de la llamada final (§3.1).
5. Rama “entera” de HP usa `DistribucionSemienteraVida(1)` (§3.1).
6. Mercenario y Sastre sin `ModVida` en Balance.dat ⇒ pierden HP al subir (§3.1).
7. `ActStats` nunca refresca el estado criminal; `VolverCriminal` no marca renegado (§3.2, §7).
8. `ModNave` Long trunca 1.2/2.3 (§4.2); `ModCarpinteria/ModHerreriA/ModDomar` sin uso.
9. Atributos de creación sin validar del lado servidor (§2.1).
10. Oro: no se cae si `GLD >= 100001` (§6.1).
11. `RobarObjeto` hacia atrás desde slot 20 (§8.8); `DoHandInmo` chequeo de obj 869 inefectivo (§8.9).
12. `AccionParaRamita` con Supervivencia 0–1 siempre tiene éxito (§8.12).
13. Cazador oculto indefinido con armaduras 648/360 (§5.12).
14. NPC tipo 18 usa índice de NPC como índice de usuario (§7).
15. Minería sale sin subir skill si `TargetObj = 0` (§8.2).
16. `tLluvia`/`tLluviaEvent` nunca habilitados (§11).
