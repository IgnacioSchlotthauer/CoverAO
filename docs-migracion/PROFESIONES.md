# Profesiones: cuánto trabajo cuesta el equipo y cómo se trabaja (P-157 a P-159, P-167 a P-172)

Pedido del dueño (26/12): *"costo en horas trabajando x ítems calcula y equipación de cada uno, las equipaciones para derrotar
jefes suelen ser un poco más caras"*, dejar el personaje trabajando sin que sea un problema y avisar por el chat global del que
junta muchos minerales. El 27/12 decidió: vetas **estáticas** (las que se rompen no le gustan), aviso cada 15 minutos y
`/TRABAJADORES`, raíces y pesca con las mismas reglas, imposible trabajar con varios personajes, y pieles que se cazan.

## Cómo se trabaja (D-540, `crates/ao-game/src/trabajo_continuo.rs`)

Los números están en `datos-editados/Dat/Trabajo.dat` y se cambian desde el editor de datos ("Trabajo: energía, avisos y límites").

- **Vetas y árboles no se agotan** y están donde estaban. Hierro solo: Minas Thyr y el primer piso de Minas Dorck; plata sola, el tercero de Dorck. Hierro y plata: Minas
  Thôrdore, Mina Kirle y Fuerte Central. Oro: Dungeon Veriil, Dungeon Fârzhé y Cavernas del Coloso.
- **Un clic (C-289).** Con la herramienta puesta, un clic en el yacimiento, el árbol o el agua y el personaje sigue solo hasta que camina, ataca o se
  queda sin energía. En la fragua, un clic funde todo el mineral.
- **La energía cuenta.** Antes volvía entera en menos de 20 segundos aunque siguieras trabajando, así que nunca se acababa. Ahora no vuelve mientras
  trabajás, tampoco si te pegan (D-600): la barra llena dura 20 minutos en tu oficio (Minero, Leñador, Pescador; el Druida con las raíces) y 8 en uno ajeno.
- **Al quedarse en cero** el personaje deja de trabajar. A los 10 segundos la energía empieza a volver rápido, y sigue con otro clic. Con el `.exe`
  viejo, que repite el intento con su macro, descansa 5 minutos y sigue.
- **Hambre y sed.** El que trabaja come y toma de lo que lleva encima. Sin comida ni bebida no recupera energía y queda parado.
- **Un personaje por jugador.** De una cuenta trabaja uno solo; tampoco dos desde la misma conexión a internet
  (`PersonajesPorConexion`). Dos personas de la misma casa cuentan como una: si molesta, se sube a 2.
- **Aviso.** Cada 15 minutos, por el chat global, dónde trabajan los que llevan 5.000 o más de materia prima encima (unos 25 minutos de trabajo); desde
  10.000, también quién es. Un lingote cuenta por los minerales que lleva; la bóveda no cuenta. `/TRABAJADORES` muestra lo mismo cuando uno quiera.
- **Fabricar con la bóveda (D-542).** En una ciudad que no sea enemiga, las ventanas de fabricar cuentan también los materiales de la bóveda: gastan
  primero lo de encima y completan con lo guardado. Afuera cuenta sólo lo que se lleva.
- **Minerales por lingote (D-601):** 12 de hierro, 24 de plata y 36 de oro. Están en `[LINGOTES]` de `Trabajo.dat`.
- **Lo que rinde.** De cada 100 intentos de minar sacan algo 12 con la habilidad en 0 y 83 con 100, y sube parejo (`[RENDIMIENTO]`). Con la fórmula del
  VB6 eran 11 con 7 puntos, 17 con 50 y 83 con 100: casi no se notaba subir la habilidad hasta el final. Talar, pescar y juntar raíces, un quinto más.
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

Horas de un trabajador del oficio con la skill en 100, con un minuto para recuperar la energía cada 20, y las pieles cazando a nivel alto. Sale de
`server-rs/tools/profesiones.py`.

| Por hora | Hierro | Plata | Oro | Madera | Piel de lobo | de oso | de lobo invernal |
|---|---|---|---|---|---|---|---|
| Lingotes, con extracción y fundición | 752 | 415 | 287 | 9.500 (leña) | 180 | 144 | 162 |

| Equipo completo | Horas de trabajo (la mitad de las clases) | Lo mismo en oro, cazando a nivel 45 |
|---|---|---|
| Sacro I (30–36) | 4,0 | 3,1 millones |
| Sacro II (37–42) | 5,3 | 4,0 millones |
| Sacro III (43–49) | 6,7 | 5,1 millones |
| Sacro IV (50) | 9,8 | 7,5 millones |

## Horas por clase

```
Horas del equipo               Sacro I              Sacro II             Sacro III              Sacro IV
Clérigo          4.6 (Cu1.4 Ca1.2 Es0.6 Ar1.5) 7.0 (Cu2.2 Ca1.7 Es0.9 Ar2.1) 8.3 (Cu2.5 Ca2.1 Es1.1 Ar2.5)11.7 (Cu3.9 Ca3.4 Es1.2 Ar3.1)
Mago                   3.1 (Cu0.6 Ca0.2 Ar2.2)       3.9 (Cu1.1 Ca0.3 Ar2.5)       4.5 (Cu1.3 Ca0.3 Ar2.9)       5.2 (Cu1.5 Ca0.4 Ar3.4)
Guerrero         4.6 (Cu1.4 Ca1.2 Es0.6 Ar1.5) 7.6 (Cu2.8 Ca1.7 Es0.9 Ar2.1) 9.0 (Cu3.3 Ca2.1 Es1.1 Ar2.5)11.5 (Cu3.8 Ca3.4 Es1.2 Ar3.1)
Asesino          3.4 (Cu1.1 Ca1.2 Es0.6 Ar0.5) 4.2 (Cu1.0 Ca1.7 Es0.7 Ar0.9) 5.2 (Cu1.2 Ca1.9 Es1.0 Ar1.0) 7.6 (Cu1.6 Ca3.4 Es1.2 Ar1.4)
Ladrón                 1.9 (Cu1.1 Ca0.2 Ar0.5)       2.1 (Cu1.0 Ca0.2 Ar0.9) 3.0 (Cu1.2 Ca0.3 Es0.5 Ar1.0) 3.9 (Cu1.6 Ca0.4 Es0.5 Ar1.4)
Bardo                  1.4 (Cu0.6 Ca0.2 Ar0.5)       2.3 (Cu1.1 Ca0.3 Ar0.9) 2.9 (Cu1.1 Ca0.3 Es0.5 Ar1.0) 3.9 (Cu1.6 Ca0.4 Es0.5 Ar1.4)
Druida                 3.2 (Cu0.8 Ca0.2 Ar2.2)       3.9 (Cu1.1 Ca0.3 Ar2.5) 5.0 (Cu1.3 Ca0.3 Es0.5 Ar2.9) 5.8 (Cu1.5 Ca0.4 Es0.5 Ar3.4)
Gladiador        4.7 (Cu1.4 Ca1.2 Es0.6 Ar1.5) 7.6 (Cu2.8 Ca1.7 Es0.9 Ar2.1) 9.0 (Cu3.3 Ca2.1 Es1.1 Ar2.5)11.5 (Cu3.8 Ca3.4 Es1.2 Ar3.1)
Paladín          4.6 (Cu1.4 Ca1.2 Es0.6 Ar1.5) 7.6 (Cu2.8 Ca1.7 Es0.9 Ar2.1) 9.0 (Cu3.3 Ca2.1 Es1.1 Ar2.5)11.5 (Cu3.8 Ca3.4 Es1.2 Ar3.1)
Cazador                3.0 (Cu1.4 Ca1.2 Ar0.4)       5.0 (Cu2.8 Ca1.7 Ar0.4) 6.4 (Cu3.3 Ca2.1 Es0.5 Ar0.5) 8.3 (Cu3.8 Ca3.4 Es0.5 Ar0.6)
Mercenario       4.7 (Cu1.4 Ca1.2 Es0.6 Ar1.5) 7.6 (Cu2.8 Ca1.7 Es0.9 Ar2.1) 9.0 (Cu3.3 Ca2.1 Es1.1 Ar2.5)11.5 (Cu3.8 Ca3.4 Es1.2 Ar3.1)
Nigromante       4.6 (Cu0.6 Ca1.2 Es0.6 Ar2.2) 5.7 (Cu1.1 Ca1.4 Es0.7 Ar2.5) 7.1 (Cu1.3 Ca1.9 Es1.0 Ar2.9)11.3 (Cu3.9 Ca2.5 Es1.5 Ar3.4)
```

Cu = cuerpo, Ca = cabeza, Es = escudo, Ar = arma.
