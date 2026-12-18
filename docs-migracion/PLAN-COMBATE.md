# Plan de combate (pelea entre clases, golpes, hechizos y movimiento)

Pedido del jugador (16/12/2026): "encargate de todo lo que es pelea: los versus entre distintas
clases, distintos tipos y distintas estadísticas. Testeá que no haya nada raro, no haya bugs de
movimientos, hits, lanzamientos de hechizos y que funcione todo ok", más tres arreglos sueltos:
hechizos de mago en el vendedor de "Hechizos Generales", la invocación de la mascota que no
aparece y la Túnica Dorada sin versión para razas bajas.

Regla: cada paso termina con pruebas automáticas que pasan, `cargo clippy -D warnings` limpio y
una entrada en `MIGRATION_LOG.md`. Lo que cambia el balance respecto del VB6 va detrás de una
opción `[compat]` y se anota como decisión.

## Fase 1 — en paralelo

| # | Paso | Estado |
|---|---|---|
| 1.1 | Datos: reclasificar los pergaminos (generales vs. de mago y demás clases) según Hechizos.dat, V0.9 y Expansiones; Túnica Dorada (Bajos) y revisar qué otras ropas/armaduras no tienen versión para enanos y gnomos | ✅ (D-301) |
| 1.2 | Auditoría de fórmulas: golpe, evasión, daño cuerpo a cuerpo, a distancia y mágico, defensa de armaduras/cascos/escudos, resistencia mágica, modificadores de clase y raza; cada una contra el VB6 (`archivo:línea`) con test de valores concretos | ✅ (D-310) |
| 1.3 | Matriz de enfrentamientos: simulación de 1 vs 1 entre todas las clases (y razas) a niveles 1, 15, 30, 40 y 50 con equipo de tienda acorde, cuerpo a cuerpo, a distancia y con hechizos; informe de tiempo para matar, % de acierto y daño por segundo, con los casos raros marcados | ✅ (D-320, [MATRIZ-COMBATE.md](MATRIZ-COMBATE.md)) |
| 1.4 | Mecánicas y bugs: rango y dirección del golpe, golpes a través de paredes, línea de visión y rango de hechizos, intervalos golpe/hechizo/flecha, paralizar/inmovilizar/remover, invisibilidad y ocultarse, veneno, muerte en medio de una acción, zonas seguras y seguro, PK/ciudadano, movimiento durante la pelea (desincronización, empujes, cambio de mapa) | ✅ (D-330, C-185) |

## Fase 2 — con lo que salga de la fase 1

| # | Paso | Estado |
|---|---|---|
| 2.1 | Corregir lo que la auditoría y la matriz muestren como error (no como balance) | ✅ (D-340..D-343, C-186) |
| 2.2 | Proponer ajustes de balance donde la matriz muestre una clase rota, con números, para que decida el jugador | ⏳ (hechizos: D-360, [AUDITORIA-HECHIZOS.md](AUDITORIA-HECHIZOS.md), [PLAN-HECHIZOS.md](PLAN-HECHIZOS.md); pociones cada 500 ms: D-361) |
| 2.3 | Mascota/familiar por clase (como en Expansiones: invocación con 3 s de casteo, panel, sube de nivel, el veterinario la cura) | ✅ (D-350, C-190; D-424: todas las criaturas de la clase, cada una con su nivel, y se elige cuál llamar) |
| 2.4 | Prueba en pantalla con dos clientes nuevos peleando entre sí (golpes, hechizos, flechas, parálisis, muerte y resurrección) y con el cliente viejo | ⏳ |
| 2.5 | Equipamiento por clase y nivel: tienda de 1 a 40 (lo mejor a 40), equipo Sacro (fabricado) por tramos desde 30 (I 30–36, II 38–42, III 44–46, IV 50 = máximo), trajes cosméticos, túnicas y gorros en todos los sastres, diseños faltantes listados ([PLAN-EQUIPAMIENTO.md](PLAN-EQUIPAMIENTO.md)) | ✅ (D-370, D-371) |
| 2.6 | Guía por clase y nivel ([PROGRESION-CLASES.md](PROGRESION-CLASES.md)) y corrección de sus inconsistencias: claves repetidas, hechizos sin vender o impagables, Sacro parejo, armaduras de facción por tipo a la altura del Sacro II, nudillos | ✅ (D-390) |

## Fase 3 — cierre

| # | Paso | Estado |
|---|---|---|
| 3.1 | Test de carga de pelea: 100 clientes falsos peleando entre sí 5 minutos sin pánicos ni desincronización | ⏳ |
| 3.2 | Resumen para el jugador con la tabla de enfrentamientos final | ⏳ |
