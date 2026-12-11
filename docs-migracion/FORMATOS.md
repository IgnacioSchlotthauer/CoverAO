# Formatos de archivos de datos de CoverAO

Todos los archivos se leen desde `Servidor/` **sin modificarlos**. Rutas resueltas sin distinguir
mayúsculas (Windows): el código VB6 pide `Mapa1.csm`, `Obj.dat`, `Ciudades.dat` y en disco existen
`mapa1.csm`, `obj.dat`, `Ciudades.Dat`.

## 1. INI: dos lectores distintos en el VB6

El servidor usa **dos** mecanismos con semánticas diferentes; el port reproduce ambos.

### 1.a `GetVar` / `WriteVar` = `GetPrivateProfileString` / `WritePrivateProfileString` (FileIO.bas:1131, 1690)

Se usa para: `Server.ini`, `Map.dat`, `mapaN.dat`, `Hechizos.dat` (CargarHechizos), `Balance.dat`,
`Ciudades.dat`, `Invokar.dat`, `Help.dat`, guilds, cuentas (escritura), **toda escritura de
charfiles** (`SaveUser`) y lecturas sueltas de charfiles (`GetVar(CharPath & ...)`).

Semántica de lectura (Win32):
- Sección y clave **case-insensitive**. Se toma la **primera** sección con ese nombre y la
  **primera** clave dentro de ella.
- Se eliminan espacios/tabs alrededor de nombre de sección, clave y valor. Si el valor está
  entre comillas `"..."` o `'...'` emparejadas, se quitan.
- **No** hay comentarios en línea: `IntervaloWS=180 'Cantidad de minutos` devuelve
  `180 'Cantidad de minutos` (luego `Val()` lee 180). Las líneas que empiezan con `;` no son
  claves (no contienen `=` válidas) — en la práctica las líneas `'...` sin `=` se ignoran; una
  línea `'algo=x` SÍ sería una clave `'algo`.
- Si no existe: valor por defecto `""` (vbNullString). El buffer es de 1024 → valores de más de
  1023 caracteres se truncan.
- `GetVar` devuelve `Left$(RTrim$(buffer), Len-1)` ⇒ el valor sin el NUL.

Semántica de escritura (Win32 `WritePrivateProfileString`):
- Si la clave existe en la sección: se reemplaza **esa línea** por `Clave=Valor` (conserva el
  nombre de clave tal como estaba escrito).
- Si la sección existe y la clave no: se agrega `Clave=Valor` al **final de la sección** (después
  de la última línea no vacía de la sección).
- Si la sección no existe: se agrega `[Seccion]` + `Clave=Valor` al final del archivo.
- Si el archivo no existe se crea. Fin de línea CRLF. Codificación ANSI (Windows-1252).

### 1.b `clsIniReader` (clsIniReader.cls:135)

Se usa para: **`obj.dat`**, **`NPCs.dat`**, carga de charfiles (`LoadUserInit`/`LoadUserStats`),
`Cuentas/*.cnt` en login, `WriteAddPj`.

- Lee con `Line Input` (corta en CR o CRLF; un LF suelto queda dentro de la línea).
- Línea que empieza con `[`: sección = `UCase$(Trim$(entre [ y el primer ]))`.
  Si no hay `]` la línea se ignora.
- Si no: busca `=` a partir de la **posición 2**; clave = `UCase$(Left$(línea, pos-1))`
  **sin trim**, valor = todo lo que sigue al `=` **sin trim** (incluye comentarios `'...`).
- Líneas antes de la primera sección se ignoran.
- Ordena secciones y claves con un quicksort propio (no estable) y busca con búsqueda binaria:
  con claves duplicadas el resultado depende del orden del quicksort → el port **reimplementa
  el mismo quicksort y la misma búsqueda** para devolver el mismo duplicado.
- `GetValue(sec, key)`: sección inexistente ⇒ **`"0"`**; clave inexistente en sección existente
  ⇒ `""`.

### 1.c Conversión numérica

Casi todos los valores pasan por `Val()` (prefijo numérico; ignora espacios intermedios, acepta
`&H`/`&O`, signo, decimales con `.`, exponente; `""` ⇒ 0) o por `CInt`/`CByte`/`CLng` directos
(que **sí** fallan con texto no numérico y redondean bancariamente). Ver `vb6compat`.

## 2. Mapas `.csm` (FileIO.bas:1233 `CargarMapa`)

Binario little-endian, estructuras VB6 escritas con `Put` (**empaquetadas, sin padding**).
Se cargan `Maps/MapaN.csm` para N = 1..`NumMaps` (Map.dat: 851). En disco hay 873.

```
tMapHeader (40 bytes)
  i32 NumeroBloqueados
  i32 NumeroLayers(2), NumeroLayers(3), NumeroLayers(4)
  i32 NumeroTriggers
  i32 NumeroLuces
  i32 NumeroParticulas
  i32 NumeroNPCs
  i32 NumeroOBJs
  i32 NumeroTE
tMapSize (8 bytes)
  i16 XMax, XMin, YMax, YMin            (siempre 100,1,100,1 en los datos reales)
tMapDat (182 bytes)
  char[64] map_name                     (Trim$ ⇒ MapInfo.name)
  u8  battle_mode
  u8  backup_mode                       (⇒ MapInfo.BackUp)
  char[4]  restrict_mode                (⇒ MapInfo.Restringir, p.ej. "No  ")
  char[16] music_number                 (⇒ MapInfo.Music, string; se usa ReadField(1, Music, "-"))
  char[16] zone                         (⇒ MapInfo.Zona, p.ej. "CIUDAD")
  char[16] terrain                      (⇒ MapInfo.Terreno, p.ej. "BOSQUE")
  char[16] ambient
  i32 base_light
  i32 letter_grh
  i32 extra1                            (⇒ MapInfo.Seguro)
  i32 extra2
  char[32] extra3
Layer1: i32[(XMax-XMin+1)*(YMax-YMin+1)]  orden VB6 de array 2D: X varía más rápido
          (L1(XMin..XMax, YMin..YMax), column-major) ⇒ índice = (y-YMin)*W + (x-XMin)
Bloqueados:  NumeroBloqueados × { i16 X, i16 Y }                      (4 B)
Layer2:      NumeroLayers(2) × { i16 X, i16 Y, i32 GrhIndex }         (8 B)
Layer3:      ídem
Layer4:      ídem
Triggers:    NumeroTriggers × { i16 X, i16 Y, i16 Trigger }           (6 B)
Partículas:  NumeroParticulas × { i16 X, i16 Y, i32 Particula }       (8 B)
Luces:       NumeroLuces × { i16 X, i16 Y, i32 color, u8 Rango }      (9 B)
Objetos:     NumeroOBJs × { i16 X, i16 Y, i16 ObjIndex, i16 Amount }  (8 B)
NPCs:        NumeroNPCs × { i16 X, i16 Y, i16 NpcNumber }             (6 B)
TileExits:   NumeroTE × { i16 X, i16 Y, i16 DestMap, i16 DestX, i16 DestY } (10 B)
```

Verificación sobre los 873 archivos reales: todos parsean con coordenadas en 1..100; 244 terminan
exactamente al final del archivo y **629 tienen bytes sobrantes al final** (basura de una
escritura previa más larga: `Open ... For Binary` + `Put` no trunca). El VB6 los ignora; el port
también.

Después de leer, por cada mapa se leen flags de `Maps/mapaN.dat` sección `[MapaN]` con `GetVar`
(sólo existen 9; si falta el archivo todos los valores son `""` ⇒ 0):
`StartPos` (`mapa-x-y`), `MagiaSinEfecto`, `InviSinEfecto`, `ResuSinEfecto`, `NoEncriptarMP`,
`Pk` (⚠ `Pk = (Val(Pk) = 0)`: sin archivo ⇒ **Pk = True**).

Los NPCs del mapa se instancian con `OpenNPC` (NPCs.dat) en el orden del archivo y se les crea
char; si `PosOrig=1` se guarda la posición original.

## 3. `obj.dat`

⚠ En el repo está en **UTF-16LE con BOM** (19 790 líneas). El VB6 lo lee con `clsIniReader`
(`Line Input`, ANSI), con lo cual en un Windows real NO podría parsearlo (cada carácter vendría
seguido de un NUL). El port detecta el BOM `FF FE` y decodifica UTF-16; ver MIGRATION_LOG.
Secciones `[INIT] NumObjs`, `[OBJn]`. Claves (LoadOBJData, FileIO.bas:664): Name, Log, NoLog,
GrhIndex, ObjType, Newbie, SubTipo, Anim, Real, Caos, Milicia, LingH, LingP, LingO, SkHerreria,
AnilloPower, MaxHIT, MinHIT, Apuñala, Envenena, Proyectil, Municiones, StaffPower,
StaffDamageBonus, CuantoAumento, Refuerzo, SND1..3, MinSkill, IndexAbierta, IndexCerrada,
IndexCerradaLlave, TipoPocion, MaxModificador, MinModificador, DuracionEfecto, Paraliza, Desde,
Map, X, Y, CuantoAgrega, NumRopaje, HechizoIndex, LingoteIndex, MineralIndex, MaxHP, MinHP, Mujer,
Hombre, MinHam, MinAgu, MINDEF, MAXDEF, RazaTipo, RazaEnana, MinELV, NoSeCae, Valor, Crucial,
abierta, Llave, Clave, Texto, VGrande, Agarrable, ID, CP1..CPn (clases prohibidas), ClaseTipo,
DefensaMagicaMax, DefensaMagicaMin, SkCarpinteria, CuantoAumenta, Madera.
Qué campo usa qué ObjType: ver `ao-data::obj` (cita líneas de LoadOBJData).

## 4. `NPCs.dat` (MODULO_NPCs.bas:714 `OpenNPC`, vía clsIniReader)

Secciones `[NPCn]`. Claves: Name, Desc, Movement, AguaValida, TierraInValida, Faccion,
AtacaDoble, NpcType, Body, Head, Heading, Attackable, Comercia, Hostile, GiveEXP, Veneno, Domable,
GiveGLD, PoderAtaque, PoderEvasion, InvReSpawn, MaxHP, MinHP, MaxHIT, MinHIT, DEF, DEFm,
Alineacion, NROITEMS, Obj1..n (`obj-cant`), LanzaSpells, Sp1..n, NroCriaturas, CI1..n/CN1..n
(entrenador), ReSpawn, BackUp, OrigPos, AfectaParalisis, Snd1..3, NROEXP, Exp1..n, TipoItems.
(`PosOrig` se lee aparte con GetVar en CargarMapa.)

## 5. `Hechizos.dat` (FileIO.bas:252 `CargarHechizos`, vía GetVar)

`[INIT] NumeroHechizos`, secciones `[HECHIZOn]`. Claves: Nombre, Desc, PalabrasMagicas,
HechizeroMsg, TargetMsg, PropioMsg, Tipo, WAV, Fxgrh, Loops, Particle, SubeHP/MinHP/MaxHP,
SubeMana/MinMana/MaxMana, SubeSta/MinSta/MaxSta, SubeHam/MinHam/MaxHam, SubeSed/MinSed/MaxSed,
SubeAG/MinAG/MaxAG, SubeFU/MinFU/MaxFU, SubeCA/MinCA/MaxCA, Invisibilidad, Paraliza, Inmoviliza,
RemoverParalisis, RemoverEstupidez, RemueveInvisibilidadParcial, CuraVeneno, Envenena, Maldicion,
RemoverMaldicion, Bendicion, Revivir, Ceguera, Estupidez, Invoca, NumNpc, Cant, Mimetiza,
Materializa, ItemIndex, MinSkill, ManaRequerido, StaRequerido, Target, NeedAnillo, NeedStaff,
StaffAffected.

## 6. `Balance.dat` (FileIO.bas:605 `LoadBalance`)

Secciones `MODEVASION`, `MODATAQUEARMAS`, `MODATAQUEPROYECTILES`, `MODDAÑOARMAS`,
`MODDAÑOPROYECTILES`, `MODDAÑOWRESTLING`, `MODESCUDO`, `MODVIDA` (clave = nombre de clase de
`ListaClases`), `MODRAZA` (clave = `ListaRazas(i) & atributo`, valores tipo `+2`),
`DISTRIBUCION` (`E1..`, `S1..`), `EXTRA.PorcentajeRecuperoMana`, `PARTY.ExponenteNivelParty`.
Los valores con punto decimal se interpretan con `Val` (siempre `.`).

## 7. `Server.ini` (FileIO.bas:1553 `LoadSini`)

`[INIT]`: IniciarDesdeBackUp, ServerIp, StartPort (7666), Hide, AllowMultiLogins, IdleLimit,
Version, PuedeCrearPersonajes, ServerSoloGMs, MapaPretoriano, Testing, Record, MaxUsers (550),
StartPos, ArmaduraImperial1.., TunicaMago.., Vestimenta.. (objetos faccionarios), Dioses,
SemiDioses, Consejeros, RolesMasters (+ secciones homónimas con la lista de nombres).
`[INTERVALOS]`: SanaIntervaloSinDescansar, StaminaIntervaloSinDescansar, SanaIntervaloDescansar,
StaminaIntervaloDescansar, IntervaloSed, IntervaloHambre, IntervaloVeneno, IntervaloParalizado,
IntervaloInvisible, IntervaloOculto, IntervaloFrio, IntervaloWAVFX, IntervaloLanzaHechizo,
IntervaloNpcAI, IntervaloNpcPuedeAtacar, IntervaloTrabajo, IntervaloUserPuedeAtacar, IntervaloWS
(minutos), IntervaloInvocacion, IntervaloPerdidaStaminaLluvia, IntervaloParaConexion,
IntervaloCerrarConexion (s), IntervaloUserPuedeUsar, IntervaloFlechasCazadores,
IntervaloMagiaGolpe, IntervaloGolpeMagia, IntervaloGolpeUsar. `[MD5Hush]`: Activado,
MD5Aceptados, MD5AceptadoN. El servidor escribe `INIT.Record` al superar el récord.

## 8. Charfiles `Charfile/NOMBRE.chr` (INI ANSI)

Nombre de archivo = nombre del PJ en **mayúsculas** + `.chr`. Escritura con `WriteVar` clave por
clave en `SaveUser` (FileIO.bas:1699), por lo que un charfile nuevo queda con las secciones en
este orden: `[FLAGS]` Muerto, Escondido, Hambre, Sed, Desnudo, Ban, Navegando, Montando,
Envenenado, Paralizado — `[CONSEJO]` PERTENECE, PERTENECECAOS — `[COUNTERS]` Pena —
`[FACCIONES]` EjercitoReal, EjercitoCaos, EjercitoMili, Republicano, Ciudadano, Rango, Renegado,
CiudMatados, ReneMatados, RepuMatados, CaosMatados, ArmiMatados, MiliMatados — `[ATRIBUTOS]`
AT1..AT5 — `[SKILLS]` SK1..SK27 (NUMSKILLS) — `[CONTACTO]` Email — `[INIT]` Genero, Raza,
Hogar, Clase, Desc, Heading, Head, Body (sólo si vivo), Arma, Escudo, Casco, LastIP1..5
(`ip - dd/mm/aaaa:hh:mm:ss`), Position (`mapa-x-y`), Logged — `[STATS]` GLD, BANCO, MaxHP,
MinHP, MaxSTA, MinSTA, MaxMAN, MinMAN, MaxHIT, MinHIT, MaxAGU, MinAGU, MaxHAM, MinHAM,
SkillPtsLibres, EXP, ELV, ELU — `[MUERTES]` UserMuertes, NpcsMuertes — `[BancoInventory]`
CantidadItems, Obj1..Obj40 (`obj-cant`) — `[Inventory]` CantidadItems, Obj1..ObjN
(`obj-cant-equipado`), WeaponEqpSlot, ArmourEqpSlot, CascoEqpSlot, EscudoEqpSlot, MonturaSlot,
BarcoSlot, MunicionSlot, AnilloSlot — `[HECHIZOS]` H1..H35 — `[MASCOTAS]` MAS1..3, NroMascotas.
Otras secciones escritas desde otros lugares: `[GUILD]` (GUILDINDEX, AspiranteA, Miembro…),
`[PENAS]` (Cant, P1..), `[INIT] Logged`, etc. Lectura con `clsIniReader` (claves sin trim).

Compatibilidad: el port escribe con la semántica de `WritePrivateProfileString` (1.a) sobre el
archivo existente, de modo que un charfile guardado por Rust conserva orden/estructura y puede
ser leído por el VB6, y viceversa.

## 9. Cuentas `Cuentas/NOMBRE.cnt` (Cuentas.bas)

Creadas con `Print #` (no WriteVar):
```
[NOMBRE]          (UCase(Trim(nombre)))
Password=...      (texto plano)
Mail=...
Ban=0
Pregunta=N
Respuesta=...
[PJS]
NumPjs=0
PJ1= ... PJ10=
```
`AddUserInAccount` incrementa `NumPjs` y escribe `PJn` con WriteVar.

## 10. Clanes `guilds/`

- `guildsinfo.inf`: `[INIT] NroGuilds`, `[GUILDn]` Founder, GuildName, Date, Antifaccion,
  Alineacion, Codex1..8, Desc, GuildNews, Leader, URL, SubLider, (relaciones/elecciones según
  modGuilds/clsClan).
- `NOMBRE-members.mem`: `[INIT] NroMembers`, `[Members] Member1..n`.
- `NOMBRE-solicitudes.sol`: aspirantes.

## 11. Otros

- `Dat/BanIps.dat`, `Dat/NombresInvalidos.txt`: una entrada por línea (`Line Input`).
- `logs/*.log`: texto, `Open For Append`.
- `WorldBackup/MapaN.Map/.Inf/.dat`: formato AO clásico (cabecera + por tile flags de bytes) escrito
  por `GrabarMapa` (FileIO.bas:448); sólo se lee si `IniciarDesdeBackUp=1` (`CargarBackUp` →
  `CargarMapaOld`, FileIO.bas:1416). Documentado en `ao-data::legacy_map` cuando se implemente.
- `Motd.ini`, `Help.dat`, `consultas.dat`, `Invokar.dat`, `Ciudades.dat`, `Head.dat`,
  `triggers.dat`, `apuestas.dat`, `ArmasHerrero.dat`, `ArmadurasHerrero.dat`,
  `ObjCarpintero.dat`: INI simples.
