# Fórmulas y reglas de juego del servidor VB6

Catálogo exhaustivo, con referencia `Archivo:línea` (números de línea de
`Servidor/Codigo/*`), el código VB6 copiado tal cual, transcripción matemática, tipos,
conversiones implícitas, origen de las constantes y rarezas (`⚠ RAREZA`, se replican salvo
decisión explícita en MIGRATION_LOG.md). Dividido en tres partes:

| Parte | Alcance | Rarezas |
|---|---|---|
| [01 — Combate y hechizos](formulas/01-combate-hechizos.md) | SistemaCombate.bas, modHechizos.bas (+ apuñalar, desarmar, hurtar, SubirSkill, veneno de NPC) | ~50 |
| [02 — Usuarios, progresión y trabajo](formulas/02-usuarios-trabajo.md) | Creación de PJ, niveles/ELU, skills, regeneración, hambre/sed, meditación, veneno, frío/lava/lluvia, muerte, criminalidad, oficios, intervalos (modNuevoTimer) y **timers del game loop** (frmMain) | ~30 |
| [03 — NPCs, economía y sistemas sociales](formulas/03-npcs-economia-social.md) | IA y pathfinding, spawn/respawn/muerte de NPCs, drops, mascotas, domar, comercio NPC y entre usuarios, banco, inventario/equipar/usar, facciones, party, clanes, centinela, torneo, áreas | ~70 |

## Primitivas compartidas (implementadas en `vb6compat`)

- `RandomNumber(L, U) = Fix(Rnd * (U - L + 1)) + L` — Matematicas.bas:55. `Rnd` es el LCG de
  24 bits de VB6 con semilla inicial `&H50000` (no hay `Randomize` en todo el servidor).
  Verificado: primeras salidas 0.7055475, 0.533424, 0.5795186.
- `Porcentaje(Total, Porc) = (Total * Porc) / 100` en Long ⇒ el `/` da Double y la asignación a
  Long redondea **bancariamente** — Matematicas.bas:33.
- `Distancia(a, b) = |Δx| + |Δy| + |Δmapa|·100` — Matematicas.bas:38.
- `Distance(x1,y1,x2,y2) = Sqr(Δy² + Δx²)` (Variant ⇒ Double) — Matematicas.bas:44.

## Rarezas con más impacto (resumen)

- Daño físico PvP: el `Refuerzo` del arma se resta dos veces (01, F-15).
- `PuedeLanzar`: con anillo de poder insuficiente devuelve True sin chequear maná/skill (01, F-40).
- Hechizos de maná/stamina usan un `daño` residual (normalmente 0) (01, F-56).
- `Sanar` recupera HP con `MaxSta` (02, 5.2). Mercenario y Sastre sin entradas en Balance.dat.
- Oro al morir: NPC con oro ≤100000 lo tira al piso, >100001 va a la billetera, exactamente
  100001 no da nada (03, 3.6); el usuario no pierde oro si tiene más de 100000 (02, 6.1).
- Áreas: `AreaID` calculado como producto, no único (03, áreas).
- `GetTickCount` mezclado con y sin máscara: overflow tras 24,8 días de uptime (02, 0.4).
