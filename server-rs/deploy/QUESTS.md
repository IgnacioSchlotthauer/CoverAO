# Crear misiones (quests)

Las misiones están en `datos-editados/Dat/Quests.dat`. El servidor las carga al arrancar si en
`server.toml` está `quests = true` (sección `[compat]`). Los jugadores las ven sólo con el cliente
nuevo: hacen doble clic sobre el NPC que las da y se abre la ventana de misiones.

## La forma fácil: el editor de datos

1. Abrí el editor de datos (ver `EDITOR-DATOS.md`) y entrá a **Otros archivos**.
2. Elegí **Misiones (quests de los gobernadores) — Dat/Quests.dat**.
3. Tocá **Nueva misión (copia de la última)**. Crea `[QUESTn]` copiando la última y sube
   `NumQuests` sola.
4. Cambiá los campos y tocá **Guardar [QUESTn]**. Al lado de cada campo dice qué es y, para NPCs y
   objetos, el nombre del número que pusiste. Si algo está mal (un NPC que no existe, una misión
   sin objetivos), te avisa al guardar.
5. Reiniciá el servidor para que la tome.

## A mano

El archivo se edita con cualquier editor que guarde en **Windows-1252 (ANSI)**, no en UTF-8. Las
líneas que empiezan con `'` son comentarios. Hay que subir `NumQuests` en `[INIT]`: el juego carga
de `QUEST1` hasta `QUEST<NumQuests>`.

```ini
[INIT]
NumQuests=13

[QUEST13]
Nombre=Goblins en la mina
Desc=Los goblins tomaron la mina vieja. Matá 20 y traeme 5 pieles de lobo.
NPC=151
Mapa=1
NivelMin=10
NivelMax=20
Matar1=505-20
Traer1=414-5
Oro=3000
Exp=4000
Obj1=38-20
Fin=Bien hecho. Los mineros te lo agradecen.
```

| Campo | Qué es |
|---|---|
| `Nombre` | Título que ve el jugador. Obligatorio. |
| `Desc` | Lo que cuenta el NPC (una sola línea, puede ser larga). |
| `NPC` | Número del NPC (en `NPCs.dat`) que la da. Tiene que ser un presentador (`NpcType=13`): 150 Aleroy, 151 Markman, 152 Namatuflê, 153 Johnson, 170 Malvor. |
| `Mapa` | Mapas donde ese NPC la ofrece, separados con guiones (`1-34`). Vacío: en todos. Sirve porque el mismo NPC está en varias ciudades. |
| `NivelMin`, `NivelMax` | Niveles entre los que se puede aceptar (0 o vacío: sin límite). |
| `Faccion` | 0 cualquiera, 1 Imperio (ciudadanos y Armada Real), 2 República (republicanos y Milicia), 3 Caos (renegados y Legión Oscura). |
| `Requiere` | Número de otra misión que hay que haber cobrado antes (cadenas de misiones). |
| `Repetible` | 1: se puede volver a hacer después de cobrarla. |
| `Matar1` .. `Matar5` | `NPC-cantidad`: criaturas a matar. Cuenta el que da el último golpe. |
| `Traer1` .. `Traer5` | `objeto-cantidad`: objetos que hay que tener en el inventario al cobrar; el NPC se los queda. |
| `Hablar` | NPC sobre el que hay que hacer doble clic (por ejemplo, llevar una carta). Los de `NpcType=14` sirven para esto. |
| `Entregar` | NPC con el que se cobra (vacío: el mismo que la da). |
| `Oro`, `Exp` | Premio en oro y experiencia. El oro que no entra en la billetera va al banco. |
| `Obj1` .. `Obj3` | `objeto-cantidad` de premio. Si no entra en el inventario, no deja cobrar hasta hacer lugar. |
| `Fin` | Lo que dice el NPC al pagar. |

Tiene que tener al menos un objetivo (`Matar`, `Traer` o `Hablar`).

## Para que quede equilibrada

- Mirá cuánta experiencia da cazar esas criaturas (en el editor, ficha del NPC): un buen premio de
  experiencia es más o menos lo que darían otras tantas criaturas, no diez veces más.
- El oro: en los primeros niveles alcanza con lo justo para pociones (unos cientos); en nivel 20
  unos miles; las de facción de nivel alto pueden dar más.
- Si la misión es repetible, que el premio sea menor que cazar lo mismo y vender el botín, si no
  todos la van a repetir sin parar.
- Los números de NPCs y objetos están en el editor (pestañas NPCs y Objetos).

## Poner el NPC en el mapa

Si el NPC que da la misión no está en la ciudad, ponelo con el editor de mapas (`EDITOR-MAPAS.md`)
en `datos-editados/Maps/mapaN.csm`, en un lugar a la vista y sin bloquear el paso.

## Ver cómo va

- Con el cliente nuevo: doble clic sobre el NPC, o `/QUEST` para ver el diario.
- `logs/Quests.log` registra quién aceptó, cobró o abandonó cada misión.
- Los errores del archivo salen al arrancar el servidor como `LoadQuests`.
- El avance de cada personaje está en su charfile, sección `[QUESTS]`.
