# Profesiones: cuánto trabajo cuesta el equipo y cómo se trabaja (P-157 a P-159, P-167 a P-172)

Pedido del dueño (26/12): *"costo en horas trabajando x ítems calcula y equipación de cada uno, las equipaciones para derrotar
jefes suelen ser un poco más caras"*, dejar el personaje trabajando sin que sea un problema y avisar por el chat global del que
junta muchos minerales. El 27/12 decidió: vetas **estáticas** (las que se rompen no le gustan), aviso cada 15 minutos y
`/TRABAJADORES`, raíces y pesca con las mismas reglas, imposible trabajar con varios personajes, y pieles que se cazan.

## Cómo se trabaja (D-540, `crates/ao-game/src/trabajo_continuo.rs`)

Los números están en `datos-editados/Dat/Trabajo.dat` y se cambian desde el editor de datos ("Trabajo: energía, avisos y límites").

- **Vetas y árboles no se agotan** y están donde estaban. Hierro solo: Minas Thyr y el primer piso de Minas Dorck; plata sola, el tercero de Dorck. Hierro y plata: Minas
  Thôrdore, Mina Kirle y Fuerte Central. Oro: Dungeon Veriil, Dungeon Fârzhé y Cavernas del Coloso.
- **La energía cuenta.** Antes volvía entera en menos de 20 segundos aunque siguieras trabajando, así que nunca se acababa. Ahora no vuelve mientras
  trabajás: la barra llena dura 20 minutos en tu oficio (Minero, Leñador, Pescador; el Druida con las raíces) y 8 en uno ajeno.
- **Descanso.** Al quedarse en cero, el personaje descansa 5 minutos y sigue solo, sin tocar nada. Si cortás el trabajo 10 segundos, o te atacan, la
  energía vuelve rápido como siempre: el que está atento no pierde los 5 minutos.
- **Hambre y sed.** El que trabaja come y toma de lo que lleva encima. Sin comida ni bebida no recupera energía y queda parado.
- **Un personaje por jugador.** De una cuenta trabaja uno solo; tampoco dos desde la misma conexión a internet
  (`PersonajesPorConexion`). Dos personas de la misma casa cuentan como una: si molesta, se sube a 2.
- **Aviso.** Cada 15 minutos, por el chat global, dónde trabajan los que llevan 5.000 o más de materia prima encima (unos 25 minutos de trabajo); desde
  10.000, también quién es. Un lingote cuenta por los minerales que lleva; la bóveda no cuenta. `/TRABAJADORES` muestra lo mismo cuando uno quiera.
- **Fabricar con la bóveda (D-542).** En una ciudad que no sea enemiga, las ventanas de fabricar cuentan también los materiales de la bóveda: gastan
  primero lo de encima y completan con lo guardado. Afuera cuenta sólo lo que se lleva.
- **Zonas seguras.** No se pesca (con caña ni con red), tala ni juntan raíces en las ciudades.

## Pieles y equipo contra jefes (D-541, `server-rs/tools/pieles.py`)

- El comerciante General ya no vende pieles: se cazan. Cada prenda pide unas doce veces menos (la Túnica Dorada: 125 de lobo, 65 de oso y 50 de lobo
  invernal; pedía 1.500, 800 y 600).
- Lobo 30% (antes 10), Oso Pardo 40% (12), Lobo Invernal 30% (12) y Huargo de Nieve 45% (15). El precio de venta baja lo mismo, para que cazarlas
  no dé más oro que antes.
- 36 osos pardos más (59 en total) en los campos de Ullathorpe, Illiandor y Suramei.
- La Espada Matadragones y el Arco Cazademonios llevan una vez y media el trabajo de un arma común de su nivel. Las otras armas contra jefes
  salen sólo de misiones.

## Cuánto cuesta el equipo

Horas de un trabajador del oficio con la skill en 100 y el personaje solo (con los descansos), y las pieles cazando a nivel alto. Sale de
`server-rs/tools/profesiones.py`. Atento, sin los descansos, los metales y la madera llevan un quinto menos.

| Por hora | Hierro | Plata | Oro | Madera | Piel de lobo | de oso | de lobo invernal |
|---|---|---|---|---|---|---|---|
| Lingotes, con extracción y fundición | 571 | 418 | 250 | 8.000 (leña) | 180 | 144 | 162 |

| Equipo completo | Horas de trabajo (la mitad de las clases) | Lo mismo en oro, cazando a nivel 45 |
|---|---|---|
| Sacro I (30–36) | 4,6 | 3,4 millones |
| Sacro II (37–42) | 6,0 | 4,5 millones |
| Sacro III (43–49) | 7,6 | 5,8 millones |
| Sacro IV (50) | 11,1 | 8,4 millones |

## Horas por clase

```
Horas del equipo               Sacro I              Sacro II             Sacro III              Sacro IV
Clérigo          5.3 (Cu1.6 Ca1.3 Es0.7 Ar1.6) 8.0 (Cu2.5 Ca2.0 Es1.1 Ar2.4) 9.4 (Cu2.9 Ca2.4 Es1.3 Ar2.8)13.2 (Cu4.4 Ca3.9 Es1.5 Ar3.5)
Mago                   3.3 (Cu0.6 Ca0.2 Ar2.5)       4.2 (Cu1.1 Ca0.3 Ar2.8)       4.8 (Cu1.3 Ca0.3 Ar3.2)       5.6 (Cu1.5 Ca0.4 Ar3.8)
Guerrero         5.3 (Cu1.6 Ca1.3 Es0.7 Ar1.6) 8.6 (Cu3.2 Ca2.0 Es1.1 Ar2.4)10.3 (Cu3.7 Ca2.4 Es1.3 Ar2.8)13.1 (Cu4.3 Ca3.9 Es1.5 Ar3.5)
Asesino          4.0 (Cu1.3 Ca1.3 Es0.7 Ar0.7) 4.8 (Cu1.0 Ca1.9 Es0.8 Ar1.0) 5.8 (Cu1.2 Ca2.2 Es1.2 Ar1.2) 8.5 (Cu1.6 Ca3.9 Es1.5 Ar1.6)
Ladrón                 2.1 (Cu1.3 Ca0.2 Ar0.7)       2.3 (Cu1.0 Ca0.2 Ar1.0) 3.3 (Cu1.2 Ca0.3 Es0.6 Ar1.2) 4.2 (Cu1.6 Ca0.4 Es0.6 Ar1.6)
Bardo                  1.5 (Cu0.6 Ca0.2 Ar0.7)       2.4 (Cu1.1 Ca0.3 Ar1.0) 3.3 (Cu1.2 Ca0.3 Es0.6 Ar1.2) 4.2 (Cu1.6 Ca0.4 Es0.6 Ar1.6)
Druida                 3.4 (Cu0.8 Ca0.2 Ar2.5)       4.2 (Cu1.1 Ca0.3 Ar2.8) 5.4 (Cu1.3 Ca0.3 Es0.6 Ar3.2) 6.2 (Cu1.5 Ca0.4 Es0.6 Ar3.8)
Gladiador        5.4 (Cu1.6 Ca1.3 Es0.7 Ar1.8) 8.6 (Cu3.2 Ca2.0 Es1.1 Ar2.4)10.3 (Cu3.7 Ca2.4 Es1.3 Ar2.8)13.1 (Cu4.3 Ca3.9 Es1.5 Ar3.5)
Paladín          5.3 (Cu1.6 Ca1.3 Es0.7 Ar1.6) 8.6 (Cu3.2 Ca2.0 Es1.1 Ar2.4)10.3 (Cu3.7 Ca2.4 Es1.3 Ar2.8)13.1 (Cu4.3 Ca3.9 Es1.5 Ar3.5)
Cazador                3.4 (Cu1.6 Ca1.3 Ar0.4)       5.7 (Cu3.2 Ca2.0 Ar0.5) 7.3 (Cu3.7 Ca2.4 Es0.6 Ar0.6) 9.5 (Cu4.3 Ca3.9 Es0.6 Ar0.7)
Mercenario       5.4 (Cu1.6 Ca1.3 Es0.7 Ar1.8) 8.6 (Cu3.2 Ca2.0 Es1.1 Ar2.4)10.3 (Cu3.7 Ca2.4 Es1.3 Ar2.8)13.1 (Cu4.3 Ca3.9 Es1.5 Ar3.5)
Nigromante       5.2 (Cu0.6 Ca1.3 Es0.7 Ar2.5) 6.3 (Cu1.1 Ca1.6 Es0.8 Ar2.8) 8.0 (Cu1.4 Ca2.2 Es1.2 Ar3.2)12.8 (Cu4.4 Ca2.9 Es1.8 Ar3.8)
```

Cu = cuerpo, Ca = cabeza, Es = escudo, Ar = arma.
