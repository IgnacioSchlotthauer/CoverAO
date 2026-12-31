# Propuesta: rangos de facción (P-80 / P-42)

Estado: **aplicada el 24/12/2026** con las opciones recomendadas (★): ver D-465 en `MIGRATION_LOG.md`.

Lo que pidió el dueño:

- *"Las jerarquías de facción van de acuerdo a cuántos mataron de otras facciones, todavía no planifiqué bien eso."*
- *"La armadura de facción se suele sacar posterior a level 40 después de matar a cierta cantidad de personajes."*
- *"Suelen existir armaduras faccionarias para los guardias que las comprás recién después de matar cierta cantidad
  de personajes; son apenas mejor que las de tienda y no se caen al morir."*
- Nivel máximo 60; del 51 al 60 no se suben stats (P-78).

**Para decidir en 10 minutos:** leé el resumen (§0), mirá la tabla de rangos (§2.1) y contestá las preguntas
de §4 (cada una trae una opción recomendada: si no decís nada, va esa). Lo demás está en los apéndices.

---

## 0. Resumen en 6 líneas

1. Los tres ejércitos (Armada Real / Sagrada Orden, Milicia Republicana, Fuerzas del Caos) pasan a tener
   **la misma escalera de 10 rangos**, cada uno con sus títulos. Hoy la Milicia tiene 7.
2. Para subir se cuentan **"méritos"**: muertes de enemigos **desde que te enlistaste** (hoy cuentan todas las
   de la vida del personaje), con reglas contra el abuso (la misma víctima no cuenta dos veces en 6 horas,
   ni alguien 10 niveles menor, ni newbies, desnudos o arenas).
3. Cada rango pide además un **nivel mínimo** y **días enlistado**: el rango 10 pide 330 méritos, nivel 55 y
   90 días. Es un objetivo de largo plazo, acorde a un juego de progreso lento.
4. **Armaduras**: la 1.ª jerarquía en el **rango 3 y nivel 40**, la 2.ª en el **rango 6 y nivel 43** (las
   mismas armaduras de hoy, ya equilibradas: la 1.ª entre el Sacro I y el II, la 2.ª igual al Sacro II).
   No se caen al morir y se pueden recomprar en el Intendente.
5. Los rangos 7 a 10 dan casco y escudo de facción, oro y cosas de prestigio (título, capa/aura), **no
   más defensa que el Sacro**: el poder sigue saliendo del nivel y del equipo fabricado.
6. Los niveles 51–60 quedan como el tramo para los rangos altos (9 y 10 piden nivel 50 y 55).

---

## 1. Cómo funciona hoy

### 1.1 En este servidor (Rust, con `alineacion` y `corregir_facciones` prendidos)

**Bandos.** Cada personaje nace con un estado civil según su ciudad de hogar: **ciudadano** (Imperio, azul),
**republicano** (República, naranja) o **renegado** (gris, hogar Orac). Desde ahí se entra a un ejército:

| ejército | color | quién puede entrar | muertes previas | nivel | rangos |
|---|---|---|---|---|---|
| Armada Real / Sagrada Orden (Imperio) | azul | ciudadanos | 15 (renegados + republicanos + Milicia + Caos) | 40 (era 25, D-651) | 10 |
| Milicia Republicana | naranja | republicanos | 15 (renegados + ciudadanos + Armada + Caos) | 40 (era 25, D-651) | 7 |
| Fuerzas del Caos | rojo | sólo renegados | 30 (cualquiera que no sea del Caos) | 40 | 10 |

Además: no haber matado gente del propio bando (Armada y Milicia), máximo 4 reenlistadas, y el fundador de
un clan neutro no puede entrar.

**Subir de rango.** Con `/RECOMPENSA` frente al noble. Se compara el **total de muertes de toda la vida del
personaje** (también las de antes de enlistarse) con una tabla:

| rango → siguiente | 1→2 | 2→3 | 3→4 | 4→5 | 5→6 | 6→7 | 7→8 | 8→9 | 9→10 |
|---|---|---|---|---|---|---|---|---|---|
| Armada (total de muertes) | 25 | 35 | 45 | 55 | 65 | 75 | 85 | 95 | 105 |
| Caos | 40 | 50 | 60 | 70 | 80 | 90 | 100 | 120 | 130 |
| Milicia (sólo 7 rangos) | 20 | 30 | 40 | 50 | 60 | 70 | — | — | — |

Consecuencias: como las muertes son de toda la vida y no hay mínimo de nivel ni de tiempo por rango, alguien
que entra con 105 muertes puede pedir `/RECOMPENSA` nueve veces seguidas y quedar rango 10 en un minuto.

**Qué da cada rango.** Sólo el título y, en dos momentos, la armadura:

- **1.ª jerarquía**: al enlistarse, pero recién se entrega a **nivel 40** (si no, queda pendiente).
- **2.ª jerarquía**: desde el **rango 6** (Milicia: 4) y **nivel 43**.
- Las dos se pueden comprar (o reponer) en el Intendente de cada ejército, con el mismo rango y nivel.
- No hay oro, objetos ni ventajas por rango.

**Cómo se cuentan las muertes** (al matar a otro jugador):

- No cuenta: víctima más de **10 niveles** menor (avisa "tu víctima era demasiado débil"), **newbie**,
  **desnuda**, o muerte en **zona de pelea/arena**.
- Sí cuenta todo lo demás, **incluida la misma víctima una y otra vez** (no hay límite por persona ni por
  tiempo): dos amigos se pueden "farmear".
- Se guarda un contador por tipo de víctima (renegados, ciudadanos, republicanos, Armada, Milicia, Caos).

**Salir o ser expulsado.** `/RETIRAR` frente al noble (o expulsión): rango 0, vuelve a su estado civil
(Caos → renegado), **se le borran las armaduras de facción** del inventario. Las muertes **no** se borran,
así que al volver a entrar recupera todos los rangos de un saque. Un ciudadano o republicano de nivel 15+ sin
ejército puede hacerse renegado con `/RETIRAR` dos veces; volver de renegado cuesta **100.000 de oro**
("perdón") y pone en 0 las muertes de su propio bando.

### 1.2 En el VB6 original de este repo

Las mismas rutinas y tablas, pero **rotas en la práctica**: nadie nacía con estado civil, sólo se contaban
muertes de miembros de ejércitos (que no existían), así que **nadie podía enlistarse**. La Milicia usaba la
tabla de la Armada, el Caos contaba sus propias muertes y no las imperiales, y algunas clases (Ladrón y
trabajadores) no recibían armadura. Todo eso ya está corregido en el servidor nuevo (D-086, D-094, D-097,
D-390, D-410).

### 1.3 En AO clásico e Imperium

- **AO 0.11/0.12**: Armada y Caos con ~10 rangos por cantidad de criminales/ciudadanos matados; recompensa
  de oro y experiencia por rango, armadura de 1.ª al entrar y de 2.ª en un rango medio. No se caen al morir.
  Matar a un ciudadano siendo de la Armada = expulsión.
- **AO 0.13**: 15 rangos (`NUM_RANGOS_FACCION`), requisitos y premios en `Balance.dat [RECOMPENSAFACCION]`;
  para entrar a la Armada: 30 criminales, nivel 25, 0 ciudadanos matados, nobleza alta, máximo 4 reenlistadas.
  Guarda nivel, fecha y muertes al ingresar (este servidor ya lo hace).
- **Imperium / CoverAO V0.9 / InmortalAO**: tres estados civiles y tres ejércitos (el modelo que se usa acá),
  Caos sólo para renegados y desde nivel 40, `/RETIRAR` a renegado, perdón pagando oro, y la regla de que
  matar a alguien 10 niveles menor no cuenta. Imperium Clásico usa 15 rangos.

Lo común en todos: **el rango es prestigio + una o dos armaduras que no se caen**, no una fuente de poder
grande. Esta propuesta sigue esa línea.

---

## 2. La propuesta

### 2.1 Tabla de rangos (igual para los tres ejércitos)

"Méritos" = muertes de enemigos que cuentan (§2.2) **desde que te enlistaste**. Los requisitos son
acumulados: para el rango 6 hacen falta 100 méritos en total, nivel 43 y 21 días enlistado.

| rango | méritos | nivel | días enlistado | recompensa |
|---|---|---|---|---|
| 1 | al enlistarse (15 muertes previas; Caos 30) | 40 (D-651; la Armada y la Milicia eran 25) | — | título, compra en el Intendente (pociones, ropa de los guardias), chat de facción |
| 2 | 10 | 40 | 3 | 25.000 de oro |
| 3 | 25 | **40** | 7 | **Armadura de 1.ª jerarquía** |
| 4 | 45 | 40 | 10 | arma de facción (re-equilibrada, ver §3.3) |
| 5 | 70 | 42 | 14 | 100.000 de oro |
| 6 | 100 | **43** | 21 | **Armadura de 2.ª jerarquía** |
| 7 | 140 | 45 | 30 | casco o gorro de facción |
| 8 | 190 | 48 | 45 | escudo de facción + 250.000 de oro |
| 9 | 250 | 50 | 60 | capa/aura de facción (sólo de aspecto) |
| 10 | 330 | 55 | 90 | título final, nombre con brillo, 500.000 de oro, entrada al "Consejo" del ejército (ver §4) |

Por qué esos números:

- **1.ª jerarquía al rango 3 y nivel 40** cumple "después del 40 y después de matar a cierta cantidad": hacen
  falta 15 muertes para entrar + 25 méritos ya enlistado.
- **2.ª jerarquía al rango 6 y nivel 43**: mismo rango y nivel que hoy (pero ahora con méritos reales).
- **Escalones crecientes** (10, 15, 20, 25, 30, 40, 50, 60, 80): los primeros rangos llegan en semanas, los
  últimos en meses.
- **Días enlistado**: impiden subir del 1 al 10 en un fin de semana aunque se junten muchas muertes, y
  premian la lealtad. Con 90 días, el rango 10 es un logro de largo plazo.
- **Oro moderado**: lo que se reparte llega, en total, a ~875.000 en todo el recorrido (un hechizo de nivel 27
  cuesta 800.000). No rompe la economía.

### 2.2 Cómo se cuentan los méritos

Una muerte da **1 mérito** si se cumple todo esto:

1. **La víctima es enemiga** de tu ejército:
   - Armada: Caos, Milicia, republicanos y renegados.
   - Milicia: Caos, Armada, ciudadanos y renegados.
   - Caos: todos los que no son del Caos.
2. **No es la misma víctima** que ya te dio un mérito en las **últimas 6 horas** (antifarmeo entre amigos).
   Tampoco cuenta si la víctima entra desde la misma IP/cuenta que vos.
3. **No es más de 10 niveles menor** que vos (ya existe). La víctima tiene que ser **nivel 20 o más**.
4. **No es newbie, no está desnuda, y no es en arena/duelo/torneo** (ya existe). Desde D-665, tampoco es de tu mismo clan.
5. Opcional (§4, P5): matar a un **soldado enlistado** vale 2 méritos y a un civil (ciudadano, republicano,
   renegado) 1.

Los contadores de muertes de toda la vida se mantienen (para `/INFO` y estadísticas); los méritos son un
contador aparte que arranca en 0 al enlistarse.

### 2.3 Salir, ser expulsado, volver

| caso | qué pasa |
|---|---|
| `/RETIRAR` (salir por las buenas) | Rango 0, méritos a 0, se borran las armaduras de facción. Se guarda el **rango máximo alcanzado** (se ve en `/INFO`). |
| Expulsión por matar a alguien del propio bando (Armada o Milicia) | Igual que retirarse, y además **15 días** sin poder volver a enlistarse. La segunda expulsión es definitiva. |
| Volver a enlistarse | Se entra en rango 1 con los requisitos normales (15 muertes previas). Recomendado: se recuperan **la mitad de los méritos** que tenías al irte, pero igual hay que cumplir nivel y días. Máximo 4 reenlistadas (ya existe). |
| Morir | No se pierde rango ni méritos. Las armaduras de facción no se caen. |
| Pasarse al bando enemigo | Hay que salir, hacerse renegado (y, para Armada/Milicia, pagar el perdón de 100.000): se empieza de cero en el otro ejército. |

### 2.4 Renegados (gris)

- Son un **estado civil, no un ejército**: no tienen rangos ni armadura de facción.
- Todo el mundo los puede atacar y matarlos cuenta como mérito para los tres ejércitos (con las reglas de §2.2).
- Las muertes que hace un renegado cuentan para **entrar al Caos** (30), que es su única puerta a un ejército.
- Para volver a ciudadano o republicano: el perdón de 100.000 de oro (ya existe).
- Sigue el Cazarecompensas para los renegados más buscados (ya existe, D-267).

### 2.5 Rangos y niveles 51–60

- Del 51 al 60 no se suben stats; el premio es el **extra leve contra enemigos de menor nivel** (P-78) y
  ahora también **los rangos 9 (nivel 50) y 10 (nivel 55)**: un objetivo nuevo de PvP en ese tramo.
- La regla de "10 niveles menor no cuenta" se mantiene: un nivel 60 sigue sumando méritos contra un 50.
- Ningún rango da defensa ni daño por encima del Sacro: el extra de 51–60 y el equipo fabricado ya son el
  techo de poder. Los rangos altos dan **prestigio y aspecto**.

---

## 3. Armaduras de facción

### 3.1 Qué jerarquía da cada rango

| jerarquía | rango | nivel | pesadas | livianas | túnicas | comparación |
|---|---|---|---|---|---|---|
| tienda máxima (referencia) | — | 40 | ≈ 40 | ≈ 38 | ≈ 34 | lo mejor que se compra en las ciudades |
| **1.ª** | 3 | 40 | 45–49 | 39–43 | 35–40 | +10/+20 % sobre la tienda; entre Sacro I y Sacro II |
| **2.ª** | 6 | 43 | 48–52 | 41–45 | 38–42 | igual al Sacro II, por debajo del Sacro III (44) |

(Defensa mínima–máxima de cada armadura, valores que ya están en `obj.dat`.)

### 3.2 Reglas

- **No se caen al morir** (ya es así: `NoSeCae=1`).
- **No se venden a un NPC** (ya es así: no son oro gratis). Nuevo: que tampoco se puedan pasar a alguien de otro ejército.
- Se entregan gratis con el rango y se pueden **recomprar** en el Intendente (si se pierde o para tener la de
  otra raza), siempre con el rango y el nivel.
- **Versiones por clase y raza**: la Armada y el Caos tienen una por clase (11) y otra para enanos y gnomos;
  la Milicia una por tipo (pesada, liviana, túnica) más bajos. Las clases sin armadura propia reciben la de
  su tipo (Ladrón y trabajadores la liviana, Herrero la pesada, Sastre la túnica).
- Al salir del ejército se pierden (se borran del inventario).

### 3.3 Lo que falta y qué propongo

- **Casco/gorro y escudo de facción** (rangos 7 y 8): hoy sólo existe el Casco Imperial (659, defensa 20,
  nivel 25), sin versión de Caos ni Milicia. Propuesta: tres juegos nuevos con defensa del Sacro II
  (casco ≈ 40, gorro ≈ 22, escudo ≈ 18) y los colores de cada ejército. Necesitan gráficos.
- **Armas de facción** (rango 4): existen Espada Imperial/Abismal (18–23), Arco Imperial/Abismal (9–16) y
  Báculo del Orden/de la Destrucción (DM +4), todos sin nivel mínimo y flojos para el 40. Propuesta: subirlas
  a lo de **tienda máxima del 40 + 5 %**, nivel 40, y agregar las de la Milicia. Necesitan gráficos para la
  Milicia.
- **Gráficos pendientes** (ya anotados en PLAN-EQUIPAMIENTO, apéndice C12–C15): placas naranjas de la Milicia,
  cuerpos propios de 2.ª para la Milicia, liviana de facción con diseño propio y pesada de 2.ª de la Armada
  para bajos.

---

## 4. Preguntas para el dueño

Cada una con la opción recomendada (★). Si no contestás, va la ★.

| # | pregunta | opciones |
|---|---|---|
| P1 | ¿Cuántos rangos? | ★ **10 para los tres** (la Milicia pasa de 7 a 10) · 15 como AO 0.13/Imperium · dejar como hoy |
| P2 | ¿Las muertes de antes de enlistarse cuentan para subir? | ★ **No**: sólo para entrar (méritos desde el enlistado) · Sí, como hoy |
| P3 | ¿Los números de la tabla §2.1 (330 méritos, nivel 55, 90 días para el 10) te parecen? | ★ **Sí** · más rápido (todo ×0,6) · más lento (todo ×1,5) |
| P4 | ¿Días enlistado como requisito? | ★ **Sí** · No, sólo méritos y nivel |
| P5 | ¿Un soldado enemigo vale más que un civil? | ★ **No, todo 1** (más simple) · soldado 2, civil 1 |
| P6 | Antifarmeo: ¿la misma víctima cada cuánto puede volver a contar? | ★ **6 horas** · 1 hora · 24 horas |
| P7 | ¿El Caos sigue pidiendo nivel 40 y 30 muertes para entrar? | ★ **Sí** (tradición de Imperium: entrar al Caos es más difícil) · igualar a 25 y 15 |
| P8 | Al volver a enlistarse, ¿qué se recupera? | ★ **La mitad de los méritos** · nada · todo |
| P9 | ¿Recompensas en oro (≈ 875.000 en total)? | ★ **Sí** · sin oro · otra cantidad |
| P10 | ¿Casco, escudo y armas de facción nuevos (rangos 4, 7, 8)? | ★ **Sí, con gráficos nuevos** · sólo armaduras como hoy |
| P11 | ¿Qué da el rango 10 además del título? | ★ **Capa/aura + 500.000 + "Consejo"** (puede proponer al GM un evento por mes y tiene canal propio) · sólo el título |
| P12 | ¿La 1.ª jerarquía (+10/+20 % sobre la tienda) está bien, o la querés "apenas mejor"? | ★ **Dejarla como está** (ya aprobada en D-390) · bajarla a +5 % sobre la tienda |
| P13 | Personajes que hoy ya tienen rango | ★ **Lo conservan**, con los méritos del mínimo de su rango · empiezan de 0 |
| P14 | Títulos de la Milicia (nuevos para 8–10 y reordenados) | ★ **Los del apéndice A** · proponé los tuyos |

---

## Apéndice A. Títulos por rango

Armada y Caos quedan como hoy. La Milicia tenía "Soldado Raso" después de "Soldado de la República"; se
reordena y se agregan tres.

| rango | Armada Real / Sagrada Orden | Fuerzas del Caos | Milicia Republicana (propuesta) |
|---|---|---|---|
| 1 | Legionario | Miembro de las Hordas | Milicia de Reserva |
| 2 | Soldado Real | Guerrero del Caos | Miliciano |
| 3 | Teniente Real | Teniente del Caos | Miliciano de Élite |
| 4 | Comandante Real | Comandante del Caos | Soldado Raso |
| 5 | General Real | General del Caos | Soldado de la República |
| 6 | Elite Real | Elite del Caos | Soldado de Élite |
| 7 | Guardián del Bien | Asolador de las Sombras | Sargento de la República *(nuevo)* |
| 8 | Caballero Imperial | Caballero Negro | Capitán de la República *(nuevo)* |
| 9 | Justiciero | Emisario de las Sombras | Comandante de la República |
| 10 | Guardia Imperial | Avatar del Apocalipsis | Mariscal de la República *(nuevo)* |

## Apéndice B. Ritmo estimado

Suponiendo un jugador activo en PvP que consigue ~3 méritos por día de juego:

| rango | méritos | días por méritos | días mínimos | llega aprox. |
|---|---|---|---|---|
| 3 (1.ª jerarquía) | 25 | ~8 | 7 | semana 2 (si ya es nivel 40) |
| 6 (2.ª jerarquía) | 100 | ~33 | 21 | mes 1–2 |
| 8 | 190 | ~63 | 45 | mes 2–3 |
| 10 | 330 | ~110 | 90 | mes 4, y además nivel 55 |

Con poca gente conectada los méritos van a ser el freno; con mucha, los días. Si el servidor tiene poco PvP,
conviene la opción "más rápido" de P3.

## Apéndice C. Qué habría que cambiar (para cuando se apruebe)

- `ao-game/src/facciones.rs`: tabla única de 10 rangos (méritos, nivel, días, recompensa), contador de méritos
  y fecha de enlistado en el personaje, títulos de la Milicia, entrega de recompensas en `/RECOMPENSA`
  (puede dar varios rangos seguidos si cumple todo), `/INFORMACION` que diga cuánto falta.
- `ao-game/src/muerte.rs` (`contar_muerte`): sumar méritos con las reglas de §2.2 (registro de última víctima
  por 6 horas, IP/cuenta, nivel 20).
- `ao-game/src/armaduras_faccion.rs`: rango 3 para la 1.ª jerarquía en el Intendente; casco, escudo y armas.
- Expulsión/retiro: méritos, rango máximo alcanzado y espera de 15 días.
- `obj.dat`: casco, gorro, escudo y armas de facción (y sus gráficos); `NPCs.dat`: lo que venden los
  intendentes.
- Migración de personajes con rango (P13) y tests como los de `ao-server/tests/facciones.rs`.
- Todo detrás de una opción de `server.toml` (por ejemplo `rangos_faccion_v2`) para poder volver atrás.

## Apéndice D. Fuentes

- Código actual: `server-rs/crates/ao-game/src/facciones.rs`, `armaduras_faccion.rs`, `muerte.rs`
  (`contar_muerte`, expulsiones), `alineacion.rs` (perdón, `/RETIRAR`, diferencia de 10 niveles).
- VB6: `Servidor/Codigo/ModFacciones.bas` (tablas `matadosArmada`/`matadosCaos`/`matadosMilicia`, títulos).
- `docs-migracion/REFERENCIA-IMPERIUM.md` §3.1–3.2, `REFERENCIA-AO.md` §2.13, `PLAN-EQUIPAMIENTO.md`
  ("Armaduras de facción", D-390, D-410), `PLAN-PROGRESION-LENTA.md`, `PEDIDOS.md` (P-42, P-78).
