# 01 — Fórmulas de combate y hechizos (VB6 → Rust)

Fuente: `Servidor/Codigo/` (números de línea idénticos a los originales).
Alcance: `SistemaCombate.bas`, `modHechizos.bas` + lo que llaman (Matematicas, Declares, y las rutinas de
`Trabajo.bas` / `Modulo_UsUaRiOs.bas` / `MODULO_NPCs.bas` invocadas desde combate: apuñalar, subir skill,
desarmar, hurtar, golpe paralizante, veneno de NPC).

Convención: **F-nn** = fórmula/regla. `⚠ RAREZA` = bug o comportamiento llamativo del original (NO corregir).

---

## 0. Semántica numérica VB6 que hay que replicar

| Tema | Regla VB6 | Equivalente Rust |
|---|---|---|
| Tipos | `Byte`=u8, `Integer`=i16, `Long`=i32, `Single`=f32, `Double`=f64, `Boolean` True=-1 | idem |
| Asignar Double/Single → Integer/Long/Byte | redondeo **bancario** (half-to-even), error 6 *Overflow* si no entra | `x.round_ties_even()` + chequeo de rango (panic/err) |
| Pasar expresión a parámetro `ByVal x As Integer` | igual que asignación: CInt implícito (bancario + overflow) | idem |
| `/` | siempre división flotante (Double) | `as f64 / ...` |
| `\` | división entera (no aparece en este alcance) | — |
| `Int(x)` | floor | `x.floor()` |
| `Fix(x)` | truncar hacia 0 | `x.trunc()` |
| `Round(x, 0)` | bancario | `round_ties_even` |
| `CLng(x)` | bancario + overflow i32 | idem |
| Byte op Byte | resultado Byte (overflow >255) | ojo al promocionar |
| Byte/Integer op literal entero | Integer | i16 |
| Integer op Long | Long | i32 |
| Single × Long | Double | f64 |
| Cualquier cosa × literal decimal (`0.4`, `2.5`) | Double | f64 |
| `x / 0` (x≠0) → error 11; `0 / 0` → error 6 | runtime error | ver rarezas |
| `Rnd` | Single en [0,1); LCG de 24 bits de VB (`seed = (seed*&H43FD43FD + &HC39EC3) And &HFFFFFF; Rnd = seed / 2^24`) — solo necesario si se exige reproducir secuencias | |

### F-00 `RandomNumber` — `Matematicas.bas:49` (fórmula :55)
```vb
RandomNumber = Fix(Rnd * (UpperBound - LowerBound + 1)) + LowerBound
```
- `LowerBound, UpperBound: Long` → resultado `Long`. `Rnd` Single × Long → Double, `Fix` trunca.
- Matemática: `R(a,b) = a + ⌊U·(b−a+1)⌋`, U∈[0,1) → entero uniforme en **[a, b] inclusive**.
- Si `b < a` (p.ej. ítem con MinHIT>MaxHIT): `b−a+1 ≤ 0` → devuelve valores en (b, a] (no falla). Replicar tal cual.
- `RandomNumber(1,100) <= P` ⇒ probabilidad exacta `P/100`. `RandomNumber(1,100) < P` ⇒ `(P−1)/100`. `RandomNumber(0,100) < P` ⇒ `P/101`.

### F-00b `MinimoInt` / `MaximoInt` — `SistemaCombate.bas:42` / `:50`
Parámetros `ByVal Integer`, retorno `Integer`. **Toda expresión pasada se convierte con CInt** (bancario,
overflow si fuera de i16). Esto es lo que redondea las probabilidades ("Chances are rounded").

### F-00c `Porcentaje` — `Matematicas.bas:32` (:33)
```vb
Porcentaje = (Total * Porc) / 100      ' Total, Porc: Long → Long
```
`round_half_even((Total·Porc) / 100)`. Ej.: `15*30/100 = 4.5 → 4`, `25*30/100 = 7.5 → 8`. `Total*Porc` en i32.

### F-00d `Distancia` — `Matematicas.bas:36` (:38)
```vb
Distancia = Abs(wp1.X - wp2.X) + Abs(wp1.Y - wp2.Y) + (Abs(wp1.map - wp2.map) * 100)
```
Manhattan + 100 por mapa distinto. Long.

---

## 1. Modificadores de clase (tabla)

- Tipo `ModClase` — `Declares.bas:891-899`: `Evasion, AtaqueArmas, AtaqueProyectiles, DañoArmas, DañoProyectiles, DañoWrestling, Escudo` **todos `Double`**.
- Carga: `FileIO.bas:605` `LoadBalance`, líneas 610-616, desde `Dat/Balance.dat` secciones
  `[MODEVASION]`, `[MODATAQUEARMAS]`, `[MODATAQUEPROYECTILES]`, `[MODDAÑOARMAS]`, `[MODDAÑOPROYECTILES]`,
  `[MODDAÑOWRESTLING]`, `[MODESCUDO]`, clave = `ListaClases(i)` (`General.bas:280-297`). Valor por `val()` (clave ausente → 0).
- **No hay modificadores de raza en combate/hechizos** (ModRaza sólo se usa para atributos al crear PJ).

⚠ RAREZA (datos): `ListaClases` tiene `Mercenario`, `Sastre` que **no existen** en Balance.dat → todos sus
modificadores = 0 (ataque 0, daño 0, evasión 0). `Nigromante` falta en `[MODDAÑOWRESTLING]` → 0.
Balance.dat define `Bandido`, `Pirata` que ningún `eClass` usa. `[MODEVASION] Carpintero=10` (probable typo).
⚠ RAREZA: `ModClase.Escudo` se carga pero **nunca se usa**; la evasión de escudo usa `.Evasion` (F-02).

---

## 2. Poder de ataque y evasión (usuario)

### F-01 Poder de evasión — `SistemaCombate.bas:62` (fórmula :65-68)
```vb
Dim lTemp As Long
lTemp = (.Stats.UserSkills(eSkill.Tacticas) + _
  .Stats.UserSkills(eSkill.Tacticas) / 33 * .Stats.UserAtributos(eAtributos.Agilidad)) * ModClase(.Clase).Evasion
PoderEvasion = (lTemp + (2.5 * MaximoInt(.Stats.ELV - 12, 0)))
```
- `T = skill Tácticas (u8)`, `AGI (u8)`, `ELV (u8)`, `Ev = ModClase.Evasion (f64)`.
- `lTemp = rhe( (T + T/33·AGI) · Ev )` (rhe = round half even, f64→i32).
- `PoderEvasion = rhe( lTemp + 2.5·max(ELV−12, 0) )` → Long. (`ELV − 12`: Byte−Integer → Integer, puede ser negativo, OK.)
- Dos redondeos encadenados: hay que respetarlos.

### F-02 Poder de evasión con escudo — `SistemaCombate.bas:58` (:59)
```vb
PoderEvasionEscudo = (UserList(UserIndex).Stats.UserSkills(eSkill.DefensaEscudos) * ModClase(UserList(UserIndex).Clase).Evasion) / 2
```
`rhe( DefEscudos · Ev / 2 )` → Long. Se **suma** a F-01 si `Invent.EscudoEqpObjIndex > 0` (`:183`, `:833-835`).
⚠ RAREZA: usa `ModClase.Evasion`, no `ModClase.Escudo`.

### F-03 Poder de ataque cuerpo a cuerpo (armas) — `SistemaCombate.bas:72` (:76-86)
```vb
If .Stats.UserSkills(eSkill.Armas) < 31 Then
    PoderAtaqueTemp = .Stats.UserSkills(eSkill.Armas) * ModClase(.Clase).AtaqueArmas
ElseIf .Stats.UserSkills(eSkill.Armas) < 61 Then
    PoderAtaqueTemp = (.Stats.UserSkills(eSkill.Armas) + .Stats.UserAtributos(eAtributos.Agilidad)) * ModClase(.Clase).AtaqueArmas
ElseIf .Stats.UserSkills(eSkill.Armas) < 91 Then
    PoderAtaqueTemp = (.Stats.UserSkills(eSkill.Armas) + 2 * .Stats.UserAtributos(eAtributos.Agilidad)) * ModClase(.Clase).AtaqueArmas
Else
   PoderAtaqueTemp = (.Stats.UserSkills(eSkill.Armas) + 3 * .Stats.UserAtributos(eAtributos.Agilidad)) * ModClase(.Clase).AtaqueArmas
End If
PoderAtaqueArma = (PoderAtaqueTemp + (2.5 * MaximoInt(.Stats.ELV - 12, 0)))
```
- `S = skill Armas`, `k = 0 si S<31; 1 si S<61; 2 si S<91; 3 si S≥91`.
- `tmp = rhe( (S + k·AGI) · AtaqueArmas )` (Long); `PoderAtaque = rhe( tmp + 2.5·max(ELV−12,0) )`.
- Tipos: `S + AGI` es Byte+Byte → Byte (máx 135, no desborda). `2*AGI` → Integer.

### F-04 Poder de ataque a distancia — `SistemaCombate.bas:90` (:94-104)
Idéntica a F-03 con `S = skill Proyectiles` y `ModClase.AtaqueProyectiles`.

### F-05 Poder de ataque sin arma (wrestling) — `SistemaCombate.bas:108` (:112-122)
Idéntica a F-03 con `S = skill artes` (eSkill 3, "Artes marciales") y **`ModClase.AtaqueArmas`** (no hay
modificador de ataque de wrestling).

### Selección del poder de ataque
`UserImpactoNpc :132-145`, `UsuarioImpacto :841-849`, `UsuarioAtacaPuesto :635-646`:
arma equipada con `ObjData.proyectil = 1` → F-04; arma sin proyectil → F-03; sin arma → F-05.
(El *nudillo* `NudiEqpIndex` no cuenta como arma: se usa F-05.)

---

## 3. Probabilidad de impacto

Fórmula común (`P` entero ∈ [10, 90]):
`P = max(10, min(90, CInt(50 + (Atq − Eva)·0.4)))`; impacta si `RandomNumber(1,100) <= P` → prob `P/100`.
`CInt` = bancario. Con `d = Atq−Eva` entero, `0.4·d` sólo tiene fracciones .0/.2/.4/.6/.8 → nunca hay empate .5
(ej.: `d=1` → 50.4 → 50; `d=2` → 50.8 → 51); igual usar `round_ties_even` sobre el f64. Overflow i16 si `|50+0.4·d| > 32767` (d > ~81 800; sólo con PoderEvasion de NPC absurdo).

### F-06 Usuario → NPC — `SistemaCombate.bas:126` (:148-152)
```vb
ProbExito = MaximoInt(10, MinimoInt(90, 50 + ((PoderAtaque - Npclist(NpcIndex).PoderEvasion) * 0.4)))
If UserList(UserIndex).flags.Privilegios > User Then
    ProbExito = 95
End If
UserImpactoNpc = (RandomNumber(1, 100) <= ProbExito)
```
- `PoderAtaque: Long`, `Npclist.PoderEvasion: Long` (dato del NPC, `Declares.bas:1354`), `ProbExito: Long`.
- GM (`Privilegios` numéricamente > 1, i.e. cualquier bit de staff) → 95 %.
- Si impacta → `SubirSkill(skill usada)` (`:154-156`).

### F-07 NPC → Usuario (+ bloqueo con escudo) — `SistemaCombate.bas:159` (:175-206)
```vb
UserEvasion = PoderEvasion(UserIndex)
...
If UserList(UserIndex).Invent.EscudoEqpObjIndex > 0 Then UserEvasion = UserEvasion + PoderEvasioEscudo
ProbExito = MaximoInt(10, MinimoInt(90, 50 + ((NpcPoderAtaque - UserEvasion) * 0.4)))
NpcImpacto = (RandomNumber(1, 100) <= ProbExito)
...
If SkillDefensa + SkillTacticas > 0 Then  'Evitamos división por cero
    ProbRechazo = MaximoInt(10, MinimoInt(90, 100 * SkillDefensa / (SkillDefensa + SkillTacticas)))
    Rechazo = (RandomNumber(1, 100) <= ProbRechazo)
```
- Todas Long. `NpcPoderAtaque = Npclist.PoderAtaque` (Long, dato .dat).
- Si **falló** y tiene escudo y `Def+Tac > 0`: `PR = clamp(10,90, CInt(100·Def/(Def+Tac)))`; con `R(1,100) <= PR` → "rechazo" (sólo mensaje/sonido + `SubirSkill(DefensaEscudos)` `:202`). El rechazo **no cambia el resultado** (ya era fallo); su único efecto mecánico es la tirada extra de RNG y la subida de skill.
- `PoderEvasionEscudo` se calcula siempre (`:177`) aunque no tenga escudo (sin RNG, sin efecto).

### F-08 NPC → NPC — `SistemaCombate.bas:534` (:543-544)
```vb
ProbExito = MaximoInt(10, MinimoInt(90, 50 + (PoderAtt - PoderEva) * 0.4))
NpcImpactoNpc = (RandomNumber(1, 100) <= ProbExito)
```
Atacante `.PoderAtaque`, víctima `.PoderEvasion` (Long). Sin escudo.

### F-09 Usuario → Usuario (+ bloqueo) — `SistemaCombate.bas:814` (:831-862)
```vb
UserPoderEvasion = PoderEvasion(VictimaIndex)
If UserList(VictimaIndex).Invent.EscudoEqpObjIndex > 0 Then
   UserPoderEvasionEscudo = PoderEvasionEscudo(VictimaIndex)
   UserPoderEvasion = UserPoderEvasion + UserPoderEvasionEscudo
...
ProbExito = MaximoInt(10, MinimoInt(90, 50 + (PoderAtaque - UserPoderEvasion) * 0.4))
UsuarioImpacto = (RandomNumber(1, 100) <= ProbExito)
...
ProbRechazo = MaximoInt(10, MinimoInt(90, 100 * SkillDefensa / (SkillDefensa + SkillTacticas)))
Rechazo = (RandomNumber(1, 100) <= ProbRechazo)
```
- Igual a F-07 pero con PoderAtaque del atacante (F-03/04/05).
- ⚠ RAREZA: **no** hay guarda de división por cero (a diferencia de `:193`). Víctima con escudo, Def=0 y Tac=0,
  y ataque fallado → `0/0` → runtime error 6 (sin `On Error` en la función; se propaga al handler del paquete).
- ⚠ RAREZA: no existe bonificación GM (95 %) en PvP, sí en PvE.
- `SubirSkill` del atacante **no** se hace aquí; se hace en `UserDañoUser` (F-15).

### F-10 Usuario → "Puesto" de entrenamiento — `SistemaCombate.bas:626` (:648-649)
```vb
Dim ProbExito As Integer
Dim PoderAtaque As Integer
...
ProbExito = MaximoInt(10, MinimoInt(90, 50 + PoderAtaque * 0.4))
```
- Evasión 0. ⚠ RAREZA: `PoderAtaque` es **Integer** (las funciones devuelven Long → CInt; overflow teórico).

---

## 4. Daño físico

### F-11 Daño base del usuario (`CalcularDaño`) — `SistemaCombate.bas:209` (fórmula :297)
```vb
CalcularDaño = (3 * DañoArma + ((DañoMaxArma / 5) * MaximoInt(0, .Stats.UserAtributos(eAtributos.Fuerza) - 15)) + DañoUsuario) * ModifClase
```
Variables: `DañoArma, DañoUsuario, DañoMaxArma: Long`; **`ModifClase: Single`** (`:213`); resultado Long.

`Daño = rhe( (3·DA + (DMax/5)·max(0, FUE−15) + DU) · (f64)(f32)Mod )`

Selección de `DA`, `DMax`, `Mod` (:222-289):

| Caso | Mod | DA | DMax |
|---|---|---|---|
| Arma `proyectil=1` (vs NPC :227-237 / vs user :256-266) | `DañoProyectiles` | `R(arma.MinHIT, arma.MaxHIT)` + si `arma.Municion=1`: `R(mun.MinHIT, mun.MaxHIT)` | `arma.MaxHIT` (la munición **no** suma a DMax, comentario "For some reason this isn't done") |
| Arma melee normal (:251-252 / :275-276) | `DañoArmas` | `R(MinHIT, MaxHIT)` | `MaxHIT` |
| Mata-dragones (`EspadaMataDragonesIndex = 402`, `Declares.bas:162`) vs NPC `NPCtype = DRAGON (6)` (:241-245) | `DañoArmas` | `R(MinHIT,MaxHIT)` | `MaxHIT` |
| Mata-dragones vs NPC no-dragón (:246-248) | `DañoArmas` | `1` | `1` |
| Mata-dragones vs usuario / puesto (:270-273) | `DañoArmas` | `1` | `1` |
| Sin arma (:280-289) | `DañoWrestling` | (`R(nudi.MinHIT,nudi.MaxHIT)` si `NudiEqpIndex>0`, si no 0) `+ R(1,3)` | (`nudi.MaxHIT` o 0) `+ 3` |

- `DU = R(Stats.MinHIT, Stats.MaxHIT)` (:291) — golpe propio del PJ (Integer en UserStats).
- `FUE − 15`: Byte − Integer → Integer. `DMax/5` → Double.
- Orden de RNG: [arma] → [munición] → [nudi] → [1..3 wrestling] → DU.
- `NpcIndex = 0` (default) ⇒ rama "ataca usuario"; `UsuarioAtacaPuesto` llama `CalcularDaño(UserIndex)` (:654) ⇒ rama usuario.
- ⚠ RAREZA: `ModifClase` es **Single** y el `ModClase` es Double → se pierde precisión (0.85 → 0.8500000238…). Para fidelidad en
  bordes .5: `mod = (ModClase as f32) as f64`.
- ⚠ RAREZA: `matoDragon` siempre `False` (:219, :245) → la rama `:295` (`MinHP + def`) es código muerto.
- ⚠ RAREZA: con `Municion=1` y `MunicionEqpObjIndex = 0` se lee `ObjData(0)` (fuera de rango si el array es 1-based → error 9).
  Normalmente lo impide el chequeo de flechas al disparar (fuera de alcance).

### F-12 Daño Usuario → NPC — `SistemaCombate.bas:302` (:305-329)
```vb
daño = CalcularDaño(UserIndex, NpcIndex)
If UserList(UserIndex).flags.Navegando = 1 And UserList(UserIndex).Invent.BarcoObjIndex > 0 Then
    daño = daño + RandomNumber(ObjData(UserList(UserIndex).Invent.BarcoObjIndex).MinHIT, ObjData(UserList(UserIndex).Invent.BarcoObjIndex).MaxHIT)
End If
If UserList(UserIndex).flags.Montando = 1 Then
    daño = daño + RandomNumber(ObjData(UserList(UserIndex).Invent.MonturaObjIndex).MinHIT, ObjData(UserList(UserIndex).Invent.MonturaObjIndex).MaxHIT)
End If
daño = daño - .Stats.def
If daño < 0 Then daño = 0
...
Call CalcularDarExp(UserIndex, NpcIndex, daño)
.Stats.MinHP = .Stats.MinHP - daño
```
- `daño: Long`; NPC `Stats.def: Integer`, `Stats.MinHP: Long`.
- `daño = max(0, F11 + [barco] + [montura] − npc.def)`. Puede ser 0.
- Exp se calcula **antes** de restar HP (F-30). Si sobrevive (`MinHP > 0`) → intento de apuñalar (F-20) con este `daño`, luego `SubirSkill(Apuñalar)` (:333-336).
- Mensaje con "¡…!" si `daño > 145` (sólo cosmético).
- ⚠ RAREZA: `Montando = 1` no verifica `MonturaObjIndex > 0`.

### F-13 Daño NPC → Usuario — `SistemaCombate.bas:365` (:373-422)
```vb
Dim daño As Integer, Lugar As Integer, absorbido As Integer, defbarco As Integer, defmontura As Integer
daño = RandomNumber(Npclist(NpcIndex).Stats.MinHIT, Npclist(NpcIndex).Stats.MaxHIT)
... defbarco = RandomNumber(Obj.MinDef, Obj.MaxDef)            ' si navega con barco
... defmontura = RandomNumber(Obj.MinDef, Obj.MaxDef)          ' si Montando=1
Lugar = RandomNumber(PartesCuerpo.bCabeza, PartesCuerpo.bTorso)  ' 1..6
Case bCabeza: absorbido = RandomNumber(casco.MinDef, casco.MaxDef)            ' si casco
Case Else:   si armadura: con escudo  absorbido = RandomNumber(arm.MinDef + esc.MinDef, arm.MaxDef + esc.MaxDef)
                          sin escudo  absorbido = RandomNumber(arm.MinDef, arm.MaxDef)
absorbido = absorbido + defbarco
absorbido = absorbido + defmontura
daño = daño - absorbido
If daño < 1 Then daño = 1
...
If .flags.Privilegios And PlayerType.User Then .Stats.MinHP = .Stats.MinHP - daño
```
- Todas **Integer** (i16). `Lugar`: 1 = cabeza (prob 1/6), 2..6 = cuerpo (5/6). Constantes `Declares.bas:259-266`.
- `daño = max(1, R(npcMin,npcMax) − (absCasco|absArm(+esc)) − defBarco − defMontura)`. **Mínimo 1**.
- Escudo sólo suma si hay **armadura** equipada; sin armadura y golpe al cuerpo → absorción 0 (+barco/montura).
- Sólo usuarios con bit `User` reciben daño (GMs inmunes).
- Orden RNG: daño → [barco] → [montura] → Lugar → [absorción].
- ⚠ RAREZA: `Montando` sin chequear `MonturaObjIndex > 0` (igual que F-12).

### F-14 Interrupción de meditación por golpe de NPC — `SistemaCombate.bas:424-431`
```vb
If daño > Fix(.Stats.MinHP / 100 * .Stats.UserAtributos(eAtributos.Inteligencia) * .Stats.UserSkills(eSkill.Meditar) / 100 * 12 / (RandomNumber(0, 5) + 7)) Then
    .flags.Meditando = False
```
- `umbral = trunc( HP/100 · INT · Meditar/100 · 12 / (R(0,5)+7) )` (todo f64; `HP` = `MinHP` **ya descontado** el golpe).
- Deja de meditar si `daño > umbral`. Divisor ∈ {7..12}. Sólo si `Meditando`.
- (En PvP, cualquier ataque corta meditación sin fórmula: `UsuarioAtacadoPorUsuario :1070-1077`.)

### F-15 Daño Usuario → Usuario — `SistemaCombate.bas:915` (:924-996)
```vb
Dim daño As Long, Lugar As Integer, absorbido As Long, defbarco As Integer, defmontura As Integer, Resist As Byte
daño = CalcularDaño(AtacanteIndex)
Call UserEnvenena(AtacanteIndex, VictimaIndex)
If .flags.Navegando = 1 And .Invent.BarcoObjIndex > 0 Then daño = daño + RandomNumber(Obj.MinHIT, Obj.MaxHIT)        ' barco atacante
If víctima navega con barco Then defbarco = RandomNumber(Obj.MinDef, Obj.MaxDef)
If .flags.Montando = 1 Then daño = daño + RandomNumber(Obj.MinHIT, Obj.MaxHIT)                                        ' montura atacante
If víctima Montando = 1 Then defmontura = RandomNumber(Obj.MinDef, Obj.MaxDef)
If .Invent.WeaponEqpObjIndex > 0 Then Resist = ObjData(.Invent.WeaponEqpObjIndex).Refuerzo
Lugar = RandomNumber(PartesCuerpo.bCabeza, PartesCuerpo.bTorso)
Case bCabeza (si casco):
    absorbido = RandomNumber(Obj.MinDef, Obj.MaxDef)
    absorbido = absorbido + defbarco - Resist
    absorbido = absorbido + defmontura - Resist
    daño = daño - absorbido
    If daño < 0 Then daño = 1
Case Else (si armadura): absorbido = RandomNumber(arm(+esc).MinDef, arm(+esc).MaxDef) ; mismas 4 líneas
UserList(VictimaIndex).Stats.MinHP = UserList(VictimaIndex).Stats.MinHP - daño
```
- `absorbido = Rdef + defBarco + defMontura − 2·Refuerzo` (Long, puede ser negativo → **aumenta** el daño).
- `daño' = daño − absorbido; si daño' < 0 → 1` (si = 0 queda 0).
- Orden RNG: F-11 → veneno (F-24, sólo si arma/munición envenena) → barco atk → barco def → montura atk → montura def → Lugar → absorción → (luego apuñalar F-20).
- Después: `SubirSkill(víctima, Tacticas)` (:998); si atacante sin hambre ni sed: `SubirSkill(Proyectiles|Armas|artes)` y apuñalar + `SubirSkill(Apuñalar)` (:1000-1020). Muerte si `MinHP <= 0` (:1022).
- `MinHP` víctima Integer − Long → Long → asignación Integer (overflow si daño > ~65k).
- ⚠ RAREZA: `Refuerzo` (penetración) se resta **dos veces** (`:961-962`, `:978-979`).
- ⚠ RAREZA: si la víctima **no** tiene casco (golpe a cabeza) o **no** tiene armadura (golpe al cuerpo), **no** se aplican defbarco/defmontura/Refuerzo: daño completo (las tiradas de RNG de barco/montura sí se consumieron).
- ⚠ RAREZA: clamp `If daño < 0 Then daño = 1` (daño exactamente 0 queda 0; negativo pasa a 1). Distinto de F-13 (`< 1 → 1`).
- ⚠ RAREZA: escudo de la víctima sólo suma con armadura puesta.

### F-16 Daño NPC → NPC — `SistemaCombate.bas:547` (:551-552)
```vb
Dim daño As Integer
daño = RandomNumber(.Stats.MinHIT, .Stats.MaxHIT)
Npclist(Victima).Stats.MinHP = Npclist(Victima).Stats.MinHP - daño
```
Sin defensa. Muere si `MinHP < 1`.

### F-17 Daño a "Puesto" + experiencia de entrenamiento — `SistemaCombate.bas:626` (:654-680)
```vb
daño = CalcularDaño(UserIndex)                    ' Long, rama "usuario"
+ barco R(MinHIT,MaxHIT) ; + montura R(MinHIT,MaxHIT)
If daño < 0 Then daño = 0
ExpaDar = daño * 1.58396226415094 * 200           ' Long
```
- `exp = rhe(daño · 1.58396226415094 · 200)` ≈ `daño · 316.79`. Si >0: party (`mdParty.ObtenerExito`) o `Exp += exp` con tope `MAXEXP = 199999999` (`Declares.bas:272`). Luego `SubirSkill(skill)`.
- Sin defensa ni evasión del objetivo.

---

## 5. Efectos especiales de golpe

### F-18 Golpe paralizante (artes marciales) vs NPC — `SistemaCombate.bas:700` (:715-722)
```vb
Dim res As Integer
res = RandomNumber(0, 100)
If res < (UserList(UserIndex).Stats.UserSkills(eSkill.artes) / 4) Then
    Npclist(NpcIndex).flags.Paralizado = 1
    Npclist(NpcIndex).flags.Inmovilizado = 0
    Npclist(NpcIndex).Contadores.Paralisis = IntervaloParalizado
```
- Prob = `#{r∈[0,100] : r < artes/4}/101` = `ceil(artes/4)/101` (artes=100 → 25/101 ≈ 24.75 %).
- Duración: `IntervaloParalizado` (Server.ini `[INTERVALOS]`, cargado `FileIO.bas:1605`; valor actual 500).
- ⚠ RAREZA: se evalúa **con cualquier arma** (no exige pelear sin arma), **ignora `AfectaParalisis`** del NPC, y se ejecuta aun si el NPC acaba de morir en `UserDañoNpc` (escribe flags en un slot liberado).

### F-19 Puede apuñalar — `Modulo_UsUaRiOs.bas:1040` (:1042-1046)
```vb
If ObjData(UserList(UserIndex).Invent.WeaponEqpObjIndex).Apuñala = 1 Then
    PuedeApuñalar = UserList(UserIndex).Stats.UserSkills(eSkill.Apuñalar) >= MIN_APUÑALAR _
                Or UserList(UserIndex).Clase = eClass.Asesino
```
`MIN_APUÑALAR = 10` (`Declares.bas:334`). Requiere arma con `Apuñala = 1`.
⚠ RAREZA: no se verifica posición "por la espalda" (heading), pese a los comentarios.

### F-20 Apuñalar — `Trabajo.bas:1169` (suerte :1181-1193, daño :1196-1214)
```vb
Public Sub DoApuñalar(..., ByVal daño As Integer)
Dim Suerte As Integer
Skill = UserList(UserIndex).Stats.UserSkills(eSkill.Apuñalar)
Case eClass.Asesino:           Suerte = Int(((0.00003 * Skill - 0.002) * Skill + 0.098) * Skill + 4.25)
Case eClass.Clerigo, Paladin:  Suerte = Int(((0.000003 * Skill + 0.0006) * Skill + 0.0107) * Skill + 4.93)
Case eClass.Bardo:             Suerte = Int(((0.000002 * Skill + 0.0002) * Skill + 0.032) * Skill + 4.81)
Case Else:                     Suerte = Int(0.0361 * Skill + 4.39)
If RandomNumber(0, 100) < Suerte Then
    If VictimUserIndex <> 0 Then
        If Clase = eClass.Asesino Then daño = Round(daño * 1.4, 0) Else daño = Round(daño * 1.5, 0)
        UserList(VictimUserIndex).Stats.MinHP = UserList(VictimUserIndex).Stats.MinHP - daño
    Else
        Npclist(VictimNpcIndex).Stats.MinHP = Npclist(VictimNpcIndex).Stats.MinHP - Int(daño * 2)
        Call SubirSkill(UserIndex, Apuñalar)
        Call CalcularDarExp(UserIndex, VictimNpcIndex, daño * 2)
```
- `Suerte = floor(polinomio(skill))` (f64, Horner tal cual); prob = `Suerte/101` (tirada `R(0,100) < Suerte`).
  Valores f64 a skill 100: Asesino 24.05 → 24; Clérigo/Paladín 15.0 → 15; Bardo 12.00999… → 12; resto 8.0 → 8 (verificado en f64 con el mismo orden de operaciones).
  ⚠ Ojo con la evaluación en f64 (p.ej. `0.0361*100+4.39` = 7.999999… o 8.0 → replicar exactamente en f64 con el mismo orden de operaciones).
- Daño **adicional** (se suma al golpe normal ya aplicado): vs usuario `round_half_even(daño·1.4)` Asesino / `·1.5` resto; vs NPC `floor(daño·2)` (= `2·daño`).
- Tipos: `daño` es **Integer** (el `Long` de F-12/F-15 se convierte con CInt al llamar → overflow si > 32767).
  `daño * 2` en la llamada a `CalcularDarExp` es Integer×Integer → overflow si daño > 16383.
- ⚠ RAREZA: vs NPC se llama `SubirSkill(Apuñalar)` **dos veces** (aquí :1212 y en el llamador `SistemaCombate.bas:335`); además el llamador lo sube aunque la apuñalada falle.
- ⚠ RAREZA: vs NPC, `CalcularDarExp` se llama **después** de restar HP → el clamp `ElDaño ≤ MinHP` usa la vida restante.
- La muerte por apuñalada se detecta después en el llamador (`:340` / `:1022`).

### F-21 Desarmar — `Trabajo.bas:1492` (tabla :1497-1529, tirada :1530-1533)
Llamado en cada impacto PvP (`SistemaCombate.bas:899`), **sin** condición de clase ni de arma.
| skill artes | Suerte |
|---|---|
| -1..10 | 35 |
| 11..20 | 30 |
| 21..30 | 28 |
| 31..40 | 24 |
| 41..50 | 22 |
| 51..60 | 20 |
| 61..70 | 18 |
| 71..80 | 15 |
| 81..90 | 10 |
| 91..99 | 7 |
| 100 | 5 |
`res = RandomNumber(1, Suerte)`; si `res <= 2` → desequipa arma de la víctima. Prob = `2/Suerte` (5 % … 40 %).
⚠ RAREZA: lo puede hacer cualquier clase con cualquier arma; se ejecuta aunque la víctima no tenga arma.

### F-22 Hurtar al golpear — `Trabajo.bas:1433` (:1439-1452)
Clase `Gladiador` (comentario dice "Bandido") con "guantes" = anillo equipado con `DefensaMagicaMin = 0 And DefensaMagicaMax = 0`.
`res = RandomNumber(1,100)`; `res < 20` → robo (prob 19 %).

### F-23 Golpe inmovilizador (mano) — `Trabajo.bas:1463` (:1469-1484)
```vb
If UserList(VictimaIndex).flags.Paralizado = 1 Then Exit Sub
' anillo equipado con DefensaMagicaMin=0 y Max=0 ("guantes")
Dim res As Integer
If (RandomNumber(1, 100) <= 25) Then
If res < TieneObjetos(869, 1, UserIndex) Then Exit Sub
    UserList(VictimaIndex).flags.Paralizado = 1
    UserList(VictimaIndex).Counters.Paralisis = IntervaloParalizado / 2
```
- Prob 25 %. Duración `rhe(IntervaloParalizado / 2)` (Integer).
- ⚠ RAREZA: **sin chequeo de clase** (comentario: "Thief"); `res` siempre 0 y `TieneObjetos` es Boolean (True = −1) → `0 < −1`/`0 < 0` siempre False → la línea :1482 nunca sale. No respeta `SUPERANILLO`. No setea `Inmovilizado`.

### F-24 Veneno por arma (PvP) — `SistemaCombate.bas:1421` (:1424-1435)
```vb
ObjInd = WeaponEqpObjIndex ; si proyectil=1 → ObjInd = MunicionEqpObjIndex
If ObjData(ObjInd).Envenena = 1 Then
    If RandomNumber(1, 100) < 60 Then UserList(VictimaIndex).flags.Envenenado = 1
```
Prob **59 %**. Se llama siempre que hubo impacto PvP (antes de absorción). No hay veneno por arma vs NPC.

### F-25 Veneno de NPC — `MODULO_NPCs.bas:601` (:604-606), invocado en `SistemaCombate.bas:520`
`N = RandomNumber(1,100)`; `N < 30` → `Envenenado = 1` (prob **29 %**), sólo si `Npclist.Veneno = 1` y el NPC impactó.
(El daño por tick del veneno está fuera de alcance: `IntervaloVeneno`.)

---

## 6. Stamina y costes físicos

### F-26 Coste de stamina por ataque — `SistemaCombate.bas:730` (:747-748)
```vb
If .Stats.MinSta >= 10 Then
    Call QuitarSta(UserIndex, RandomNumber(1, 10))
Else  ' "Estas muy cansado para luchar" → no ataca
```
`QuitarSta` (`Trabajo.bas:1223`): `MinSta = max(0, MinSta − Cantidad)` (Cantidad Integer). Coste uniforme 1..10, se cobra **antes** de saber si hay objetivo.
Además `Counters.Trabajando` y `Counters.Ocultando` −1 si ≠0 cuando el golpe no encontró user/NPC (:808-810).

---

## 7. Subida de skills por uso

### F-27 `SubirSkill` — `Modulo_UsUaRiOs.bas:1050` (:1053-1090)
```vb
If .flags.Hambre = 0 And .flags.Sed = 0 Then
    If .Stats.UserSkills(Skill) = MAXSKILLPOINTS Then Exit Sub
    Lvl = .Stats.ELV
    If Lvl > UBound(LevelSkill) Then Lvl = UBound(LevelSkill)
    If .Stats.UserSkills(Skill) >= LevelSkill(Lvl).LevelValue Then Exit Sub
    If Lvl <= 3 Then Prob = 25 ElseIf Lvl < 6 Then 35 ElseIf Lvl < 10 Then 40 ElseIf Lvl < 20 Then 45 Else 50
    If RandomNumber(1, Prob) = 7 Then
        skill += 1 ; Exp += 50 (tope MAXEXP) ; CheckUserLevel
```
- `MAXSKILLPOINTS = 100` (`Declares.bas:356`). `LevelSkill(1..50)` hardcodeado en `General.bas:221-270`:
  `3,5,7,10,13,15,17,20,23,25,27,30,33,35,37,40,43,45,47,50,53,55,57,60,63,65,67,70,73,75,77,80,83,85,87,90,93,95,97,100`, y 100 para 41..50.
- Prob por llamada = `1/Prob` (1/25, 1/35, 1/40, 1/45, 1/50). Siempre consume 1 RNG si pasa los chequeos.
- Puntos donde se llama en este alcance:
  - PvE impacto: skill de ataque (`SistemaCombate.bas:155`); escudo al rechazar (`:202`); Tácticas tras cada ataque de NPC, impacte o no (`:528`); Apuñalar (`:335` + `Trabajo.bas:1212`).
  - PvP: DefensaEscudos al rechazar (`:870`); Tácticas víctima en cada impacto (`:998`); skill de ataque y Apuñalar del atacante si sin hambre/sed (`:1000-1019`).
  - Puesto: skill de ataque (`:694`).
  - Hechizos: `Magia` cuando el hechizo tuvo efecto (`modHechizos.bas:428`, `:466`, `:501`).
- ⚠ RAREZA: la skill `Resistencia` (eSkill 9) nunca sube ni se usa (líneas `Resis` comentadas `modHechizos.bas:429`, `:467`).

---

## 8. Experiencia por daño

### F-30 `CalcularDarExp` — `SistemaCombate.bas:1352` (:1362-1378)
```vb
If ElDaño <= 0 Then ElDaño = 0
If Npclist(NpcIndex).Stats.MaxHP <= 0 Then Exit Sub
If ElDaño > Npclist(NpcIndex).Stats.MinHP Then ElDaño = Npclist(NpcIndex).Stats.MinHP
ExpaDar = CLng(ElDaño * (Npclist(NpcIndex).GiveEXP / Npclist(NpcIndex).Stats.MaxHP))
If ExpaDar <= 0 Then Exit Sub
If ExpaDar > Npclist(NpcIndex).flags.ExpCount Then
    ExpaDar = Npclist(NpcIndex).flags.ExpCount
    Npclist(NpcIndex).flags.ExpCount = 0
Else
    Npclist(NpcIndex).flags.ExpCount = Npclist(NpcIndex).flags.ExpCount - ExpaDar
```
- `exp = CLng( min(max(d,0), npcHP) · (GiveEXP / MaxHP) )` (f64, bancario), limitado por el pozo `ExpCount` (Long).
- Todos Long; `Stats.Exp` es **Double** (`Declares.bas:965`), tope `MAXEXP`.
- Si ExpCount ya es 0 y `exp > 0` → da 0 (pero entra al `If ExpaDar > 0` falso → no mensaje).

---

## 9. Hechizos — validación y costes

### F-40 `PuedeLanzar` — `modHechizos.bas:239`
```vb
If Hechizos(HechizoIndex).NeedAnillo > 0 Then
    If UserList(UserIndex).Invent.AnilloEqpObjIndex > 1 Then
        If ObjData(UserList(UserIndex).Invent.AnilloEqpObjIndex).AnilloPower < Hechizos(HechizoIndex).NeedAnillo Then
            PuedeLanzar = True
            Exit Function
        End If
    Else
        ... PuedeLanzar = False
    End If
End If
If UserList(UserIndex).Stats.UserSkills(eSkill.Magia) < Hechizos(HechizoIndex).MinSkill Then ... False      ' :269
If UserList(UserIndex).Stats.MinSta < Hechizos(HechizoIndex).StaRequerido Then ... False                     ' :275
If Hechizos(HechizoIndex).Tipo = uInvocacion Then
    If UserList(UserIndex).Clase = eClass.Druida And UserList(UserIndex).Invent.AnilloEqpObjIndex = FLAUTAMAGICA Then DruidManaBonus = 0.7 Else 1
Else
    DruidManaBonus = 1
If UserList(UserIndex).Stats.MinMAN < Hechizos(HechizoIndex).ManaRequerido * DruidManaBonus Then ... False   ' :296
```
- Orden: muerto (:248) → anillo (:254) → skill Magia ≥ MinSkill → `MinSta ≥ StaRequerido` → `MinMAN ≥ ManaRequerido·bonus`.
- `DruidManaBonus: Single` (0.7f32 → comparación Integer vs `Integer*Single` = Double: `MinMAN < ManaReq · 0.699999988079071`).
- `FLAUTAMAGICA = 208`, `LAUDMAGICO = 696` (`Declares.bas:163-165`).
- ⚠ RAREZA GRAVE: si el hechizo pide anillo y el anillo equipado tiene `AnilloPower < NeedAnillo` → devuelve **True sin chequear skill, stamina ni maná** (el mensaje de error está comentado). Si `AnilloPower >= NeedAnillo` sigue con los chequeos normales. Anillo índice 1 cuenta como "sin anillo" (`> 1`).
- ⚠ RAREZA: el bonus 0.7 sólo se aplica al chequeo de hechizos de invocación, pero el cobro con 0.5 es para mimetismo (F-41) → el chequeo de mimetismo exige maná completo.

### F-41 Cobro de maná y stamina — `modHechizos.bas`
Terreno `HandleHechizoTerreno :406` (:427-438):
```vb
If UserList(UserIndex).Clase = eClass.Druida And UserList(UserIndex).Invent.AnilloEqpObjIndex = FLAUTAMAGICA Then
    UserList(UserIndex).Stats.MinMAN = UserList(UserIndex).Stats.MinMAN - Hechizos(uh).ManaRequerido * 0.7
Else
    UserList(UserIndex).Stats.MinMAN = UserList(UserIndex).Stats.MinMAN - Hechizos(uh).ManaRequerido
End If
If UserList(UserIndex).Stats.MinMAN < 0 Then UserList(UserIndex).Stats.MinMAN = 0
UserList(UserIndex).Stats.MinSta = UserList(UserIndex).Stats.MinSta - Hechizos(uh).StaRequerido
If UserList(UserIndex).Stats.MinSta < 0 Then UserList(UserIndex).Stats.MinSta = 0
```
Usuario `HandleHechizoUsuario :445` (:469-476) y NPC `HandleHechizoNPC :484` (:505-513):
```vb
If Clase = eClass.Druida And AnilloEqpObjIndex = FLAUTAMAGICA And Hechizos(uh).Mimetiza = 1 Then
    MinMAN = MinMAN - Hechizos(uh).ManaRequerido * 0.5
Else
    MinMAN = MinMAN - Hechizos(uh).ManaRequerido
```
- `MinMAN: Integer`; `MinMAN − ManaReq·0.7` es Double → **rhe** al asignar (p.ej. ManaReq=25: 25·0.7=17.5 → `MinMAN − 17.5` → .5 → par). Clamp ≥ 0. Stamina: `max(0, MinSta − StaRequerido)`.
- Sólo se cobra si `b = True` (el hechizo tuvo efecto). Antes del cobro: `SubirSkill(Magia)`.
- Terreno: descuento 0.7 a druida+flauta para **cualquier** hechizo de terreno (no sólo invocación).
- ⚠ RAREZA: `HandleHechizoNPC` no exige `ModoCombate` (los otros dos sí, :412 / :451).

### F-42 Rango de lanzamiento — `modHechizos.bas:520` (:530, :541, :552, :558)
```vb
If Abs(UserList(UserList(UserIndex).flags.TargetUser).Pos.Y - UserList(UserIndex).Pos.Y) <= RANGO_VISION_Y Then
```
`RANGO_VISION_Y = 6` (`AI_NPC.bas:49`). ⚠ RAREZA: sólo se valida la distancia **vertical**; no X ni mapa. `MAXDISTANCIAMAGIA = 18` (`SistemaCombate.bas:40`) está declarada y no se usa.
Al final: `Counters.Trabajando` y `Counters.Ocultando` −1 si ≠0 (:573-577), aunque no pueda lanzar.

---

## 10. Hechizos — daño y curación (usuario lanza)

### F-50 Curación a NPC — `modHechizos.bas:1116` (:1127-1134)
```vb
daño = RandomNumber(Hechizos(hIndex).MinHP, Hechizos(hIndex).MaxHP)
daño = daño + Porcentaje(daño, 3 * UserList(UserIndex).Stats.ELV)
Npclist(NpcIndex).Stats.MinHP = min(MaxHP, MinHP + daño)
```
`cura = d + rhe(d·3·ELV/100)` con `d = R(MinHP,MaxHP)`. `3 * ELV`: Integer×Byte → Integer.

### F-51 Daño mágico a NPC — `modHechizos.bas:1116` (:1138-1182)
```vb
daño = RandomNumber(Hechizos(hIndex).MinHP, Hechizos(hIndex).MaxHP)
daño = daño + Porcentaje(daño, 3 * UserList(UserIndex).Stats.ELV)
If UserList(UserIndex).Invent.WeaponEqpObjIndex > 0 Then
    If ObjData(UserList(UserIndex).Invent.WeaponEqpObjIndex).StaffDamageBonus > 0 Then
        daño = daño + ObjData(UserList(UserIndex).Invent.WeaponEqpObjIndex).StaffDamageBonus ')) ' / 100
    Else
        daño = daño - (daño * 0.1)
    End If
Else
    daño = daño - (daño * 0.2)
End If
If UserList(UserIndex).Invent.AnilloEqpObjIndex = LAUDMAGICO Or UserList(UserIndex).Invent.AnilloEqpObjIndex = FLAUTAMAGICA Then
    daño = daño * 1.04  'laud magico de los bardos
End If
daño = daño - Npclist(NpcIndex).Stats.defM
If daño < 0 Then daño = 0
Npclist(NpcIndex).Stats.MinHP = Npclist(NpcIndex).Stats.MinHP - daño
Call CalcularDarExp(UserIndex, NpcIndex, daño)
```
- `daño: Long`. Pasos (cada asignación redondea bancario):
  1. `d0 = R(MinHP, MaxHP)`
  2. `d1 = d0 + rhe(d0·3·ELV/100)`
  3. arma con `StaffDamageBonus>0`: `d2 = d1 + bonus` (**suma plana**, el `/100` está comentado); arma sin bonus: `d2 = rhe(d1 − d1·0.1)`; sin arma: `d2 = rhe(d1 − d1·0.2)`
  4. laúd/flauta: `d3 = rhe(d2·1.04)`
  5. `d4 = max(0, d3 − npc.defM)` (`defM: Integer`, `Declares.bas:1243`)
- PvE usa **3·ELV %**; PvP usa **2·ELV %** (F-53).
- ⚠ RAREZA: el chequeo de clase Mago / `StaffAffected` está comentado → la penalización sin báculo (−10 %/−20 %) y el bonus de báculo se aplican a **todas** las clases y a **todos** los hechizos. Cualquier arma (espada) sin bonus da −10 %, sin arma −20 %.
- ⚠ RAREZA: laúd/flauta ×1.04 se aplica a cualquier clase que los tenga equipados.
- Exp: `CalcularDarExp` **después** de restar HP (en `:1177`, la resta está en `:1175`) → clamp con HP restante (diferente del golpe físico, F-12). Muere si `MinHP < 1`.

### F-52 Curación a usuario — `modHechizos.bas:1223` (:1450-1482)
```vb
daño = RandomNumber(Hechizos(H).MinHP, Hechizos(H).MaxHP)
daño = daño + Porcentaje(daño, 3 * UserList(UserIndex).Stats.ELV)
UserList(tempChr).Stats.MinHP = UserList(tempChr).Stats.MinHP + daño
If ... > MaxHP Then = MaxHP
```
`cura = d + rhe(d·3·ELV_lanzador/100)`, tope MaxHP. (`MinHP` Integer + Long → asignación Integer.)

### F-53 Daño mágico a usuario (PvP) — `modHechizos.bas:1223` (:1494-1543)
```vb
daño = RandomNumber(Hechizos(H).MinHP, Hechizos(H).MaxHP)
daño = daño + Porcentaje(daño, 2 * UserList(UserIndex).Stats.ELV)
If Hechizos(H).StaffAffected Then
    If UserList(UserIndex).Clase = eClass.Mago Then
        If UserList(UserIndex).Invent.WeaponEqpObjIndex > 0 Then
            daño = (daño * (ObjData(UserList(UserIndex).Invent.WeaponEqpObjIndex).StaffDamageBonus + 70)) / 100
        Else
            daño = daño * 0.7 'Baja daño a 70% del original
        End If
    End If
End If
If UserList(UserIndex).Invent.AnilloEqpObjIndex = LAUDMAGICO Or UserList(UserIndex).Invent.AnilloEqpObjIndex = FLAUTAMAGICA Then
    daño = daño * 1.04  'laud magico de los bardos
End If
If (UserList(tempChr).Invent.CascoEqpObjIndex > 0) Then
    daño = daño - RandomNumber(ObjData(casco).DefensaMagicaMin, ObjData(casco).DefensaMagicaMax)
End If
If (UserList(tempChr).Invent.AnilloEqpObjIndex > 0) Then
    daño = daño - RandomNumber(ObjData(anillo).DefensaMagicaMin, ObjData(anillo).DefensaMagicaMax)
End If
If (UserList(tempChr).Invent.WeaponEqpObjIndex > 0) Then
    daño = (daño + ObjData(UserList(tempChr).Invent.WeaponEqpObjIndex).DañoMagico)
End If
If daño < 0 Then daño = 0
If Not PuedeAtacar(UserIndex, tempChr) Then Exit Sub
...
UserList(tempChr).Stats.MinHP = UserList(tempChr).Stats.MinHP - daño
```
- `daño: Long`. Pasos:
  1. `d0 = R(MinHP,MaxHP)`; `d1 = d0 + rhe(d0·2·ELV/100)`
  2. si `StaffAffected` y lanzador Mago: con arma `d2 = rhe(d1·(StaffDamageBonus+70)/100)` (Long×Integer → Long, `/` → Double); sin arma `d2 = rhe(d1·0.7)`
  3. laúd/flauta (lanzador): `d3 = rhe(d2·1.04)`
  4. `d4 = d3 − R(casco.DefMagMin, casco.DefMagMax) − R(anillo.DefMagMin, anillo.DefMagMax)` (víctima)
  5. `d5 = d4 + arma_víctima.DañoMagico`
  6. `d = max(0, d5)`
- Muere si `MinHP < 1`.
- ⚠ RAREZA: el `DañoMagico` del **arma de la víctima** se **suma** al daño recibido (no al infligido).
- ⚠ RAREZA: un Mago con un arma cualquiera sin `StaffDamageBonus` hace 70 % (igual que sin arma).
- ⚠ RAREZA: las tiradas RNG de defensa mágica se consumen **antes** de `PuedeAtacar`; si no puede atacar, `Exit Sub` sin efecto (RNG gastado).
- ⚠ RAREZA: anillo "guante" de Gladiador (DefMag 0/0) da `R(0,0)=0`, sin efecto. `SUPERANILLO` no protege del daño.
- No hay skill de resistencia mágica: la única "resistencia" es DefensaMagica de casco+anillo.

### F-54 Hambre / Sed — `modHechizos.bas:1243-1346`
- `SubeHam=1`: `MinHam = min(MaxHam, MinHam + R(MinHam_h, MaxHam_h))` (:1247-1251).
- `SubeHam=2`: `MinHam −= R(...)`; si `< 1` → 0 y `Hambre = 1` (:1274-1290). Requiere `PuedeAtacar`; sobre sí mismo → `Exit Sub` (:1266-1270).
- `SubeSed=1/2`: igual con `MinAGU/MaxAGU`, `MinSed/MaxSed` del hechizo, flag `Sed` (:1300-1341). ⚠ RAREZA: `SubeSed=2` sí permite auto-objetivo (Ham no).

### F-55 Agilidad / Fuerza — `modHechizos.bas:1349-1447`
```vb
daño = RandomNumber(Hechizos(H).MinAgilidad, Hechizos(H).MaxAgilidad)
UserList(tempChr).flags.DuracionEfecto = 1200
UserList(tempChr).Stats.UserAtributos(eAtributos.Agilidad) = UserList(tempChr).Stats.UserAtributos(eAtributos.Agilidad) + daño
If ... > MAXATRIBUTOS Then ... = MAXATRIBUTOS
...  (SubeAgilidad = 2)
UserList(tempChr).flags.DuracionEfecto = 700
UserList(tempChr).Stats.UserAtributos(eAtributos.Agilidad) = UserList(tempChr).Stats.UserAtributos(eAtributos.Agilidad) - daño
If ... < MINATRIBUTOS Then ... = MINATRIBUTOS
```
- Buff (=1): `+R(min,max)`, tope `MAXATRIBUTOS = 35`, `DuracionEfecto = 1200` (Long, ticks). Debuff (=2): `−R`, piso `MINATRIBUTOS = 6`, `DuracionEfecto = 700`. Igual para Fuerza (`MinFuerza/MaxFuerza`, :1418-1444). `TomoPocion = True`.
- ⚠ RAREZA: `UserAtributos` es **Byte** y el clamp se hace después de asignar → si `atributo − daño < 0` (o `> 255`) → **runtime error 6 Overflow** antes del clamp.
- ⚠ RAREZA: `DuracionEfecto` se sobrescribe (no acumula) y los buffs se apilan sobre el valor actual (sin respaldo aquí).
- Buff a criminal requiere quitar seguro, pero aquí no llama a `VolverCriminal` (sí en invisibilidad/remover parálisis).

### F-56 Maná / Stamina — `modHechizos.bas:1565-1646`
```vb
UserList(tempChr).Stats.MinMAN = UserList(tempChr).Stats.MinMAN + daño       ' :1568
UserList(tempChr).Stats.MinMAN = UserList(tempChr).Stats.MinMAN - daño       ' :1599
UserList(tempChr).Stats.MinSta = UserList(tempChr).Stats.MinSta + daño       ' :1610
UserList(tempChr).Stats.MinSta = UserList(tempChr).Stats.MinSta - daño       ' :1639
```
- ⚠ RAREZA GRAVE: **nunca se tira** `R(MiMana, MaMana)` ni `R(MinSta, MaxSta)` del hechizo (campos `Declares.bas:618-623` sin uso). `daño` es el valor residual de la última rama ejecutada en el mismo Sub (Ham/Sed/Agi/Fue/HP) o **0**. Un hechizo que sólo sube/baja maná o stamina no tiene efecto numérico (pero cobra maná y sube skill).
- Topes: `≤ MaxMAN` / `≤ MaxSta`; para restas `< 1 → 0`.

### Orden de evaluación dentro de `HechizoPropUsuario`
Un mismo hechizo puede tener varios `Sube*`; se evalúan en orden Ham → Sed → Agi → Fue → HP → Maná → Sta, compartiendo `daño` y `b`. Al inicio: objetivo muerto → sale (:1237).

---

## 11. Hechizos — estados (usuario lanza)

Todas las duraciones son contadores en ticks del timer del servidor; valores de `Server.ini [INTERVALOS]`
(`FileIO.bas:1605` IntervaloParalizado, `:1608` IntervaloInvisible, `:1617` IntervaloInvocacion; actuales 500 / 500 / 1001).
Decremento: `General.bas:1071` (parálisis usuario: `>0 → −1`, en 0 limpia Paralizado+Inmovilizado), `:1040` (NPC), `:1051` (ceguera/estupidez comparten `Counters.Ceguera`), `:1024` (invisibilidad cuenta **hacia arriba** hasta `IntervaloInvisible`).

### F-60 Invisibilidad (a usuario) — `modHechizos.bas:601-658`
`flags.invisible = 1` (:653). No toca `Counters.Invisibilidad`.
Bloqueos: objetivo muerto, saliendo, mapa `InviSinEfecto > 0`, Armada ayudando a criminal / seguro activo (si no es zona de pelea, convierte en criminal :641), usuario normal → GM objetivo (sale sin `b`).
⚠ RAREZA: como el contador no se resetea, re-lanzar invisibilidad **no renueva** la duración (sigue contando desde el valor previo; `General.bas:1026`).

### F-61 Envenenar / Curar veneno — `:660-673`, `:675-710`
`Envenenado = 1` sin tirada ni resistencia (requiere `PuedeAtacar`, no a sí mismo). Curar: `Envenenado = 0`.

### F-62 Maldición / Remover / Bendición — `:712-737`
Sólo flags (`Maldicion`, `Bendicion`); sin efecto numérico en este alcance. Remover/Bendición sin ningún chequeo.

### F-63 Paralizar / Inmovilizar usuario — `modHechizos.bas:739-769`
```vb
If UserList(tU).flags.Paralizado = 0 Then
    ...
    b = True
    If UserList(tU).Invent.AnilloEqpObjIndex = SUPERANILLO Then ... Exit Sub
    If Hechizos(H).Inmoviliza = 1 Then UserList(tU).flags.Inmovilizado = 1
    UserList(tU).flags.Paralizado = 1
    UserList(tU).Counters.Paralisis = IntervaloParalizado
```
- Duración `IntervaloParalizado`. Inmovilizar = Paralizado=1 **y** Inmovilizado=1 (comparte contador).
- Inmunidad: `SUPERANILLO = 700` (`modHechizos.bas:34`) — pero `b = True` ya se puso → **se cobra maná y sube skill**.
- Si ya está paralizado: nada, `b` queda como estaba (no cobra).
- Sin tirada de éxito/resistencia.

### F-64 Remover parálisis / estupidez — `:772-799`, `:801-826`
Remover parálisis: limpia `Inmovilizado` y `Paralizado` (no resetea `Counters.Paralisis`). Remover estupidez: `Estupidez = 0`.

### F-65 Resucitar — `modHechizos.bas:829-933`
Requisitos: objetivo muerto, sin `SeguroResu`, mapa sin `ResuSinEfecto`, **`MinSta = MaxSta` del lanzador** (:847), Mago con arma: `StaffPower >= NeedStaff` (:854-861); Bardo: `LAUDMAGICO`; Druida: `FLAUTAMAGICA`.
Efecto sobre el resucitado (:902-909): `MinAGU=0, Sed=1, MinHam=0, Hambre=1, MinMAN=0, MinSta=0`, luego `RevivirUsuario` (fuera de alcance).
Coste de vida del lanzador (:912-917):
```vb
If (TriggerZonaPelea(UserIndex, tU) <> TRIGGER6_PERMITE) Then
    If UserList(UserIndex).flags.Privilegios And PlayerType.User Then
        UserList(UserIndex).Stats.MinHP = UserList(UserIndex).Stats.MinHP * (1 - UserList(tU).Stats.ELV * 0.015)
```
- `HP' = rhe( HP · (1 − ELV_objetivo · 0.015) )` (Integer). ELV 40 → ×0.4. **ELV ≥ 67 → factor ≤ 0** → el lanzador muere.
- Si `HP' <= 0` → `UserDie(lanzador)`, `b = False` (no cobra maná) **pero el objetivo igual resucita** (:928).
- ⚠ RAREZA: Mago **sin arma** no tiene chequeo de báculo (sólo se valida si tiene arma equipada).
- ⚠ RAREZA: `daño` (`:876-880`, suma `DañoMagico` del arma) se calcula y no se usa (código muerto).
- ⚠ RAREZA: si el objetivo no estaba muerto, `b = False` pisa un `b = True` previo del mismo hechizo.

### F-66 Ceguera — `modHechizos.bas:935-952`
```vb
UserList(tU).flags.Ceguera = 1
UserList(tU).Counters.Ceguera = IntervaloParalizado / 3
```
Duración `rhe(IntervaloParalizado/3)` (500/3=166.67 → 167). Sin chequeo de SUPERANILLO.

### F-67 Estupidez (turbación) — `modHechizos.bas:954-972`
```vb
If UserList(tU).flags.Estupidez = 0 Then
    UserList(tU).flags.Estupidez = 1
    UserList(tU).Counters.Ceguera = IntervaloParalizado
```
Usa el contador `Ceguera` (no `Counters.Estupidez`); duración `IntervaloParalizado`. Sin SUPERANILLO.
⚠ RAREZA: ceguera y estupidez comparten `Counters.Ceguera`; lanzar una pisa la duración de la otra, y al expirar se limpian ambas.

---

## 12. Hechizos — estados sobre NPC (usuario lanza) — `modHechizos.bas:976`

| Efecto | Líneas | Regla |
|---|---|---|
| Invisibilidad | 985-989 | `flags.invisible=1`, sin chequeos |
| Envenenar | 991-1000 | requiere `PuedeAtacarNPC`; `Envenenado=1` |
| Curar veneno | 1002-1006 | `Envenenado=0` |
| Maldición / Remover / Bendición | 1008-1029 | flags |
| Paralizar | 1031-1048 | si `AfectaParalisis = 0`: `Paralizado=1, Inmovilizado=0, Contadores.Paralisis = IntervaloParalizado`; si ≠0 "inmune", `b=False`, sale |
| Remover parálisis | 1050-1095 | sólo dueño (mascota), Guardia Real si Armada, Guardia Caos si Caos; pone `Paralizado=0, Contadores.Paralisis=0` |
| Inmovilizar | 1097-1112 | si `AfectaParalisis = 0`: `Inmovilizado=1, Paralizado=0, Contadores.Paralisis = IntervaloParalizado` |

- `Contadores.Paralisis: Integer` (NPC), `AfectaParalisis: Byte`.
- ⚠ RAREZA: el flag se llama `AfectaParalisis` pero **0 = es afectado**, ≠0 = inmune (semántica invertida).
- ⚠ RAREZA: Remover parálisis no limpia `Inmovilizado`; para NPC sin dueño que no es guardia no hay mensaje ni efecto (b sin cambios). Línea 1071 inalcanzable.
- ⚠ RAREZA: Inmovilizar sobre NPC inmune no pone `b=False` ni sale (a diferencia de Paralizar).

---

## 13. Invocación y terreno

### F-70 Invocación — `modHechizos.bas:347` (:353-397)
- Límite `MAXMASCOTAS = 3` (`Declares.bas:375`); no en mapa seguro / trigger zona segura.
- Invoca `Hechizos.cant` NPCs `NumNpc` en la posición objetivo mientras `NroMascotas < 3`; cada uno: `TiempoExistencia = IntervaloInvocacion` (Long), `GiveGLD = 0`.
- ⚠ RAREZA: si un `SpawnNpc` falla → `Exit Sub` **sin `b = True`** → las mascotas ya creadas quedan pero no se cobra maná ni sube skill.

### F-71 Revelar invisibles (área) — `modHechizos.bas:305` (:320-334)
Cuadrado `[X−8, X+8] × [Y−8, Y+8]` alrededor del objetivo.
⚠ RAREZA: sólo envía FX/partícula sobre los invisibles; **no** les quita la invisibilidad. Siempre `b = True`.

---

## 14. Hechizos lanzados por NPC

### F-80 NPC → usuario — `modHechizos.bas:36`
Precondiciones: `CanAttack`, objetivo no invisible ni oculto, mapa sin `MagiaSinEfecto` (:42-46).
- `SubeHP = 1` (:51-62): `daño (Integer) = R(MinHP,MaxHP)`; **cura** al usuario (tope MaxHP).
  ⚠ RAREZA: el mensaje dice "te ha quitado … puntos de vida" pero suma vida.
- `SubeHP = 2` (:64-104), sólo si objetivo tiene bit `User`:
```vb
daño = RandomNumber(Hechizos(Spell).MinHP, Hechizos(Spell).MaxHP)
If CascoEqpObjIndex > 0 Then daño = daño - RandomNumber(casco.DefensaMagicaMin, casco.DefensaMagicaMax)
If AnilloEqpObjIndex > 0 Then daño = daño - RandomNumber(anillo.DefensaMagicaMin, anillo.DefensaMagicaMax)
If daño < 0 Then daño = 0
UserList(UserIndex).Stats.MinHP = UserList(UserIndex).Stats.MinHP - daño
```
  `d = max(0, R(min,max) − R(cascoDM) − R(anilloDM))` (Integer). Sin nivel, sin `DañoMagico` de arma de la víctima (a diferencia de F-53). Muere si `MinHP < 1`.
- Paraliza/Inmoviliza (:108-128): si no paralizado → SUPERANILLO inmune (y `Exit Sub`: corta el resto del hechizo); `Inmovilizado=1` si Inmoviliza; `Paralizado=1`; `Counters.Paralisis = IntervaloParalizado`.
- Estupidez (:130-146): si `Estupidez=0` → SUPERANILLO inmune; `Estupidez=1`; `Counters.Ceguera = IntervaloInvisible`.
  ⚠ RAREZA: duración de estupidez por NPC = `IntervaloInvisible`, por usuario = `IntervaloParalizado` (F-67).

### F-81 NPC → NPC — `modHechizos.bas:151` (:159-176)
Sólo `SubeHP = 2`: `MinHP −= R(MinHP,MaxHP)` (`daño` Integer). ⚠ RAREZA: no resta `defM` (el usuario→NPC sí, F-51).

---

## 15. Reglas de rango / permiso con números

| Regla | Ubicación | Valor |
|---|---|---|
| Distancia máx. ataque a NPC | `SistemaCombate.bas:1239` | `Distancia >= 18` → no (`MAXDISTANCIAARCO = 18`, `:39`) |
| Distancia máx. ataque a usuario | `SistemaCombate.bas:883` | `Distancia > 18` → no |
| Armada ataca en ciudad segura | `:1170` | mapas 58, 59, 60 |
| Caos ataca en ciudad segura | `:1178` | mapas 151, 156 |
| Rey pretoriano | `:580`, `:1341` | no atacable si `pretorianosVivos > 0` |

⚠ RAREZA: NPC usa `>=` y usuario `>` con la misma constante (18 bloquea vs NPC, permite vs usuario).

---

## 16. Resumen de rarezas destacadas

1. `PuedeLanzar`: anillo con `AnilloPower < NeedAnillo` → lanza **sin chequear skill/stamina/maná** (F-40).
2. Hechizos de maná/stamina usan `daño` residual (normalmente 0): no hacen nada numéricamente (F-56).
3. PvP físico: `Refuerzo` restado dos veces; barco/montura/penetración ignorados si la víctima no tiene casco/armadura; clamp `<0 → 1` (F-15).
4. Daño mágico PvP: el `DañoMagico` del arma de la **víctima** aumenta el daño recibido (F-53).
5. Daño mágico PvE: penalización/bonus de báculo aplicados a todas las clases (chequeo comentado) (F-51).
6. `0/0` en probabilidad de rechazo PvP (Def=Tac=0 con escudo) → runtime error (F-09).
7. Debuff de Agilidad/Fuerza puede desbordar Byte antes del clamp (F-55).
8. Golpe paralizante por "artes" funciona con cualquier arma e ignora inmunidad del NPC (F-18).
9. `DoHandInmo` sin chequeo de clase; condición `res < TieneObjetos(...)` muerta (F-23). `Desarmar` sin restricción de clase (F-21).
10. Apuñalar vs NPC sube skill dos veces; exp calculada tras restar HP; daño Integer (overflow) (F-20).
11. `ModifClase` Single trunca los Double de Balance.dat (F-11); `ModClase.Escudo` sin uso (F-02).
12. Rango de hechizo sólo vertical (F-42); revelar invisibles sólo visual (F-71); invisibilidad no renueva duración (F-60).
13. Ceguera/estupidez comparten contador; estupidez por NPC usa `IntervaloInvisible` (F-66/67/80).
14. NPC "cura" con `SubeHP=1` y mensaje de daño (F-80); NPC→NPC ignora `defM` (F-81).
15. Resucitar: objetivo resucita aunque el lanzador muera; Mago sin arma no requiere báculo; con ELV objetivo ≥ 67 el lanzador siempre muere (F-65).
16. Datos: clases `Mercenario`/`Sastre` sin entradas en Balance.dat (mods = 0); `Nigromante` sin wrestling (sección 1).
