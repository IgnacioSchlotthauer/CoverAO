# Profesiones: cuánto trabajo cuesta el equipo y qué cambiar (P-157 a P-159)

Pedido del dueño (26/12): *"costo en horas trabajando x ítems calcula y equipación de cada uno, las equipaciones para derrotar
jefes suelen ser un poco más caras"*, materia prima dinámica y estática, dejar el personaje trabajando sin que sea un problema
y avisar por el chat global del que junta muchos minerales. **Nada de la segunda parte está programado: espera su decisión.**

## Cómo es hoy

Los números salen de `server-rs/tools/profesiones.py` (un trabajador del oficio con la skill en 100, un intento cada 0,9 s).

| Por hora | Hierro | Plata | Oro | Madera |
|---|---|---|---|---|
| Lingotes, con extracción y fundición | 690 | 509 | 308 | 10.000 (leña) |

| Equipo completo | Horas de trabajo (la mitad de las clases) | Lo mismo en oro, cazando a nivel 45 |
|---|---|---|
| Sacro I (30–36) | 4,4 | 3,1 millones |
| Sacro II (37–42) | 6,3 | 4,5 millones |
| Sacro III (43–49) | 7,5 | 5,4 millones |
| Sacro IV (50) | 10,4 | 7,5 millones |
| Los cuatro | 28,6 | 20,5 millones |

- **La energía no frena a nadie.** Cada golpe cuesta 2 y en el mismo tiempo se recuperan decenas. Lo que corta es la sed: a los 40
  minutos sin tomar la energía deja de volver, y a un Minero de nivel 50 se le acaba unos 8 minutos después.
- **Nada se agota.** Los 245 yacimientos (139 de hierro, 88 de plata, 18 de oro) y los árboles son infinitos.
- **A nadie se lo echa por dejar el personaje trabajando:** el Centinela del original, que pregunta una clave y echa al que no
  contesta, arranca apagado.
- **Las pieles las vende el Vendedor General sin límite** (800, 1.000 y 1.500). Cazar una lleva entre uno y dos minutos (hay 23 osos
  pardos en todo el mundo), así que nadie las caza y el sastre no depende de otro jugador. Con pieles cazadas, la Túnica Dorada
  llevaría 64 horas en vez de 4.
- **El equipo contra jefes no es más caro:** la Espada Matadragones lleva 1,3 horas, igual que una espada común de su nivel, y el
  Arco Cazademonios 0,6. Las otras armas de ese tipo salen sólo de misiones.

## Propuesta

1. **Vetas fijas**, hierro cerca de las ciudades: no se agotan. La energía pasa a contar: unos 20 minutos de trabajo, 5 de descanso, y el
   personaje arranca de nuevo solo. Rinden la mitad que hoy.
2. **Vetas ricas**, plata, oro y hierro en dungeons y zonas peligrosas: tienen unos 800 minerales (5 minutos), se rompen y aparece otra en
   otro lugar del mismo mapa. Rinden como hoy, así que el que está atento gana el doble que el que deja el personaje solo.
3. **Aviso global:** con 5.000 minerales encima, "Se corre la voz de que alguien junta una carga grande en Minas Thôrdore", sin nombre. Con
   10.000, con nombre. Cuentan los lingotes y la leña por lo que costó juntarlos, no cuenta la bóveda, como mucho uno cada 15 minutos por
   personaje, y no en zona segura.
4. **Un solo personaje trabajando por jugador**, para que dejarlo solo no se convierta en tener cinco.
5. **Pieles:** sacarlas de la tienda, bajar las cantidades a más o menos la doceava parte y sumar osos, para que una túnica lleve lo mismo que una
   armadura.
6. **Equipo contra jefes:** una vez y media el trabajo de uno común de su nivel.

## Horas por clase

```
Horas del equipo               Sacro I              Sacro II             Sacro III              Sacro IV
Clérigo          4.4 (Cu1.3 Ca1.1 Es0.6 Ar1.3) 6.6 (Cu2.1 Ca1.6 Es0.9 Ar1.9) 7.7 (Cu2.3 Ca1.9 Es1.1 Ar2.3)10.8 (Cu3.6 Ca3.2 Es1.2 Ar2.9)
Mago                   4.2 (Cu1.7 Ca0.4 Ar2.0)       6.1 (Cu3.1 Ca0.7 Ar2.3)       7.2 (Cu3.7 Ca0.8 Ar2.6)       8.2 (Cu4.1 Ca1.0 Ar3.1)
Guerrero         4.4 (Cu1.3 Ca1.1 Es0.6 Ar1.3) 7.1 (Cu2.6 Ca1.6 Es0.9 Ar1.9) 8.4 (Cu3.1 Ca1.9 Es1.1 Ar2.3)10.7 (Cu3.5 Ca3.2 Es1.2 Ar2.9)
Asesino          3.3 (Cu1.1 Ca1.1 Es0.6 Ar0.6) 6.1 (Cu3.0 Ca1.6 Es0.7 Ar0.9) 7.5 (Cu3.7 Ca1.8 Es1.0 Ar1.0)10.3 (Cu4.6 Ca3.2 Es1.2 Ar1.3)
Ladrón                 2.1 (Cu1.1 Ca0.4 Ar0.6)       4.4 (Cu3.0 Ca0.5 Ar0.9) 5.9 (Cu3.7 Ca0.7 Es0.5 Ar1.0) 7.5 (Cu4.6 Ca1.0 Es0.5 Ar1.3)
Bardo                  2.7 (Cu1.7 Ca0.4 Ar0.6)       4.6 (Cu3.1 Ca0.7 Ar0.9) 3.3 (Cu1.0 Ca0.8 Es0.5 Ar1.0) 7.5 (Cu4.6 Ca1.0 Es0.5 Ar1.3)
Druida                 4.5 (Cu2.0 Ca0.4 Ar2.0)       6.1 (Cu3.1 Ca0.7 Ar2.3) 7.6 (Cu3.7 Ca0.8 Es0.5 Ar2.6) 8.7 (Cu4.1 Ca1.0 Es0.5 Ar3.1)
Gladiador        4.5 (Cu1.3 Ca1.1 Es0.6 Ar1.5) 7.1 (Cu2.6 Ca1.6 Es0.9 Ar1.9) 8.4 (Cu3.1 Ca1.9 Es1.1 Ar2.3)10.7 (Cu3.5 Ca3.2 Es1.2 Ar2.9)
Paladín          4.4 (Cu1.3 Ca1.1 Es0.6 Ar1.3) 7.1 (Cu2.6 Ca1.6 Es0.9 Ar1.9) 8.4 (Cu3.1 Ca1.9 Es1.1 Ar2.3)10.7 (Cu3.5 Ca3.2 Es1.2 Ar2.9)
Cazador                2.8 (Cu1.3 Ca1.1 Ar0.3)       4.6 (Cu2.6 Ca1.6 Ar0.4) 6.0 (Cu3.1 Ca1.9 Es0.5 Ar0.5) 7.7 (Cu3.5 Ca3.2 Es0.5 Ar0.6)
Mercenario       4.5 (Cu1.3 Ca1.1 Es0.6 Ar1.5) 7.1 (Cu2.6 Ca1.6 Es0.9 Ar1.9) 8.4 (Cu3.1 Ca1.9 Es1.1 Ar2.3)10.7 (Cu3.5 Ca3.2 Es1.2 Ar2.9)
Nigromante       5.4 (Cu1.7 Ca1.1 Es0.6 Ar2.0) 7.3 (Cu3.1 Ca1.3 Es0.7 Ar2.3) 6.6 (Cu1.2 Ca1.8 Es1.0 Ar2.6)10.5 (Cu3.6 Ca2.4 Es1.5 Ar3.1)
```

Cu = cuerpo, Ca = cabeza, Es = escudo, Ar = arma. Las pieles, compradas con oro de cazar a nivel 45.
